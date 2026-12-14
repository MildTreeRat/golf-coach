//! `record_powder_photo`, driven as Dart drives it: a raw RGBA file under `.app/tmp/`, strings in and
//! a card out, against a scratch data root [M44 P10]. Then the golfer's two declarations on a strike
//! that waits, `pick_divot` and `declare_no_divot` [M44 P11]. Then the real reader [M44 P24].
//!
//! **Most photos here are stood in**: a tiny raw file, and a reader that answers what the test says,
//! through `app::powder::record_powder_photo_with`. What is pinned there is what does not depend on
//! the pixels: the ids and the line's places, the strip and the reference, a baseline and a block
//! judged at their tenth, two divots over a block's end, the waiting strikes, the refusals, and the
//! card's words and geometry. A declaration resolves what a stood-in photo left waiting, so its taps
//! are worked by hand across the stood-in strip. **The stood-in reference is not the strip's
//! bytes**, and taller than the strip, as the real one is since P23b, so a facade storing the crop's
//! pixels as the line's reference fails here.
//!
//! **The real reader** (`impact::powder::read_powder`, through `record_powder_photo` itself) reads
//! synthetic drills drawn by `crates/impact/tests/powder_scene`, the turf and poses its P22 gate
//! draws, photo by photo as the phone takes them [M44 P24]. A debug build reads an 800 px photo in
//! two to three seconds, so each drill is short.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use app::api::powder::{
    declare_no_divot, pick_divot, record_powder_photo, PhotoTap, PowderIn, PowderOutcome,
    PowderStatus, StripSpan,
};
use app::api::setup::{create_golfer, init_state, Handedness as Hand};
use app::powder::{
    record_powder_photo_with, record_powder_photo_with_ladder, Reading, SeenDivot, Strip,
    PENDING_DIR,
};
use app::Dirs;
use app::Ladder;
use contracts::club::ClubId;
use contracts::drill::{crop_file, LevelEntry};
use contracts::intent::ClubCategory;
use contracts::low_point::POWDER_READER_VERSION;
use contracts::powder::{
    PowderClubState, PowderLine, PowderNotRead, PowderSource, PowderStage, PowderState,
    PowderStrike,
};
use contracts::Timestamp;
use feedback::powder_rules::{
    baseline_tip, block_result, window_verdict, GUESSTIMATE_NOTE, LINE_LABEL, NEW_LINE,
    NOT_OFFERED, NO_DIVOT, TAP_END, TAP_START, TARGET_SIDE, WHICH_DIRECTION,
};
use impact::powder::{read_powder, STRIP_HEIGHT_PX, STRIP_WIDTH_PX};
use impact::Frame;
use storage::drill_store::{DrillStore, PowderStore};
use tempfile::TempDir;

#[path = "../../impact/tests/powder_scene/mod.rs"]
mod powder_scene;

use powder_scene::{photo, turf, Pose, World};

const INSTALL: &str = "a1b2";
const TAKEN: &str = "2026-11-14T09:00:00-05:00";
const NOW: &str = "2026-11-14T09:00:05-05:00";

/// The stood-in strip: 40 pixels across with the line 8 in from the left, at 8 pixels an inch, so
/// an inch after the line is a fifth of the way further across.
const STRIP_W: usize = 40;
const STRIP_H: usize = 16;
const LINE_X: f64 = 8.0;
const PX_PER_IN: f64 = 8.0;

/// Every reason the reader may give, in C8's order, and whether it got as far as cutting the strip.
const REASONS: [(PowderNotRead, bool); 6] = [
    (PowderNotRead::NoLine, false),
    (PowderNotRead::NoDirection, false),
    (PowderNotRead::NoScale, false),
    (PowderNotRead::NoNewDivot, true),
    (PowderNotRead::DivotClipped, true),
    (PowderNotRead::DecodeFailed, false),
];

/// A scratch data root with an install id and a right-handed golfer, as first-run setup leaves it.
struct Phone {
    _dir: TempDir,
    root: String,
}

static PHOTOS: AtomicUsize = AtomicUsize::new(0);

impl Phone {
    fn new() -> Phone {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let root = dir.path().join("processed").display().to_string();
        init_state(root.clone(), INSTALL.to_string()).expect("an install id");
        create_golfer(
            root.clone(),
            "Aaron".to_string(),
            Hand::Right,
            NOW.to_string(),
        )
        .expect("a golfer");
        Phone { _dir: dir, root }
    }

    fn tmp(&self) -> PathBuf {
        Dirs::of(&self.root).app.join("tmp")
    }

    /// A 4 by 2 photo as Swift writes it: raw RGBA under `.app/tmp/`.
    fn input(&self, club: &str) -> PowderIn {
        fs::create_dir_all(self.tmp()).expect("tmp");
        let n = PHOTOS.fetch_add(1, Ordering::Relaxed);
        let path = self.tmp().join(format!("powder-{n}.rgba"));
        fs::write(&path, vec![200; 4 * 2 * 4]).expect("a raw photo");
        PowderIn {
            root: self.root.clone(),
            player_id: "aaron".to_string(),
            club: club.to_string(),
            raw_path: path.display().to_string(),
            width: 4,
            height: 2,
            captured_at: TAKEN.to_string(),
            now: NOW.to_string(),
            toward: None,
        }
    }

    /// A drawn photo as Swift writes it, with the golfer's tap when they answered which way they
    /// were hitting.
    fn drawn(&self, frame: &Frame, toward: Option<PhotoTap>) -> PowderIn {
        let mut input = self.input("7i");
        let rgba: Vec<u8> = frame
            .rgb
            .chunks_exact(3)
            .flat_map(|rgb| [rgb[0], rgb[1], rgb[2], 255])
            .collect();
        fs::write(&input.raw_path, rgba).expect("a raw photo");
        input.width = frame.width as i64;
        input.height = frame.height as i64;
        input.toward = toward;
        input
    }

    /// A drawn photo through the phone's own call, and so the real reader.
    fn real(&self, frame: &Frame, toward: Option<PhotoTap>) -> PowderOutcome {
        record_powder_photo(self.drawn(frame, toward)).unwrap_or_else(|refused| panic!("{refused}"))
    }

    /// One stood-in photo: the reader answers `reading`, whatever the pixels.
    fn stand_in(&self, club: &str, reading: Reading) -> PowderOutcome {
        self.try_stand_in(club, reading)
            .unwrap_or_else(|refused| panic!("{refused}"))
    }

    /// One stood-in photo on a named ladder. [`Ladder::Count`] is [`Self::stand_in`].
    fn stand_in_on(&self, club: &str, ladder: Ladder, reading: Reading) -> PowderOutcome {
        record_powder_photo_with_ladder(
            self.input(club),
            &mut |_: &Frame, _: Option<&[u8]>, _: Option<[f64; 2]>| reading.clone(),
            ladder,
        )
        .unwrap_or_else(|refused| panic!("{refused}"))
    }

    fn try_stand_in(&self, club: &str, reading: Reading) -> Result<PowderOutcome, String> {
        record_powder_photo_with(
            self.input(club),
            &mut |_: &Frame, _: Option<&[u8]>, _: Option<[f64; 2]>| reading.clone(),
        )
    }

    /// One stood-in photo that also answers what the reader was handed as the line's last strip.
    fn handed(&self, club: &str, reading: Reading) -> (PowderOutcome, Option<Vec<u8>>) {
        let seen = RefCell::new(None);
        let outcome = record_powder_photo_with(
            self.input(club),
            &mut |_: &Frame, previous: Option<&[u8]>, tap: Option<[f64; 2]>| {
                assert_eq!(tap, None, "no answer was given");
                *seen.borrow_mut() = Some(previous.map(<[u8]>::to_vec));
                reading.clone()
            },
        )
        .unwrap_or_else(|refused| panic!("{refused}"));
        (outcome, seen.into_inner().expect("the reader was reached"))
    }

    fn store(&self) -> PowderStore {
        PowderStore::open_powder(&self.root, "aaron").expect("a powder store")
    }

    fn state(&self) -> PowderState {
        self.store()
            .state()
            .expect("a readable state")
            .expect("a stored state")
    }

    fn club(&self, club: ClubId) -> PowderClubState {
        self.state().clubs[&club].clone()
    }

    fn strikes(&self) -> Vec<PowderStrike> {
        let log = self.store().all_strikes().expect("readable strikes");
        assert_eq!(log.skipped, 0);
        log.strikes
    }

    fn strike(&self, id: &str) -> PowderStrike {
        self.strikes()
            .into_iter()
            .find(|strike| strike.strike_id == id)
            .unwrap_or_else(|| panic!("no strike {id}"))
    }

    fn last_line(&self) -> Option<Vec<u8>> {
        self.store().last_line().expect("a readable last strip")
    }

    /// The golfer's two taps on the strike waiting under `id`, each a share across its strip.
    fn pick(&self, id: &str, start_x: f64, end_x: f64) -> Result<PowderOutcome, String> {
        pick_divot(
            self.root.clone(),
            id.to_string(),
            start_x,
            end_x,
            NOW.to_string(),
        )
    }

    /// "No divot" on the strike waiting under `id`.
    fn declare(&self, id: &str) -> Result<PowderOutcome, String> {
        declare_no_divot(self.root.clone(), id.to_string(), NOW.to_string())
    }

    /// Everything the drill has written, by path, to show that a refusal changed none of it.
    fn written(&self) -> Vec<(PathBuf, Vec<u8>)> {
        fn walk(dir: &Path, into: &mut Vec<(PathBuf, Vec<u8>)>) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for entry in entries {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, into);
                } else {
                    into.push((path.clone(), fs::read(&path).unwrap()));
                }
            }
        }
        let mut files = Vec::new();
        walk(&Path::new(&self.root).join("drills"), &mut files);
        walk(&Dirs::of(&self.root).app.join(PENDING_DIR), &mut files);
        files.sort();
        files
    }

    fn pending(&self, id: &str) -> [PathBuf; 2] {
        let dir = Dirs::of(&self.root).app.join(PENDING_DIR);
        [
            dir.join(format!("{id}.json")),
            dir.join(format!("{id}.jpg")),
        ]
    }

    /// Puts the 7 iron where a test starts it, as an earlier session would have left it, on a line
    /// already taking strikes.
    fn seed(&self, club: PowderClubState, strikes_issued: i64) {
        let mut clubs = std::collections::BTreeMap::new();
        clubs.insert(ClubId::SevenIron, club);
        self.store()
            .put_state(&PowderState {
                player_id: "aaron".into(),
                strikes_issued,
                lines_issued: 1,
                line: Some(PowderLine {
                    line_id: "a1b2-P1".into(),
                    n_on_line: strikes_issued.max(1),
                }),
                clubs,
                updated_at: Timestamp::parse(NOW).unwrap(),
            })
            .expect("a seeded state");
    }
}

/// A strip filled with `shade`, so that one strip's bytes are told from another's, and its line's
/// reference a shade lighter and three strips tall, so that it is told from the strip's own bytes
/// (the module doc).
fn strip(shade: u8) -> Strip {
    Strip {
        frame: Frame {
            width: STRIP_W,
            height: STRIP_H,
            rgb: vec![shade; STRIP_W * STRIP_H * 3],
        },
        reference: vec![shade.wrapping_add(1); STRIP_W * 3 * STRIP_H * 3],
        line_x_px: LINE_X,
        px_per_in: PX_PER_IN,
    }
}

fn read(shade: u8, new_line: bool, divots: &[(f64, f64)]) -> Reading {
    Reading::Read {
        strip: strip(shade),
        new_line,
        divots: divots
            .iter()
            .map(|&(start_in, end_in)| SeenDivot { start_in, end_in })
            .collect(),
    }
}

/// One divot on the line in progress.
fn divot(start_in: f64) -> Reading {
    read(10, false, &[(start_in, start_in + 2.5)])
}

fn needs_pick(shade: u8) -> Reading {
    Reading::NeedsPick {
        strip: strip(shade),
    }
}

fn refused(reason: PowderNotRead) -> Reading {
    let cut = REASONS
        .iter()
        .find(|(each, _)| *each == reason)
        .is_some_and(|(_, cut)| *cut);
    Reading::NotRead {
        reason,
        strip: cut.then(|| strip(99)),
    }
}

/// Inches from the line as a share across the stood-in strip, worked by hand.
fn share(inches: f64) -> f64 {
    (LINE_X + inches * PX_PER_IN) / STRIP_W as f64
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

/// The JPEG's size, from its baseline frame header, so a strip is checked without a decoder.
fn jpeg_size(path: &Path) -> (usize, usize) {
    let bytes = fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert_eq!(&bytes[..2], [0xFF, 0xD8], "{} is no JPEG", path.display());
    assert_eq!(&bytes[bytes.len() - 2..], [0xFF, 0xD9]);
    let at = bytes
        .windows(2)
        .position(|pair| pair == [0xFF, 0xC0])
        .expect("a baseline frame header");
    let height = u16::from_be_bytes([bytes[at + 5], bytes[at + 6]]) as usize;
    let width = u16::from_be_bytes([bytes[at + 7], bytes[at + 8]]) as usize;
    (width, height)
}

fn at_level(stage: PowderStage, level: usize) -> PowderClubState {
    PowderClubState {
        stage,
        level: Some(level),
        block: Vec::new(),
        history: Vec::new(),
    }
}

// --- A reading ------------------------------------------------------------------------------------

/// The drill's first photo: a read divot stored with its strip, the line opened, the reference
/// written, the photo removed, and the card in `feedback`'s words.
#[test]
fn a_first_divot_read_opens_the_line_and_is_stored_with_its_strip() {
    let phone = Phone::new();
    let input = phone.input("7i");
    let raw = input.raw_path.clone();
    let reading = read(10, true, &[(1.2, 4.0)]);
    let mut previous = None;
    let outcome = record_powder_photo_with(input, &mut |_: &Frame, handed: Option<&[u8]>, _| {
        previous = Some(handed.map(<[u8]>::to_vec));
        reading.clone()
    })
    .unwrap();
    assert_eq!(
        previous,
        Some(None),
        "the drill's first photo has no reference"
    );
    assert_eq!(outcome.status, PowderStatus::Read, "{outcome:?}");
    assert!(!Path::new(&raw).exists(), "the photo stays");

    let one = phone.strike("a1b2-1");
    assert_eq!(one.source, Some(PowderSource::Read));
    assert_eq!(one.divot(), Some((1.2, 4.0)));
    assert_eq!((one.line_id.as_str(), one.n_on_line), ("a1b2-P1", 1));
    assert_eq!((one.stage, one.window_in), (PowderStage::Baseline, None));
    assert_eq!(
        (one.club, one.category),
        (ClubId::SevenIron, ClubCategory::MidIron)
    );
    assert_eq!(one.reader_version, POWDER_READER_VERSION);
    assert_eq!(one.captured_at, Timestamp::parse(TAKEN).unwrap());
    let crop = phone.store().crop_path("a1b2-1");
    assert_eq!(one.crop, Some(crop_file("a1b2-1")));
    assert_eq!(jpeg_size(&crop), (STRIP_W, STRIP_H));
    assert_eq!(outcome.strip_path, Some(crop.display().to_string()));
    assert_eq!(phone.last_line(), Some(strip(10).reference));

    let state = phone.state();
    assert_eq!((state.strikes_issued, state.lines_issued), (1, 1));
    assert_eq!(
        state.line,
        Some(PowderLine {
            line_id: "a1b2-P1".into(),
            n_on_line: 1
        })
    );
    assert_eq!(state.clubs[&ClubId::SevenIron].block, ["a1b2-1"]);
    assert_eq!(state.updated_at, Timestamp::parse(NOW).unwrap());

    assert_eq!(outcome.strikes.len(), 1);
    let card = &outcome.strikes[0];
    assert_eq!(card.strike_id, "a1b2-1");
    assert_eq!(
        card.divot,
        "Divot starts 1.2 in after the line, ends 4.0 in after it"
    );
    assert_eq!(card.verdict, None, "the baseline has no window");
    assert_eq!(card.ball_first.as_deref(), Some("Ball first"));
    assert_eq!(
        card.low_point.as_deref(),
        Some("Low point about 2.6 in after the line (estimated)")
    );
    assert_eq!(outcome.line_note.as_deref(), Some(NEW_LINE));
    assert_eq!(outcome.guesstimate_note.as_deref(), Some(GUESSTIMATE_NOTE));
    assert_eq!(outcome.block_line, "Baseline: 1 of 10");
    assert_eq!(outcome.block_result, None);
    assert_eq!((outcome.message, outcome.retake_helps), (None, false));
    assert_eq!(outcome.pending_id, None);
}

/// The line goes on taking strikes against the last strip until a reading says it is new, and then
/// the next line opens and its strip replaces the reference whole.
#[test]
fn the_line_takes_each_divot_in_turn_until_a_reading_says_it_is_new() {
    let phone = Phone::new();
    phone.stand_in("7i", read(10, true, &[(1.0, 3.0)]));
    let (outcome, previous) = phone.handed("7i", read(20, false, &[(0.5, 2.0)]));
    assert_eq!(
        previous,
        Some(strip(10).reference),
        "read against the last strip"
    );
    assert_eq!(outcome.line_note, None);
    let two = phone.strike("a1b2-2");
    assert_eq!((two.line_id.as_str(), two.n_on_line), ("a1b2-P1", 2));
    assert_eq!(phone.last_line(), Some(strip(20).reference));

    let (outcome, previous) = phone.handed("7i", read(30, true, &[(0.8, 2.4)]));
    assert_eq!(previous, Some(strip(20).reference));
    assert_eq!(outcome.line_note.as_deref(), Some(NEW_LINE));
    let three = phone.strike("a1b2-3");
    assert_eq!((three.line_id.as_str(), three.n_on_line), ("a1b2-P2", 1));
    let state = phone.state();
    assert_eq!((state.strikes_issued, state.lines_issued), (3, 2));
    assert_eq!(state.line.map(|line| line.line_id), Some("a1b2-P2".into()));
    assert_eq!(phone.last_line(), Some(strip(30).reference));
}

/// A photo missed: both new divots read, each its own strike on one strip, at consecutive places,
/// with the guesstimate said once on the card.
#[test]
fn two_new_divots_are_two_strikes_on_one_strip() {
    let phone = Phone::new();
    let outcome = phone.stand_in("7i", read(10, false, &[(1.0, 3.5), (-0.5, 2.0)]));
    let ids: Vec<&str> = outcome
        .strikes
        .iter()
        .map(|card| card.strike_id.as_str())
        .collect();
    assert_eq!(ids, ["a1b2-1", "a1b2-2"]);
    let (one, two) = (phone.strike("a1b2-1"), phone.strike("a1b2-2"));
    assert_eq!([one.n_on_line, two.n_on_line], [1, 2]);
    assert_eq!(one.line_id, two.line_id);
    let store = phone.store();
    assert_eq!(
        fs::read(store.crop_path("a1b2-1")).unwrap(),
        fs::read(store.crop_path("a1b2-2")).unwrap()
    );
    assert_eq!(
        outcome.strikes[1].ball_first.as_deref(),
        Some("Fat: the club met the ground before the ball")
    );
    assert_eq!(outcome.guesstimate_note.as_deref(), Some(GUESSTIMATE_NOTE));
    assert_eq!(outcome.block_line, "Baseline: 2 of 10");
    assert_eq!(phone.state().line.map(|line| line.n_on_line), Some(2));
}

/// The card's geometry, worked by hand across the stood-in strip: the line, the window the photo was
/// hit at, the divot's bar and its estimated low point.
#[test]
fn the_card_draws_the_line_the_window_and_each_divot_across_the_strip() {
    let phone = Phone::new();
    let baseline = phone.stand_in("7i", read(10, false, &[(1.0, 3.0)]));
    let view = baseline.strip.expect("a strip");
    assert!(close(view.line_at, share(0.0)) && close(view.line_at, 0.2));
    assert_eq!(view.window, None, "the baseline has no window");
    assert_eq!(
        (view.line_label.as_str(), view.target_side.as_str()),
        (LINE_LABEL, TARGET_SIDE)
    );
    let bar = baseline.strikes[0].bar.expect("a bar");
    assert!(close(bar.from, 0.4) && close(bar.to, 0.8), "{bar:?}");
    assert!(close(baseline.strikes[0].low_point_at.unwrap(), 0.6));

    let phone = Phone::new();
    phone.seed(at_level(PowderStage::Ladder, 3), 0);
    let ladder = phone.stand_in("7i", read(10, false, &[(2.5, 4.0)]));
    let window = ladder.strip.and_then(|view| view.window).expect("a window");
    assert!(close(window.from, share(0.0)) && close(window.to, share(2.0)));
    let card = &ladder.strikes[0];
    assert_eq!(card.verdict.as_deref(), Some("Outside 2.0 in"));
    assert_eq!(
        card.bar.map(|StripSpan { from, to }| (from, to)),
        Some((share(2.5), share(4.0)))
    );
}

/// A strip nothing can be drawn across still stores the reader's inches, and the card goes without
/// its geometry.
#[test]
fn a_strip_with_no_scale_to_draw_stores_the_inches_and_draws_nothing() {
    let phone = Phone::new();
    let mut flat = strip(10);
    flat.px_per_in = 0.0;
    let outcome = phone.stand_in(
        "7i",
        Reading::Read {
            strip: flat,
            new_line: false,
            divots: vec![SeenDivot {
                start_in: 1.0,
                end_in: 2.0,
            }],
        },
    );
    assert_eq!(phone.strike("a1b2-1").divot(), Some((1.0, 2.0)));
    assert_eq!(outcome.strip, None);
    assert_eq!(
        (outcome.strikes[0].bar, outcome.strikes[0].low_point_at),
        (None, None)
    );
}

// --- The line and the club -------------------------------------------------------------------------

/// The line is the drill's (C4): a second club hits off it, reads against the first club's strip, and
/// takes the line's next place, while each club keeps its own block.
#[test]
fn every_club_hits_off_one_line_and_reads_against_its_one_strip() {
    let phone = Phone::new();
    phone.stand_in("7i", read(10, true, &[(1.0, 3.0)]));
    let (_, previous) = phone.handed("pw", read(20, false, &[(0.5, 1.5)]));
    assert_eq!(previous, Some(strip(10).reference));
    let wedge = phone.strike("a1b2-2");
    assert_eq!((wedge.line_id.as_str(), wedge.n_on_line), ("a1b2-P1", 2));
    assert_eq!(wedge.category, ClubCategory::Wedge);
    let state = phone.state();
    assert_eq!(state.clubs[&ClubId::SevenIron].block, ["a1b2-1"]);
    assert_eq!(state.clubs[&ClubId::PitchingWedge].block, ["a1b2-2"]);
    assert_eq!(phone.last_line(), Some(strip(20).reference));
    let store = phone.store();
    assert!(store.last_line_path().is_file());
    assert_eq!(fs::read_dir(store.dir().join("last")).unwrap().count(), 1);
}

/// The drill's first photo opens the line even when it is not read (P6 finding 3), and the reading
/// after it stays on that line: with no reference the reader had nothing to say a line is new
/// against, so its `new_line` is not taken.
#[test]
fn a_first_photo_not_read_opens_the_line_and_the_reading_after_it_stays_on_it() {
    let phone = Phone::new();
    let outcome = phone.stand_in("7i", refused(PowderNotRead::NoLine));
    assert_eq!(outcome.status, PowderStatus::NotRead);
    assert_eq!(outcome.line_note.as_deref(), Some(NEW_LINE));
    let one = phone.strike("a1b2-1");
    assert_eq!((one.line_id.as_str(), one.n_on_line), ("a1b2-P1", 1));
    assert_eq!(phone.last_line(), None);

    let (_, previous) = phone.handed("7i", read(10, true, &[(1.0, 3.0)]));
    assert_eq!(previous, None);
    let two = phone.strike("a1b2-2");
    assert_eq!((two.line_id.as_str(), two.n_on_line), ("a1b2-P1", 2));
    assert_eq!(phone.state().lines_issued, 1);
}

// --- Blocks -----------------------------------------------------------------------------------------

/// Ten baseline starts. The 1.5 in window holds five (0.5, 0.8, 1.2, 1.4 and 1.5, its edge) and the
/// 1.0 in window two, so the club starts at level 4, 1.5 in. A fat start is outside every window.
const BASELINE: [f64; 10] = [0.5, 2.2, 0.8, 3.5, 1.2, -0.5, 1.4, 4.5, 1.5, 2.8];

#[test]
fn a_baseline_judged_at_its_tenth_strike_sets_the_level_and_moves_the_club_to_the_ladder() {
    let phone = Phone::new();
    for (n, start) in BASELINE.iter().enumerate() {
        let outcome = phone.stand_in("7i", divot(*start));
        if n < 9 {
            assert_eq!(outcome.block_line, format!("Baseline: {} of 10", n + 1));
            assert_eq!(outcome.block_result, None);
        } else {
            assert_eq!(outcome.block_result, Some(baseline_tip(5, 1.5, true)));
            assert_eq!(outcome.block_line, "Block: 0 of 10, 0 inside");
        }
    }
    let club = phone.club(ClubId::SevenIron);
    assert_eq!((club.stage, club.level), (PowderStage::Ladder, Some(4)));
    assert!(club.block.is_empty());
    assert_eq!(
        club.history,
        [LevelEntry {
            at: Timestamp::parse(NOW).unwrap(),
            from: None,
            to: Some(4),
            block: (1..=10).map(|n| format!("a1b2-{n}")).collect(),
        }]
    );

    let outcome = phone.stand_in("7i", divot(1.0));
    let ladder = phone.strike("a1b2-11");
    assert_eq!(
        (ladder.stage, ladder.window_in),
        (PowderStage::Ladder, Some(1.5))
    );
    assert_eq!(outcome.strikes[0].verdict.as_deref(), Some("Inside 1.5 in"));
    assert_eq!(outcome.block_line, "Block: 1 of 10, 1 inside");
}

/// A baseline whose widest window holds too few starts the club at the widest, and says so.
#[test]
fn a_baseline_the_widest_window_cannot_hold_starts_at_the_widest() {
    let phone = Phone::new();
    let mut outcome = None;
    for n in 0..10 {
        let start = if n < 4 { 3.0 } else { -1.0 };
        outcome = Some(phone.stand_in("7i", divot(start)));
    }
    assert_eq!(
        outcome.unwrap().block_result,
        Some(baseline_tip(4, 4.0, false))
    );
    assert_eq!(phone.club(ClubId::SevenIron).level, Some(0));
}

/// C10's reading of a block applied to the powder drill: the first divot is the baseline's tenth,
/// and the second opens the ladder's first block, stamped with the window the judgment left.
#[test]
fn two_divots_on_a_baseline_of_nine_close_it_and_open_the_next_block() {
    let phone = Phone::new();
    for start in &BASELINE[..9] {
        phone.stand_in("7i", divot(*start));
    }
    let outcome = phone.stand_in("7i", read(10, false, &[(BASELINE[9], 4.0), (1.0, 2.0)]));
    assert_eq!(outcome.strikes.len(), 2);
    assert!(outcome.block_result.is_some());
    let (tenth, next) = (phone.strike("a1b2-10"), phone.strike("a1b2-11"));
    assert_eq!(
        (tenth.stage, tenth.window_in),
        (PowderStage::Baseline, None)
    );
    assert_eq!(
        (next.stage, next.window_in),
        (PowderStage::Ladder, Some(1.5))
    );
    let club = phone.club(ClubId::SevenIron);
    assert_eq!(
        club.history[0].block.last().map(String::as_str),
        Some("a1b2-10")
    );
    assert_eq!(club.block, ["a1b2-11"]);
    assert_eq!(outcome.block_line, "Block: 1 of 10, 1 inside");
    assert_eq!(outcome.strikes[1].verdict.as_deref(), Some("Inside 1.5 in"));
}

/// A ladder block at 2.0 in: seven inside moves in a level, then three inside moves out.
#[test]
fn a_ladder_block_moves_in_at_seven_inside_and_out_at_three() {
    let phone = Phone::new();
    phone.seed(at_level(PowderStage::Ladder, 3), 0);
    let mut outcome = None;
    for n in 0..10 {
        let start = if n < 7 { 1.0 } else { 3.0 };
        outcome = Some(phone.stand_in("7i", divot(start)));
    }
    assert_eq!(
        outcome.unwrap().block_result,
        Some(block_result(7, 10, 2.0, 1.5, false, false))
    );
    let club = phone.club(ClubId::SevenIron);
    assert_eq!(club.level, Some(4));
    assert_eq!(
        (club.history[0].from, club.history[0].to),
        (Some(3), Some(4))
    );

    let mut outcome = None;
    for n in 0..10 {
        let start = if n < 3 { 1.0 } else { 2.0 };
        outcome = Some(phone.stand_in("7i", divot(start)));
    }
    assert_eq!(
        outcome.unwrap().block_result,
        Some(block_result(3, 10, 1.5, 2.0, false, false))
    );
    let club = phone.club(ClubId::SevenIron);
    assert_eq!(club.level, Some(3));
    assert_eq!(club.history.len(), 2);
    assert_eq!(phone.strike("a1b2-11").window_in, Some(1.5));
}

/// A strike not read is stored and never counted, so it neither fills a block nor moves a level.
#[test]
fn a_strike_not_read_is_stored_and_never_counted() {
    let phone = Phone::new();
    phone.stand_in("7i", divot(1.0));
    let outcome = phone.stand_in("7i", refused(PowderNotRead::DivotClipped));
    assert_eq!(outcome.status, PowderStatus::NotRead);
    assert_eq!(outcome.block_line, "Baseline: 1 of 10");
    assert_eq!(phone.club(ClubId::SevenIron).block, ["a1b2-1"]);
    assert_eq!(outcome.strikes[0].divot, "not read");
    assert_eq!(
        (
            outcome.strikes[0].verdict.as_ref(),
            outcome.guesstimate_note
        ),
        (None, None)
    );
}

// --- Strikes that wait, and the reference ---------------------------------------------------------

/// A pick: the strike waits with its strip and its scale, nothing is counted, and the reference
/// advances, since the divot is on the grass whatever becomes of the pick. The club's next photo
/// stores it as `not_picked`.
#[test]
fn a_divot_that_needs_a_pick_waits_and_the_next_photo_stores_it_not_picked() {
    let phone = Phone::new();
    let outcome = phone.stand_in("7i", needs_pick(40));
    assert_eq!(outcome.status, PowderStatus::NeedsPick);
    assert_eq!(outcome.pending_id.as_deref(), Some("a1b2-1"));
    let [record, jpeg] = phone.pending("a1b2-1");
    assert!(record.is_file() && jpeg.is_file());
    assert_eq!(jpeg_size(&jpeg), (STRIP_W, STRIP_H));
    assert_eq!(outcome.strip_path, Some(jpeg.display().to_string()));
    assert!(outcome.strikes.is_empty());
    assert!(outcome.strip.is_some());
    assert_eq!(outcome.line_note.as_deref(), Some(NEW_LINE));
    assert_eq!((outcome.message, outcome.retake_helps), (None, false));
    assert!(phone.strikes().is_empty());
    assert_eq!(phone.last_line(), Some(strip(40).reference));
    let state = phone.state();
    assert_eq!(
        state.strikes_issued, 1,
        "the id is issued when the photo is taken"
    );
    assert!(state.clubs[&ClubId::SevenIron].block.is_empty());
    let held: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    assert_eq!(held["kind"], "needs_pick");
    assert_eq!(
        (
            held["across"]["width_px"].as_f64(),
            held["across"]["line_x_px"].as_f64(),
            held["across"]["px_per_in"].as_f64()
        ),
        (Some(STRIP_W as f64), Some(LINE_X), Some(PX_PER_IN))
    );

    let (_, previous) = phone.handed("7i", divot(1.0));
    assert_eq!(previous, Some(strip(40).reference));
    let waited = phone.strike("a1b2-1");
    assert_eq!(waited.not_read, Some(PowderNotRead::NotPicked));
    assert_eq!((waited.line_id.as_str(), waited.n_on_line), ("a1b2-P1", 1));
    assert!(phone.store().crop_path("a1b2-1").is_file());
    assert!(phone.pending("a1b2-1").iter().all(|path| !path.exists()));
    assert_eq!(phone.strike("a1b2-2").n_on_line, 2);
    assert_eq!(phone.club(ClubId::SevenIron).block, ["a1b2-2"]);
}

/// Nothing new: the strike waits for "No divot" or a retake, and the reference stays, so the
/// retake still shows the divot as new. The retake stores the waiting strike as `no_new_divot`.
#[test]
fn nothing_new_waits_and_leaves_the_reference_for_the_retake() {
    let phone = Phone::new();
    phone.stand_in("7i", read(10, true, &[(1.0, 3.0)]));
    let outcome = phone.stand_in("7i", refused(PowderNotRead::NoNewDivot));
    assert_eq!(outcome.status, PowderStatus::NoNewDivot);
    assert_eq!(outcome.pending_id.as_deref(), Some("a1b2-2"));
    assert_eq!(
        outcome.message.as_deref(),
        Some(PowderNotRead::NoNewDivot.sentence())
    );
    assert!(outcome.retake_helps);
    assert_eq!(outcome.guesstimate_note, None);
    assert_eq!(outcome.line_note, None);
    assert!(phone.pending("a1b2-2").iter().all(|path| path.is_file()));
    assert_eq!(phone.last_line(), Some(strip(10).reference));

    let (retake, previous) = phone.handed("7i", read(20, false, &[(0.6, 2.0)]));
    assert_eq!(previous, Some(strip(10).reference), "the reference stayed");
    assert_eq!(retake.strikes[0].strike_id, "a1b2-3");
    let waited = phone.strike("a1b2-2");
    assert_eq!(waited.not_read, Some(PowderNotRead::NoNewDivot));
    assert_eq!(waited.crop, Some(crop_file("a1b2-2")));
    assert!(phone.pending("a1b2-2").iter().all(|path| !path.exists()));
    assert_eq!(phone.club(ClubId::SevenIron).block, ["a1b2-1", "a1b2-3"]);
}

/// A club's next photo stores only that club's waiting strike, as the tape's does: another club's
/// photo leaves it waiting.
#[test]
fn another_clubs_photo_leaves_a_waiting_strike_waiting() {
    let phone = Phone::new();
    phone.stand_in("7i", needs_pick(40));
    phone.stand_in("pw", divot(1.0));
    assert!(phone.pending("a1b2-1").iter().all(|path| path.is_file()));
    assert_eq!(phone.strikes().len(), 1);
    phone.stand_in("7i", divot(1.0));
    assert_eq!(
        phone.strike("a1b2-1").not_read,
        Some(PowderNotRead::NotPicked)
    );
}

/// Every reason the reader gives is stored under its own name, with the strip when the reader cut
/// one and none otherwise, and none of them moves the reference.
#[test]
fn every_reason_the_reader_gives_is_stored_by_its_own_name_and_leaves_the_reference() {
    for (reason, cut) in REASONS {
        let phone = Phone::new();
        phone.stand_in("7i", read(10, true, &[(1.0, 3.0)]));
        let outcome = phone.stand_in("7i", refused(reason));
        let name = serde_json::to_value(reason).unwrap();
        if reason == PowderNotRead::NoNewDivot {
            assert_eq!(outcome.status, PowderStatus::NoNewDivot);
            phone.stand_in("7i", divot(1.0));
        } else {
            assert_eq!(outcome.status, PowderStatus::NotRead, "{name}");
            assert_eq!(outcome.strip_path.is_some(), cut, "{name}");
        }
        let stored = phone.strike("a1b2-2");
        assert_eq!(serde_json::to_value(stored.not_read).unwrap(), name);
        assert_eq!(stored.crop.is_some(), cut, "{name}");
        assert_eq!(stored.n_on_line, 2, "{name}");
        assert_eq!(outcome.message.as_deref(), Some(reason.sentence()));
        assert_eq!(outcome.retake_helps, reason.retake_helps());
        // Only `no_direction` asks which way the golfer was hitting (D21 step 3). [M44 P24]
        assert_eq!(
            outcome.direction_prompt.as_deref(),
            (reason == PowderNotRead::NoDirection).then_some(WHICH_DIRECTION),
            "{name}"
        );
        let counted: &[&str] = if reason == PowderNotRead::NoNewDivot {
            &["a1b2-1", "a1b2-3"]
        } else {
            &["a1b2-1"]
        };
        assert_eq!(phone.club(ClubId::SevenIron).block, counted, "{name}");
        if reason != PowderNotRead::NoNewDivot {
            assert_eq!(phone.last_line(), Some(strip(10).reference), "{name}");
        }
    }
}

/// A raw file of the wrong size never reaches the reader, and is stored as not decoded.
#[test]
fn a_raw_file_of_the_wrong_size_is_stored_as_not_decoded() {
    let phone = Phone::new();
    let mut input = phone.input("7i");
    input.width = 5;
    let outcome = record_powder_photo_with(input, &mut |_: &Frame, _: Option<&[u8]>, _| {
        panic!("the reader is not reached")
    })
    .unwrap();
    assert_eq!(outcome.status, PowderStatus::NotRead);
    let stored = phone.strike("a1b2-1");
    assert_eq!(stored.not_read, Some(PowderNotRead::DecodeFailed));
    assert_eq!(stored.crop, None);
}

// --- Refusals ---------------------------------------------------------------------------------------

/// What only the facade gives, or what a reading cannot be, is refused before anything is written,
/// and the photo is gone all the same.
#[test]
fn a_reader_answering_not_picked_or_a_reading_of_no_divot_is_refused() {
    let phone = Phone::new();
    for reading in [
        Reading::NotRead {
            reason: PowderNotRead::NotPicked,
            strip: Some(strip(10)),
        },
        read(10, false, &[]),
    ] {
        let input = phone.input("7i");
        let raw = input.raw_path.clone();
        let refused =
            record_powder_photo_with(input, &mut |_: &Frame, _: Option<&[u8]>, _| reading.clone());
        assert!(refused.is_err(), "{reading:?}");
        assert!(!Path::new(&raw).exists());
    }
    assert!(!phone.store().state_path().exists());
    assert!(phone.strikes().is_empty());
}

/// One way a photo's input is wrong.
type Change = fn(&mut PowderIn);

/// Refused before anything is written, and the photo is gone all the same, since past the path's
/// check it is Rust's (C14). The driver and the putter are not offered (D9).
#[test]
fn a_refused_photo_stores_nothing_and_is_removed() {
    let phone = Phone::new();
    let refusals: [(&str, Change); 5] = [
        ("driver", |input| input.club = "driver".into()),
        ("putter", |input| input.club = "putter".into()),
        ("golfer", |input| input.player_id = "nobody".into()),
        ("offset", |input| input.now = "2026-11-14T09:00:05".into()),
        ("club", |input| input.club = "7 iron".into()),
    ];
    for (name, change) in refusals {
        let mut input = phone.input("7i");
        change(&mut input);
        let raw = input.raw_path.clone();
        let refused = record_powder_photo_with(input, &mut |_: &Frame, _: Option<&[u8]>, _| {
            panic!("{name}: the reader is not reached")
        });
        let message = refused.expect_err(name);
        if name == "driver" || name == "putter" {
            assert!(message.starts_with(NOT_OFFERED), "{message}");
            assert!(message.contains(name), "{message}");
        }
        assert!(!Path::new(&raw).exists(), "{name}");
    }
    assert!(!Path::new(&phone.root).join("drills").exists());
}

/// A path anywhere but `.app/tmp/` is refused and left alone, so a caller's bug cannot delete a
/// store's file.
#[test]
fn a_photo_outside_the_apps_tmp_is_refused_and_left_where_it_is() {
    let phone = Phone::new();
    let elsewhere = Path::new(&phone.root).join("photo.rgba");
    fs::write(&elsewhere, vec![255; 4 * 2 * 4]).unwrap();
    let mut input = phone.input("7i");
    for path in [
        elsewhere.display().to_string(),
        phone
            .tmp()
            .join("..")
            .join("photo.rgba")
            .display()
            .to_string(),
    ] {
        input.raw_path = path.clone();
        let refused = record_powder_photo_with(
            input.clone(),
            &mut |_: &Frame, _: Option<&[u8]>, _: Option<[f64; 2]>| divot(1.0),
        );
        assert!(refused.is_err(), "{path}");
    }
    assert!(elsewhere.is_file());
}

/// A drill record that cannot be read is never read as a fresh one: the photo is refused with a
/// sentence and the record is left as it was.
#[test]
fn an_unreadable_drill_record_refuses_the_photo_and_is_left_alone() {
    let phone = Phone::new();
    let store = phone.store();
    fs::create_dir_all(store.dir()).unwrap();
    fs::write(store.state_path(), "{ torn").unwrap();
    let refused = phone.try_stand_in("7i", divot(1.0));
    assert!(refused
        .unwrap_err()
        .starts_with("The drill's record on this phone cannot be read"));
    assert_eq!(fs::read_to_string(store.state_path()).unwrap(), "{ torn");
    assert!(!store.strikes_path().exists());
}

/// The phone's own call reads with the real reader: a photo with no powder in it is stored as not
/// read, `no_line`, with nothing made up for it (ADR-010 §2). P10 to P23b refused every photo here,
/// with nothing stored. [M44 P24]
#[test]
fn record_powder_photo_reads_with_the_real_reader_and_stores_a_photo_with_no_line_as_not_read() {
    let phone = Phone::new();
    let input = phone.input("7i");
    let raw = input.raw_path.clone();
    let outcome = record_powder_photo(input).expect("a photo read");
    assert_eq!(outcome.status, PowderStatus::NotRead, "{outcome:?}");
    assert_eq!(
        outcome.message.as_deref(),
        Some(PowderNotRead::NoLine.sentence())
    );
    assert_eq!(outcome.direction_prompt, None);
    assert!(!Path::new(&raw).exists());
    let stored = phone.strike("a1b2-1");
    assert_eq!(stored.not_read, Some(PowderNotRead::NoLine));
    assert_eq!(stored.reader_version, POWDER_READER_VERSION);
    assert_eq!(phone.last_line(), None);
}

/// The golfer's tap reaches the reader in the photo's pixels, and only on the photo it is passed
/// with. [M44 P24]
#[test]
fn the_golfers_tap_reaches_the_reader_in_the_photos_pixels_and_only_when_given() {
    let phone = Phone::new();
    let mut handed = Vec::new();
    for toward in [None, Some(PhotoTap { x: 0.25, y: 1.0 }), None] {
        let mut input = phone.input("7i");
        input.toward = toward;
        record_powder_photo_with(input, &mut |_: &Frame, _: Option<&[u8]>, tap| {
            handed.push(tap);
            divot(1.0)
        })
        .unwrap();
    }
    // The stood-in photo is 4 by 2.
    assert_eq!(handed, [None, Some([1.0, 2.0]), None]);
}

/// A tap off the photo is refused before anything is read, the photo removed and nothing stored.
/// [M44 P24]
#[test]
fn a_tap_off_the_photo_is_refused_with_the_photo_removed_and_nothing_stored() {
    let phone = Phone::new();
    for (x, y) in [(1.5, 0.5), (0.5, -0.1), (f64::NAN, 0.5)] {
        let mut input = phone.input("7i");
        let raw = input.raw_path.clone();
        input.toward = Some(PhotoTap { x, y });
        let refused = record_powder_photo_with(input, &mut |_: &Frame, _: Option<&[u8]>, _| {
            panic!("a photo with a tap off it is never read")
        })
        .expect_err("a tap off the photo");
        assert!(refused.contains("not on it"), "{refused}");
        assert!(!Path::new(&raw).exists());
    }
    assert!(phone.written().is_empty());
}

// --- The real reader, on drawn drills [M44 P24] ---------------------------------------------------

/// How far a read divot's start or end may lie from the drawn one, inches: the P22 gate's
/// `ENDS_WITHIN_IN` (`crates/impact/tests/powder_synthetic.rs`).
const ENDS_WITHIN_IN: f64 = 0.35;

/// Where the next ball sits across the line, inches: the P22 gate's.
const BALL_ACROSS_IN: f64 = 0.2;

/// A drill on one patch of turf, as the P22 gate draws one: the next ball set, a swing, and a photo
/// aimed between the newest divot and the next ball.
struct Turf {
    world: World,
    ball_along: f64,
    newest_along: f64,
}

impl Turf {
    fn new(seed: u64) -> Turf {
        Turf {
            world: turf(seed),
            ball_along: 0.0,
            newest_along: 0.0,
        }
    }

    /// The next ball, this far along the line.
    fn ball(&mut self, along: f64) {
        self.ball_along = along;
        self.world.ball = Some([BALL_ACROSS_IN, along]);
    }

    /// A swing at the ball: a divot from and to inches after the line, this wide. It lifts the ball.
    fn swing(&mut self, span: [f64; 2], width: f64) {
        self.world.divots.push((span, width, self.ball_along));
        self.newest_along = self.ball_along;
        self.world.ball = None;
    }

    /// A swing that took no divot (D20).
    fn miss(&mut self) {
        self.world.ball = None;
    }

    /// The pose of a photo aimed between the newest divot and the next ball.
    fn pose(&self, turn_deg: f64, ppi: f64) -> Pose {
        Pose::new(turn_deg, ppi).looking_at([2.0, (self.newest_along + self.ball_along) / 2.0])
    }
}

/// The divots a card stored, as read, start first, against the drawn ones: each end within
/// [`ENDS_WITHIN_IN`].
fn assert_divots(phone: &Phone, ids: &[&str], drawn: &[[f64; 2]]) {
    let mut read: Vec<(f64, f64)> = ids
        .iter()
        .map(|id| {
            let strike = phone.strike(id);
            assert_eq!(strike.source, Some(PowderSource::Read), "{id}");
            strike
                .divot()
                .unwrap_or_else(|| panic!("{id} has no divot"))
        })
        .collect();
    read.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut drawn = drawn.to_vec();
    drawn.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(read.len(), drawn.len(), "{read:?} for {drawn:?}");
    for (read, drawn) in read.iter().zip(&drawn) {
        assert!(
            (read.0 - drawn[0]).abs() <= ENDS_WITHIN_IN
                && (read.1 - drawn[1]).abs() <= ENDS_WITHIN_IN,
            "{read:?} for {drawn:?}"
        );
    }
}

/// The line's reference as stored: the reader's whole line, at the strip's width and at least as
/// tall as the strip, since every photo here shows more of the line than the 24 in crop.
fn assert_whole_line(phone: &Phone) -> Vec<u8> {
    let stored = phone.last_line().expect("a reference");
    let row = STRIP_WIDTH_PX * 3;
    assert_eq!(stored.len() % row, 0, "whole rows");
    assert!(
        stored.len() / row >= STRIP_HEIGHT_PX,
        "{} rows",
        stored.len() / row
    );
    stored
}

/// A drill on one line through the phone's call, as the P22 gate's first drill opens (its "up the
/// photo"): the first divot read off its own soil, one carried a swing after it, a photo missed so
/// two new divots, then a swing that took no divot (D20), which the golfer declares. Each strike is
/// stored as the scene calls for, every crop is the 24 in strip, and the reference is the reader's
/// whole line, never the crop. The steps are the gate's, in its order: the same swings with the
/// miss photographed before the two divots are a limit of the reader's, pinned in
/// `crates/impact/tests/powder_synthetic.rs` (the plan's P24 findings).
#[test]
fn a_drawn_drill_on_one_line_is_stored_as_its_scene_calls_for_through_the_real_reader() {
    let phone = Phone::new();
    let mut turf = Turf::new(1);

    turf.ball(-16.0);
    turf.swing([-0.6, 4.4], 2.0);
    turf.ball(-12.0);
    let first = photo(&turf.world, turf.pose(5.0, 30.0));
    let outcome = phone.real(&first, None);
    assert_eq!(outcome.status, PowderStatus::Read, "{outcome:?}");
    assert_eq!(outcome.line_note.as_deref(), Some(NEW_LINE));
    assert_divots(&phone, &["a1b2-1"], &[[-0.6, 4.4]]);
    let crop = phone.store().crop_path("a1b2-1");
    assert_eq!(jpeg_size(&crop), (STRIP_WIDTH_PX, STRIP_HEIGHT_PX));
    // What is stored is the reader's own reference, byte for byte.
    let expected = read_powder(&first, None, None);
    let reference = &expected.strip().expect("a strip").reference;
    assert_eq!(assert_whole_line(&phone), reference.rgb);

    turf.swing([0.4, 5.1], 1.8);
    turf.ball(-8.0);
    let outcome = phone.real(&photo(&turf.world, turf.pose(-20.0, 29.0)), None);
    assert_eq!(outcome.status, PowderStatus::Read, "{outcome:?}");
    assert_eq!(outcome.line_note, None);
    assert_divots(&phone, &["a1b2-2"], &[[0.4, 5.1]]);
    let second = assert_whole_line(&phone);
    assert_ne!(second, reference.rgb, "the reference moved on");

    // The golfer forgot a photo: two new divots on the next.
    turf.swing([-1.0, 3.8], 2.1);
    turf.ball(-4.0);
    turf.swing([0.9, 5.6], 1.7);
    turf.ball(0.0);
    let outcome = phone.real(&photo(&turf.world, turf.pose(15.0, 31.0)), None);
    assert_eq!(outcome.status, PowderStatus::Read, "{outcome:?}");
    assert_eq!(outcome.strikes.len(), 2);
    assert_divots(&phone, &["a1b2-3", "a1b2-4"], &[[-1.0, 3.8], [0.9, 5.6]]);
    let third = assert_whole_line(&phone);
    assert_ne!(third, second);

    // No divot: the turf is as the last photo showed it, so the strike waits for the golfer, and
    // the reference stays for a retake.
    turf.miss();
    turf.ball(4.0);
    let outcome = phone.real(&photo(&turf.world, turf.pose(0.0, 30.0)), None);
    assert_eq!(outcome.status, PowderStatus::NoNewDivot, "{outcome:?}");
    assert_eq!(outcome.no_divot_label.as_deref(), Some(NO_DIVOT));
    assert_eq!(outcome.pending_id.as_deref(), Some("a1b2-5"));
    assert_eq!(phone.last_line(), Some(third));
    let declared = phone.declare("a1b2-5").expect("no divot declared");
    assert_eq!(declared.status, PowderStatus::NoDivot);
    assert_eq!(
        phone.strike("a1b2-5").source,
        Some(PowderSource::DeclaredNoDivot)
    );

    let strikes = phone.strikes();
    assert!(strikes.iter().all(
        |strike| strike.line_id == "a1b2-P1" && strike.reader_version == POWDER_READER_VERSION
    ));
    let places: Vec<i64> = strikes.iter().map(|strike| strike.n_on_line).collect();
    assert_eq!(places, [1, 2, 3, 4, 5]);
    assert_eq!(
        phone.club(ClubId::SevenIron).block,
        ["a1b2-1", "a1b2-2", "a1b2-3", "a1b2-4", "a1b2-5"]
    );
    assert!(
        fs::read_dir(phone.tmp()).unwrap().next().is_none(),
        "every photo removed"
    );
}

/// The golfer at the top of the photo, as the P22 gate's third drill: the line's first divot
/// centred on it, so the photo cannot say which way the target is. The card asks, the golfer taps
/// the photo on the target's side, and the same photo recorded with the tap is read with their side
/// (D21 step 3). The next photo carries it by registration, passed no tap, and reads its divot
/// after the line, which a side taken the wrong way round would read before it.
#[test]
fn no_direction_asks_and_the_same_photo_with_the_golfers_tap_sets_the_side_the_line_carries() {
    let phone = Phone::new();
    let mut turf = Turf::new(3);

    turf.ball(-12.0);
    turf.swing([-2.0, 2.0], 2.0);
    turf.ball(-8.0);
    let pose = turf.pose(180.0, 30.0);
    let asked = photo(&turf.world, pose);
    let outcome = phone.real(&asked, None);
    assert_eq!(outcome.status, PowderStatus::NotRead, "{outcome:?}");
    assert_eq!(
        outcome.message.as_deref(),
        Some(PowderNotRead::NoDirection.sentence())
    );
    assert_eq!(outcome.direction_prompt.as_deref(), Some(WHICH_DIRECTION));
    assert!(outcome.retake_helps);
    assert_eq!(outcome.strip_path, None);
    assert_eq!(
        phone.strike("a1b2-1").not_read,
        Some(PowderNotRead::NoDirection)
    );
    assert_eq!(phone.last_line(), None, "no strip was cut");

    // The golfer taps 4 in after the line, by the ball: the photo is turned half a turn, so that is
    // to its left.
    let [x, y] = pose.place([4.0, -8.0]);
    let size = asked.width as f64;
    let tap = PhotoTap {
        x: x / size,
        y: y / size,
    };
    assert!(tap.x < 0.5, "{tap:?}");
    let outcome = phone.real(&asked, Some(tap));
    assert_eq!(outcome.status, PowderStatus::Read, "{outcome:?}");
    assert_eq!(outcome.direction_prompt, None);
    assert_divots(&phone, &["a1b2-2"], &[[-2.0, 2.0]]);
    let answered = phone.strike("a1b2-2");
    assert_eq!(
        (answered.line_id.as_str(), answered.n_on_line),
        ("a1b2-P1", 2)
    );
    let reference = assert_whole_line(&phone);

    // The next photo, turned a little, is passed no tap and carries the side.
    turf.swing([0.5, 5.0], 1.8);
    turf.ball(-4.0);
    let outcome = phone.real(&photo(&turf.world, turf.pose(170.0, 29.0)), None);
    assert_eq!(outcome.status, PowderStatus::Read, "{outcome:?}");
    assert_divots(&phone, &["a1b2-3"], &[[0.5, 5.0]]);
    assert_ne!(assert_whole_line(&phone), reference);
    assert_eq!(phone.club(ClubId::SevenIron).block, ["a1b2-2", "a1b2-3"]);
}

/// The powder drill writes only its own directory: the tape's store, beside it, is never made.
#[test]
fn the_powder_drill_writes_nothing_of_the_tapes() {
    let phone = Phone::new();
    phone.stand_in("7i", read(10, true, &[(1.0, 3.0)]));
    phone.stand_in("7i", needs_pick(20));
    let tape = DrillStore::open(&phone.root, "aaron").unwrap();
    assert!(!tape.dir().exists());
    assert!(!Dirs::of(&phone.root).app.join("drill_pending").exists());
}

// --- The golfer's two declarations [P11] ------------------------------------------------------------

/// Two taps on a waiting strip (C11), turned into inches through the strip's scale: stored as picked
/// with the strip it waited with, counted, and the waiting strike taken away. Its id and its place on
/// the line are the photo's, and the reference is the one the photo advanced.
#[test]
fn two_taps_on_a_waiting_strip_store_a_picked_divot_in_inches_from_the_line() {
    let phone = Phone::new();
    let waiting = phone.stand_in("7i", needs_pick(40));
    assert_eq!(waiting.tap_prompts, [TAP_START, TAP_END]);
    assert_eq!(waiting.no_divot_label, None);
    let held = fs::read(&phone.pending("a1b2-1")[1]).unwrap();

    let outcome = phone.pick("a1b2-1", share(1.0), share(3.0)).unwrap();
    assert_eq!(outcome.status, PowderStatus::Picked, "{outcome:?}");
    let picked = phone.strike("a1b2-1");
    assert_eq!(picked.source, Some(PowderSource::Picked));
    assert_eq!(picked.not_read, None);
    let (start, end) = picked.divot().expect("a divot");
    assert!(close(start, 1.0) && close(end, 3.0), "{start}, {end}");
    assert_eq!((picked.line_id.as_str(), picked.n_on_line), ("a1b2-P1", 1));
    assert_eq!(
        (picked.stage, picked.window_in),
        (PowderStage::Baseline, None)
    );
    assert_eq!(picked.crop, Some(crop_file("a1b2-1")));
    let crop = phone.store().crop_path("a1b2-1");
    assert_eq!(fs::read(&crop).unwrap(), held, "the strip it waited with");
    assert!(phone.pending("a1b2-1").iter().all(|path| !path.exists()));
    let state = phone.state();
    assert_eq!((state.strikes_issued, state.lines_issued), (1, 1));
    assert_eq!(state.line.map(|line| line.n_on_line), Some(1));
    assert_eq!(state.clubs[&ClubId::SevenIron].block, ["a1b2-1"]);
    assert_eq!(phone.last_line(), Some(strip(40).reference));

    assert_eq!(outcome.pending_id, None);
    assert_eq!(outcome.strip_path, Some(crop.display().to_string()));
    assert_eq!(outcome.strikes.len(), 1);
    let card = &outcome.strikes[0];
    assert_eq!(card.strike_id, "a1b2-1");
    assert_eq!(
        card.divot,
        "Divot starts 1.0 in after the line, ends 3.0 in after it (picked)"
    );
    assert_eq!(card.verdict, None, "the baseline has no window");
    assert_eq!(card.ball_first.as_deref(), Some("Ball first"));
    assert_eq!(
        card.low_point.as_deref(),
        Some("Low point about 2.0 in after the line (estimated)")
    );
    let bar = card.bar.expect("a bar");
    assert!(close(bar.from, 0.4) && close(bar.to, 0.8), "{bar:?}");
    assert!(close(card.low_point_at.unwrap(), 0.6));
    assert!(close(outcome.strip.expect("a strip").line_at, 0.2));
    assert_eq!(outcome.guesstimate_note.as_deref(), Some(GUESSTIMATE_NOTE));
    assert_eq!(outcome.line_note.as_deref(), Some(NEW_LINE));
    assert_eq!(outcome.block_line, "Baseline: 1 of 10");
    assert_eq!((outcome.message, outcome.retake_helps), (None, false));
    assert!(outcome.tap_prompts.is_empty());
    assert_eq!(outcome.no_divot_label, None);
}

/// Taps in either order make one divot, starting at the left tap, since the strip has the target to
/// its right. A start before the line is fat, picked as a reading would have it, and two taps on one
/// place are a divot of no length, which the contract accepts.
#[test]
fn taps_in_either_order_make_one_divot_starting_at_the_left_tap() {
    let phone = Phone::new();
    phone.stand_in("7i", needs_pick(40));
    let outcome = phone.pick("a1b2-1", share(2.0), share(-0.5)).unwrap();
    let (start, end) = phone.strike("a1b2-1").divot().unwrap();
    assert!(close(start, -0.5) && close(end, 2.0), "{start}, {end}");
    assert_eq!(
        outcome.strikes[0].ball_first.as_deref(),
        Some("Fat: the club met the ground before the ball")
    );
    let bar = outcome.strikes[0].bar.unwrap();
    assert!(close(bar.from, 0.1) && close(bar.to, 0.6), "{bar:?}");

    let phone = Phone::new();
    phone.stand_in("7i", needs_pick(40));
    phone.pick("a1b2-1", 0.5, 0.5).unwrap();
    let (start, end) = phone.strike("a1b2-1").divot().unwrap();
    assert_eq!(start, end);
    assert!(close(start, 1.5), "{start}");
}

/// Both edges of the strip take a tap, and nothing past them does: a tap off the strip is refused,
/// nothing is written, and the strike keeps waiting.
#[test]
fn a_tap_off_the_strip_is_refused_and_the_strike_keeps_waiting() {
    let phone = Phone::new();
    phone.stand_in("7i", needs_pick(40));
    let before = phone.written();
    for (start, end) in [
        (-0.1, 0.5),
        (0.5, 1.1),
        (f64::NAN, 0.5),
        (0.5, f64::INFINITY),
    ] {
        let answer = phone.pick("a1b2-1", start, end).expect_err("off the strip");
        assert!(answer.contains("from 0 to 1 across the strip"), "{answer}");
    }
    assert_eq!(phone.written(), before);

    phone.pick("a1b2-1", 0.0, 1.0).unwrap();
    let (start, end) = phone.strike("a1b2-1").divot().unwrap();
    assert!(close(start, -1.0) && close(end, 4.0), "{start}, {end}");
}

/// A pick is counted as a reading is: a baseline's tenth, picked, judges the baseline.
#[test]
fn a_picked_tenth_strike_judges_the_baseline() {
    let phone = Phone::new();
    for start in &BASELINE[..9] {
        phone.stand_in("7i", divot(*start));
    }
    let waiting = phone.stand_in("7i", needs_pick(40));
    assert_eq!(waiting.block_line, "Baseline: 9 of 10");
    let outcome = phone
        .pick("a1b2-10", share(BASELINE[9]), share(BASELINE[9] + 1.0))
        .unwrap();
    assert_eq!(outcome.block_result, Some(baseline_tip(5, 1.5, true)));
    assert_eq!(outcome.block_line, "Block: 0 of 10, 0 inside");
    let club = phone.club(ClubId::SevenIron);
    assert_eq!((club.stage, club.level), (PowderStage::Ladder, Some(4)));
    assert_eq!(
        club.history[0].block,
        (1..=10).map(|n| format!("a1b2-{n}")).collect::<Vec<_>>()
    );
}

/// "No divot" (C7, D13), offered on a photo with nothing new: stored as a declaration with no
/// position and the strip it waited with, counted, and outside the window it was hit at. The
/// reference stays, since the photo showed nothing new to account for.
#[test]
fn no_divot_is_stored_as_a_declaration_counted_and_outside_the_window() {
    let phone = Phone::new();
    phone.seed(at_level(PowderStage::Ladder, 3), 0);
    phone.stand_in("7i", read(10, false, &[(1.0, 3.0)]));
    let waiting = phone.stand_in("7i", refused(PowderNotRead::NoNewDivot));
    assert_eq!(waiting.no_divot_label.as_deref(), Some(NO_DIVOT));
    assert!(waiting.tap_prompts.is_empty());
    let held = fs::read(&phone.pending("a1b2-2")[1]).unwrap();

    let outcome = phone.declare("a1b2-2").unwrap();
    assert_eq!(outcome.status, PowderStatus::NoDivot, "{outcome:?}");
    let declared = phone.strike("a1b2-2");
    assert_eq!(declared.source, Some(PowderSource::DeclaredNoDivot));
    assert_eq!((declared.divot(), declared.not_read), (None, None));
    assert_eq!(
        (declared.stage, declared.window_in),
        (PowderStage::Ladder, Some(2.0))
    );
    assert_eq!(declared.crop, Some(crop_file("a1b2-2")));
    assert_eq!(fs::read(phone.store().crop_path("a1b2-2")).unwrap(), held);
    assert!(phone.pending("a1b2-2").iter().all(|path| !path.exists()));
    assert_eq!(phone.club(ClubId::SevenIron).block, ["a1b2-1", "a1b2-2"]);
    assert_eq!(phone.last_line(), Some(strip(10).reference));

    let card = &outcome.strikes[0];
    assert_eq!(card.divot, NO_DIVOT);
    assert_eq!(card.verdict, Some(window_verdict(false, 2.0)));
    assert_eq!(
        (card.ball_first.as_ref(), card.low_point.as_ref()),
        (None, None)
    );
    assert_eq!((card.bar, card.low_point_at), (None, None));
    assert_eq!(outcome.guesstimate_note, None);
    assert_eq!(outcome.block_line, "Block: 2 of 10, 1 inside");
    assert_eq!((outcome.message, outcome.retake_helps), (None, false));
    assert_eq!(outcome.pending_id, None);
    let window = outcome
        .strip
        .and_then(|view| view.window)
        .expect("a window");
    assert!(close(window.to, share(2.0)), "{window:?}");
    assert_eq!(outcome.no_divot_label, None);
}

/// A pick takes only a divot the reader saw and could not tell apart, and "No divot" only a photo
/// with nothing new (`crate::powder`'s doc says why a pick takes no `no_new_divot`): each refuses
/// the other's, writes nothing, and leaves the strike waiting for the right one.
#[test]
fn a_pick_and_no_divot_each_refuse_the_other_kind_of_waiting_strike() {
    let phone = Phone::new();
    phone.stand_in("7i", needs_pick(40));
    let before = phone.written();
    let answer = phone.declare("a1b2-1").expect_err("a divot was seen");
    assert!(answer.contains("Tap where it starts"), "{answer}");
    assert_eq!(phone.written(), before);
    assert_eq!(
        phone.pick("a1b2-1", 0.4, 0.8).unwrap().status,
        PowderStatus::Picked
    );

    let phone = Phone::new();
    phone.stand_in("7i", refused(PowderNotRead::NoNewDivot));
    let before = phone.written();
    let answer = phone.pick("a1b2-1", 0.4, 0.8).expect_err("nothing new");
    assert!(answer.contains("no divot to tap"), "{answer}");
    assert_eq!(phone.written(), before);
    assert_eq!(
        phone.declare("a1b2-1").unwrap().status,
        PowderStatus::NoDivot
    );
}

/// A declaration names a waiting strike and nothing else: an id never issued, a strike read and
/// stored, one already resolved, one the club's next photo stored as not picked, and an id that is
/// no strike id are each refused, and nothing is written.
#[test]
fn a_pick_or_declaration_on_a_strike_that_is_not_waiting_is_refused() {
    let phone = Phone::new();
    phone.stand_in("7i", divot(1.0));
    phone.stand_in("7i", needs_pick(20));
    phone.pick("a1b2-2", 0.4, 0.6).unwrap();
    phone.stand_in("7i", needs_pick(30));
    phone.stand_in("7i", divot(1.0));
    assert_eq!(
        phone.strike("a1b2-3").not_read,
        Some(PowderNotRead::NotPicked)
    );
    let before = phone.written();
    for id in ["a1b2-1", "a1b2-2", "a1b2-3", "a1b2-9"] {
        let picked = phone.pick(id, 0.4, 0.6).expect_err(id);
        assert!(picked.contains("no strike is waiting"), "{picked}");
        let declared = phone.declare(id).expect_err(id);
        assert!(declared.contains("no strike is waiting"), "{declared}");
    }
    for id in ["", "../a1b2-1", "a1b2 1"] {
        let picked = phone.pick(id, 0.4, 0.6).expect_err(id);
        assert!(picked.contains("is not a strike id"), "{picked}");
        assert!(phone.declare(id).is_err(), "{id}");
    }
    assert_eq!(phone.written(), before);
}

/// A strike is resolved only into the club as it was when its photo was taken, as the tape's is: a
/// stage or a window changed since refuses the declaration, writes nothing, and the club's next
/// photo stores the strike as it waited.
#[test]
fn a_waiting_strike_whose_club_has_moved_on_is_refused_and_stored_by_the_next_photo() {
    let phone = Phone::new();
    phone.stand_in("7i", needs_pick(40));
    let mut moved = phone.state();
    moved
        .clubs
        .insert(ClubId::SevenIron, at_level(PowderStage::Ladder, 3));
    phone.store().put_state(&moved).unwrap();
    let before = phone.written();
    let answer = phone.pick("a1b2-1", 0.4, 0.8).expect_err("a new stage");
    assert!(answer.contains("changed since the photo"), "{answer}");
    assert_eq!(phone.written(), before);
    phone.stand_in("7i", divot(1.0));
    assert_eq!(
        phone.strike("a1b2-1").not_read,
        Some(PowderNotRead::NotPicked)
    );

    let phone = Phone::new();
    phone.seed(at_level(PowderStage::Ladder, 3), 0);
    phone.stand_in("7i", refused(PowderNotRead::NoNewDivot));
    let mut moved = phone.state();
    moved
        .clubs
        .insert(ClubId::SevenIron, at_level(PowderStage::Ladder, 4));
    phone.store().put_state(&moved).unwrap();
    let answer = phone.declare("a1b2-1").expect_err("a new window");
    assert!(answer.contains("changed since the photo"), "{answer}");
    phone.stand_in("7i", divot(1.0));
    assert_eq!(
        phone.strike("a1b2-1").not_read,
        Some(PowderNotRead::NoNewDivot)
    );
}

/// A call cut off after storing the strike and before taking the waiting one away: the next try is
/// refused, takes the leftover away, and stores nothing twice.
#[test]
fn a_waiting_strike_already_stored_is_taken_away_and_not_stored_twice() {
    let phone = Phone::new();
    phone.stand_in("7i", needs_pick(40));
    let leftover: Vec<(PathBuf, Vec<u8>)> = phone
        .pending("a1b2-1")
        .into_iter()
        .map(|path| {
            let bytes = fs::read(&path).unwrap();
            (path, bytes)
        })
        .collect();
    phone.pick("a1b2-1", 0.4, 0.8).unwrap();
    for (path, bytes) in &leftover {
        fs::write(path, bytes).unwrap();
    }
    let answer = phone.pick("a1b2-1", 0.4, 0.8).expect_err("stored already");
    assert!(answer.contains("already stored"), "{answer}");
    assert!(phone.pending("a1b2-1").iter().all(|path| !path.exists()));
    assert_eq!(phone.strikes().len(), 1);
    assert_eq!(phone.club(ClubId::SevenIron).block, ["a1b2-1"]);
}

/// A pick is placed on its strip by its strip's scale, so with the strip gone, or no scale to place
/// a tap by, it is refused and the strike waits for the next photo. A scale changed on the phone is
/// held to the test the reader's was. "No divot" needs neither, and goes without the strip.
#[test]
fn a_pick_needs_its_strip_and_its_scale_and_no_divot_goes_without_the_strip() {
    let phone = Phone::new();
    phone.stand_in("7i", needs_pick(40));
    let [record, jpeg] = phone.pending("a1b2-1");
    fs::remove_file(&jpeg).unwrap();
    let answer = phone.pick("a1b2-1", 0.4, 0.8).expect_err("no strip");
    assert!(answer.contains("is gone"), "{answer}");
    assert!(phone.strikes().is_empty());
    assert!(record.is_file());

    let phone = Phone::new();
    let mut flat = strip(40);
    flat.px_per_in = f64::NAN;
    phone.stand_in("7i", Reading::NeedsPick { strip: flat });
    let answer = phone.pick("a1b2-1", 0.4, 0.8).expect_err("no scale");
    assert!(answer.contains("no scale"), "{answer}");

    let phone = Phone::new();
    phone.stand_in("7i", needs_pick(40));
    let [record, _] = phone.pending("a1b2-1");
    let mut held: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    held["across"]["px_per_in"] = serde_json::json!(0.0);
    fs::write(&record, serde_json::to_vec(&held).unwrap()).unwrap();
    let answer = phone.pick("a1b2-1", 0.4, 0.8).expect_err("a changed scale");
    assert!(answer.contains("no scale"), "{answer}");
    assert!(phone.strikes().is_empty());

    let phone = Phone::new();
    phone.stand_in("7i", refused(PowderNotRead::NoNewDivot));
    fs::remove_file(&phone.pending("a1b2-1")[1]).unwrap();
    let outcome = phone.declare("a1b2-1").unwrap();
    assert_eq!(phone.strike("a1b2-1").crop, None);
    assert_eq!((outcome.strip_path, outcome.strip), (None, None));
    assert_eq!(phone.club(ClubId::SevenIron).block, ["a1b2-1"]);
}

// --- Off the ladder (M50 P5) -----------------------------------------------------------------------

fn ladder_held(
    club: &PowderClubState,
) -> (PowderStage, Option<usize>, Vec<String>, Vec<LevelEntry>) {
    (
        club.stage,
        club.level,
        club.block.clone(),
        club.history.clone(),
    )
}

/// [`Ladder::Count`] is the path the drill had: the strike joins the block.
#[test]
fn powder_counts_count_is_todays_path() {
    let phone = Phone::new();
    let outcome = phone.stand_in_on("7i", Ladder::Count, divot(1.0));
    assert_eq!(outcome.status, PowderStatus::Read);
    assert_eq!(outcome.block_line, "Baseline: 1 of 10");
    assert_eq!(outcome.block_result, None);
    let club = phone.club(ClubId::SevenIron);
    assert_eq!(club.block, ["a1b2-1"]);
    assert_eq!(club.stage, PowderStage::Baseline);
    assert_eq!(phone.strike("a1b2-1").source, Some(PowderSource::Read));
}

/// [`Ladder::Leave`] stores the strike and leaves the stage, the block and the history. The line's
/// place and the reference still move, because the next photo is read against them.
#[test]
fn powder_counts_leave_stores_the_strike_and_leaves_the_ladder() {
    let phone = Phone::new();
    phone.seed(
        PowderClubState {
            stage: PowderStage::Ladder,
            level: Some(4),
            block: vec!["a1b2-2".into(), "a1b2-3".into()],
            history: vec![LevelEntry {
                at: Timestamp::parse(NOW).unwrap(),
                from: None,
                to: Some(4),
                block: vec!["a1b2-1".into()],
            }],
        },
        3,
    );
    let before = ladder_held(&phone.club(ClubId::SevenIron));
    let line_before = phone.state().line.expect("the seeded line");
    let outcome = phone.stand_in_on("7i", Ladder::Leave, read(10, false, &[(1.0, 3.0)]));
    assert_eq!(outcome.status, PowderStatus::Read);
    assert_eq!(outcome.block_result, None);
    assert_eq!(ladder_held(&phone.club(ClubId::SevenIron)), before);
    assert_eq!(phone.strike("a1b2-4").source, Some(PowderSource::Read));
    let line = phone.state().line.expect("the line");
    assert_eq!(line.line_id, line_before.line_id);
    assert_eq!(line.n_on_line, line_before.n_on_line + 1);
    assert_eq!(phone.last_line(), Some(strip(10).reference));
}

/// A tenth strike, and a second divot on the same photo, would close the block on today's path.
/// Off the ladder both are stored and the block stays at nine, so the next counted strike is the
/// one that is judged, without either of them.
#[test]
fn powder_counts_leave_does_not_judge_a_full_block() {
    let phone = Phone::new();
    for start in &BASELINE[..9] {
        phone.stand_in_on("7i", Ladder::Count, divot(*start));
    }
    assert_eq!(phone.club(ClubId::SevenIron).block.len(), 9);
    let before = ladder_held(&phone.club(ClubId::SevenIron));
    let places = phone.state().line.expect("a line").n_on_line;
    let outcome = phone.stand_in_on(
        "7i",
        Ladder::Leave,
        read(10, false, &[(1.0, 3.0), (2.0, 4.0)]),
    );
    assert_eq!(outcome.status, PowderStatus::Read);
    assert_eq!(outcome.strikes.len(), 2);
    assert_eq!(outcome.block_result, None);
    assert_eq!(outcome.block_line, "Baseline: 9 of 10");
    assert_eq!(ladder_held(&phone.club(ClubId::SevenIron)), before);
    assert_eq!(phone.strikes().len(), 11);
    assert_eq!(phone.state().line.expect("a line").n_on_line, places + 2);
    assert_eq!(phone.last_line(), Some(strip(10).reference));

    phone.stand_in_on("7i", Ladder::Count, divot(BASELINE[9]));
    let club = phone.club(ClubId::SevenIron);
    assert_eq!(club.stage, PowderStage::Ladder);
    let judged = &club.history[0].block;
    assert_eq!(judged.len(), 10);
    assert_eq!(judged.last().map(String::as_str), Some("a1b2-12"));
    assert!(!judged.iter().any(|id| id == "a1b2-10" || id == "a1b2-11"));
}

/// Two taps and "No divot" store the strike the photo was asked as. Off the ladder, neither joins
/// the block. The calls that resolve a waiting strike take no flag of their own.
#[test]
fn powder_counts_leave_two_taps_and_no_divot_stay_off_the_block() {
    let phone = Phone::new();
    let asked = phone.stand_in_on("7i", Ladder::Leave, needs_pick(40));
    assert_eq!(asked.status, PowderStatus::NeedsPick);
    assert_eq!(phone.last_line(), Some(strip(40).reference));
    let pending = asked.pending_id.expect("a strike waiting for two taps");
    let picked = phone.pick(&pending, 0.4, 0.8).unwrap();
    assert_eq!(picked.status, PowderStatus::Picked);
    assert_eq!(picked.block_line, "Baseline: 0 of 10");
    assert!(phone.club(ClubId::SevenIron).block.is_empty());
    assert_eq!(
        phone.strikes()[0].source,
        Some(PowderSource::Picked),
        "the two taps stored the strike"
    );

    let asked = phone.stand_in_on("7i", Ladder::Leave, refused(PowderNotRead::NoNewDivot));
    assert_eq!(asked.status, PowderStatus::NoNewDivot);
    assert_eq!(
        phone.last_line(),
        Some(strip(40).reference),
        "nothing new leaves the reference, on either value of the flag"
    );
    let pending = asked.pending_id.expect("a strike waiting on no new divot");
    let none = phone.declare(&pending).unwrap();
    assert_eq!(none.status, PowderStatus::NoDivot);
    assert_eq!(none.block_line, "Baseline: 0 of 10");
    let club = phone.club(ClubId::SevenIron);
    assert!(club.block.is_empty());
    assert_eq!(club.stage, PowderStage::Baseline);
    assert!(club.level.is_none());
    assert!(club.history.is_empty());
    assert_eq!(phone.strikes().len(), 2);
    assert_eq!(
        phone.strikes()[1].source,
        Some(PowderSource::DeclaredNoDivot)
    );
    assert_eq!(phone.state().line.expect("the line").n_on_line, 2);
}

/// A pending record written before the flag has no `ladder` field. Resolving it still counts.
#[test]
fn powder_counts_an_absent_flag_still_joins_the_block() {
    let phone = Phone::new();
    let asked = phone.stand_in("7i", needs_pick(40));
    let id = asked.pending_id.expect("a strike waiting");
    let [record, _] = phone.pending(&id);
    let mut held: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    held.as_object_mut().expect("a record").remove("ladder");
    fs::write(&record, serde_json::to_vec(&held).unwrap()).unwrap();
    let picked = phone.pick(&id, 0.4, 0.8).unwrap();
    assert_eq!(picked.status, PowderStatus::Picked);
    assert_eq!(phone.club(ClubId::SevenIron).block, [id]);
}
