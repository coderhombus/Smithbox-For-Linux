//! Just enough of FLVER2 to read dummies/nodes and to insert one more dummy.
//!
//! Layout: `SoulsFormats/Formats/FLVER/FLVER2/*.cs`, `FLVER/Dummy.cs`, `FLVER/Node.cs`.
//!
//! The file is edited in place rather than deserialised and rewritten: 64 bytes are inserted at the
//! end of the dummy table and the header fields that hold absolute offsets are moved along. Nothing
//! else changes, so vertex data, materials and unknown fields survive byte for byte.

use anyhow::{bail, ensure, Context, Result};

use crate::bytes::{i16_at, put, slice, u32_at, usize32_at, utf16_at, vec3_at};

/// The version used by Elden Ring's own models.
pub const VERSION: u32 = 0x2001A;

const HEADER_LEN: usize = 0x80;
pub const DUMMY_LEN: usize = 0x40;
const MATERIAL_LEN: usize = 0x20;
const NODE_LEN: usize = 0x80;
const MESH_LEN: usize = 0x30;
const FACE_SET_LEN: usize = 0x20;
const VERTEX_BUFFER_LEN: usize = 0x20;
const BUFFER_LAYOUT_LEN: usize = 0x10;
const TEXTURE_LEN: usize = 0x20;
const SKELETON_SET_LEN: usize = 0x20;

/// One dummy polygon, kept in its raw form so that unknown fields are carried over when cloning.
#[derive(Clone, Debug, PartialEq)]
pub struct Dummy(pub [u8; DUMMY_LEN]);

impl Dummy {
    fn vec3(&self, offset: usize) -> [f32; 3] {
        vec3_at(&self.0, offset).expect("fixed-size record")
    }

    fn set_vec3(&mut self, offset: usize, value: [f32; 3]) {
        for (i, v) in value.into_iter().enumerate() {
            self.0[offset + i * 4..][..4].copy_from_slice(&v.to_le_bytes());
        }
    }

    pub fn position(&self) -> [f32; 3] {
        self.vec3(0x00)
    }
    pub fn set_position(&mut self, value: [f32; 3]) {
        self.set_vec3(0x00, value)
    }
    pub fn forward(&self) -> [f32; 3] {
        self.vec3(0x10)
    }
    pub fn set_forward(&mut self, value: [f32; 3]) {
        self.set_vec3(0x10, value)
    }
    pub fn upward(&self) -> [f32; 3] {
        self.vec3(0x20)
    }
    pub fn set_upward(&mut self, value: [f32; 3]) {
        self.set_vec3(0x20, value);
        self.0[0x2F] = 1; // UseUpwardVector
    }
    pub fn id(&self) -> i16 {
        i16_at(&self.0, 0x1C).expect("fixed-size record")
    }
    pub fn set_id(&mut self, id: i16) {
        self.0[0x1C..0x1E].copy_from_slice(&id.to_le_bytes());
    }
    /// Node whose space the position is given in.
    pub fn parent_node(&self) -> i16 {
        i16_at(&self.0, 0x1E).expect("fixed-size record")
    }
    /// Bone the dummy follows at runtime; -1 for none.
    pub fn attach_node(&self) -> i16 {
        i16_at(&self.0, 0x2C).expect("fixed-size record")
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub parent: i16,
    pub translation: [f32; 3],
    /// Euler radians, applied in X, Z, Y order.
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

struct Tables {
    dummies: usize,
    materials: usize,
    nodes: usize,
    meshes: usize,
    face_sets: usize,
    vertex_buffers: usize,
    buffer_layouts: usize,
    textures: usize,
    skeletons: usize,
    end: usize,
    data: usize,
}

pub struct Flver<'a> {
    raw: &'a [u8],
    tables: Tables,
    pub dummies: Vec<Dummy>,
    pub nodes: Vec<Node>,
}

pub fn is_flver(raw: &[u8]) -> bool {
    raw.starts_with(b"FLVER\0")
}

impl<'a> Flver<'a> {
    pub fn parse(raw: &'a [u8]) -> Result<Self> {
        ensure!(raw.starts_with(b"FLVER\0L\0"), "not a little-endian FLVER");
        let version = u32_at(raw, 0x08)?;
        ensure!(
            version == VERSION,
            "unsupported FLVER version {version:#x} (expected {VERSION:#x})"
        );
        ensure!(slice(raw, 0x49, 1)? == [1], "FLVER strings are not Unicode");

        // Tables follow the header back to back, in this order.
        let mut cursor = HEADER_LEN;
        let mut table = |count: usize, len: usize| -> Result<usize> {
            let start = cursor;
            cursor = count
                .checked_mul(len)
                .and_then(|size| start.checked_add(size))
                .filter(|end| *end <= raw.len())
                .context("FLVER table exceeds the file")?;
            Ok(start)
        };
        let count = |offset| usize32_at(raw, offset);
        let tables = Tables {
            dummies: table(count(0x14)?, DUMMY_LEN)?,
            materials: table(count(0x18)?, MATERIAL_LEN)?,
            nodes: table(count(0x1C)?, NODE_LEN)?,
            meshes: table(count(0x20)?, MESH_LEN)?,
            face_sets: table(count(0x50)?, FACE_SET_LEN)?,
            vertex_buffers: table(count(0x24)?, VERTEX_BUFFER_LEN)?,
            buffer_layouts: table(count(0x54)?, BUFFER_LAYOUT_LEN)?,
            textures: table(count(0x58)?, TEXTURE_LEN)?,
            skeletons: table(1, SKELETON_SET_LEN)?,
            end: cursor,
            data: count(0x0C)?,
        };
        ensure!(
            tables.data.is_multiple_of(16) && (tables.end..=raw.len()).contains(&tables.data),
            "FLVER data offset is out of range"
        );

        let dummies = (tables.dummies..tables.materials)
            .step_by(DUMMY_LEN)
            .map(|at| Ok(Dummy(crate::bytes::array(raw, at)?)))
            .collect::<Result<_>>()?;
        let nodes = (tables.nodes..tables.meshes)
            .step_by(NODE_LEN)
            .map(|at| {
                Ok(Node {
                    translation: vec3_at(raw, at)?,
                    name: utf16_at(raw, usize32_at(raw, at + 0x0C)?)?,
                    rotation: vec3_at(raw, at + 0x10)?,
                    parent: i16_at(raw, at + 0x1C)?,
                    scale: vec3_at(raw, at + 0x20)?,
                })
            })
            .collect::<Result<_>>()?;

        Ok(Self {
            raw,
            tables,
            dummies,
            nodes,
        })
    }

    pub fn dummy(&self, id: i16) -> Option<&Dummy> {
        self.dummies.iter().find(|dummy| dummy.id() == id)
    }

    /// Returns a copy of the file with `dummy` appended to the dummy table.
    pub fn with_dummy(&self, dummy: &Dummy) -> Result<Vec<u8>> {
        ensure!(
            self.dummy(dummy.id()).is_none(),
            "dummy {} already exists",
            dummy.id()
        );
        for node in [dummy.parent_node(), dummy.attach_node()] {
            ensure!(
                node == -1 || usize::try_from(node).is_ok_and(|node| node < self.nodes.len()),
                "dummy refers to missing node {node}"
            );
        }

        let mut out = self.raw.to_vec();
        for field in self.offset_fields() {
            let value = usize32_at(self.raw, field)?;
            if value == 0 {
                continue; // "not present"
            }
            // Everything these fields can point at lives between the tables and the vertex data. A
            // value outside that range means the layout is not what we think it is.
            if !(self.tables.end..=self.tables.data).contains(&value) {
                bail!("unexpected offset {value:#x} in FLVER field {field:#x}");
            }
            put(&mut out, field, &((value + DUMMY_LEN) as u32).to_le_bytes())?;
        }
        let count = self.dummies.len() as u32 + 1;
        put(&mut out, 0x14, &count.to_le_bytes())?;

        let at = self.tables.materials;
        out.splice(at..at, dummy.0);

        // Re-read the result: the original dummies and nodes must come back unchanged.
        let check = Flver::parse(&out).context("patched FLVER does not parse")?;
        ensure!(
            check.dummies.split_last() == Some((dummy, &self.dummies[..]))
                && check.nodes.len() == self.nodes.len()
                && check
                    .nodes
                    .iter()
                    .zip(&self.nodes)
                    .all(|(a, b)| a.name == b.name),
            "patched FLVER failed verification"
        );
        Ok(out)
    }

    /// Locations of every field that holds an absolute file offset. Face set and vertex buffer
    /// offsets are relative to the data section and therefore stay as they are.
    fn offset_fields(&self) -> Vec<usize> {
        let t = &self.tables;
        let mut fields = vec![0x0C]; // data offset
        let mut table = |start: usize, end: usize, len: usize, offsets: &[usize]| {
            for record in (start..end).step_by(len) {
                fields.extend(offsets.iter().map(|offset| record + offset));
            }
        };
        table(t.materials, t.nodes, MATERIAL_LEN, &[0x00, 0x04, 0x14]); // name, MTD, GX list
        table(t.nodes, t.meshes, NODE_LEN, &[0x0C]); // name
        table(t.meshes, t.face_sets, MESH_LEN, &[0x18, 0x1C, 0x24, 0x2C]); // bounds, bones, face sets, buffers
        table(t.buffer_layouts, t.textures, BUFFER_LAYOUT_LEN, &[0x0C]); // members
        table(t.textures, t.skeletons, TEXTURE_LEN, &[0x00, 0x04]); // path, type
        table(t.skeletons, t.end, SKELETON_SET_LEN, &[0x04, 0x08]); // both skeletons
        debug_assert!(t.face_sets <= t.vertex_buffers && t.vertex_buffers <= t.buffer_layouts);
        fields
    }
}
