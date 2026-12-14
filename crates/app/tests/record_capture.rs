//! `record_capture`: one id, one photo, the ladder flag, and that capture's reader. [M50 P6]
//!
//! The tape and the powder are stood in, through [`app::capture_record::record_capture_with`],
//! for what does not depend on the pixels: which store the id writes, and whether the flag joins
//! the block. The monitor is the real screen reader, which has no such seam. An unknown id and a
//! missing photo never reach a reader.

use std::fs;
use std::path::{Path, PathBuf};

use app::api::capture::{record_capture, CaptureLadder, CapturePhoto, CaptureRecord};
use app::api::drill::{TapeIn, TapeStatus};
use app::api::powder::{PowderIn, PowderStatus};
use app::api::record::{PhotoIn, RecordStatus};
use app::api::setup::{create_golfer, get_state, init_state, set_state, Handedness};
use app::capture_record::record_capture_with;
use app::drill::Reading as TapeReading;
use app::powder::{Reading as PowderReading, SeenDivot, Strip};
use app::Dirs;
use contracts::club::ClubId;
use impact::tape::{
    self, Crop, CropGrid, FoundLabel, Orientation, TapeMark, TapeReading as MarkReading,
    CROP_PX_PER_MM, STRIKEPRO_IRON,
};
use impact::Frame;
use storage::drill_store::{DrillStore, PowderStore};
use storage::shot_store::ShotStore;
use tempfile::TempDir;

const INSTALL: &str = "a1b2";
const TAKEN: &str = "2026-11-04T20:42:00-05:00";
const NOW: &str = "2026-11-04T20:43:00-05:00";

struct Phone {
    _dir: TempDir,
    root: String,
    player: String,
}

impl Phone {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let root = dir.path().join("processed").display().to_string();
        init_state(root.clone(), INSTALL.into()).expect("an install id");
        let golfer = create_golfer(root.clone(), "Aaron".into(), Handedness::Right, NOW.into())
            .expect("a golfer");
        let mut state = get_state(root.clone());
        state.player_id = Some(golfer.player_id.clone());
        state.club = Some("7i".into());
        set_state(root.clone(), state).expect("a club");
        Phone {
            _dir: dir,
            root,
            player: golfer.player_id,
        }
    }

    fn rgba(&self, name: &str) -> String {
        let tmp = Dirs::of(&self.root).app.join("tmp");
        fs::create_dir_all(&tmp).expect("tmp");
        let path = tmp.join(name);
        fs::write(&path, vec![200u8; 4 * 2 * 4]).expect("a raw photo");
        path.display().to_string()
    }

    fn tape(&self, name: &str) -> TapeIn {
        TapeIn {
            root: self.root.clone(),
            player_id: self.player.clone(),
            club: "7i".into(),
            raw_path: self.rgba(name),
            width: 4,
            height: 2,
            captured_at: TAKEN.into(),
            now: NOW.into(),
            call: None,
        }
    }

    fn powder(&self, name: &str) -> PowderIn {
        PowderIn {
            root: self.root.clone(),
            player_id: self.player.clone(),
            club: "7i".into(),
            raw_path: self.rgba(name),
            width: 4,
            height: 2,
            captured_at: TAKEN.into(),
            now: NOW.into(),
            toward: None,
        }
    }
}

fn empty() -> CapturePhoto {
    CapturePhoto {
        monitor: None,
        tape: None,
        powder: None,
    }
}

fn tape_block(phone: &Phone) -> Vec<String> {
    DrillStore::open(&phone.root, &phone.player)
        .expect("a tape store")
        .state()
        .expect("a readable tape state")
        .expect("a stored tape state")
        .clubs[&ClubId::SevenIron]
        .block
        .clone()
}

fn powder_block(phone: &Phone) -> Vec<String> {
    PowderStore::open_powder(&phone.root, &phone.player)
        .expect("a powder store")
        .state()
        .expect("a readable powder state")
        .expect("a stored powder state")
        .clubs[&ClubId::SevenIron]
        .block
        .clone()
}

fn tape_strikes(phone: &Phone) -> usize {
    DrillStore::open(&phone.root, &phone.player)
        .expect("a tape store")
        .all_strikes()
        .expect("readable strikes")
        .strikes
        .len()
}

fn powder_strikes(phone: &Phone) -> usize {
    PowderStore::open_powder(&phone.root, &phone.player)
        .expect("a powder store")
        .all_strikes()
        .expect("readable strikes")
        .strikes
        .len()
}

fn no_tape_state(phone: &Phone) -> bool {
    DrillStore::open(&phone.root, &phone.player)
        .expect("a tape store")
        .state()
        .expect("readable")
        .is_none()
}

fn no_powder_state(phone: &Phone) -> bool {
    PowderStore::open_powder(&phone.root, &phone.player)
        .expect("a powder store")
        .state()
        .expect("readable")
        .is_none()
}

#[test]
fn record_capture_unknown_id_refuses_and_stores_nothing() {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let root = dir.path().join("processed");
    fs::create_dir(&root).expect("a root");
    let kept = dir.path().join("keep.jpg");
    fs::write(&kept, b"not a photo").expect("a file");
    let got = record_capture(
        "nope".into(),
        CapturePhoto {
            monitor: Some(PhotoIn {
                root: root.display().to_string(),
                path: kept.display().to_string(),
                boxes_json: "[]".into(),
                captured_at: TAKEN.into(),
                now: NOW.into(),
                challenge_call: None,
            }),
            tape: None,
            powder: None,
        },
        CaptureLadder::Leave,
    );
    assert!(got.retries);
    assert_eq!(got.sentence.as_deref(), Some("'nope' is not a capture"));
    assert!(got.step.is_none());
    assert!(got.monitor.is_none() && got.tape.is_none() && got.powder.is_none());
    assert!(kept.exists(), "an unknown id does not take the file");
    assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
}

#[test]
fn record_capture_a_missing_photo_refuses_and_stores_nothing() {
    for id in ["launch_monitor", "impact_tape", "foot_powder"] {
        let got = record_capture(id.into(), empty(), CaptureLadder::Count);
        assert!(got.retries, "{id}");
        let expected = format!("no {id} photo was given");
        assert_eq!(got.sentence.as_deref(), Some(expected.as_str()), "{id}");
        assert!(got.monitor.is_none() && got.tape.is_none() && got.powder.is_none());
    }
    // The slot the id names is the photo. A filled other slot is not read, so its bad time
    // never becomes the sentence.
    let got = record_capture(
        "impact_tape".into(),
        CapturePhoto {
            monitor: Some(PhotoIn {
                root: "unused".into(),
                path: "unused".into(),
                boxes_json: "[]".into(),
                captured_at: "yesterday".into(),
                now: NOW.into(),
                challenge_call: None,
            }),
            tape: None,
            powder: None,
        },
        CaptureLadder::Count,
    );
    assert_eq!(
        got.sentence.as_deref(),
        Some("no impact_tape photo was given")
    );
}

#[test]
fn record_capture_a_refused_call_keeps_the_sentence_and_stores_nothing() {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let root = dir.path().join("processed");
    fs::create_dir(&root).expect("a root");
    let got = record_capture(
        "launch_monitor".into(),
        CapturePhoto {
            monitor: Some(PhotoIn {
                root: root.display().to_string(),
                path: "missing.jpg".into(),
                boxes_json: "[]".into(),
                captured_at: "yesterday".into(),
                now: NOW.into(),
                challenge_call: None,
            }),
            tape: None,
            powder: None,
        },
        CaptureLadder::Leave,
    );
    assert!(got.retries);
    assert!(got.monitor.is_none() && got.tape.is_none() && got.powder.is_none());
    let sentence = got.sentence.expect("a sentence");
    assert!(!sentence.is_empty());
    assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
}

fn spike() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vision-ocr")
}

fn monitor(ladder: CaptureLadder) -> (Phone, CaptureRecord) {
    let phone = Phone::new();
    let tmp = phone._dir.path().join("inbox");
    fs::create_dir_all(&tmp).expect("inbox");
    let photo = tmp.join("IMG_2889.jpg");
    fs::copy(spike().join("captures/IMG_2889.jpg"), &photo).expect("a capture");
    let boxes = fs::read_to_string(spike().join("boxes/C0/raw/IMG_2889.json")).expect("boxes");
    let got = record_capture(
        "launch_monitor".into(),
        CapturePhoto {
            monitor: Some(PhotoIn {
                root: phone.root.clone(),
                path: photo.display().to_string(),
                boxes_json: boxes,
                captured_at: TAKEN.into(),
                now: NOW.into(),
                challenge_call: None,
            }),
            tape: None,
            powder: None,
        },
        ladder,
    );
    (phone, got)
}

#[test]
fn record_capture_monitor_stores_through_its_reader_and_ignores_the_ladder() {
    let (counted, count) = monitor(CaptureLadder::Count);
    let (left, leave) = monitor(CaptureLadder::Leave);
    let count_photo = count.monitor.expect("the monitor's outcome");
    let leave_photo = leave.monitor.expect("the monitor's outcome");
    assert!(matches!(
        count_photo.status,
        RecordStatus::Read | RecordStatus::Flagged
    ));
    assert_eq!(count_photo.status, leave_photo.status);
    assert_eq!(count.retries, leave.retries);
    assert_eq!(count.step, leave.step);
    assert_eq!(count.sentence, leave.sentence);
    assert!(!count.retries);
    assert!(count.tape.is_none() && count.powder.is_none());
    assert!(leave.tape.is_none() && leave.powder.is_none());
    for (phone, photo) in [(&counted, &count_photo), (&left, &leave_photo)] {
        ShotStore::new(Dirs::of(&phone.root).shots)
            .get(&photo.photo_sha256)
            .expect("a readable shot")
            .expect("a stored shot");
        assert!(no_tape_state(phone));
        assert!(no_powder_state(phone));
    }
}

const SIDES: Orientation = Orientation {
    toe_printed_right: false,
    top_line_printed_top: true,
};

fn found() -> FoundLabel {
    let grid = CropGrid::new(&STRIKEPRO_IRON, CROP_PX_PER_MM);
    let pixels = grid.width * grid.height;
    let (width, height) = (grid.width, grid.height);
    FoundLabel {
        corners: [[10.0, 10.0], [90.0, 10.0], [90.0, 50.0], [10.0, 50.0]],
        crop: Crop {
            grid,
            frame: Frame {
                width,
                height,
                rgb: vec![236; pixels * 3],
            },
            outside: vec![false; pixels],
        },
    }
}

fn tape_mark() -> TapeReading {
    TapeReading {
        outcome: tape::TapeOutcome::Read(MarkReading {
            found: found(),
            orientation: SIDES,
            new_label: false,
            marks: vec![TapeMark {
                centroid_px: [0.0, 0.0],
                offset_h_mm: 1.0,
                offset_v_mm: 0.0,
                area_mm2: 78.5,
            }],
        }),
        sides: Some(SIDES),
    }
}

fn stand_tape(phone: &Phone, ladder: CaptureLadder) -> CaptureRecord {
    record_capture_with(
        "impact_tape",
        CapturePhoto {
            monitor: None,
            tape: Some(phone.tape("tape.rgba")),
            powder: None,
        },
        ladder,
        &mut |_, _, _, _| tape_mark(),
        &mut |_, _, _| panic!("the powder reader"),
    )
}

#[test]
fn record_capture_tape_stores_through_its_reader_and_the_ladder_reaches_it() {
    let counted = Phone::new();
    let count = stand_tape(&counted, CaptureLadder::Count);
    assert!(!count.retries);
    assert!(count.step.is_none());
    assert_eq!(
        count.tape.expect("the tape's outcome").status,
        TapeStatus::Read
    );
    assert!(count.monitor.is_none() && count.powder.is_none());
    assert_eq!(tape_block(&counted).len(), 1);
    assert_eq!(tape_strikes(&counted), 1);
    assert!(no_powder_state(&counted));

    let left = Phone::new();
    let leave = stand_tape(&left, CaptureLadder::Leave);
    assert!(!leave.retries);
    assert_eq!(
        leave.tape.expect("the tape's outcome").status,
        TapeStatus::Read
    );
    assert!(tape_block(&left).is_empty());
    assert_eq!(tape_strikes(&left), 1);
    assert!(no_powder_state(&left));
}

fn strip() -> Strip {
    let width = 8;
    let height = 4;
    Strip {
        frame: Frame {
            width,
            height,
            rgb: vec![10; width * height * 3],
        },
        reference: vec![11; width * 3 * height * 3],
        line_x_px: 2.0,
        px_per_in: 2.0,
    }
}

fn powder_divot() -> PowderReading {
    PowderReading::Read {
        strip: strip(),
        new_line: false,
        divots: vec![SeenDivot {
            start_in: 1.0,
            end_in: 3.5,
        }],
    }
}

fn stand_powder(phone: &Phone, ladder: CaptureLadder) -> CaptureRecord {
    record_capture_with(
        "foot_powder",
        CapturePhoto {
            monitor: None,
            tape: None,
            powder: Some(phone.powder("powder.rgba")),
        },
        ladder,
        &mut |_, _, _, _| panic!("the tape reader"),
        &mut |_, _, _| powder_divot(),
    )
}

#[test]
fn record_capture_powder_stores_through_its_reader_and_the_ladder_reaches_it() {
    let counted = Phone::new();
    let count = stand_powder(&counted, CaptureLadder::Count);
    assert!(!count.retries);
    assert!(count.step.is_none());
    assert_eq!(
        count.powder.expect("the powder's outcome").status,
        PowderStatus::Read
    );
    assert!(count.monitor.is_none() && count.tape.is_none());
    assert_eq!(powder_block(&counted).len(), 1);
    assert_eq!(powder_strikes(&counted), 1);
    assert!(no_tape_state(&counted));

    let left = Phone::new();
    let leave = stand_powder(&left, CaptureLadder::Leave);
    assert!(!leave.retries);
    assert_eq!(
        leave.powder.expect("the powder's outcome").status,
        PowderStatus::Read
    );
    assert!(powder_block(&left).is_empty());
    assert_eq!(powder_strikes(&left), 1);
    assert!(no_tape_state(&left));
}

#[test]
fn record_capture_the_public_call_stores_a_tape_and_a_powder_the_reader_refused() {
    let phone = Phone::new();
    let tape = record_capture(
        "impact_tape".into(),
        CapturePhoto {
            monitor: None,
            tape: Some(phone.tape("real-tape.rgba")),
            powder: None,
        },
        CaptureLadder::Leave,
    );
    assert!(tape.retries);
    assert!(tape.tape.expect("the tape's outcome").message.is_some());
    assert_eq!(tape_strikes(&phone), 1);
    assert!(tape_block(&phone).is_empty());
    assert!(no_powder_state(&phone));

    let powder = record_capture(
        "foot_powder".into(),
        CapturePhoto {
            monitor: None,
            tape: None,
            powder: Some(phone.powder("real-powder.rgba")),
        },
        CaptureLadder::Count,
    );
    assert!(powder.retries);
    assert!(powder
        .powder
        .expect("the powder's outcome")
        .message
        .is_some());
    assert_eq!(powder_strikes(&phone), 1);
    assert!(powder_block(&phone).is_empty());
    assert_eq!(tape_strikes(&phone), 1);
}
