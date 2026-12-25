//! Builds small synthetic files, so that no game assets are needed in the repository.
#![allow(dead_code)]

use std::{fs, path::Path};

use aes::{
    cipher::{generic_array::GenericArray, BlockEncrypt, KeyInit},
    Aes128,
};
use er_weapon_dummy_core::{archive::path_hash, dcx};

pub fn put32(data: &mut [u8], at: usize, value: usize) {
    data[at..at + 4].copy_from_slice(&(value as u32).to_le_bytes());
}
fn put64(data: &mut [u8], at: usize, value: usize) {
    data[at..at + 8].copy_from_slice(&(value as u64).to_le_bytes());
}
pub fn get32(data: &[u8], at: usize) -> usize {
    u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize
}
fn put_vec3(data: &mut [u8], at: usize, value: [f32; 3]) {
    for (i, v) in value.into_iter().enumerate() {
        data[at + i * 4..][..4].copy_from_slice(&v.to_le_bytes());
    }
}
fn utf16(text: &str) -> Vec<u8> {
    let units = text.encode_utf16().chain([0]);
    units.flat_map(u16::to_le_bytes).collect()
}

/// `(id, parent node, position)`
pub type TestDummy = (i16, i16, [f32; 3]);

/// Node 1 is a child of node 0 and shifted by this much.
pub const NODE_1_SHIFT: [f32; 3] = [0.0, 0.5, 0.0];

/// A FLVER with every table populated, so that each kind of offset field is exercised.
pub fn flver(dummies: &[TestDummy]) -> Vec<u8> {
    let materials = 0x80 + dummies.len() * 0x40;
    let nodes = materials + 0x20;
    let meshes = nodes + 2 * 0x80;
    let face_sets = meshes + 0x30;
    let buffers = face_sets + 0x20;
    let layouts = buffers + 0x20;
    let textures = layouts + 0x10;
    let skeletons = textures + 0x20;
    let mut out = vec![0; skeletons + 0x20];
    out[..8].copy_from_slice(b"FLVER\0L\0");
    put32(&mut out, 0x08, 0x2001A);
    for (at, count) in [
        (0x14, dummies.len()),
        (0x18, 1),
        (0x1C, 2),
        (0x20, 1),
        (0x24, 1),
        (0x50, 1),
        (0x54, 1),
        (0x58, 1),
    ] {
        put32(&mut out, at, count);
    }
    out[0x49] = 1;

    for (i, (id, parent, position)) in dummies.iter().enumerate() {
        let at = 0x80 + i * 0x40;
        put_vec3(&mut out, at, *position);
        put_vec3(&mut out, at + 0x10, [0.0, -0.1, 0.0]);
        out[at + 0x1C..][..2].copy_from_slice(&id.to_le_bytes());
        out[at + 0x1E..][..2].copy_from_slice(&parent.to_le_bytes());
        put_vec3(&mut out, at + 0x20, [0.0, 0.0, -0.05]);
        out[at + 0x2C..][..2].copy_from_slice(&(-1i16).to_le_bytes());
        out[at + 0x2F] = 1;
        put32(&mut out, at + 0x34, 0xDEAD_0000 + i); // unknown, must survive cloning
    }
    for (i, parent) in [-1i16, 0].into_iter().enumerate() {
        let at = nodes + i * 0x80;
        put_vec3(&mut out, at, [[0.0; 3], NODE_1_SHIFT][i]);
        out[at + 0x1C..][..2].copy_from_slice(&parent.to_le_bytes());
        put_vec3(&mut out, at + 0x20, [1.0; 3]);
    }

    let blobs = [
        (materials, "material"),
        (materials + 0x04, "mtd"),
        (materials + 0x14, "gx"),
        (nodes + 0x0C, "root"),
        (nodes + 0x80 + 0x0C, "Dummy_Blade"),
        (meshes + 0x18, "bounds"),
        (meshes + 0x1C, "bones"),
        (meshes + 0x24, "faces"),
        (meshes + 0x2C, "buffers"),
        (layouts + 0x0C, "members"),
        (textures, "texture"),
        (textures + 0x04, "type"),
        (skeletons + 0x04, "skeleton"),
        (skeletons + 0x08, "skeletons"),
    ];
    for (field, text) in blobs {
        let at = out.len();
        put32(&mut out, field, at);
        out.extend(utf16(text));
    }
    out.resize(out.len().next_multiple_of(16), 0);
    let data = out.len();
    put32(&mut out, 0x0C, data);
    // Relative to the data section, so these must not move.
    put32(&mut out, face_sets + 0x0C, 0x10);
    put32(&mut out, buffers + 0x1C, 0x20);
    out.extend((0..0x100).map(|i| i as u8));
    out
}

pub fn bnd(files: &[(u32, &str, &[u8])]) -> Vec<u8> {
    let mut out = vec![0; 0x40 + files.len() * 0x24];
    out[..4].copy_from_slice(b"BND4");
    out[0x0A] = 1;
    put32(&mut out, 0x0C, files.len());
    put64(&mut out, 0x10, 0x40);
    out[0x18..0x20].copy_from_slice(b"07D7R6\0\0");
    put64(&mut out, 0x20, 0x24);
    out[0x30..0x32].copy_from_slice(&[1, 0x74]);
    for (i, (id, name, _)) in files.iter().enumerate() {
        let (at, name_at) = (0x40 + i * 0x24, out.len());
        put32(&mut out, at + 0x1C, *id as usize);
        put32(&mut out, at + 0x20, name_at);
        out.extend(utf16(&format!("N:\\GR\\data\\{name}")));
    }
    for (i, (_, _, data)) in files.iter().enumerate() {
        out.resize(out.len().next_multiple_of(16), 0);
        let (at, data_at) = (0x40 + i * 0x24, out.len());
        out[at] = 0x40;
        put32(&mut out, at + 0x04, 0xFFFF_FFFF);
        put64(&mut out, at + 0x08, data.len());
        put64(&mut out, at + 0x10, data.len());
        put32(&mut out, at + 0x18, data_at);
        out.extend_from_slice(data);
    }
    out
}

/// A sword-like weapon with a scabbard that has no dummies, like the Uchigatana.
pub fn weapon(dummies: &[TestDummy]) -> Vec<u8> {
    let (main, scabbard) = (flver(dummies), flver(&[]));
    let bnd = bnd(&[
        (100, "wp.tpf", b"texture!"),
        (200, "wp.flver", &main),
        (201, "wp_1.flver", &scabbard),
        (400, "wp.anibnd", b"animation"),
    ]);
    dcx::compress_stored(&bnd).unwrap()
}

/// Donor 120 at the base of a 1 m blade.
pub const SWORD: &[TestDummy] = &[
    (120, 1, [0.0, -0.1, 0.0]),
    (300, 1, [0.0, -0.05, 0.0]),
    (301, 1, [0.0, -1.05, 0.0]),
];
/// Already has the dummy.
pub const STAR_LINED: &[TestDummy] = &[(120, 1, [0.0; 3]), (800, 1, [0.0, -0.17, 0.0])];

/// Writes an archive pair with an unencrypted header and AES-encrypted contents.
pub fn write_archive(game: &Path, name: &str, files: &[(&str, Vec<u8>)]) {
    let key = [7u8; 16];
    let cipher = Aes128::new(&key.into());
    let entries = 0x20 + 8;
    let mut header = vec![0; entries + files.len() * 0x28];
    header[..5].copy_from_slice(b"BHD5\xFF");
    put32(&mut header, 0x10, 1);
    put32(&mut header, 0x14, 0x20);
    put32(&mut header, 0x20, files.len());
    put32(&mut header, 0x24, entries);
    let mut data = vec![0xEE; 0x30];
    for (i, (path, contents)) in files.iter().enumerate() {
        let (at, key_at) = (entries + i * 0x28, header.len());
        header[at..at + 8].copy_from_slice(&path_hash(path).to_le_bytes());
        put32(&mut header, at + 0x08, contents.len());
        put32(&mut header, at + 0x0C, contents.len());
        put64(&mut header, at + 0x10, data.len());
        put64(&mut header, at + 0x20, key_at);
        let mut contents = contents.clone();
        let encrypted = contents.len().min(0x400) / 16 * 16;
        for block in contents[..encrypted].chunks_exact_mut(16) {
            cipher.encrypt_block(GenericArray::from_mut_slice(block));
        }
        data.extend(contents);
        header.extend(key);
        header.extend(2u32.to_le_bytes());
        for value in [0, encrypted as i64, -1, -1] {
            header.extend(value.to_le_bytes());
        }
    }
    fs::write(game.join(format!("{name}.bhd")), header).unwrap();
    fs::write(game.join(format!("{name}.bdt")), data).unwrap();
}
