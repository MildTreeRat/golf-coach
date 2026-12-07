//! The mesh cache's key: where a built mesh is kept, named by what it was built from (C18).
//! [M45 P12]
//!
//! A mesh is a pure function of its inputs (a club's spec and appearance, the slot's typical
//! values where the spec is silent) and of the generator, so the cache needs no index and no
//! invalidation: the generator's version is the directory and the inputs' hash is the file name.
//! Raise [`MESH_VERSION`](crate::MESH_VERSION) and every old file is simply never asked for again.
//!
//! **The hash is FNV-1a at 128 bits, hand-rolled.** `crates/storage` took RustCrypto's SHA-256
//! rather than hand-roll one because its hashes are a dedupe identity frozen Python computes too,
//! so they have to agree bit for bit with `hashlib`. This one is read by nothing but this cache: no
//! other language computes it, and a collision draws the wrong club rather than losing a fact.
//! FNV-1a is nine lines and its constants check themselves (the tests below derive the offset
//! basis from the prime). At 128 bits, a phone holding 10,000 meshes has a collision chance near
//! 10^-31, and C20 allows this crate no hashing dependency to do better with.

use std::fmt;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::MESH_VERSION;

/// What a mesh was built from, hashed: the cache file's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContentHash(u128);

impl ContentHash {
    /// 32 lower-case hex digits.
    pub fn hex(&self) -> String {
        format!("{:032x}", self.0)
    }

    /// The cache key of this mesh reflected for a left-handed player (M45 P45b). A different file
    /// from the right-handed mesh, derived from this key, so the two never share one and a
    /// right-handed key is left exactly as it was named.
    pub fn mirrored(self) -> Result<ContentHash, serde_json::Error> {
        content_hash("left-handed", &self.hex())
    }
}

impl fmt::Display for ContentHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:032x}", self.0)
    }
}

/// Tags every hash as this cache's, so the same bytes hashed for anything else never collide with
/// a mesh's key by construction.
const DOMAIN: &[u8] = b"golf-coach gear mesh\0";

/// The hash of `inputs` as built into the part named `part` (`"shaft"`, `"iron-head"`): the same
/// spec drawn as two parts is two meshes. The part is hashed with its length in front, so no part
/// name and JSON can run together into another's.
///
/// The inputs are hashed as `serde_json` writes them, which is fixed for a struct (its fields in
/// declaration order, a float in its shortest round-trip digits) and for a `BTreeMap`. A `HashMap`
/// writes its keys in a different order each run, so an input holding one would miss the cache
/// every time: hold a `BTreeMap` instead. The version is not hashed, because the directory carries
/// it: raising it moves the directory and leaves every name, so the pinned names in the tests stand.
pub fn content_hash<T: Serialize + ?Sized>(
    part: &str,
    inputs: &T,
) -> Result<ContentHash, serde_json::Error> {
    let json = serde_json::to_vec(inputs)?;
    let length = (part.len() as u64).to_le_bytes();
    Ok(ContentHash(fnv1a_128(&[
        DOMAIN,
        &length,
        part.as_bytes(),
        &json,
    ])))
}

/// Where the mesh named `hash` is cached: `<data root>/.app/meshes/<MESH_VERSION>/<hash>.gmesh`
/// (C18). Under `.app/`, where the phone's export walks only the folders it names
/// (`crates/app/src/export.rs`), so the cache stays home and no list should ever name it: a mesh is
/// rebuilt from facts the export already carries.
pub fn cache_path(data_root: &Path, hash: ContentHash) -> PathBuf {
    data_root
        .join(".app")
        .join("meshes")
        .join(MESH_VERSION.to_string())
        .join(format!("{hash}.gmesh"))
}

/// FNV-1a's 128-bit offset basis and prime, from the algorithm's definition (Fowler, Noll and Vo).
const OFFSET_BASIS: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;

fn fnv1a_128(chunks: &[&[u8]]) -> u128 {
    let mut hash = OFFSET_BASIS;
    for &byte in chunks.iter().flat_map(|c| c.iter()) {
        hash ^= u128::from(byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_offset_basis_is_the_fnv0_hash_of_its_definitions_signature() {
        // FNV-1's basis is defined as the FNV-0 hash (multiply, then xor, from zero) of this
        // string, so a mistyped prime or basis fails here rather than only renaming the cache.
        let mut hash = 0u128;
        for &byte in b"chongo <Landon Curt Noll> /\\../\\" {
            hash = hash.wrapping_mul(PRIME);
            hash ^= u128::from(byte);
        }
        assert_eq!(hash, OFFSET_BASIS);
    }

    #[test]
    fn fnv1a_128_gives_the_published_values() {
        assert_eq!(fnv1a_128(&[b""]), OFFSET_BASIS);
        assert_eq!(
            fnv1a_128(&[b"a"]),
            0xd228_cb69_6f1a_8caf_7891_2b70_4e4a_8964
        );
        // Chunks are one stream: how the bytes were split does not change the hash.
        assert_eq!(fnv1a_128(&[b"foo", b"bar"]), fnv1a_128(&[b"foobar"]));
    }
}
