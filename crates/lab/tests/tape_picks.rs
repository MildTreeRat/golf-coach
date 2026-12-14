//! The phone-pull gate (M49 P2): the 2026-12-10 close of the iPhone drill, replayed in order per
//! club by `golf-lab read-tape`'s own run, held to the plan's D5.
//!
//! The pull is gitignored under `target/m47/device-close-20261210-170100/`. `cargo clean` deletes
//! it with the rest of `target/`. Without `strikes.jsonl` the gate fails rather than passing on
//! nothing. It hashes every file it reads first, so a different close is not graded as this one.
//! It decodes 139 photos, 30 of them HEIC, so it is ignored by default and runs in release:
//!
//! ```text
//! cargo test --release -p golf-lab --test tape_picks -- --include-ignored
//! ```
//!
//! **What it holds** (D5, as D6 and P6 amend it). A `picked` strike on a found label is a `Read`
//! within [`WRONG_MM`] of the tap on either axis, the same bound as [`WRONG_MM`] in
//! `strike_tape.rs`, when a ball is centred inside that square. A tap on a tail, with no ball
//! centred there, stays an ask. A stored `read` on a found label stays within [`WRONG_MM`] of its
//! stored position when the reader places it. A `no_label`, a `no_new_mark`, a `mark_clipped` and
//! a `needs_pick` do not fail: they are named. A read farther than [`WRONG_MM`] from a ball's
//! centre does. A `declared_off_tape` is not a `Read`. A strike with no original fails the gate.
//! A strike with no position is printed and not required.
//!
//! The hand is the pull's golfer record. The sequence is [`read_tape_photos`] with `sequence`,
//! the desk's own reference rule. A library photo keeps
//! its asset name (`IMG_3001.heic`); the camera's name is `PhotoSource.fileStamp` of the capture
//! clock. Both pair to a strike by that clock.
//!
//! **P5** measured one camera JPEG with [`count_new_ink`]. **P6** reads `ba90-45`, the first of
//! those whose new ink already lay inside 5 mm of the tap, and `one_real_ball` pins that read.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use contracts::drill::{StrikeSource, TapeNotRead, TapeStrike};
use contracts::golfer::{Golfer, Handedness as GolferHand};
use contracts::Timestamp;
use golf_lab::read_tape::{decode_photo, read_tape_photos, Request};
use impact::tape::{
    ball_within, count_new_ink, diff_marks, read_tape, Handedness, LabelType, Orientation,
    TapeOutcome, TapeRefusal, LABEL_TYPES,
};
use impact::Frame;
use serde_json::Value;
use storage::manifest::hash_file;
use storage::shot_store::hash_image;

/// C24's "wrong", as `strike_tape.rs` holds it: either axis, millimetres.
const WRONG_MM: f64 = 5.0;

/// The M47 close the plan names. `cargo clean` removes it.
const PULL: &str = "target/m47/device-close-20261210-170100";

/// sha256 of the sorted `relative-path digest` lines of every file this gate reads: the strike
/// log, the golfer record, and the 139 originals. Computed once from that close.
const PULL_SHA256: &str = "11bfacf8f195329c9c7a0e7b53ce6ddb5e7f770ea6cb7be11705c40951ed2ecf";

/// One original and the strikes the phone stored from it, in strike-id order.
struct Photo {
    path: PathBuf,
    name: String,
    strikes: Vec<TapeStrike>,
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn pull_root() -> PathBuf {
    repo_root().join(PULL)
}

/// Fail with the path when the pull is gone, which is what `cargo clean` does to it.
fn require_file(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|error| {
        panic!(
            "{}: {error} (the M49 phone pull; `cargo clean` deletes target/)",
            path.display()
        )
    })
}

/// `PhotoSource.fileStamp`: the capture clock's first 19 characters, `-` and `:` dropped, `T`
/// written as `-`. The offset is not in the name. `2026-11-14T15:06:28-06:00` is
/// `20261114-150628`.
fn wall_stamp(at: Timestamp) -> String {
    let iso = at.isoformat();
    let clock = &iso[..19];
    let mut stamp = String::with_capacity(15);
    for c in clock.chars() {
        match c {
            '-' | ':' => {}
            'T' => stamp.push('-'),
            other => stamp.push(other),
        }
    }
    stamp
}

/// `camera-YYYYMMDD-HHMMSS.jpg`, or the same with `uniqueURL`'s `-N` when a second photo shares
/// the second. `None` when the name is not a camera file.
fn camera_stamp(name: &str) -> Option<String> {
    let rest = name.strip_prefix("camera-")?.strip_suffix(".jpg")?;
    let mut parts = rest.split('-');
    let date = parts.next()?;
    let time = parts.next()?;
    let extra = parts.next();
    if parts.next().is_some() || date.len() != 8 || time.len() != 6 {
        return None;
    }
    if !date.bytes().all(|b| b.is_ascii_digit()) || !time.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if let Some(n) = extra {
        if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
    }
    Some(format!("{date}-{time}"))
}

/// The library photo's DateTimeOriginal, `2026:11:14 15:06:56`, as the same stamp. These files
/// carry one such clock; zero or two different ones are a photo this gate cannot pair.
fn exif_stamp(bytes: &[u8]) -> Result<String, String> {
    let mut found = Vec::new();
    let mut i = 0;
    while i + 19 <= bytes.len() {
        if is_exif_clock(&bytes[i..i + 19]) {
            found.push(stamp_from_exif(&bytes[i..i + 19]));
            i += 19;
        } else {
            i += 1;
        }
    }
    found.sort();
    found.dedup();
    match found.as_slice() {
        [one] => Ok(one.clone()),
        [] => Err("no capture clock".to_string()),
        many => Err(format!("{} capture clocks", many.len())),
    }
}

fn is_exif_clock(bytes: &[u8]) -> bool {
    let digit = |i: usize| bytes[i].is_ascii_digit();
    bytes[0] == b'2'
        && bytes[1] == b'0'
        && digit(2)
        && digit(3)
        && bytes[4] == b':'
        && digit(5)
        && digit(6)
        && bytes[7] == b':'
        && digit(8)
        && digit(9)
        && bytes[10] == b' '
        && digit(11)
        && digit(12)
        && bytes[13] == b':'
        && digit(14)
        && digit(15)
        && bytes[16] == b':'
        && digit(17)
        && digit(18)
}

fn stamp_from_exif(bytes: &[u8]) -> String {
    let text = std::str::from_utf8(bytes).expect("an EXIF clock is ASCII");
    let (ymd, hms) = text.split_once(' ').expect("the clock has a space");
    format!("{}-{}", ymd.replace(':', ""), hms.replace(':', ""))
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or_else(|_| panic!("{} is outside {}", path.display(), root.display()))
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// The pin: every file this gate opens, one `relative-path digest` line, sorted, hashed.
fn pull_digest(root: &Path, files: &[PathBuf]) -> String {
    let mut lines: Vec<String> = files
        .iter()
        .map(|path| {
            let digest =
                hash_file(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            format!("{} {digest}\n", rel(root, path))
        })
        .collect();
    lines.sort();
    hash_image(lines.concat().as_bytes())
}

fn label_of(id: &str) -> &'static LabelType {
    LABEL_TYPES
        .into_iter()
        .find(|label| label.id == id)
        .unwrap_or_else(|| panic!("no label type {id}"))
}

/// The tape reader's hand, mapped from the golfer record by the wire name both spell. `impact`
/// takes no `contracts` dependency, so the caller maps it (`Handedness`'s doc).
fn tape_hand(hand: GolferHand) -> Handedness {
    match hand {
        GolferHand::Right => Handedness::Right,
        GolferHand::Left => Handedness::Left,
    }
}

fn source_name(source: Option<StrikeSource>) -> &'static str {
    match source {
        Some(StrikeSource::Read) => "read",
        Some(StrikeSource::Picked) => "picked",
        Some(StrikeSource::DeclaredOffTape) => "declared_off_tape",
        None => "unplaced",
    }
}

fn reason_name(reason: TapeNotRead) -> &'static str {
    match reason {
        TapeNotRead::NoLabel => "no_label",
        TapeNotRead::NoOrientation => "no_orientation",
        TapeNotRead::NoNewMark => "no_new_mark",
        TapeNotRead::MarkClipped => "mark_clipped",
        TapeNotRead::DecodeFailed => "decode_failed",
        TapeNotRead::NotPicked => "not_picked",
    }
}

fn strike_number(id: &str) -> i64 {
    id.rsplit_once('-')
        .and_then(|(_, n)| n.parse().ok())
        .unwrap_or(0)
}

fn marks_of(line: &Value) -> Vec<(f64, f64)> {
    line["marks"]
        .as_array()
        .map(|marks| {
            marks
                .iter()
                .map(|mark| {
                    (
                        mark["offset_h_mm"]
                            .as_f64()
                            .expect("a mark has offset_h_mm"),
                        mark["offset_v_mm"]
                            .as_f64()
                            .expect("a mark has offset_v_mm"),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn far(got: f64, want: f64) -> bool {
    (got - want).abs() > WRONG_MM
}

/// A pairing of stored positions to distinct marks, each within [`WRONG_MM`] on either axis.
/// `None` when the counts differ or no pairing fits. Two marks is the most one photo stored.
fn assignment(want: &[(f64, f64)], marks: &[(f64, f64)]) -> Option<Vec<usize>> {
    if want.len() != marks.len() {
        return None;
    }
    let mut used = vec![false; marks.len()];
    let mut chosen = vec![0; want.len()];
    if place(0, want, marks, &mut used, &mut chosen) {
        Some(chosen)
    } else {
        None
    }
}

fn place(
    index: usize,
    want: &[(f64, f64)],
    marks: &[(f64, f64)],
    used: &mut [bool],
    chosen: &mut [usize],
) -> bool {
    if index == want.len() {
        return true;
    }
    for mark in 0..marks.len() {
        if used[mark] || far(marks[mark].0, want[index].0) || far(marks[mark].1, want[index].1) {
            continue;
        }
        used[mark] = true;
        chosen[index] = mark;
        if place(index + 1, want, marks, used, chosen) {
            return true;
        }
        used[mark] = false;
    }
    false
}

fn fmt_marks(marks: &[(f64, f64)]) -> String {
    marks
        .iter()
        .map(|(h, v)| format!("({h:.2}, {v:.2})"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// One club through `read-tape --sequence`, the desk's run, a parsed line a photo.
fn read_club(photos: &[Photo], label: &'static LabelType, hand: Handedness) -> Vec<Value> {
    let request = Request {
        photos: photos.iter().map(|photo| photo.path.clone()).collect(),
        sequence: true,
        label,
        review: None,
        hand,
    };
    let mut out = Vec::new();
    read_tape_photos(&request, &mut out).expect("the run writes its lines");
    String::from_utf8(out)
        .expect("the lines are UTF-8")
        .lines()
        .map(|line| serde_json::from_str(line).expect("one JSON object a line"))
        .collect()
}

/// The pull, paired and ordered as the gate replays it: the hand, then each club's photos in
/// capture order.
fn load_clubs() -> (Handedness, BTreeMap<String, Vec<Photo>>) {
    let root = pull_root();
    let strikes_path = root.join("processed/drills/aaron/impact/strike_tape/strikes.jsonl");
    let strike_bytes = require_file(&strikes_path);
    let mut strikes: Vec<TapeStrike> = strike_bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.iter().all(u8::is_ascii_whitespace))
        .map(|line| {
            serde_json::from_slice(line).unwrap_or_else(|error| {
                panic!(
                    "{} has a line that is not a strike: {error}",
                    strikes_path.display()
                )
            })
        })
        .collect();
    assert!(!strikes.is_empty(), "the pull has no strikes");
    let player = strikes[0].player_id.clone();
    assert!(
        strikes.iter().all(|strike| strike.player_id == player),
        "the pull names more than one golfer"
    );

    let golfer_path = root.join(format!("processed/golfers/{player}.golfer.json"));
    let golfer: Golfer = serde_json::from_slice(&require_file(&golfer_path))
        .unwrap_or_else(|error| panic!("{}: {error}", golfer_path.display()));
    let hand = tape_hand(golfer.handedness);

    let originals = root.join("processed/.app/tape_originals");
    let entries = std::fs::read_dir(&originals).unwrap_or_else(|error| {
        panic!(
            "{}: {error} (the M49 phone pull; `cargo clean` deletes target/)",
            originals.display()
        )
    });
    let mut files: Vec<PathBuf> = entries
        .map(|entry| {
            entry
                .unwrap_or_else(|error| panic!("{}: {error}", originals.display()))
                .path()
        })
        .filter(|path| path.is_file())
        .collect();
    files.sort();

    let mut hashed = vec![strikes_path, golfer_path];
    hashed.extend(files.iter().cloned());
    assert_eq!(
        pull_digest(&root, &hashed),
        PULL_SHA256,
        "the pull is not the 2026-12-10 close this gate was read from"
    );

    let mut by_stamp: BTreeMap<String, PathBuf> = BTreeMap::new();
    for path in &files {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_else(|| panic!("{} has no UTF-8 name", path.display()))
            .to_string();
        let stamp = match camera_stamp(&name) {
            Some(stamp) => stamp,
            None => {
                let bytes = require_file(path);
                exif_stamp(&bytes).unwrap_or_else(|why| {
                    panic!("{} cannot be paired with a strike: {why}", path.display())
                })
            }
        };
        if by_stamp.insert(stamp.clone(), path.clone()).is_some() {
            panic!("{name} shares its capture clock {stamp} with another original");
        }
    }

    strikes.sort_by_key(|strike| strike_number(&strike.strike_id));
    let mut grouped: BTreeMap<String, Vec<TapeStrike>> = BTreeMap::new();
    for strike in strikes {
        grouped
            .entry(wall_stamp(strike.captured_at))
            .or_default()
            .push(strike);
    }
    let mut unpaired = Vec::new();
    let mut photos_by_club: BTreeMap<String, Vec<Photo>> = BTreeMap::new();
    for (stamp, group) in grouped {
        let Some(path) = by_stamp.remove(&stamp) else {
            for strike in &group {
                unpaired.push(strike.strike_id.clone());
            }
            continue;
        };
        let club = group[0].club;
        let label = group[0].label_type.clone();
        assert!(
            group
                .iter()
                .all(|strike| strike.club == club && strike.label_type == label),
            "{stamp} was stored under more than one club or label"
        );
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap()
            .to_string();
        photos_by_club
            .entry(club.as_str().to_string())
            .or_default()
            .push(Photo {
                path,
                name,
                strikes: group,
            });
    }
    assert!(
        unpaired.is_empty(),
        "strikes with no original: {}",
        unpaired.join(", ")
    );
    assert!(
        by_stamp.is_empty(),
        "originals with no strike: {}",
        by_stamp
            .values()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );

    for photos in photos_by_club.values_mut() {
        photos.sort_by(|a, b| {
            a.strikes[0]
                .captured_at
                .cmp(&b.strikes[0].captured_at)
                .then_with(|| a.name.cmp(&b.name))
        });
    }
    (hand, photos_by_club)
}

#[test]
#[ignore = "reads the gitignored 2026-12-10 phone pull; run with --include-ignored, in release"]
fn the_pulled_taps_are_read_within_5mm() {
    let (hand, photos_by_club) = load_clubs();
    let (mut wrong, mut picked, mut read, mut declared, mut unplaced, mut worst) =
        (Vec::new(), 0, 0, 0, 0, 0.0_f64);
    let (mut asked_picked, mut asked_read) = (0, 0);
    for (club, photos) in &photos_by_club {
        let label_id = photos[0].strikes[0].label_type.clone();
        assert!(
            photos.iter().all(|photo| {
                photo
                    .strikes
                    .iter()
                    .all(|strike| strike.label_type == label_id)
            }),
            "{club} mixes label types"
        );
        let label = label_of(&label_id);
        let lines = read_club(&photos, label, hand);
        assert_eq!(lines.len(), photos.len(), "{club}");
        for (index, (photo, line)) in photos.iter().zip(&lines).enumerate() {
            let outcome = line["outcome"].as_str().unwrap_or("");
            let reason = line["reason"].as_str().unwrap_or("");
            let marks = marks_of(line);
            let strike_bits = photo
                .strikes
                .iter()
                .map(|strike| {
                    format!(
                        "{}:{}",
                        strike.strike_id,
                        strike
                            .not_read
                            .map(reason_name)
                            .unwrap_or_else(|| source_name(strike.source))
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            eprintln!(
                "tape_picks {club} {} {outcome} {reason} {strike_bits} marks={}",
                photo.name,
                fmt_marks(&marks)
            );
            let positioned: Vec<&TapeStrike> = photo
                .strikes
                .iter()
                .filter(|strike| {
                    matches!(
                        strike.source,
                        Some(StrikeSource::Read | StrikeSource::Picked)
                    )
                })
                .collect();
            let declarations: Vec<&TapeStrike> = photo
                .strikes
                .iter()
                .filter(|strike| strike.source == Some(StrikeSource::DeclaredOffTape))
                .collect();
            if !positioned.is_empty() && !declarations.is_empty() {
                wrong.push(format!(
                    "{club} {}: a declaration and a position from one photo",
                    photo.name
                ));
            }
            for strike in &declarations {
                declared += 1;
                if outcome == "read" {
                    wrong.push(format!(
                        "{} (declared_off_tape) on {}: read {}",
                        strike.strike_id,
                        photo.name,
                        fmt_marks(&marks)
                    ));
                }
            }
            for strike in &photo.strikes {
                if strike.source.is_none() {
                    unplaced += 1;
                    eprintln!(
                        "unplaced {} {} {} on {} -> {outcome} {reason}",
                        strike.strike_id,
                        club,
                        strike.not_read.map(reason_name).unwrap_or("unplaced"),
                        photo.name
                    );
                }
            }
            if positioned.is_empty() {
                continue;
            }
            if outcome != "read" {
                // D6: a missing sticker is not this comparison. An edge mark, two new marks, and
                // a tap the one gate did not place stay questions.
                let asked = reason == "no_label"
                    || reason == "mark_clipped"
                    || reason == "no_new_mark"
                    || outcome == "needs_pick";
                for strike in &positioned {
                    if asked {
                        eprintln!(
                            "asked {} ({}) {outcome} {reason} on {}",
                            strike.strike_id,
                            source_name(strike.source),
                            photo.name
                        );
                        match strike.source {
                            Some(StrikeSource::Picked) => asked_picked += 1,
                            Some(StrikeSource::Read) => asked_read += 1,
                            _ => {}
                        }
                    } else {
                        let (h, v) = strike
                            .position()
                            .expect("a read or a pick has both offsets");
                        wrong.push(format!(
                            "{} ({}) on {}: {outcome} {reason}, stored ({h:.2}, {v:.2})",
                            strike.strike_id,
                            source_name(strike.source),
                            photo.name
                        ));
                    }
                }
                continue;
            }
            let want: Vec<(f64, f64)> = positioned
                .iter()
                .map(|strike| {
                    strike
                        .position()
                        .expect("a read or a pick has both offsets")
                })
                .collect();
            match assignment(&want, &marks) {
                Some(chosen) => {
                    for (strike, mark) in positioned.iter().zip(chosen) {
                        match strike.source {
                            Some(StrikeSource::Picked) => picked += 1,
                            Some(StrikeSource::Read) => read += 1,
                            _ => {}
                        }
                        let (h, v) = strike.position().unwrap();
                        worst = worst
                            .max((marks[mark].0 - h).abs())
                            .max((marks[mark].1 - v).abs());
                    }
                }
                None => {
                    for strike in &positioned {
                        let (h, v) = strike.position().unwrap();
                        // A tap with no ball centred within 5 mm stays an ask (D2, D6). The
                        // read may still be a different ball on the same label.
                        if !tap_has_ball(photos, index, label, hand, (h, v)) {
                            eprintln!(
                                "asked {} ({}) no ball within {WRONG_MM} mm of ({h:.2}, {v:.2}) on {}, read {}",
                                strike.strike_id,
                                source_name(strike.source),
                                photo.name,
                                fmt_marks(&marks)
                            );
                            match strike.source {
                                Some(StrikeSource::Picked) => asked_picked += 1,
                                Some(StrikeSource::Read) => asked_read += 1,
                                _ => {}
                            }
                            continue;
                        }
                        wrong.push(format!(
                            "{} ({}) on {}: stored ({h:.2}, {v:.2}), read {}",
                            strike.strike_id,
                            source_name(strike.source),
                            photo.name,
                            fmt_marks(&marks)
                        ));
                    }
                }
            }
        }
    }
    eprintln!(
        "tape_picks {picked} picked, {read} read, {asked_picked} picks asked, {asked_read} reads asked, {declared} declared, {unplaced} unplaced, worst {worst:.2} mm"
    );
    assert!(wrong.is_empty(), "the pull:\n{}", wrong.join("\n"));
    assert_eq!(
        (picked + asked_picked, read + asked_read, declared, unplaced),
        (59, 69, 5, 9),
        "picked {picked}+{asked_picked} read {read}+{asked_read}"
    );
}

/// The disc about the tap that counts as "at the tap", millimetres: one drawn mark
/// (`tape_diff.rs`'s radius) and the same 5 mm as [`WRONG_MM`]. Ink farther out is another patch.
const AT_THE_TAP_MM: f64 = 5.0;

/// The same reference `read_tape_photos` keeps: a placed strike, a pick, a clipped mark, or a
/// `no_new_mark`. A `no_label` does not become the next photo's previous crop.
/// Whether the diff sees a ball centred within [`WRONG_MM`] of this tap. Walks the club the
/// same way [`read_club`] does, so the previous crop is the one the read used.
fn tap_has_ball(
    photos: &[Photo],
    index: usize,
    label: &'static LabelType,
    hand: Handedness,
    tap: (f64, f64),
) -> bool {
    let mut reference: Option<Frame> = None;
    for (at, candidate) in photos.iter().take(index + 1).enumerate() {
        let frame = decode_photo(&candidate.path)
            .unwrap_or_else(|error| panic!("{}: {error}", candidate.path.display()));
        let outcome = read_tape(&frame, reference.as_ref(), label, hand);
        if at == index {
            let (Some(previous), Some(found)) = (reference.as_ref(), outcome.found()) else {
                // No previous crop, or no label: the read is not a diff of two balls. A far
                // placement then is still this gate's to fail.
                return true;
            };
            let printed = Orientation::of_hand(hand).to_printed_mm([tap.0, tap.1]);
            return ball_within(&found.crop, previous, label, printed, WRONG_MM).unwrap_or_else(
                |error| panic!("{} could not be measured: {error:?}", candidate.name),
            );
        }
        if keeps_reference(&outcome) {
            if let Some(found) = outcome.found() {
                reference = Some(found.crop.frame.clone());
            }
        }
    }
    true
}

fn keeps_reference(outcome: &TapeOutcome) -> bool {
    match outcome {
        TapeOutcome::Read(_) | TapeOutcome::NeedsPick(_) => true,
        TapeOutcome::NotRead { reason, .. } => {
            matches!(reason, TapeRefusal::MarkClipped | TapeRefusal::NoNewMark)
        }
    }
}

fn outcome_name(outcome: &TapeOutcome) -> &'static str {
    match outcome {
        TapeOutcome::Read(_) => "read",
        TapeOutcome::NeedsPick(_) => "needs_pick",
        TapeOutcome::NotRead { reason, .. } => reason.as_str(),
    }
}

fn locate<'a>(
    clubs: &'a BTreeMap<String, Vec<Photo>>,
    id: &str,
) -> Option<(&'a str, &'a [Photo], usize)> {
    for (club, photos) in clubs {
        let Some(index) = photos
            .iter()
            .position(|photo| photo.strikes.iter().any(|strike| strike.strike_id == id))
        else {
            continue;
        };
        return Some((club.as_str(), photos, index));
    }
    None
}

#[test]
#[ignore = "reads the gitignored 2026-12-10 phone pull; run with --include-ignored, in release"]
fn one_real_ball() {
    let (hand, clubs) = load_clubs();
    let (club, photos, index) = locate(&clubs, "ba90-45").expect("ba90-45 is in the pull");
    let photo = &photos[index];
    let strike = photo
        .strikes
        .iter()
        .find(|strike| strike.strike_id == "ba90-45")
        .expect("locate found the strike");
    let (tap_h, tap_v) = strike.position().expect("ba90-45 is a pick");
    let label = label_of(&strike.label_type);
    let mut reference: Option<Frame> = None;
    let mut placed = false;
    for (at, candidate) in photos.iter().take(index + 1).enumerate() {
        let frame = decode_photo(&candidate.path)
            .unwrap_or_else(|error| panic!("{}: {error}", candidate.path.display()));
        let outcome = read_tape(&frame, reference.as_ref(), label, hand);
        if at == index {
            let previous = reference.as_ref().expect("ba90-45 has a previous crop");
            let found = outcome.found().expect("ba90-45 found a label");
            let printed = Orientation::of_hand(hand).to_printed_mm([tap_h, tap_v]);
            let ink = count_new_ink(&found.crop, previous, label, printed, AT_THE_TAP_MM)
                .unwrap_or_else(|error| panic!("ba90-45 could not be counted: {error:?}"));
            let centre = ink
                .nearest_centre_mm
                .map(|mm| Orientation::of_hand(hand).to_reading_mm(mm));
            let change = diff_marks(&found.crop, previous, label)
                .unwrap_or_else(|error| panic!("ba90-45 could not be diffed: {error:?}"));
            eprintln!(
                "one_real_ball ba90-45 club={club} photo={} outcome={} tap=({tap_h:.2}, {tap_v:.2}) \
                 at_tap={:.2}/{:.2} crop={:.2}/{:.2} nearest={:.2} nearest_patch={:.2}/{:.2} centre={centre:?}",
                photo.name,
                outcome_name(&outcome),
                ink.at_tap_before_mm2,
                ink.at_tap_after_mm2,
                ink.crop_before_mm2,
                ink.crop_after_mm2,
                ink.nearest_mm,
                ink.nearest_patch_mm2,
                ink.nearest_patch_after_mm2,
            );
            for spot in &change.new_marks {
                let [h, v] = Orientation::of_hand(hand).to_reading_mm(spot.centre_mm);
                eprintln!(
                    "  new_mark area={:.2} elong={:.2} clipped={} reading=({h:.2}, {v:.2}) from_tap={:.2}",
                    spot.area_mm2,
                    spot.elongation,
                    spot.clipped,
                    (h - tap_h).hypot(v - tap_v),
                );
            }
            let TapeOutcome::Read(reading) = &outcome else {
                panic!(
                    "ba90-45 on {} replayed as {}, not a read",
                    photo.name,
                    outcome_name(&outcome)
                );
            };
            assert_eq!(reading.marks.len(), 1, "one new ball on {}", photo.name);
            let mark = &reading.marks[0];
            assert!(
                !far(mark.offset_h_mm, tap_h) && !far(mark.offset_v_mm, tap_v),
                "ba90-45 read ({:.2}, {:.2}), tap ({tap_h:.2}, {tap_v:.2})",
                mark.offset_h_mm,
                mark.offset_v_mm
            );
            assert!(
                ink.at_tap_before_mm2 > 0.0,
                "ba90-45's tap holds no new ink"
            );
            placed = true;
            break;
        }
        if keeps_reference(&outcome) {
            if let Some(found) = outcome.found() {
                reference = Some(found.crop.frame.clone());
            }
        }
    }
    assert!(placed, "ba90-45 was not reached");
}
