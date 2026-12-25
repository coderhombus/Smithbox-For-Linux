//! BND4 container, limited to the variant used by Elden Ring `partsbnd` files.
//! Layout: `SoulsFormats/Formats/Binder/BND4/BND4.cs`, `BinderFileHeader.ReadBinder4FileHeader`.

use anyhow::{ensure, Context, Result};

use crate::bytes::{put, slice, u32_at, usize32_at, usize64_at, utf16_at};

const HEADER_LEN: usize = 0x40;
const ENTRY_LEN: usize = 0x24;
/// IDs | Names1 | Names2 | Compression, i.e. the layout with 0x24-byte entries.
const FORMAT: u8 = 0x74;

#[derive(Clone, Debug)]
pub struct Entry {
    pub id: u32,
    /// Full internal path, e.g. `N:\GR\data\...\WP_A_0550.flver`.
    pub name: String,
    header: usize,
    pub offset: usize,
    pub len: usize,
}

impl Entry {
    pub fn file_name(&self) -> &str {
        self.name.rsplit(['\\', '/']).next().unwrap_or(&self.name)
    }
}

pub fn entries(bnd: &[u8]) -> Result<Vec<Entry>> {
    ensure!(bnd.starts_with(b"BND4"), "not a BND4 file");
    ensure!(
        slice(bnd, 8, 4)? == [0, 0, 1, 0]
            && usize64_at(bnd, 0x10)? == HEADER_LEN
            && usize64_at(bnd, 0x20)? == ENTRY_LEN
            && slice(bnd, 0x30, 2)? == [1, FORMAT],
        "unsupported BND4 variant"
    );
    (0..usize32_at(bnd, 0xC)?)
        .map(|i| {
            let header = HEADER_LEN + i * ENTRY_LEN;
            slice(bnd, header, ENTRY_LEN)?;
            let len = usize64_at(bnd, header + 0x08)?;
            ensure!(
                usize64_at(bnd, header + 0x10)? == len,
                "compressed BND4 entries are not supported"
            );
            let offset = usize32_at(bnd, header + 0x18)?;
            slice(bnd, offset, len)?;
            Ok(Entry {
                id: u32_at(bnd, header + 0x1C)?,
                name: utf16_at(bnd, usize32_at(bnd, header + 0x20)?)?,
                header,
                offset,
                len,
            })
        })
        .collect()
}

/// Replaces the contents of `entry` and shifts whatever follows it.
///
/// The size change must be a multiple of 16 so that the alignment of all later files is preserved
/// without touching the padding.
pub fn replace(bnd: &[u8], entry: &Entry, contents: &[u8]) -> Result<Vec<u8>> {
    let delta = contents
        .len()
        .checked_sub(entry.len)
        .filter(|delta| delta % 16 == 0)
        .context("replacement must grow by a multiple of 16 bytes")?;
    let end = entry.offset + entry.len;

    let mut out = Vec::with_capacity(bnd.len() + delta);
    out.extend_from_slice(slice(bnd, 0, entry.offset)?);
    out.extend_from_slice(contents);
    out.extend_from_slice(&bnd[end..]);

    let len = (contents.len() as u64).to_le_bytes();
    put(&mut out, entry.header + 0x08, &len)?;
    put(&mut out, entry.header + 0x10, &len)?;
    for other in entries(bnd)? {
        if other.header != entry.header && other.offset >= end {
            let offset = u32::try_from(other.offset + delta).context("BND4 is too large")?;
            put(&mut out, other.header + 0x18, &offset.to_le_bytes())?;
        }
    }
    Ok(out)
}
