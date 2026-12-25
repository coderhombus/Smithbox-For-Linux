//! Applies the rules to one weapon `partsbnd.dcx`.

use std::fmt;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::{
    bnd4,
    config::{ModelOverride, Rules},
    dcx,
    flver::{is_flver, Flver},
    placement,
};

/// Name of a weapon model file, e.g. `wp_a_0550_l.partsbnd.dcx`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct WeaponFile(String);

const SUFFIX: &str = ".partsbnd.dcx";

impl WeaponFile {
    pub fn new(number: u16, low_detail: bool) -> Self {
        let low = if low_detail { "_l" } else { "" };
        Self(format!("wp_a_{number:04}{low}{SUFFIX}"))
    }

    /// Recognises weapon models by name. Everything else (armour, hair, characters, ...) is refused.
    pub fn parse(file_name: &str) -> Option<Self> {
        let name = file_name.to_ascii_lowercase();
        let stem = name.strip_prefix("wp_a_")?.strip_suffix(SUFFIX)?;
        let number = stem.strip_suffix("_l").unwrap_or(stem);
        (number.len() == 4 && number.bytes().all(|b| b.is_ascii_digit())).then_some(Self(name))
    }

    pub fn file_name(&self) -> &str {
        &self.0
    }

    /// The four-digit model number, i.e. `EquipParamWeapon.equipModelId`.
    pub fn number(&self) -> &str {
        &self.0[5..9]
    }

    pub fn is_low_detail(&self) -> bool {
        self.0.ends_with(concat!("_l", ".partsbnd.dcx"))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelStatus {
    AlreadyPresent,
    /// Has no dummies to anchor a new one to (scabbards, quivers, ...).
    NoAnchor,
    Added {
        method: String,
        position: [f32; 3],
        parent_node: String,
    },
}

impl fmt::Display for ModelStatus {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::AlreadyPresent => f.write_str("already has the dummy"),
            Self::NoAnchor => f.write_str("no dummies to anchor to, left alone"),
            Self::Added {
                method,
                position: [x, y, z],
                parent_node,
            } => write!(
                f,
                "dummy added at ({x:.4}, {y:.4}, {z:.4}) on {parent_node} [{method}]"
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelReport {
    pub model: String,
    #[serde(flatten)]
    pub status: ModelStatus,
}

pub struct Patched {
    /// The new file, or `None` if no model in it needed a change.
    pub data: Option<Vec<u8>>,
    pub models: Vec<ModelReport>,
}

pub fn patch_partsbnd(
    input: &[u8],
    rules: &Rules,
    model_override: Option<&ModelOverride>,
) -> Result<Patched> {
    let mut bnd = dcx::decompress(input)?;
    let mut models = vec![];
    let mut changed = false;

    for index in 0..bnd4::entries(&bnd)?.len() {
        // Offsets move whenever a model grows, so look the entry up again each time.
        let entry = bnd4::entries(&bnd)?.swap_remove(index);
        let raw = &bnd[entry.offset..entry.offset + entry.len];
        if !is_flver(raw) {
            continue;
        }
        let name = entry.file_name().to_owned();
        let (status, patched) =
            patch_flver(raw, rules, model_override).with_context(|| name.clone())?;
        models.push(ModelReport {
            model: name,
            status,
        });
        if let Some(patched) = patched {
            bnd = bnd4::replace(&bnd, &entry, &patched)?;
            changed = true;
        }
    }

    Ok(Patched {
        data: changed.then(|| dcx::compress_stored(&bnd)).transpose()?,
        models,
    })
}

fn patch_flver(
    raw: &[u8],
    rules: &Rules,
    model: Option<&ModelOverride>,
) -> Result<(ModelStatus, Option<Vec<u8>>)> {
    let flver = Flver::parse(raw)?;
    if flver.dummy(rules.dummy_id).is_some() {
        return Ok((ModelStatus::AlreadyPresent, None));
    }
    // Scabbards and the like share the file with the weapon. They have no dummies of their own, so
    // they are left alone even if the weapon has an override.
    if flver.dummies.is_empty() {
        return Ok((ModelStatus::NoAnchor, None));
    }
    let Some((dummy, method)) = placement::resolve(&flver, rules, model)? else {
        return Ok((ModelStatus::NoAnchor, None));
    };
    let parent = usize::try_from(dummy.parent_node()).ok();
    let status = ModelStatus::Added {
        method: method.as_str().to_owned(),
        position: dummy.position(),
        parent_node: parent
            .and_then(|index| flver.nodes.get(index))
            .map_or_else(|| "-".to_owned(), |node| node.name.clone()),
    };
    Ok((status, Some(flver.with_dummy(&dummy)?)))
}
