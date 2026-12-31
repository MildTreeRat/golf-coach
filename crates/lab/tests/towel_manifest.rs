//! The real-clip list P21 cut from the two Downloads files (M54 P21).
//!
//! `data/raw/` is gitignored, so the committed list lives here, beside this test, and the clips
//! stay under `data/raw/towel/clips/`. P22 reads the same JSON. This test does not call
//! `read_towel`: the labels are an independent look at the slow-motion frames (D21). A missing
//! clip, or bytes that are not the ones those frames were labeled from, fails the gate rather
//! than passing on nothing, as the powder and tape real gates do.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;
use storage::manifest::hash_file;

const MANIFEST: &str = include_str!("towel_manifest.json");

const LABELS: [&str; 3] = ["contacted", "cleared", "unsure"];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn manifest() -> Value {
    serde_json::from_str(MANIFEST).expect("towel_manifest.json parses")
}

#[test]
fn towel_manifest() {
    let doc = manifest();
    let clip_dir = doc["clip_dir"]
        .as_str()
        .expect("clip_dir is the directory P22 reads");
    assert_eq!(clip_dir, "data/raw/towel/clips");

    let clips = doc["clips"].as_array().expect("clips is a list");
    assert!(!clips.is_empty(), "the manifest lists no clips");

    let mut ids = BTreeSet::new();
    let mut contacted = 0usize;
    let mut cleared = 0usize;
    let root = repo_root();

    for clip in clips {
        let id = clip["id"].as_str().expect("id");
        assert!(ids.insert(id.to_string()), "duplicate id {id}");

        let label = clip["label"].as_str().expect("label");
        assert!(
            LABELS.contains(&label),
            "{id}: label {label:?} is not contacted, cleared, or unsure"
        );
        let reason = clip["reason"].as_str().expect("reason");
        assert!(!reason.trim().is_empty(), "{id}: empty reason");

        match label {
            "contacted" => contacted += 1,
            "cleared" => cleared += 1,
            _ => {}
        }

        let rel = clip["clip"].as_str().expect("clip");
        assert!(
            rel.starts_with("data/raw/towel/clips/") && rel.ends_with(".mp4"),
            "{id}: clip path {rel} is not under data/raw/towel/clips/"
        );
        let path = root.join(rel);
        let sha = hash_file(&path).unwrap_or_else(|e| {
            panic!(
                "{}: {e} (the gate reads P21's gitignored clips, and fails without them)",
                path.display()
            )
        });
        let want = clip["sha256"].as_str().expect("sha256");
        assert_eq!(
            sha,
            want,
            "{} is not the clip the labels were written from",
            path.display()
        );
    }

    assert!(
        contacted >= 1,
        "no contacted clip: both sure classes must be present"
    );
    assert!(
        cleared >= 1,
        "no cleared clip: both sure classes must be present"
    );
}
