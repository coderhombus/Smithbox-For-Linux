//! Decides where the new dummy goes and which existing dummy it is modelled on.
//!
//! The new dummy is always a clone of one from the *same* model, so its parent and attach node
//! indices, flags and unknown fields are valid for that model by construction. Nothing is ever
//! copied from the Star-Lined Sword.
//!
//! See `docs/RESEARCH.md` for how the rule was derived from the reference models.

use anyhow::{ensure, Context, Result};

use crate::{
    config::{ModelOverride, Orientation, Rules},
    flver::{Dummy, Flver, Node},
};

type Vec3 = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// The donor dummy already sits at the base of the blade: cloned as is.
    Donor,
    /// Placed a fixed distance along the line between the two blade dummies.
    Blade,
    /// No blade dummies to check the donor against: cloned as is.
    DonorUnchecked,
    /// Placed by a per-model override.
    Override,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Donor => "donor",
            Self::Blade => "blade",
            Self::DonorUnchecked => "donor-unchecked",
            Self::Override => "override",
        }
    }
}

/// Builds the dummy to insert, or returns `None` if the model has nothing to anchor it to.
pub fn resolve(
    flver: &Flver,
    rules: &Rules,
    model: Option<&ModelOverride>,
) -> Result<Option<(Dummy, Method)>> {
    let donor_id = model.and_then(|m| m.donor_id);
    let distance = model.and_then(|m| m.blade_distance);
    let position = model.and_then(|m| m.position);

    let blade = Blade::find(flver, rules)?;
    let donor = flver.dummy(donor_id.unwrap_or(rules.donor_id));
    ensure!(
        donor_id.is_none() || donor.is_some(),
        "the donor dummy named in the override does not exist"
    );

    let (mut dummy, mut method) = match (donor, blade) {
        _ if position.is_some() => {
            let base = donor.or(blade.map(|b| b.start)).or(flver.dummies.first());
            let base = base.context("the model has no dummy to take the parent node from")?;
            let mut dummy = base.clone();
            dummy.set_position(position.expect("just checked"));
            (dummy, Method::Override)
        }
        (Some(donor), _) if donor_id.is_some() && distance.is_none() => {
            (donor.clone(), Method::Override)
        }
        (Some(donor), Some(blade)) if distance.is_none() && blade.has_at_base(flver, donor)? => {
            (donor.clone(), Method::Donor)
        }
        (_, Some(blade)) => {
            let method = match distance {
                Some(_) => Method::Override,
                None => Method::Blade,
            };
            let distance = distance.unwrap_or(rules.blade_distance);
            (blade.point_at(distance), method)
        }
        (Some(donor), None) => (donor.clone(), Method::DonorUnchecked),
        (None, None) => return Ok(None),
    };

    if rules.orientation == Orientation::StarLined {
        // Same facing as the vanilla dummy 800: forward along the blade, up along local +X. The
        // component of X along the blade is removed so that the two stay perpendicular.
        if let Some(forward) = normalize(dummy.forward()) {
            let x = [1.0, 0.0, 0.0];
            if let Some(up) = normalize(sub(x, scale(forward, dot(x, forward)))) {
                dummy.set_forward(scale(forward, 0.2));
                dummy.set_upward(scale(up, 0.1));
            }
        }
    }
    if let Some(model) = model {
        if let Some(forward) = model.forward {
            dummy.set_forward(forward);
            method = Method::Override;
        }
        if let Some(upward) = model.upward {
            dummy.set_upward(upward);
            method = Method::Override;
        }
    }

    ensure!(
        [dummy.position(), dummy.forward(), dummy.upward()]
            .iter()
            .flatten()
            .all(|v| v.is_finite()),
        "computed placement is not finite"
    );
    dummy.set_id(rules.dummy_id);
    Ok(Some((dummy, method)))
}

/// The line between the dummies that mark the base and the tip of the blade.
#[derive(Clone, Copy)]
struct Blade<'a> {
    start: &'a Dummy,
    /// Unit vector and length, in the space of `start`'s parent node.
    direction: Vec3,
    length: f32,
}

impl<'a> Blade<'a> {
    fn find(flver: &'a Flver, rules: &Rules) -> Result<Option<Self>> {
        let [start, end] = rules.blade_ids.map(|id| flver.dummy(id));
        let (Some(start), Some(end)) = (start, end) else {
            return Ok(None);
        };
        let line = sub(position_in(flver, end, start)?, start.position());
        let length = dot(line, line).sqrt();
        Ok(normalize(line).map(|direction| Self {
            start,
            direction,
            length,
        }))
    }

    /// Whether `dummy` is on the blade (not on the grip or guard) and close to its base.
    fn has_at_base(&self, flver: &Flver, dummy: &Dummy) -> Result<bool> {
        let offset = sub(
            position_in(flver, dummy, self.start)?,
            self.start.position(),
        );
        let along = dot(offset, self.direction);
        let across = sub(offset, scale(self.direction, along));
        let limit = self.length * MAX_BASE_FRACTION;
        Ok((0.0..=limit).contains(&along) && dot(across, across).sqrt() <= limit)
    }

    fn point_at(&self, distance: f32) -> Dummy {
        // Keep short blades (daggers, claws) from getting it near the tip.
        let distance = distance.min(self.length * MAX_BASE_FRACTION);
        let mut dummy = self.start.clone();
        dummy.set_position(add(self.start.position(), scale(self.direction, distance)));
        dummy
    }
}

/// How far up the blade still counts as "the base".
const MAX_BASE_FRACTION: f32 = 0.25;

/// Position of `dummy` expressed in the space of `reference`'s parent node.
fn position_in(flver: &Flver, dummy: &Dummy, reference: &Dummy) -> Result<Vec3> {
    if dummy.parent_node() == reference.parent_node() {
        return Ok(dummy.position());
    }
    let world = Transform::of_node(&flver.nodes, dummy.parent_node())?.apply(dummy.position());
    Transform::of_node(&flver.nodes, reference.parent_node())?.apply_inverse(world)
}

/// Affine transform for row vectors, matching `FLVER.Node.ComputeLocalTransform`.
struct Transform {
    rows: [Vec3; 3],
    translation: Vec3,
}

impl Transform {
    fn of_node(nodes: &[Node], index: i16) -> Result<Self> {
        let mut result = Self {
            rows: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: [0.0; 3],
        };
        let mut index = index;
        // A chain longer than the node count means the hierarchy loops.
        for _ in 0..=nodes.len() {
            if index < 0 {
                return Ok(result);
            }
            let node = nodes.get(index as usize).context("missing parent node")?;
            let local = Self::local(node);
            result = Self {
                rows: result.rows.map(|row| local.rotate(row)),
                translation: local.apply(result.translation),
            };
            index = node.parent;
        }
        anyhow::bail!("node hierarchy contains a loop")
    }

    fn local(node: &Node) -> Self {
        let [(sx, cx), (sy, cy), (sz, cz)] = node.rotation.map(f32::sin_cos);
        let rows = [0, 1, 2].map(|axis| {
            let mut v = [0.0; 3];
            v[axis] = node.scale[axis];
            v = [v[0], v[1] * cx - v[2] * sx, v[1] * sx + v[2] * cx];
            v = [v[0] * cz - v[1] * sz, v[0] * sz + v[1] * cz, v[2]];
            [v[0] * cy + v[2] * sy, v[1], v[2] * cy - v[0] * sy]
        });
        Self {
            rows,
            translation: node.translation,
        }
    }

    fn rotate(&self, v: Vec3) -> Vec3 {
        let [x, y, z] = self.rows;
        add(add(scale(x, v[0]), scale(y, v[1])), scale(z, v[2]))
    }

    fn apply(&self, v: Vec3) -> Vec3 {
        add(self.rotate(v), self.translation)
    }

    fn apply_inverse(&self, v: Vec3) -> Result<Vec3> {
        let v = sub(v, self.translation);
        let [x, y, z] = self.rows;
        let det = dot(x, cross(y, z));
        ensure!(det.abs() > 1e-9, "node transform cannot be inverted");
        Ok([
            dot(v, cross(y, z)) / det,
            dot(v, cross(z, x)) / det,
            dot(v, cross(x, y)) / det,
        ])
    }
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    a.map(|v| v * s)
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: Vec3) -> Option<Vec3> {
    let length = dot(v, v).sqrt();
    (length > 1e-4).then(|| scale(v, 1.0 / length))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_transform_round_trips() {
        let node = |parent, translation, rotation| Node {
            name: String::new(),
            parent,
            translation,
            rotation,
            scale: [1.0, 2.0, 0.5],
        };
        let nodes = [
            node(-1, [0.1, -0.2, 0.3], [0.3, -1.1, 2.0]),
            node(0, [1.0, 0.5, -0.4], [-0.7, 0.2, 0.9]),
        ];
        let transform = Transform::of_node(&nodes, 1).unwrap();
        let point = [0.4, -0.6, 1.5];
        let back = transform.apply_inverse(transform.apply(point)).unwrap();
        for (a, b) in back.iter().zip(point) {
            assert!((a - b).abs() < 1e-4, "{back:?}");
        }
    }

    #[test]
    fn rotation_matches_soulsformats_order() {
        // System.Numerics: v * Rx * Rz * Ry. (0,1,0) turned 90 degrees about X gives (0,0,1),
        // which Z leaves alone and 90 degrees about Y turns into (1,0,0).
        let quarter = std::f32::consts::FRAC_PI_2;
        let node = Node {
            name: String::new(),
            parent: -1,
            translation: [0.0; 3],
            rotation: [quarter, quarter, quarter],
            scale: [1.0; 3],
        };
        let v = Transform::local(&node).apply([0.0, 1.0, 0.0]);
        assert!((v[0] - 1.0).abs() < 1e-6 && v[1].abs() < 1e-6 && v[2].abs() < 1e-6);
    }

    #[test]
    fn looping_hierarchy_is_an_error() {
        let node = Node {
            name: String::new(),
            parent: 0,
            translation: [0.0; 3],
            rotation: [0.0; 3],
            scale: [1.0; 3],
        };
        assert!(Transform::of_node(&[node], 0).is_err());
    }
}
