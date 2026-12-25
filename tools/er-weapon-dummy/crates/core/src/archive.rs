//! Reads weapon models straight from the game's encrypted archives (`Data0.bhd`/`.bdt`, ...).
//!
//! Layout: `SoulsFormats/Formats/BHD5.cs` (game `EldenRing`); RSA: `CryptographyUtility.cs`;
//! path hash: `Andre.Formats/Util/BhdDictionary.cs`.

use std::{
    collections::HashMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
    sync::Mutex,
};

use aes::{
    cipher::{generic_array::GenericArray, BlockDecrypt, KeyInit},
    Aes128,
};
use anyhow::{ensure, Context, Result};
use base64::Engine;
use num_bigint::BigUint;
use rayon::prelude::*;

use crate::{
    bytes::{array, i64_at, slice, u64_at, usize32_at, usize64_at},
    keys,
    patch::WeaponFile,
};

const ENTRY_LEN: usize = 0x28;

struct Archive {
    bdt: Mutex<File>,
    header: Vec<u8>,
}

struct Location {
    archive: usize,
    entry: usize,
}

pub struct GameArchives {
    archives: Vec<Archive>,
    weapons: HashMap<WeaponFile, Location>,
}

/// Header files of the archives that exist in `game_dir`.
pub fn header_paths(game_dir: &Path) -> Vec<std::path::PathBuf> {
    keys::ELDEN_RING
        .iter()
        .map(|(name, _)| game_dir.join(format!("{name}.bhd")))
        .filter(|path| path.is_file())
        .collect()
}

impl GameArchives {
    pub fn open(game_dir: &Path) -> Result<Self> {
        let mut archives = vec![];
        let mut files = HashMap::new();
        for (name, key) in keys::ELDEN_RING {
            let bhd = game_dir.join(format!("{name}.bhd"));
            if !bhd.is_file() {
                continue; // e.g. no DLC
            }
            let open = || -> Result<Archive> {
                let raw = std::fs::read(&bhd)?;
                let header = if raw.starts_with(b"BHD5") {
                    raw
                } else {
                    decrypt_rsa(&raw, &PublicKey::from_base64(key)?)
                };
                let bdt = Mutex::new(File::open(bhd.with_extension("bdt"))?);
                Ok(Archive { bdt, header })
            };
            let archive = open().with_context(|| format!("cannot open {}", bhd.display()))?;
            for (hash, entry) in
                index(&archive.header).with_context(|| format!("cannot read {}", bhd.display()))?
            {
                files.entry(hash).or_insert(Location {
                    archive: archives.len(),
                    entry,
                });
            }
            archives.push(archive);
        }
        ensure!(
            !archives.is_empty(),
            "no game archives (Data0.bhd, ...) in {}",
            game_dir.display()
        );

        // Archives store only hashes of paths. Trying every possible weapon name is cheap and, unlike
        // a fixed list, also finds models added by future updates.
        let weapons = (0..10_000)
            .flat_map(|number| [false, true].map(|low| WeaponFile::new(number, low)))
            .filter_map(|file| {
                let hash = path_hash(&format!("/parts/{}", file.file_name()));
                Some((file, files.remove(&hash)?))
            })
            .collect();
        Ok(Self { archives, weapons })
    }

    pub fn weapons(&self) -> impl Iterator<Item = &WeaponFile> {
        self.weapons.keys()
    }

    pub fn read(&self, file: &WeaponFile) -> Result<Vec<u8>> {
        let location = self.weapons.get(file).context("not in the game archives")?;
        let archive = &self.archives[location.archive];
        let (header, entry) = (&archive.header, location.entry);

        let mut data = vec![0; usize32_at(header, entry + 0x08)?];
        {
            let mut bdt = archive.bdt.lock().unwrap_or_else(|e| e.into_inner());
            bdt.seek(SeekFrom::Start(u64_at(header, entry + 0x10)?))?;
            bdt.read_exact(&mut data)?;
        }
        let key = usize64_at(header, entry + 0x20)?;
        if key != 0 {
            decrypt_aes(header, key, &mut data)?;
        }
        Ok(data)
    }
}

pub fn path_hash(path: &str) -> u64 {
    path.bytes().fold(0, |hash: u64, byte| {
        hash.wrapping_mul(0x85).wrapping_add(byte.into())
    })
}

/// Lists `(path hash, entry offset)` for every file in a BHD5 header.
fn index(header: &[u8]) -> Result<Vec<(u64, usize)>> {
    ensure!(
        header.starts_with(b"BHD5\xFF"),
        "not a BHD5 header (wrong key, or an unsupported game version)"
    );
    let buckets = usize32_at(header, 0x14)?;
    let mut entries = vec![];
    for bucket in 0..usize32_at(header, 0x10)? {
        let at = buckets + bucket * 8;
        let start = usize32_at(header, at + 4)?;
        for i in 0..usize32_at(header, at)? {
            let entry = start + i * ENTRY_LEN;
            slice(header, entry, ENTRY_LEN)?;
            entries.push((u64_at(header, entry)?, entry));
        }
    }
    Ok(entries)
}

fn decrypt_aes(header: &[u8], at: usize, data: &mut [u8]) -> Result<()> {
    let cipher = Aes128::new(&array::<16>(header, at)?.into());
    for i in 0..usize32_at(header, at + 16)? {
        let range = at + 20 + i * 16;
        let (start, end) = (i64_at(header, range)?, i64_at(header, range + 8)?);
        if start == -1 || end == -1 || start == end {
            continue;
        }
        let range = usize::try_from(start)?..usize::try_from(end)?;
        let encrypted = data.get_mut(range).context("bad encrypted range")?;
        ensure!(encrypted.len() % 16 == 0, "bad encrypted range");
        for block in encrypted.chunks_exact_mut(16) {
            cipher.decrypt_block(GenericArray::from_mut_slice(block));
        }
    }
    Ok(())
}

struct PublicKey {
    modulus: BigUint,
    exponent: BigUint,
    len: usize,
}

impl PublicKey {
    /// Parses a PKCS#1 `RSAPublicKey`: a DER sequence of two integers.
    fn from_base64(text: &str) -> Result<Self> {
        let der = base64::engine::general_purpose::STANDARD.decode(text)?;
        let (sequence, _) = der_value(&der, 0x30)?;
        let (modulus, rest) = der_value(sequence, 0x02)?;
        let (exponent, _) = der_value(rest, 0x02)?;
        let modulus = BigUint::from_bytes_be(modulus);
        Ok(Self {
            len: modulus.bits().div_ceil(8) as usize,
            modulus,
            exponent: BigUint::from_bytes_be(exponent),
        })
    }
}

fn der_value(data: &[u8], tag: u8) -> Result<(&[u8], &[u8])> {
    ensure!(slice(data, 0, 1)? == [tag], "malformed RSA key");
    let first = slice(data, 1, 1)?[0];
    let (start, len) = if first < 0x80 {
        (2, first as usize)
    } else {
        let count = (first & 0x7F) as usize;
        let bytes = slice(data, 2, count)?;
        (2 + count, bytes.iter().fold(0, |n, b| n << 8 | *b as usize))
    };
    Ok((slice(data, start, len)?, &data[start + len..]))
}

/// Raw RSA with the public key: each modulus-sized block yields one byte less of plain text.
fn decrypt_rsa(data: &[u8], key: &PublicKey) -> Vec<u8> {
    data.par_chunks(key.len)
        .flat_map_iter(|block| {
            let plain = BigUint::from_bytes_be(block).modpow(&key.exponent, &key.modulus);
            let plain = plain.to_bytes_be();
            let mut out = vec![0; (key.len - 1).saturating_sub(plain.len())];
            out.extend_from_slice(&plain);
            out
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_keys_are_valid() {
        for (name, key) in keys::ELDEN_RING {
            let key = PublicKey::from_base64(key).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(key.len, 256, "{name}");
        }
    }

    #[test]
    fn rsa_blocks_are_left_padded() {
        // p = 61, q = 53: n = 3233 (two bytes), e = 17, d = 413.
        let key = PublicKey {
            modulus: 3233u32.into(),
            exponent: 17u32.into(),
            len: 2,
        };
        let encrypt = |m: u32| {
            let c = BigUint::from(m).modpow(&413u32.into(), &key.modulus);
            let c = c.to_bytes_be();
            [vec![0; 2 - c.len()], c].concat()
        };
        let data = [encrypt(0x42), encrypt(0), encrypt(7)].concat();
        assert_eq!(decrypt_rsa(&data, &key), [0x42, 0, 7]);
    }
}
