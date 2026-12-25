//! Bounds-checked little-endian access. Every input is an untrusted file, so nothing here panics.

use anyhow::{Context, Result};

pub fn slice(data: &[u8], offset: usize, len: usize) -> Result<&[u8]> {
    offset
        .checked_add(len)
        .and_then(|end| data.get(offset..end))
        .with_context(|| format!("unexpected end of data at {offset:#x} (+{len:#x})"))
}

pub fn array<const N: usize>(data: &[u8], offset: usize) -> Result<[u8; N]> {
    Ok(slice(data, offset, N)?.try_into().expect("length checked"))
}

macro_rules! readers {
    ($($name:ident: $ty:ty),*) => {$(
        pub fn $name(data: &[u8], offset: usize) -> Result<$ty> {
            Ok(<$ty>::from_le_bytes(array(data, offset)?))
        }
    )*};
}
readers!(i16_at: i16, u32_at: u32, i64_at: i64, u64_at: u64, f32_at: f32);

pub fn usize32_at(data: &[u8], offset: usize) -> Result<usize> {
    Ok(u32_at(data, offset)? as usize)
}

pub fn usize64_at(data: &[u8], offset: usize) -> Result<usize> {
    usize::try_from(u64_at(data, offset)?).context("64-bit offset out of range")
}

pub fn vec3_at(data: &[u8], offset: usize) -> Result<[f32; 3]> {
    Ok([
        f32_at(data, offset)?,
        f32_at(data, offset + 4)?,
        f32_at(data, offset + 8)?,
    ])
}

pub fn put(data: &mut [u8], offset: usize, value: &[u8]) -> Result<()> {
    offset
        .checked_add(value.len())
        .and_then(|end| data.get_mut(offset..end))
        .with_context(|| format!("write out of bounds at {offset:#x}"))?
        .copy_from_slice(value);
    Ok(())
}

/// Reads a NUL-terminated UTF-16LE string.
pub fn utf16_at(data: &[u8], mut offset: usize) -> Result<String> {
    let mut units = vec![];
    loop {
        match u16::from_le_bytes(array(data, offset)?) {
            0 => return Ok(String::from_utf16_lossy(&units)),
            unit => units.push(unit),
        }
        offset += 2;
    }
}
