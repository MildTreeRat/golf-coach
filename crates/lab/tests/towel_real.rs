//! The towel reader on P21's real clips (M54 P22).
//!
//! The clips sit under gitignored `data/raw/towel/clips/`, hashed in `towel_manifest.json`. This
//! gate decodes each clip to RGB frames and calls `impact::towel::read_towel`. A sure manifest
//! label the reader disagrees with fails. An unsure label does not: the reader may call it
//! contacted, cleared, or unclear, and an unclear reading carries no flag. A missing clip, or
//! bytes that are not the ones the labels were written from, fails rather than passing on nothing.

use std::path::{Path, PathBuf};

use contracts::low_point::TOWEL_READER_VERSION;
use golf_lab::ffmpeg::Ffmpeg;
use impact::towel::{read_towel, TowelFlag, READER_VERSION};
use serde_json::Value;
use storage::manifest::hash_file;

const MANIFEST: &str = include_str!("towel_manifest.json");

/// Half of 1920, as `read-impact` already decodes: every size test in the reader is a fraction of
/// the frame or of the ball, and a 4K clip is four times the pixels for the same judgment.
const DECODE_WIDTH: u32 = 960;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `GOLF_FFMPEG`, then `PATH`, as the lab finds it. This Mac keeps the binary at
/// `~/.local/share/golf-coach/ffmpeg-7.1`, which is not named `ffmpeg` and is not on `PATH`
/// (P21's finding), so the gate uses that file when the finder misses.
fn find_ffmpeg() -> Ffmpeg {
    if let Ok(found) = Ffmpeg::find() {
        return found;
    }
    if let Some(home) = std::env::var_os("HOME") {
        let fallback = PathBuf::from(home).join(".local/share/golf-coach/ffmpeg-7.1");
        if fallback.is_file() {
            return Ffmpeg::at(fallback);
        }
    }
    panic!("{}", Ffmpeg::find().expect_err("the finder already missed"));
}

fn manifest() -> Value {
    serde_json::from_str(MANIFEST).expect("towel_manifest.json parses")
}

fn flag_name(flag: Option<TowelFlag>) -> &'static str {
    match flag {
        Some(TowelFlag::Contacted) => "contacted",
        Some(TowelFlag::Cleared) => "cleared",
        None => "unclear",
    }
}

#[test]
fn towel_real() {
    assert_eq!(
        READER_VERSION, TOWEL_READER_VERSION,
        "impact::towel::READER_VERSION and contracts TOWEL_READER_VERSION must stay equal"
    );

    let ffmpeg = find_ffmpeg();
    let doc = manifest();
    let clips = doc["clips"].as_array().expect("clips is a list");
    assert!(!clips.is_empty(), "the manifest lists no clips");

    let root = repo_root();
    let mut sure_wrong = Vec::new();

    for clip in clips {
        let id = clip["id"].as_str().expect("id");
        let label = clip["label"].as_str().expect("label");
        let rel = clip["clip"].as_str().expect("clip");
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

        let frames = ffmpeg
            .decode_frames(&path, Some(DECODE_WIDTH))
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        assert!(!frames.is_empty(), "{id}: decoded no frames");

        let reading = read_towel(&frames);
        assert_eq!(
            reading.reader_version, TOWEL_READER_VERSION,
            "{id}: reading version {} is not the key's {TOWEL_READER_VERSION}",
            reading.reader_version
        );
        if reading.flag.is_none() {
            assert_eq!(
                reading.low_point_in, None,
                "{id}: an unclear reading carries no inches"
            );
        }

        let got = flag_name(reading.flag);
        match label {
            "contacted" | "cleared" if got != label => {
                sure_wrong.push(format!("{id}: label {label}, reader {got}"));
            }
            "contacted" | "cleared" | "unsure" => {}
            other => panic!("{id}: label {other:?} is not contacted, cleared, or unsure"),
        }
    }

    assert!(
        sure_wrong.is_empty(),
        "the reader disagreed with a sure label:\n  {}",
        sure_wrong.join("\n  ")
    );
}
