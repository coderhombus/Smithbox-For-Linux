//! DCX container. Layout: `SoulsFormats/Formats/DCX.cs`, `DecompressDCXKRAK`/`DecompressDCXDFLT`.
//!
//! Output is always written as *stored* Kraken: the normal `KRAK` header, with every 256 KiB block
//! flagged as uncompressed (`CC 06`). That needs no Oodle encoder, and it is how the hand-made
//! Uchigatana file that is known to work in game is encoded.

use std::io::Read;

use anyhow::{bail, ensure, Context, Result};

use crate::bytes::slice;

const HEADER_LEN: usize = 0x4C;
const BLOCK_LEN: usize = 0x40000;
const STORED_BLOCK: [u8; 2] = [0xCC, 0x06];
/// Largest payload accepted; guards against allocating from a corrupt header.
const MAX_LEN: usize = 1 << 30;

fn be32(data: &[u8], offset: usize) -> Result<usize> {
    let bytes = slice(data, offset, 4)?;
    Ok(u32::from_be_bytes(bytes.try_into().expect("length checked")) as usize)
}

pub fn decompress(data: &[u8]) -> Result<Vec<u8>> {
    ensure!(data.starts_with(b"DCX\0"), "not a DCX file");
    ensure!(slice(data, 0x18, 4)? == b"DCS\0", "unsupported DCX header");
    ensure!(slice(data, 0x24, 4)? == b"DCP\0", "unsupported DCX header");
    ensure!(slice(data, 0x44, 4)? == b"DCA\0", "unsupported DCX header");
    let raw_len = be32(data, 0x1C)?;
    let packed_len = be32(data, 0x20)?;
    ensure!(raw_len <= MAX_LEN, "DCX payload is implausibly large");
    let packed = slice(data, HEADER_LEN, packed_len)?;

    let raw = match slice(data, 0x28, 4)? {
        b"KRAK" => match read_stored(packed, raw_len) {
            Some(raw) => raw,
            None => {
                let mut raw = vec![0; raw_len];
                let written = oozextract::Extractor::new()
                    .read_from_slice(packed, &mut raw)
                    .map_err(|e| anyhow::anyhow!("Kraken decompression failed: {e:?}"))?;
                ensure!(written == raw_len, "Kraken stream is truncated");
                raw
            }
        },
        b"DFLT" => {
            let mut raw = Vec::with_capacity(raw_len);
            flate2::read::ZlibDecoder::new(packed)
                .take(raw_len as u64 + 1)
                .read_to_end(&mut raw)
                .context("zlib decompression failed")?;
            raw
        }
        other => bail!(
            "unsupported DCX compression {:?}",
            String::from_utf8_lossy(other)
        ),
    };
    ensure!(raw.len() == raw_len, "DCX payload has the wrong length");
    Ok(raw)
}

/// Unpacks a stream made only of stored blocks, or returns `None` if it is anything else.
fn read_stored(packed: &[u8], raw_len: usize) -> Option<Vec<u8>> {
    let mut raw = Vec::with_capacity(raw_len);
    let mut rest = packed;
    while raw.len() < raw_len {
        rest = rest.strip_prefix(&STORED_BLOCK)?;
        let len = BLOCK_LEN.min(raw_len - raw.len());
        raw.extend_from_slice(rest.get(..len)?);
        rest = &rest[len..];
    }
    rest.is_empty().then_some(raw)
}

pub fn compress_stored(raw: &[u8]) -> Result<Vec<u8>> {
    ensure!(!raw.is_empty() && raw.len() <= MAX_LEN, "bad payload size");
    let packed_len = raw.len() + raw.len().div_ceil(BLOCK_LEN) * STORED_BLOCK.len();

    let mut out = Vec::with_capacity(HEADER_LEN + packed_len + 16);
    out.extend_from_slice(b"DCX\0");
    for value in [0x11000u32, 0x18, 0x24, 0x44, 0x4C] {
        out.extend_from_slice(&value.to_be_bytes());
    }
    out.extend_from_slice(b"DCS\0");
    out.extend_from_slice(&(raw.len() as u32).to_be_bytes());
    out.extend_from_slice(&(packed_len as u32).to_be_bytes());
    out.extend_from_slice(b"DCP\0KRAK");
    for value in [0x20u32, 0x0600_0000, 0, 0, 0, 0x10100] {
        out.extend_from_slice(&value.to_be_bytes());
    }
    out.extend_from_slice(b"DCA\0");
    out.extend_from_slice(&8u32.to_be_bytes());
    debug_assert_eq!(out.len(), HEADER_LEN);

    for block in raw.chunks(BLOCK_LEN) {
        out.extend_from_slice(&STORED_BLOCK);
        out.extend_from_slice(block);
    }
    out.resize(out.len().next_multiple_of(16), 0);
    Ok(out)
}
