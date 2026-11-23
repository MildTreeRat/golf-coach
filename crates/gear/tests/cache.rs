//! The mesh cache's key (the M45 plan's C18): its path, and a hash that moves with every input and
//! nothing else. [M45 P12]

use std::collections::BTreeMap;
use std::path::Path;

use gear::{cache_path, content_hash, MESH_VERSION};
use serde::Serialize;

#[derive(Serialize)]
struct Inputs {
    loft_deg: f64,
    lie_deg: f64,
    model: &'static str,
}

const SEVEN_IRON: Inputs = Inputs {
    loft_deg: 34.0,
    lie_deg: 62.5,
    model: "T100",
};

#[test]
fn the_cache_path_is_the_version_then_the_hash() {
    let hash = content_hash("iron-head", &SEVEN_IRON).unwrap();
    assert_eq!(
        cache_path(Path::new("/data"), hash),
        Path::new("/data/.app/meshes")
            .join(MESH_VERSION.to_string())
            .join(format!("{}.gmesh", hash.hex()))
    );
    assert_eq!(hash.hex().len(), 32);
    assert!(hash
        .hex()
        .bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
    assert_eq!(hash.to_string(), hash.hex());
}

#[test]
fn the_hash_moves_with_every_input_and_the_part_and_nothing_else() {
    let hash = |part: &str, inputs: &Inputs| content_hash(part, inputs).unwrap();
    assert_eq!(
        hash("iron-head", &SEVEN_IRON),
        hash("iron-head", &SEVEN_IRON)
    );
    let nudged = Inputs {
        loft_deg: 34.000_000_001,
        ..SEVEN_IRON
    };
    assert_ne!(hash("iron-head", &nudged), hash("iron-head", &SEVEN_IRON));
    let renamed = Inputs {
        model: "T150",
        ..SEVEN_IRON
    };
    assert_ne!(hash("iron-head", &renamed), hash("iron-head", &SEVEN_IRON));
    assert_ne!(hash("shaft", &SEVEN_IRON), hash("iron-head", &SEVEN_IRON));
    // The part's length is hashed before it, so a part and its JSON cannot run together into
    // another part's: `"a"` then `"bc"` is not `"ab"` then `"c"`.
    assert_ne!(
        content_hash("a", "bc").unwrap(),
        content_hash("ab", "c").unwrap()
    );
    // A `BTreeMap` writes its keys sorted, so the order they went in does not move the hash.
    let one: BTreeMap<&str, f64> = [("loft", 34.0), ("lie", 62.5)].into();
    let other: BTreeMap<&str, f64> = [("lie", 62.5), ("loft", 34.0)].into();
    assert_eq!(
        content_hash("iron-head", &one).unwrap(),
        content_hash("iron-head", &other).unwrap()
    );
}

#[test]
fn a_hash_is_pinned_so_changing_the_hash_is_a_decision() {
    // Worked outside Rust (Python's integers, FNV-1a over the domain tag, the part's length as a
    // little-endian u64, the part and `{"loft_deg":34.0,"lie_deg":62.5,"model":"T100"}`), so a
    // change to the bytes hashed fails here rather than silently orphaning every phone's cache.
    assert_eq!(
        content_hash("iron-head", &SEVEN_IRON).unwrap().hex(),
        "c8697ce32dfdb3243ae5504cfcd6e77d"
    );
}
