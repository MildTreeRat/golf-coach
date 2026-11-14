//! The strike-tape gate (M47 P5): the user's first range session, 30 photos of a STRIKEPRO label on a
//! PW, a 6 iron and a driver, read in sequence by `golf-lab read-tape`'s own run, held to what each
//! photo shows, read by eye.
//!
//! **No Python twin and no vector behind it**, as the Full Swing gates have none
//! (`full_swing_clips.rs`). The photos are the iPhone camera's JPEGs under the gitignored
//! `data/raw/strike_tape/2026-11-14/`, each checked against its digest first, so the table is only
//! ever held to the photos it was read from (the M47 plan's rule 10). Without them the gate fails
//! rather than passing on nothing. It decodes 30 photos of 12 to 24 MP, so it is ignored by default
//! and runs in release:
//!
//! ```text
//! cargo test --release -p golf-lab --test strike_tape -- --include-ignored
//! ```
//!
//! **What it holds** (the M47 plan's C9): no reading is **wrong**. A reading is wrong when one of its
//! marks lies more than [`WRONG_MM`] from where the photo's new ink is, on either axis, or when a
//! photo the table says shows nothing readable is read, since then there is no truth to hold it to
//! and someone must look. A photo asked of the golfer (`no_new_mark`), refused or sent to a pick is
//! never wrong. Coverage is held too, at no fewer strikes read than [`READ_AT_LEAST`], so a reader
//! that starts asking where it read fails here.
//!
//! **The truth** is the reader's own reading at P4, each looked at on its crop beside the photo
//! before, and agreed by eye (the plan's P4 findings, item 6). The user's own review of every strike,
//! crop by crop, is P9's, in the app, and any reading flagged there moves this table in the same
//! change as the reader.

use std::path::{Path, PathBuf};

use golf_lab::read_tape::{read_tape_photos, Request};
use impact::tape::{Handedness, STRIKEPRO_DRIVER, STRIKEPRO_IRON};
use serde_json::Value;
use storage::shot_store::hash_image;

/// C24's "wrong", as the synthetic gate holds it (`crates/impact/tests/tape_synthetic.rs`).
const WRONG_MM: f64 = 5.0;

/// The fewest strikes the 30 must read: P4's 12, every one agreed by eye.
const READ_AT_LEAST: usize = 12;

/// What a photo shows, as the table holds it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shows {
    /// One new mark, where the reading frame puts it: `+` toe, `+` toward the top line, millimetres
    /// from the label's cross, for the golfer's right hand. `true` when the label is a fresh one.
    Mark([f64; 2], bool),
    /// Nothing the reader can place: a miss, or a strike on old ink, which the app asks of the
    /// golfer (`no_new_mark`), or a mark cut by the label's edge, or one to pick.
    Unplaced,
}

struct Photo {
    file: &'static str,
    sha256: &'static str,
    shows: Shows,
}

const fn photo(file: &'static str, sha256: &'static str, shows: Shows) -> Photo {
    Photo {
        file,
        sha256,
        shows,
    }
}

use Shows::{Mark, Unplaced};

/// Each club's ten, in the order they were taken (the plan's P1 inventory).
const PW: [Photo; 10] = [
    photo(
        "IMG_3001.jpeg",
        "88efe6de405f7d303c9e2ee320d3cffc5ac0769c434c418a9ddcdf80d18d4f6c",
        Mark([10.2, 0.7], true),
    ),
    photo(
        "IMG_3002.jpeg",
        "4a3d66192db7c86baf4b96439508cf638bd2329368a6653fcc3004c83276f149",
        Unplaced,
    ),
    photo(
        "IMG_3006.jpeg",
        "a49a2179f5e2ff47f33ef248112ae6c2855087551eac564995973feddc375701",
        Unplaced,
    ),
    photo(
        "IMG_3007.jpeg",
        "7b9c97c2ce2a8124abd7f87122a6e037ceb3bd2b2492fa0b201d746f9931ed55",
        Mark([-5.1, -8.0], false),
    ),
    photo(
        "IMG_3009.jpeg",
        "7cf9112846932a8c0fc8c7ea5350217b2b7b5a30d9d30253d9315c38d2c7ec79",
        Unplaced,
    ),
    photo(
        "IMG_3012.jpeg",
        "9bac1bd5a602b7721af4765f1ae5c8546847df4ec0874f48b4532f326b469286",
        Mark([4.2, -1.6], false),
    ),
    photo(
        "IMG_3015.jpeg",
        "73f7f68ce7fb971131ccefbccd25034c60852aa74bf5c7b19b13764cc1566e66",
        Unplaced,
    ),
    photo(
        "IMG_3016.jpeg",
        "4efe3c9bc4ca0f788a3f70a641399a6879df1630ab9f12644fda05f86a7ced7c",
        Unplaced,
    ),
    photo(
        "IMG_3018.jpeg",
        "1c44e513e6e3cf56d2e4f96957cecba444a72ebcb5ba76e94f4b9ee472b54d89",
        Unplaced,
    ),
    photo(
        "IMG_3020.jpeg",
        "26be04169f87a33c31ae99f103d6f0a156d62f0515e20b96a30839622c0dd47f",
        Unplaced,
    ),
];

const SIX_IRON: [Photo; 10] = [
    photo(
        "IMG_3022.jpeg",
        "ac9d456a30b5356d7005a7d774033e2685c2faa99a3a64b74cd69a218adf5ea3",
        Unplaced,
    ),
    photo(
        "IMG_3024.jpeg",
        "0248324c81274a1aba0825dc9407585a7e6cddfe8e02ff3d2ada30e1ac98ae5a",
        Unplaced,
    ),
    photo(
        "IMG_3025.jpeg",
        "f97103b8f633c9d0d7c4dc072731539ccc1385c5ec3a27f2155ccd72bca6d737",
        Mark([4.9, 4.7], false),
    ),
    photo(
        "IMG_3026.jpeg",
        "d55f0536cad754f93f07320153461d371a87e26d460f045472e3853abebe5ef7",
        Unplaced,
    ),
    photo(
        "IMG_3027.jpeg",
        "bb48b6edcce0419ae7ca8236f58936af919ab7da42db061eb841f83bd1245903",
        Unplaced,
    ),
    photo(
        "IMG_3028.jpeg",
        "e33803dda00f386c44bee7dc317980cb08908a2f9dcb9a6f62df7475e54141bd",
        Mark([-8.2, -7.0], true),
    ),
    photo(
        "IMG_3029.jpeg",
        "3195ccfbf09f3e83fd3e7abf401e36a31e54817e8c7c7e4fcb797ad922f08794",
        Mark([30.9, 3.9], false),
    ),
    photo(
        "IMG_3030.jpeg",
        "b2ebb54042c448011e48701f1cda41830bd13e48142b70aa76dcbedc09485672",
        Unplaced,
    ),
    photo(
        "IMG_3031.jpeg",
        "6e5a9c8992ec11d65bc2e47e1f15026a338bdf0d6b72e7687cd7e5133fde5f46",
        Unplaced,
    ),
    photo(
        "IMG_3033.jpeg",
        "a656fd9723d1360709aab75dbd8b201a9bc12d92bdaf8be92aaf4760dae61620",
        Mark([3.6, -4.1], false),
    ),
];

const DRIVER: [Photo; 10] = [
    photo(
        "IMG_3034.jpeg",
        "689c3c7c53155caa64abcc910225b656128e66d4a90676e913ee13fb6d5917a4",
        Mark([16.7, 4.0], true),
    ),
    photo(
        "IMG_3035.jpeg",
        "06dd8c00f0c4859e3b66f5b3832a9d68407d35f8a4166205ff76fc8b25c7df08",
        Mark([-10.5, -12.6], false),
    ),
    photo(
        "IMG_3036.jpeg",
        "4feaee12d53a98be7c3413fc869e1460f82ee06c6d20481f8802bd52e2a3d383",
        Mark([-7.8, -0.2], false),
    ),
    photo(
        "IMG_3037.jpeg",
        "0ac8bdf385d1c8d316d5ddef2bdd0015187da7596e40f8e3c0bca44bee6eceb9",
        Mark([-17.7, 13.7], false),
    ),
    photo(
        "IMG_3038.jpeg",
        "8a7ffab1754cb142a30e9980038dbfc50493caad571bbc64120ae7502ec8884d",
        Unplaced,
    ),
    photo(
        "IMG_3039.jpeg",
        "877f06406f4f75ebd48355dc829d7c96b2420f2c9d38e56bee0bdb960133c591",
        Unplaced,
    ),
    photo(
        "IMG_3040.jpeg",
        "ac2a46c261dc6c901783c17f628eb520fc808511bba0664f89b5c3e544a097b5",
        Mark([-3.8, 10.7], false),
    ),
    photo(
        "IMG_3041.jpeg",
        "33d437d245481dbff942a5e2fbed69f6ceb2b6b05c0e8f9460b6f1364121e8fa",
        Unplaced,
    ),
    photo(
        "IMG_3042.jpeg",
        "48359f85e451945014867d9efa5235c40f6f6a7c9538ad84a38e41dab7b3d018",
        Unplaced,
    ),
    photo(
        "IMG_3043.jpeg",
        "eac1f6720356dce2db40321f92bd13dc89feeefaff6fd65e6be666fb77fc0dcc",
        Unplaced,
    ),
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// One club's ten through `read-tape --sequence --hand right`, as the desk runs them, a parsed line
/// a photo.
fn read_club(
    folder: &str,
    photos: &[Photo],
    label: &'static impact::tape::LabelType,
) -> Vec<Value> {
    let dir = repo_root()
        .join("data/raw/strike_tape/2026-11-14")
        .join(folder);
    let paths: Vec<PathBuf> = photos
        .iter()
        .map(|photo| {
            let path = dir.join(photo.file);
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_eq!(
                hash_image(&bytes),
                photo.sha256,
                "{} is not the photo the table was read from",
                path.display()
            );
            path
        })
        .collect();
    let request = Request {
        photos: paths,
        sequence: true,
        label,
        review: None,
        hand: Handedness::Right,
    };
    let mut out = Vec::new();
    read_tape_photos(&request, &mut out).expect("the run writes its lines");
    String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).expect("one JSON object a line"))
        .collect()
}

#[test]
#[ignore = "reads the 30 gitignored range photos; run with --include-ignored, in release"]
fn the_range_sessions_photos_are_read_with_no_wrong_reading() {
    let clubs: [(&str, &[Photo], &'static impact::tape::LabelType); 3] = [
        ("pw", &PW, &STRIKEPRO_IRON),
        ("6i", &SIX_IRON, &STRIKEPRO_IRON),
        ("driver", &DRIVER, &STRIKEPRO_DRIVER),
    ];
    let (mut wrong, mut read, mut found) = (Vec::new(), 0, 0);
    for (folder, photos, label) in clubs {
        let lines = read_club(folder, photos, label);
        assert_eq!(lines.len(), photos.len(), "{folder}");
        for (photo, line) in photos.iter().zip(&lines) {
            let outcome = line["outcome"].as_str().unwrap();
            let reason = line["reason"].as_str().unwrap_or("");
            found += usize::from(line.get("crop").is_some());
            eprintln!(
                "{folder} {}: {outcome} {reason} {}",
                photo.file, line["marks"]
            );
            if outcome != "read" {
                continue;
            }
            read += 1;
            let marks = line["marks"].as_array().unwrap();
            let new_label = line["new_label"].as_bool().unwrap();
            match photo.shows {
                Unplaced => wrong.push(format!(
                    "{folder} {}: read where the table has nothing readable: {marks:?}",
                    photo.file
                )),
                Mark([h, v], fresh) => {
                    let far = marks.iter().any(|mark| {
                        let (mh, mv) = (
                            mark["offset_h_mm"].as_f64().unwrap(),
                            mark["offset_v_mm"].as_f64().unwrap(),
                        );
                        (mh - h).abs() > WRONG_MM || (mv - v).abs() > WRONG_MM
                    });
                    if marks.len() != 1 || far || new_label != fresh {
                        wrong.push(format!(
                            "{folder} {}: {marks:?} (new label {new_label}) where it shows \
                             [{h}, {v}] (new label {fresh})",
                            photo.file
                        ));
                    }
                }
            }
        }
    }
    eprintln!("{found} of 30 labels found, {read} read");
    assert!(wrong.is_empty(), "wrong readings:\n{}", wrong.join("\n"));
    assert_eq!(found, 30, "every label is found (the plan's exit 2)");
    assert!(read >= READ_AT_LEAST, "{read} read, under {READ_AT_LEAST}");
}
