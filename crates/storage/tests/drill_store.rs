//! `storage::drill_store`: the impact drill's history on disk. [M46 P17]
//!
//! **No vector and no Python twin** (the module doc), so this is the store's gate, on a scratch root
//! per test. It pins what the M46 plan's P17 asks for: C7's layout exactly, a strike and a state
//! round tripping, a strike id already held refused with the file untouched, a torn last line skipped
//! and counted and not swallowing the next strike, and two clubs kept apart. Beside those, what the
//! store refuses before writing anything, the strict state reader and its write guard, and the lock,
//! which is what makes an id's check and its append one step when two calls race.
//!
//! **Since M44 P4 the store is every drill's** (`DrillStore<R, S>`, the M44 plan's C2), and the last
//! three tests are that phase's: the tape's files byte for byte as they were written before the
//! store was generic, read and written again through it; a second drill's directory beside the
//! tape's; and the rules above held for that second drill, by a toy record and state. The tests
//! above them are M46's, unedited but for their imports (the M44 plan's rule 11).
//!
//! **The last four are M44 P7's**, the low-point drill's own store (`PowderStore`, the M44 plan's
//! C13) on the real `PowderStrike` and `PowderState`: its layout, its strikes, its state, crops and
//! one line reference, and the tape's files left as they were beside it.
//!
//! **Since M54 P4 the towel method has its own store** (`TowelStore`) at `low_point/towel/`: the
//! strikes, the state, and one clip file per strike, addressed by the strike id. The tape's files
//! and the powder's are left as they were beside it.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Barrier;

use contracts::club::{category_of, ClubId};
use contracts::drill::{
    crop_file, label_id, strike_id, AppliedLabel, ClubDrillState, DrillRecord, DrillStage,
    DrillState, DrillStateDoc, DrillTopic, LevelEntry, PowderMethod, StrikeCall, StrikeSource,
    Suggestion, TapeMethod, TapeNotRead, TapeStrike,
};
use contracts::face_impact::TAPE_READER_VERSION;
use contracts::low_point::{POWDER_READER_VERSION, TOWEL_READER_VERSION};
use contracts::powder::{
    line_id, PowderClubState, PowderLine, PowderNotRead, PowderSource, PowderStage, PowderState,
    PowderStrike,
};
use contracts::towel::{
    TowelClubState, TowelFlag, TowelSource, TowelStage, TowelState, TowelStrike,
};
use contracts::{ge, ContractError, Timestamp, Validate};
use serde::{Deserialize, Serialize};
use storage::drill_store::{
    DrillStore, PowderStore, StrikeLog, TowelStore, CLIPS_DIR, CLIP_SUFFIX, LINE_REFERENCE,
};
use storage::StoreError;

const INSTALL: &str = "a1b2";
const PLAYER: &str = "aaron";

fn when() -> Timestamp {
    Timestamp::parse("2026-11-13T08:00:00Z").unwrap()
}

/// The `n`th strike, read in the baseline on `club`.
fn strike(n: i64, club: ClubId) -> TapeStrike {
    let id = strike_id(INSTALL, n);
    TapeStrike {
        crop: Some(crop_file(&id)),
        strike_id: id,
        player_id: PLAYER.into(),
        club,
        category: category_of(club),
        label_type: "strikepro_iron".into(),
        label_id: label_id(INSTALL, 1),
        n_on_label: n,
        captured_at: when(),
        stage: DrillStage::Baseline,
        level_radius_mm: None,
        call: None,
        offset_h_mm: Some(1.5 * n as f64),
        offset_v_mm: Some(-0.25),
        source: Some(StrikeSource::Read),
        not_read: None,
        reader_version: TAPE_READER_VERSION,
    }
}

/// The `n`th strike, not read: no position, no source and no crop.
fn not_read(n: i64, club: ClubId) -> TapeStrike {
    TapeStrike {
        offset_h_mm: None,
        offset_v_mm: None,
        source: None,
        not_read: Some(TapeNotRead::NoLabel),
        crop: None,
        ..strike(n, club)
    }
}

/// A seven iron on the ladder mid-block with a suggestion waiting, and a driver in its first
/// baseline: every field of a club's state, present and absent.
fn state() -> DrillState {
    let mut clubs = BTreeMap::new();
    clubs.insert(
        ClubId::SevenIron,
        ClubDrillState {
            stage: DrillStage::Ladder,
            level: Some(2),
            block: vec![strike_id(INSTALL, 11)],
            suggestion: Some(Suggestion::Recentre),
            history: vec![LevelEntry {
                at: when(),
                from: None,
                to: Some(2),
                block: (1..=10).map(|n| strike_id(INSTALL, n)).collect(),
            }],
            label: Some(AppliedLabel {
                label_id: label_id(INSTALL, 2),
                n_on_label: 3,
            }),
        },
    );
    clubs.insert(
        ClubId::Driver,
        ClubDrillState {
            stage: DrillStage::Baseline,
            level: None,
            block: Vec::new(),
            suggestion: None,
            history: Vec::new(),
            label: None,
        },
    );
    DrillState {
        player_id: PLAYER.into(),
        strikes_issued: 11,
        labels_issued: 2,
        clubs,
        updated_at: when(),
    }
}

fn open(root: &Path) -> DrillStore {
    DrillStore::open(root, PLAYER).unwrap()
}

/// Every file under `root`, relative and spelled with `/`, sorted.
fn files_under(root: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, into: &mut Vec<String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, into);
            } else {
                let relative = path.strip_prefix(root).unwrap();
                let parts: Vec<_> = relative.iter().map(|p| p.to_str().unwrap()).collect();
                into.push(parts.join("/"));
            }
        }
    }
    let mut files = Vec::new();
    if root.exists() {
        walk(root, root, &mut files);
    }
    files.sort();
    files
}

/// Append raw text to `strikes.jsonl`, as a torn write or a hand edit would leave it.
fn append_raw(store: &DrillStore, text: &str) {
    fs::create_dir_all(store.dir()).unwrap();
    fs::File::options()
        .create(true)
        .append(true)
        .open(store.strikes_path())
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn ids(log: &StrikeLog) -> Vec<&str> {
    log.strikes.iter().map(|s| s.strike_id.as_str()).collect()
}

// --- The layout -----------------------------------------------------------------------------------

#[test]
fn the_layout_is_c7s_paths_exactly_and_nothing_is_made_until_a_write() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());
    let dir = root
        .path()
        .join("drills")
        .join("aaron")
        .join("impact")
        .join("strike_tape");
    assert_eq!(store.dir(), dir);
    assert_eq!(store.strikes_path(), dir.join("strikes.jsonl"));
    assert_eq!(store.state_path(), dir.join("state.json"));
    assert_eq!(
        store.last_path(ClubId::SevenIron),
        dir.join("last").join("7i.rgb")
    );
    // Byte for byte, so the crop's path is spelled with the platform's separator throughout.
    assert_eq!(
        store.crop_path("a1b2-7").as_os_str(),
        dir.join("crops").join("a1b2-7.jpg").as_os_str()
    );
    assert!(files_under(root.path()).is_empty());

    store.append_strike(&strike(1, ClubId::SevenIron)).unwrap();
    store.put_state(&state()).unwrap();
    let crop = store.put_crop("a1b2-1", b"\xff\xd8 a jpeg").unwrap();
    store.put_last(ClubId::SevenIron, &[1, 2, 3]).unwrap();
    assert_eq!(crop, store.crop_path("a1b2-1"));
    // Every write is where C7 puts it, and none leaves its `.tmp` behind.
    assert_eq!(
        files_under(root.path()),
        [
            "drills/aaron/impact/strike_tape/crops/a1b2-1.jpg",
            "drills/aaron/impact/strike_tape/last/7i.rgb",
            "drills/aaron/impact/strike_tape/state.json",
            "drills/aaron/impact/strike_tape/strikes.jsonl",
        ]
    );
}

#[test]
fn a_player_id_that_is_not_a_slug_opens_no_store() {
    let root = tempfile::tempdir().unwrap();
    for bad in ["../aaron", "Dave Smith", "", "aaron/../dave"] {
        assert!(
            matches!(
                DrillStore::open(root.path(), bad),
                Err(StoreError::Invalid(_))
            ),
            "{bad:?}"
        );
    }
}

// --- The strikes ----------------------------------------------------------------------------------

#[test]
fn strikes_round_trip_in_the_order_appended_with_an_absent_value_as_an_absent_key() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());
    assert_eq!(
        store.all_strikes().unwrap(),
        StrikeLog::default(),
        "no file is an empty log"
    );

    let declared = TapeStrike {
        offset_h_mm: None,
        offset_v_mm: None,
        source: Some(StrikeSource::DeclaredOffTape),
        crop: None,
        ..strike(3, ClubId::SevenIron)
    };
    let written = [
        strike(1, ClubId::SevenIron),
        not_read(2, ClubId::SevenIron),
        declared,
    ];
    for one in &written {
        store.append_strike(one).unwrap();
    }
    let log = store.strikes(ClubId::SevenIron).unwrap();
    assert_eq!(log.strikes, written);
    assert_eq!(log.skipped, 0);

    // One compact object a line, each ending in a newline, and a strike not read holds no key for
    // what it does not have.
    let text = fs::read_to_string(store.strikes_path()).unwrap();
    let lines: Vec<&str> = text.split_terminator('\n').collect();
    assert_eq!(lines.len(), 3);
    assert!(text.ends_with('\n'));
    let second: serde_json::Value = serde_json::from_str(lines[1]).unwrap();
    for absent in [
        "offset_h_mm",
        "offset_v_mm",
        "source",
        "crop",
        "call",
        "level_radius_mm",
    ] {
        assert!(second.get(absent).is_none(), "{absent}");
    }
    assert_eq!(second["not_read"], "no_label");
}

#[test]
fn a_strike_id_already_held_is_refused_and_the_file_is_untouched() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());
    store.append_strike(&strike(1, ClubId::SevenIron)).unwrap();
    let before = fs::read(store.strikes_path()).unwrap();

    // The same id on another club, with another position: still the same id.
    let again = TapeStrike {
        offset_h_mm: Some(-9.0),
        ..strike(1, ClubId::Driver)
    };
    match store.append_strike(&again) {
        Err(StoreError::Refused(message)) => {
            assert_eq!(
                message,
                "strike 'a1b2-1' is already stored; refusing to store it twice"
            );
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert_eq!(fs::read(store.strikes_path()).unwrap(), before);
    assert_eq!(ids(&store.all_strikes().unwrap()), ["a1b2-1"]);
}

#[test]
fn a_torn_last_line_is_skipped_and_counted_and_the_next_strike_starts_a_line_of_its_own() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());
    store.append_strike(&strike(1, ClubId::SevenIron)).unwrap();
    store.append_strike(&strike(2, ClubId::SevenIron)).unwrap();
    // A write of strike 3 cut off mid-line: no closing brace and no newline.
    let whole = serde_json::to_string(&strike(3, ClubId::SevenIron)).unwrap();
    append_raw(&store, &whole[..whole.len() / 2]);

    let log = store.strikes(ClubId::SevenIron).unwrap();
    assert_eq!(ids(&log), ["a1b2-1", "a1b2-2"]);
    assert_eq!(log.skipped, 1);

    // A torn line holds no id, so strike 3 is not already held, and it lands on a line of its own
    // rather than being glued to the fragment, where both would be lost.
    store.append_strike(&strike(3, ClubId::SevenIron)).unwrap();
    let log = store.strikes(ClubId::SevenIron).unwrap();
    assert_eq!(ids(&log), ["a1b2-1", "a1b2-2", "a1b2-3"]);
    assert_eq!(log.strikes[2], strike(3, ClubId::SevenIron));
    assert_eq!(log.skipped, 1);
    let text = fs::read_to_string(store.strikes_path()).unwrap();
    assert_eq!(text.split_terminator('\n').count(), 4);
}

#[test]
fn a_refused_line_another_golfers_and_a_second_id_are_skipped_and_counted_and_the_first_kept() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());
    let line = |strike: &TapeStrike| serde_json::to_string(strike).unwrap();
    let first = strike(1, ClubId::SevenIron);
    let mut unversioned = serde_json::to_value(strike(2, ClubId::SevenIron)).unwrap();
    unversioned["reader_version"] = 0.into();
    let dave = TapeStrike {
        player_id: "dave".into(),
        ..strike(3, ClubId::SevenIron)
    };
    let second_of_first = TapeStrike {
        offset_h_mm: Some(-9.0),
        ..first.clone()
    };
    append_raw(
        &store,
        &[
            line(&first),
            "not json".into(),
            unversioned.to_string(),
            line(&dave),
            String::new(),
            "   ".into(),
            line(&second_of_first),
            String::new(),
        ]
        .join("\n"),
    );

    let log = store.all_strikes().unwrap();
    assert_eq!(log.strikes, [first]);
    // Blank lines are newlines, not strikes, and are not counted.
    assert_eq!(log.skipped, 4);
}

/// The lab's merge reads a phone's files as bytes (P21), and the store's own rules are what it reads
/// them by: the same strikes and the same count skipped as the file read in place, and the strict
/// state reader's answer, refusals included. A store opened at the `drills/` directory is the store
/// opened at the root above it.
#[test]
fn another_copys_bytes_read_by_the_stores_own_rules() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());
    assert_eq!(
        DrillStore::in_drills(root.path().join("drills"), PLAYER)
            .unwrap()
            .dir(),
        store.dir()
    );
    assert!(matches!(
        DrillStore::in_drills(root.path(), "../aaron"),
        Err(StoreError::Invalid(_))
    ));

    store.append_strike(&strike(1, ClubId::SevenIron)).unwrap();
    store.append_strike(&strike(2, ClubId::Driver)).unwrap();
    let dave = TapeStrike {
        player_id: "dave".into(),
        ..strike(3, ClubId::SevenIron)
    };
    append_raw(
        &store,
        &format!(
            "{}\n{{\"strike_id\": ",
            serde_json::to_string(&dave).unwrap()
        ),
    );
    store.put_state(&state()).unwrap();

    // Read from bytes held anywhere, here a copy outside the store's directory.
    let copy = |path: &Path| fs::read(path).unwrap();
    let in_place = store.all_strikes().unwrap();
    assert_eq!(in_place.skipped, 2, "dave's line and the torn one");
    assert_eq!(store.parse_strikes(&copy(&store.strikes_path())), in_place);
    assert_eq!(
        store.parse_state(&copy(&store.state_path())),
        Ok(store.state().unwrap().unwrap())
    );

    let theirs = DrillStore::open(root.path(), "dave").unwrap();
    assert_eq!(
        ids(&theirs.parse_strikes(&copy(&store.strikes_path()))),
        ["a1b2-3"]
    );
    assert_eq!(
        theirs.parse_state(&copy(&store.state_path())),
        Err("it holds the drill of 'aaron', not of 'dave'".to_string())
    );
    assert!(store.parse_state(b"{\"player_id\": \"aaron\"").is_err());
}

#[test]
fn two_clubs_are_kept_apart() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());
    for (n, club) in [
        (1, ClubId::SevenIron),
        (2, ClubId::Driver),
        (3, ClubId::SevenIron),
        (4, ClubId::Driver),
        (5, ClubId::SevenIron),
    ] {
        store.append_strike(&strike(n, club)).unwrap();
    }
    append_raw(&store, "{\"strike_id\":");
    let iron = store.strikes(ClubId::SevenIron).unwrap();
    let driver = store.strikes(ClubId::Driver).unwrap();
    assert_eq!(ids(&iron), ["a1b2-1", "a1b2-3", "a1b2-5"]);
    assert_eq!(ids(&driver), ["a1b2-2", "a1b2-4"]);
    assert!(store
        .strikes(ClubId::PitchingWedge)
        .unwrap()
        .strikes
        .is_empty());
    // A torn line names no club, so each club's read counts it.
    assert_eq!((iron.skipped, driver.skipped), (1, 1));
    assert_eq!(
        ids(&store.all_strikes().unwrap()),
        ["a1b2-1", "a1b2-2", "a1b2-3", "a1b2-4", "a1b2-5"]
    );

    store.put_last(ClubId::SevenIron, &[7; 6]).unwrap();
    store.put_last(ClubId::Driver, &[1; 9]).unwrap();
    assert_eq!(store.last(ClubId::SevenIron).unwrap(), Some(vec![7; 6]));
    assert_eq!(store.last(ClubId::Driver).unwrap(), Some(vec![1; 9]));
    assert_eq!(store.last(ClubId::PitchingWedge).unwrap(), None);

    store.put_state(&state()).unwrap();
    let read = store.state().unwrap().unwrap();
    assert_eq!(
        read.clubs[&ClubId::SevenIron],
        state().clubs[&ClubId::SevenIron]
    );
    assert_eq!(read.clubs[&ClubId::Driver], state().clubs[&ClubId::Driver]);

    // And two golfers: another's drill is another directory.
    let dave = DrillStore::open(root.path(), "dave").unwrap();
    assert!(dave.all_strikes().unwrap().strikes.is_empty());
    assert_eq!(dave.state().unwrap(), None);
    assert_eq!(dave.last(ClubId::SevenIron).unwrap(), None);
}

#[test]
fn a_strike_the_store_cannot_take_writes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());

    let neither = TapeStrike {
        not_read: None,
        ..not_read(1, ClubId::SevenIron)
    };
    assert!(matches!(
        store.append_strike(&neither),
        Err(StoreError::Invalid(_))
    ));

    let dave = TapeStrike {
        player_id: "dave".into(),
        ..strike(1, ClubId::SevenIron)
    };
    match store.append_strike(&dave) {
        Err(StoreError::Refused(message)) => assert_eq!(
            message,
            "a strike of 'dave' does not belong in the drill of 'aaron'"
        ),
        other => panic!("expected a refusal, got {other:?}"),
    }

    // The contract holds the crop to the id, so an id that climbs out of `crops/` is consistent
    // there and refused here.
    for bad in ["../a1b2-1", "a1b2/1", "a1b2.1", ""] {
        let climbing = TapeStrike {
            strike_id: bad.into(),
            crop: Some(crop_file(bad)),
            ..strike(1, ClubId::SevenIron)
        };
        assert!(
            matches!(store.append_strike(&climbing), Err(StoreError::Refused(_))),
            "{bad:?}"
        );
        assert!(
            matches!(store.put_crop(bad, b"jpeg"), Err(StoreError::Refused(_))),
            "{bad:?}"
        );
    }
    assert!(files_under(root.path()).is_empty());
}

// --- The state ------------------------------------------------------------------------------------

#[test]
fn the_state_round_trips_and_is_absent_before_the_first_write() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());
    assert_eq!(store.state().unwrap(), None);
    store.put_state(&state()).unwrap();
    assert_eq!(store.state().unwrap(), Some(state()));

    let mut later = state();
    later.strikes_issued = 12;
    later.clubs.remove(&ClubId::Driver);
    store.put_state(&later).unwrap();
    assert_eq!(store.state().unwrap(), Some(later));
}

#[test]
fn an_unreadable_state_is_an_error_and_is_never_written_over() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());
    fs::create_dir_all(store.dir()).unwrap();
    fs::write(
        store.state_path(),
        "{\"player_id\": \"aaron\", \"strikes_iss",
    )
    .unwrap();
    let before = fs::read(store.state_path()).unwrap();

    assert!(matches!(store.state(), Err(StoreError::Unreadable { .. })));
    match store.put_state(&state()) {
        Err(StoreError::Refused(message)) => {
            assert!(message.starts_with("drill state at "), "{message}");
            assert!(
                message.ends_with("exists but cannot be read; refusing to overwrite it"),
                "{message}"
            );
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert_eq!(fs::read(store.state_path()).unwrap(), before);

    // Another golfer's state in this golfer's directory reads as nobody's, and is not replaced.
    let dave = DrillState {
        player_id: "dave".into(),
        ..state()
    };
    fs::write(store.state_path(), serde_json::to_string(&dave).unwrap()).unwrap();
    assert!(matches!(store.state(), Err(StoreError::Unreadable { .. })));
    assert!(matches!(
        store.put_state(&state()),
        Err(StoreError::Refused(_))
    ));
}

#[test]
fn a_state_the_store_cannot_take_writes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());

    // The putter has no ladder, so the contract refuses a state holding one.
    let mut putter = state();
    let driver = putter.clubs[&ClubId::Driver].clone();
    putter.clubs.insert(ClubId::Putter, driver);
    assert!(matches!(
        store.put_state(&putter),
        Err(StoreError::Invalid(_))
    ));

    let dave = DrillState {
        player_id: "dave".into(),
        ..state()
    };
    match store.put_state(&dave) {
        Err(StoreError::Refused(message)) => assert_eq!(
            message,
            "a state of 'dave' does not belong in the drill of 'aaron'"
        ),
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert!(files_under(root.path()).is_empty());
}

// --- The crops and the last crop ------------------------------------------------------------------

#[test]
fn a_crop_and_a_last_crop_round_trip_byte_for_byte_and_are_replaced_whole() {
    let root = tempfile::tempdir().unwrap();
    let store = open(root.path());

    let jpeg: Vec<u8> = (0..=255).collect();
    let path = store.put_crop("a1b2-1", &jpeg).unwrap();
    assert_eq!(fs::read(&path).unwrap(), jpeg);

    assert_eq!(store.last(ClubId::SevenIron).unwrap(), None);
    let rgb: Vec<u8> = (0..3 * 40 * 20).map(|i| (i % 251) as u8).collect();
    store.put_last(ClubId::SevenIron, &rgb).unwrap();
    assert_eq!(store.last(ClubId::SevenIron).unwrap(), Some(rgb));
    store.put_last(ClubId::SevenIron, &[9, 9, 9]).unwrap();
    assert_eq!(store.last(ClubId::SevenIron).unwrap(), Some(vec![9, 9, 9]));
}

// --- The lock -------------------------------------------------------------------------------------

#[test]
fn racing_appends_store_each_id_once() {
    let root = tempfile::tempdir().unwrap();
    let (racers, strikes) = (8_usize, 12_i64);
    let start = Barrier::new(racers);
    let refused = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for racer in 0..racers {
            let (root, start, refused) = (root.path(), &start, &refused);
            scope.spawn(move || {
                // A store per call, as the facade opens one, so only a lock shared by every store
                // in the process keeps an id's check and its append together. Every racer offers
                // every strike, each from its own starting point, so they contend on every id.
                start.wait();
                for k in 0..strikes {
                    let n = (k + racer as i64) % strikes + 1;
                    let club = [ClubId::SevenIron, ClubId::Driver][racer % 2];
                    match open(root).append_strike(&strike(n, club)) {
                        Ok(()) => {}
                        Err(StoreError::Refused(_)) => {
                            refused.fetch_add(1, Ordering::SeqCst);
                        }
                        Err(other) => panic!("{other:?}"),
                    }
                }
            });
        }
    });
    let store = open(root.path());
    let log = store.all_strikes().unwrap();
    // A duplicate that slipped past the check would be a second line with an id, which a read skips
    // and counts, so `skipped` is what catches a lost race, and the raw line count backs it up.
    assert_eq!(log.skipped, 0);
    let text = fs::read_to_string(store.strikes_path()).unwrap();
    assert_eq!(text.split_terminator('\n').count(), strikes as usize);
    let mut held = ids(&log);
    held.sort_unstable();
    let mut expected: Vec<String> = (1..=strikes).map(|n| strike_id(INSTALL, n)).collect();
    expected.sort_unstable();
    assert_eq!(held, expected);
    assert_eq!(
        refused.load(Ordering::SeqCst),
        racers * strikes as usize - strikes as usize
    );
}

// --- Every drill's, and the tape's bytes unchanged (M44 P4) ---------------------------------------

/// `strikes.jsonl` as the tape's store wrote [`written_before_p4`]'s strikes **before the store was
/// generic**: captured from the store at `e100a1e` (M44 P3) and held as text, so a change to how the
/// generic store spells a line fails here rather than in a phone's history.
const STRIKES_BEFORE_P4: &str = concat!(
    r#"{"strike_id":"a1b2-1","player_id":"aaron","club":"7i","category":"mid_iron","label_type":"strikepro_iron","label_id":"a1b2-L1","n_on_label":1,"captured_at":"2026-11-13T08:00:00Z","stage":"baseline","offset_h_mm":1.5,"offset_v_mm":-0.25,"source":"read","reader_version":1,"crop":"crops/a1b2-1.jpg"}"#,
    "\n",
    r#"{"strike_id":"a1b2-2","player_id":"aaron","club":"7i","category":"mid_iron","label_type":"strikepro_iron","label_id":"a1b2-L1","n_on_label":2,"captured_at":"2026-11-13T08:00:00Z","stage":"baseline","not_read":"no_label","reader_version":1}"#,
    "\n",
    r#"{"strike_id":"a1b2-3","player_id":"aaron","club":"7i","category":"mid_iron","label_type":"strikepro_iron","label_id":"a1b2-L1","n_on_label":3,"captured_at":"2026-11-13T08:00:00Z","stage":"baseline","source":"declared_off_tape","reader_version":1}"#,
    "\n",
    r#"{"strike_id":"a1b2-4","player_id":"aaron","club":"driver","category":"driver","label_type":"strikepro_wood","label_id":"a1b2-L1","n_on_label":4,"captured_at":"2026-11-13T08:00:00Z","stage":"differential","level_radius_mm":12.5,"call":"toe","offset_h_mm":-3.25,"offset_v_mm":0.1,"source":"picked","reader_version":1,"crop":"crops/a1b2-4.jpg"}"#,
    "\n",
);

/// `state.json` as the tape's store wrote [`state`] before the store was generic, captured with
/// [`STRIKES_BEFORE_P4`]. Pretty, two-space, and with no newline after the last brace.
const STATE_BEFORE_P4: &str = r#"{
  "player_id": "aaron",
  "strikes_issued": 11,
  "labels_issued": 2,
  "clubs": {
    "driver": {
      "stage": "baseline",
      "block": [],
      "history": []
    },
    "7i": {
      "stage": "ladder",
      "level": 2,
      "block": [
        "a1b2-11"
      ],
      "suggestion": "recentre",
      "history": [
        {
          "at": "2026-11-13T08:00:00Z",
          "to": 2,
          "block": [
            "a1b2-1",
            "a1b2-2",
            "a1b2-3",
            "a1b2-4",
            "a1b2-5",
            "a1b2-6",
            "a1b2-7",
            "a1b2-8",
            "a1b2-9",
            "a1b2-10"
          ]
        }
      ],
      "label": {
        "label_id": "a1b2-L2",
        "n_on_label": 3
      }
    }
  },
  "updated_at": "2026-11-13T08:00:00Z"
}"#;

/// One strike of each kind a line can hold: read, not read, declared off the tape, and a picked
/// differential strike on another club and label type with its circle and its call.
fn written_before_p4() -> Vec<TapeStrike> {
    // Written by M46's reader, version 1, as the bytes below were: the version is a stored value
    // that moved at M47 (`TAPE_READER_VERSION` 2), and these strikes keep theirs.
    let at_one = |strike: TapeStrike| TapeStrike {
        reader_version: 1,
        ..strike
    };
    vec![
        at_one(strike(1, ClubId::SevenIron)),
        at_one(not_read(2, ClubId::SevenIron)),
        at_one(TapeStrike {
            offset_h_mm: None,
            offset_v_mm: None,
            source: Some(StrikeSource::DeclaredOffTape),
            crop: None,
            ..strike(3, ClubId::SevenIron)
        }),
        at_one(TapeStrike {
            stage: DrillStage::Differential,
            level_radius_mm: Some(12.5),
            call: Some(StrikeCall::Toe),
            offset_h_mm: Some(-3.25),
            offset_v_mm: Some(0.1),
            source: Some(StrikeSource::Picked),
            label_type: "strikepro_wood".into(),
            ..strike(4, ClubId::Driver)
        }),
    ]
}

/// The tape's store opened by the generic store's own constructor, naming its directory as any
/// drill does, rather than by the tape's `open`.
fn generic_tape(root: &Path) -> DrillStore<TapeStrike, DrillState> {
    DrillStore::<TapeStrike, DrillState>::open_at(
        root,
        PLAYER,
        DrillTopic::Impact,
        TapeMethod::StrikeTape.as_str(),
    )
    .unwrap()
}

/// Every file under `root` with its bytes, by [`files_under`]'s names.
fn bytes_under(root: &Path) -> Vec<(String, Vec<u8>)> {
    files_under(root)
        .into_iter()
        .map(|name| {
            let bytes = fs::read(root.join(&name)).unwrap();
            (name, bytes)
        })
        .collect()
}

/// The exit's fourth clause (the M44 plan's rule 11): the tape's store writes what it wrote before
/// it was generic, and a tape store written then is read and written again through the generic
/// store with every file byte for byte as it was.
#[test]
fn a_tape_store_written_before_the_store_was_generic_reads_and_rewrites_byte_for_byte() {
    // The tape's store, opened as every call site opens it, writes the bytes it wrote before.
    let now = tempfile::tempdir().unwrap();
    let tape = open(now.path());
    for one in written_before_p4() {
        tape.append_strike(&one).unwrap();
    }
    tape.put_state(&state()).unwrap();
    assert_eq!(
        fs::read_to_string(tape.strikes_path()).unwrap(),
        STRIKES_BEFORE_P4
    );
    assert_eq!(
        fs::read_to_string(tape.state_path()).unwrap(),
        STATE_BEFORE_P4
    );

    // A store written before P4, with a crop and a last crop beside its record, as a phone holds it.
    let before = tempfile::tempdir().unwrap();
    let generic = generic_tape(before.path());
    assert_eq!(generic.dir(), open(before.path()).dir());
    fs::create_dir_all(generic.dir().join("crops")).unwrap();
    fs::create_dir_all(generic.dir().join("last")).unwrap();
    fs::write(generic.strikes_path(), STRIKES_BEFORE_P4).unwrap();
    fs::write(generic.state_path(), STATE_BEFORE_P4).unwrap();
    let jpeg: Vec<u8> = (0..=255).rev().collect();
    let rgb: Vec<u8> = (0..3 * 8 * 4).map(|i| (i * 7 % 256) as u8).collect();
    fs::write(generic.crop_path("a1b2-1"), &jpeg).unwrap();
    fs::write(generic.crop_path("a1b2-4"), &jpeg[..17]).unwrap();
    fs::write(generic.dir().join("last").join("7i.rgb"), &rgb).unwrap();
    fs::write(generic.dir().join("last").join("driver.rgb"), &rgb[..12]).unwrap();

    // Read through the generic store: every strike, none skipped, and the state as it was written.
    let log = generic.all_strikes().unwrap();
    assert_eq!(log.strikes, written_before_p4());
    assert_eq!(log.skipped, 0);
    let read = generic.state().unwrap().unwrap();
    assert_eq!(read, state());
    // The tape's club-keyed reference is the generic one named by the club's wire name.
    let tape = open(before.path());
    assert_eq!(
        tape.last_path(ClubId::SevenIron),
        generic.reference_path(ClubId::SevenIron.as_str())
    );
    assert_eq!(
        generic.reference(ClubId::SevenIron.as_str()).unwrap(),
        tape.last(ClubId::SevenIron).unwrap()
    );

    // And written again, through the generic store alone, into an empty root: the same files.
    let again = tempfile::tempdir().unwrap();
    let rewritten = generic_tape(again.path());
    for one in &log.strikes {
        rewritten.append_strike(one).unwrap();
        if let Some(crop) = &one.crop {
            let bytes = fs::read(generic.dir().join(crop)).unwrap();
            rewritten.put_crop(&one.strike_id, &bytes).unwrap();
        }
    }
    rewritten.put_state(&read).unwrap();
    for club in [ClubId::SevenIron, ClubId::Driver] {
        let reference = generic.reference(club.as_str()).unwrap().unwrap();
        rewritten.put_reference(club.as_str(), &reference).unwrap();
    }
    assert_eq!(bytes_under(again.path()), bytes_under(before.path()));
}

/// A second drill's record, as little as the traits ask of one: an id, a golfer, a club and one
/// value. **Its `Deserialize` is a plain derive**, with no `validated!`, so what it refuses is
/// refused by the store's own check.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct ToyStrike {
    strike_id: String,
    player_id: String,
    club: ClubId,
    n: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inches: Option<f64>,
}

impl Validate for ToyStrike {
    fn validate(&self) -> Result<(), ContractError> {
        ge("ToyStrike.n", self.n, 1)
    }
}

impl DrillRecord for ToyStrike {
    fn strike_id(&self) -> &str {
        &self.strike_id
    }
    fn player_id(&self) -> &str {
        &self.player_id
    }
    fn club(&self) -> ClubId {
        self.club
    }
    fn counts(&self) -> bool {
        self.inches.is_some()
    }
}

/// A second drill's state: the golfer, the counter and the time the traits ask for, and no clubs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct ToyState {
    player_id: String,
    strikes_issued: i64,
    updated_at: Timestamp,
}

impl Validate for ToyState {
    fn validate(&self) -> Result<(), ContractError> {
        ge("ToyState.strikes_issued", self.strikes_issued, 0)
    }
}

impl DrillStateDoc for ToyState {
    fn player_id(&self) -> &str {
        &self.player_id
    }
    fn updated_at(&self) -> Timestamp {
        self.updated_at
    }
    fn strikes_issued(&self) -> i64 {
        self.strikes_issued
    }
}

type ToyStore = DrillStore<ToyStrike, ToyState>;

/// The toy drill at the low-point drill's directory, which is where the second drill will sit.
fn toy_store(root: &Path, player_id: &str) -> Result<ToyStore, StoreError> {
    ToyStore::open_at(
        root,
        player_id,
        DrillTopic::LowPoint,
        PowderMethod::FootPowder.as_str(),
    )
}

fn toy_strike(n: i64, club: ClubId) -> ToyStrike {
    ToyStrike {
        strike_id: strike_id(INSTALL, n),
        player_id: PLAYER.into(),
        club,
        n,
        inches: Some(0.5 * n as f64),
    }
}

fn toy_state() -> ToyState {
    ToyState {
        player_id: PLAYER.into(),
        strikes_issued: 3,
        updated_at: when(),
    }
}

/// C2: a second drill's store is the same store at `<topic>/<method>/` beside the tape's, every one
/// of its files there, and neither drill reads the other's, so one id in both is two strikes.
#[test]
fn a_second_drills_directory_sits_beside_the_tapes_and_neither_reads_the_others() {
    let root = tempfile::tempdir().unwrap();
    let tape = open(root.path());
    let toy = toy_store(root.path(), PLAYER).unwrap();
    assert_eq!(
        toy.dir(),
        root.path()
            .join("drills")
            .join("aaron")
            .join("low_point")
            .join("foot_powder")
    );
    assert_eq!(
        toy.dir().parent().unwrap().parent(),
        tape.dir().parent().unwrap().parent()
    );
    assert_eq!(
        ToyStore::in_drills_at(
            root.path().join("drills"),
            PLAYER,
            DrillTopic::LowPoint,
            PowderMethod::FootPowder.as_str()
        )
        .unwrap()
        .dir(),
        toy.dir()
    );
    assert!(matches!(
        toy_store(root.path(), "../aaron"),
        Err(StoreError::Invalid(_))
    ));

    tape.append_strike(&strike(1, ClubId::SevenIron)).unwrap();
    tape.put_state(&state()).unwrap();
    toy.append_strike(&toy_strike(1, ClubId::SevenIron))
        .unwrap();
    toy.put_state(&toy_state()).unwrap();
    toy.put_crop("a1b2-1", b"\xff\xd8 a jpeg").unwrap();
    toy.put_reference("line", &[4, 5, 6]).unwrap();
    assert_eq!(
        files_under(root.path()),
        [
            "drills/aaron/impact/strike_tape/state.json",
            "drills/aaron/impact/strike_tape/strikes.jsonl",
            "drills/aaron/low_point/foot_powder/crops/a1b2-1.jpg",
            "drills/aaron/low_point/foot_powder/last/line.rgb",
            "drills/aaron/low_point/foot_powder/state.json",
            "drills/aaron/low_point/foot_powder/strikes.jsonl",
        ]
    );

    assert_eq!(
        toy.all_strikes().unwrap(),
        StrikeLog {
            strikes: vec![toy_strike(1, ClubId::SevenIron)],
            skipped: 0
        }
    );
    assert_eq!(toy.state().unwrap(), Some(toy_state()));
    assert_eq!(toy.reference("line").unwrap(), Some(vec![4, 5, 6]));
    assert_eq!(ids(&tape.all_strikes().unwrap()), ["a1b2-1"]);
    assert_eq!(tape.all_strikes().unwrap().skipped, 0);
    assert_eq!(tape.state().unwrap(), Some(state()));
    // A drill's reference is named by the drill: the tape's are clubs', and `line` is none of them.
    assert_eq!(tape.last(ClubId::SevenIron).unwrap(), None);
}

/// The module doc's rules, held by the generic store for a drill that is not the tape: a held id
/// refused with the file untouched, a torn line skipped and counted and not swallowing the next, a
/// line the contract refuses skipped even with no `validated!` behind it, another golfer's strike
/// and state refused, an id that is not a file name refused, one club's strikes, and the strict
/// state reader and its write guard.
#[test]
fn every_rule_of_the_store_holds_for_a_second_drill() {
    let root = tempfile::tempdir().unwrap();
    let toy = toy_store(root.path(), PLAYER).unwrap();

    // Refused before anything is written.
    let unnumbered = ToyStrike {
        n: 0,
        ..toy_strike(1, ClubId::SevenIron)
    };
    assert!(matches!(
        toy.append_strike(&unnumbered),
        Err(StoreError::Invalid(_))
    ));
    let dave = ToyStrike {
        player_id: "dave".into(),
        ..toy_strike(1, ClubId::SevenIron)
    };
    match toy.append_strike(&dave) {
        Err(StoreError::Refused(message)) => assert_eq!(
            message,
            "a strike of 'dave' does not belong in the drill of 'aaron'"
        ),
        other => panic!("expected a refusal, got {other:?}"),
    }
    let climbing = ToyStrike {
        strike_id: "../a1b2-1".into(),
        ..toy_strike(1, ClubId::SevenIron)
    };
    assert!(matches!(
        toy.append_strike(&climbing),
        Err(StoreError::Refused(_))
    ));
    match toy.put_state(&ToyState {
        player_id: "dave".into(),
        ..toy_state()
    }) {
        Err(StoreError::Refused(message)) => assert_eq!(
            message,
            "a state of 'dave' does not belong in the drill of 'aaron'"
        ),
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert!(files_under(root.path()).is_empty());

    // A held id refused, with the file untouched.
    toy.append_strike(&toy_strike(1, ClubId::SevenIron))
        .unwrap();
    let before = fs::read(toy.strikes_path()).unwrap();
    match toy.append_strike(&toy_strike(1, ClubId::Driver)) {
        Err(StoreError::Refused(message)) => assert_eq!(
            message,
            "strike 'a1b2-1' is already stored; refusing to store it twice"
        ),
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert_eq!(fs::read(toy.strikes_path()).unwrap(), before);

    // A line the toy's plain derive reads and its contract refuses, another golfer's, a second id,
    // and a torn last line: each skipped and counted, and the next append on a line of its own.
    let mut refused = serde_json::to_value(toy_strike(2, ClubId::SevenIron)).unwrap();
    refused["n"] = 0.into();
    let torn = serde_json::to_string(&toy_strike(4, ClubId::Driver)).unwrap();
    let mut raw = fs::File::options()
        .append(true)
        .open(toy.strikes_path())
        .unwrap();
    for line in [
        refused.to_string(),
        serde_json::to_string(&dave).unwrap(),
        serde_json::to_string(&toy_strike(1, ClubId::Driver)).unwrap(),
    ] {
        raw.write_all(format!("{line}\n").as_bytes()).unwrap();
    }
    raw.write_all(&torn.as_bytes()[..torn.len() / 2]).unwrap();
    drop(raw);
    toy.append_strike(&toy_strike(3, ClubId::Driver)).unwrap();
    let log = toy.all_strikes().unwrap();
    assert_eq!(
        log.strikes,
        [
            toy_strike(1, ClubId::SevenIron),
            toy_strike(3, ClubId::Driver)
        ]
    );
    assert_eq!(log.skipped, 4);
    assert_eq!(
        toy.parse_strikes(&fs::read(toy.strikes_path()).unwrap()),
        log
    );
    let driver = toy.strikes(ClubId::Driver).unwrap();
    assert_eq!(driver.strikes, [toy_strike(3, ClubId::Driver)]);
    assert_eq!(driver.skipped, 4);

    // The state: absent before the first, round tripping, refused by its contract after a parse
    // that a plain derive lets through, and never written over when it does not read.
    assert_eq!(toy.state().unwrap(), None);
    assert!(matches!(
        toy.put_state(&ToyState {
            strikes_issued: -1,
            ..toy_state()
        }),
        Err(StoreError::Invalid(_))
    ));
    toy.put_state(&toy_state()).unwrap();
    assert_eq!(toy.state().unwrap(), Some(toy_state()));
    assert_eq!(
        toy.parse_state(&fs::read(toy.state_path()).unwrap()),
        Ok(toy_state())
    );
    assert_eq!(
        toy_store(root.path(), "dave")
            .unwrap()
            .parse_state(&fs::read(toy.state_path()).unwrap()),
        Err("it holds the drill of 'aaron', not of 'dave'".to_string())
    );
    let mut negative = serde_json::to_value(toy_state()).unwrap();
    negative["strikes_issued"] = (-1).into();
    fs::write(toy.state_path(), negative.to_string()).unwrap();
    let held = fs::read(toy.state_path()).unwrap();
    assert!(matches!(toy.state(), Err(StoreError::Unreadable { .. })));
    match toy.put_state(&toy_state()) {
        Err(StoreError::Refused(message)) => assert!(
            message.ends_with("exists but cannot be read; refusing to overwrite it"),
            "{message}"
        ),
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert_eq!(fs::read(toy.state_path()).unwrap(), held);
}

// --- The low-point drill by foot powder (M44 P7) --------------------------------------------------

/// The `n`th powder strike, read in the baseline on `club`, the `n`th off the first line.
fn powder(n: i64, club: ClubId) -> PowderStrike {
    let id = strike_id(INSTALL, n);
    PowderStrike {
        crop: Some(crop_file(&id)),
        strike_id: id,
        player_id: PLAYER.into(),
        club,
        category: category_of(club),
        line_id: line_id(INSTALL, 1),
        n_on_line: n,
        captured_at: when(),
        stage: PowderStage::Baseline,
        window_in: None,
        divot_start_in: Some(0.25 * n as f64),
        divot_end_in: Some(0.25 * n as f64 + 3.5),
        source: Some(PowderSource::Read),
        not_read: None,
        reader_version: POWDER_READER_VERSION,
    }
}

/// The `n`th, picked on the ladder against the 2.5 in window, and fat: it starts before the line.
fn picked_fat(n: i64, club: ClubId) -> PowderStrike {
    PowderStrike {
        stage: PowderStage::Ladder,
        window_in: Some(2.5),
        divot_start_in: Some(-0.75),
        divot_end_in: Some(2.0),
        source: Some(PowderSource::Picked),
        ..powder(n, club)
    }
}

/// The `n`th, declared with no divot: no position, and the strip it was declared on kept.
fn no_divot(n: i64, club: ClubId) -> PowderStrike {
    PowderStrike {
        divot_start_in: None,
        divot_end_in: None,
        source: Some(PowderSource::DeclaredNoDivot),
        ..powder(n, club)
    }
}

/// The `n`th, not read: no line in the photo, so no position, no source and no strip.
fn powder_not_read(n: i64, club: ClubId) -> PowderStrike {
    PowderStrike {
        divot_start_in: None,
        divot_end_in: None,
        source: None,
        not_read: Some(PowderNotRead::NoLine),
        crop: None,
        ..powder(n, club)
    }
}

/// Off the second line, a seven iron on the ladder mid-block and a pitching wedge in its first
/// baseline: every field of the state, present and absent.
fn powder_state() -> PowderState {
    let mut clubs = BTreeMap::new();
    clubs.insert(
        ClubId::SevenIron,
        PowderClubState {
            stage: PowderStage::Ladder,
            level: Some(2),
            block: vec![strike_id(INSTALL, 11)],
            history: vec![LevelEntry {
                at: when(),
                from: None,
                to: Some(2),
                block: (1..=10).map(|n| strike_id(INSTALL, n)).collect(),
            }],
        },
    );
    clubs.insert(
        ClubId::PitchingWedge,
        PowderClubState {
            stage: PowderStage::Baseline,
            level: None,
            block: Vec::new(),
            history: Vec::new(),
        },
    );
    PowderState {
        player_id: PLAYER.into(),
        strikes_issued: 11,
        lines_issued: 2,
        line: Some(PowderLine {
            line_id: line_id(INSTALL, 2),
            n_on_line: 1,
        }),
        clubs,
        updated_at: when(),
    }
}

fn open_powder(root: &Path) -> PowderStore {
    PowderStore::open_powder(root, PLAYER).unwrap()
}

/// Append raw text to a powder store's `strikes.jsonl`, as `append_raw` does to the tape's.
fn append_raw_powder(store: &PowderStore, text: &str) {
    fs::create_dir_all(store.dir()).unwrap();
    fs::File::options()
        .create(true)
        .append(true)
        .open(store.strikes_path())
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

/// C13: the powder drill's paths exactly, its two constructors one directory, and nothing made
/// until a write. Every write lands where C13 puts it, and the reference is `last/line.rgb`.
#[test]
fn the_powder_layout_is_c13s_paths_exactly_and_nothing_is_made_until_a_write() {
    let root = tempfile::tempdir().unwrap();
    let store = open_powder(root.path());
    let dir = root
        .path()
        .join("drills")
        .join("aaron")
        .join("low_point")
        .join("foot_powder");
    assert_eq!(store.dir(), dir);
    assert_eq!(store.strikes_path(), dir.join("strikes.jsonl"));
    assert_eq!(store.state_path(), dir.join("state.json"));
    assert_eq!(store.last_line_path(), dir.join("last").join("line.rgb"));
    assert_eq!(store.last_line_path(), store.reference_path(LINE_REFERENCE));
    assert_eq!(
        store.crop_path("a1b2-7").as_os_str(),
        dir.join("crops").join("a1b2-7.jpg").as_os_str()
    );
    assert_eq!(
        PowderStore::powder_in_drills(root.path().join("drills"), PLAYER)
            .unwrap()
            .dir(),
        dir
    );
    // The slug rule is the generic store's, so both constructors hold it.
    for bad in ["../aaron", "Dave Smith", "", "aaron/../dave"] {
        assert!(matches!(
            PowderStore::open_powder(root.path(), bad),
            Err(StoreError::Invalid(_))
        ));
        assert!(matches!(
            PowderStore::powder_in_drills(root.path().join("drills"), bad),
            Err(StoreError::Invalid(_))
        ));
    }
    assert!(files_under(root.path()).is_empty());

    store.append_strike(&powder(1, ClubId::SevenIron)).unwrap();
    store.put_state(&powder_state()).unwrap();
    let crop = store.put_crop("a1b2-1", b"\xff\xd8 a strip").unwrap();
    store.put_last_line(&[1, 2, 3]).unwrap();
    assert_eq!(crop, store.crop_path("a1b2-1"));
    assert_eq!(
        files_under(root.path()),
        [
            "drills/aaron/low_point/foot_powder/crops/a1b2-1.jpg",
            "drills/aaron/low_point/foot_powder/last/line.rgb",
            "drills/aaron/low_point/foot_powder/state.json",
            "drills/aaron/low_point/foot_powder/strikes.jsonl",
        ]
    );
}

/// The four kinds of powder strike round trip in the order appended, each club's apart, with an
/// absent value an absent key. A held id, a strike the contract refuses and another golfer's are
/// refused with the file untouched, and a tape strike's line in the powder file is skipped and
/// counted: neither drill's record reads as the other's.
#[test]
fn powder_strikes_round_trip_in_order_and_a_held_id_is_refused_with_the_file_untouched() {
    let root = tempfile::tempdir().unwrap();
    let store = open_powder(root.path());
    assert_eq!(store.all_strikes().unwrap(), StrikeLog::default());

    let made = [
        powder(1, ClubId::SevenIron),
        picked_fat(2, ClubId::SevenIron),
        no_divot(3, ClubId::PitchingWedge),
        powder_not_read(4, ClubId::SevenIron),
    ];
    for one in &made {
        store.append_strike(one).unwrap();
    }
    let log = store.all_strikes().unwrap();
    assert_eq!(log.strikes, made);
    assert_eq!(log.skipped, 0);
    let seven = store.strikes(ClubId::SevenIron).unwrap();
    assert_eq!(
        seven.strikes,
        [made[0].clone(), made[1].clone(), made[3].clone()]
    );
    assert_eq!(
        store.strikes(ClubId::PitchingWedge).unwrap().strikes,
        [made[2].clone()]
    );

    // One line per strike, and what a strike does not hold is not on its line at all.
    let text = fs::read_to_string(store.strikes_path()).unwrap();
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 4);
    assert!(text.ends_with('\n'));
    for key in ["window_in", "not_read"] {
        assert!(lines[0].get(key).is_none(), "{key}");
    }
    assert_eq!(lines[1]["divot_start_in"], -0.75);
    assert_eq!(lines[2]["source"], "declared_no_divot");
    for key in ["divot_start_in", "divot_end_in", "window_in", "not_read"] {
        assert!(lines[2].get(key).is_none(), "{key}");
    }
    assert_eq!(lines[3]["not_read"], "no_line");
    for key in ["divot_start_in", "divot_end_in", "source", "crop"] {
        assert!(lines[3].get(key).is_none(), "{key}");
    }

    // Refused, with the file as it was.
    let before = fs::read(store.strikes_path()).unwrap();
    match store.append_strike(&powder(1, ClubId::PitchingWedge)) {
        Err(StoreError::Refused(message)) => assert_eq!(
            message,
            "strike 'a1b2-1' is already stored; refusing to store it twice"
        ),
        other => panic!("expected a refusal, got {other:?}"),
    }
    let start_alone = PowderStrike {
        divot_end_in: None,
        ..powder(5, ClubId::SevenIron)
    };
    assert!(matches!(
        store.append_strike(&start_alone),
        Err(StoreError::Invalid(_))
    ));
    let dave = PowderStrike {
        player_id: "dave".into(),
        ..powder(5, ClubId::SevenIron)
    };
    assert!(matches!(
        store.append_strike(&dave),
        Err(StoreError::Refused(_))
    ));
    assert_eq!(fs::read(store.strikes_path()).unwrap(), before);

    // A tape strike's line is not a powder strike: skipped and counted, and the next one kept.
    append_raw_powder(
        &store,
        &format!(
            "{}\n",
            serde_json::to_string(&strike(5, ClubId::SevenIron)).unwrap()
        ),
    );
    store.append_strike(&powder(6, ClubId::SevenIron)).unwrap();
    let log = store.all_strikes().unwrap();
    assert_eq!(log.strikes.len(), 5);
    assert_eq!(log.strikes[4], powder(6, ClubId::SevenIron));
    assert_eq!(log.skipped, 1);
}

/// The state round trips and is absent before the first; a tape's state is not a powder state, so
/// it is unreadable and never written over; a crop round trips byte for byte; and the drill holds
/// **one** reference, the line's, replaced whole, whichever club is hitting.
#[test]
fn the_powder_state_and_crops_round_trip_and_the_line_holds_one_reference() {
    let root = tempfile::tempdir().unwrap();
    let store = open_powder(root.path());

    assert_eq!(store.state().unwrap(), None);
    store.put_state(&powder_state()).unwrap();
    assert_eq!(store.state().unwrap(), Some(powder_state()));
    assert_eq!(
        store.parse_state(&fs::read(store.state_path()).unwrap()),
        Ok(powder_state())
    );
    // A club the drill does not offer is refused by the contract, before anything is written.
    let mut with_driver = powder_state();
    with_driver.clubs.insert(
        ClubId::Driver,
        with_driver.clubs[&ClubId::PitchingWedge].clone(),
    );
    let held = fs::read(store.state_path()).unwrap();
    assert!(matches!(
        store.put_state(&with_driver),
        Err(StoreError::Invalid(_))
    ));
    assert_eq!(fs::read(store.state_path()).unwrap(), held);

    // The tape's state, where the powder drill's should be.
    fs::write(store.state_path(), serde_json::to_string(&state()).unwrap()).unwrap();
    let tape_state = fs::read(store.state_path()).unwrap();
    assert!(matches!(store.state(), Err(StoreError::Unreadable { .. })));
    match store.put_state(&powder_state()) {
        Err(StoreError::Refused(message)) => assert!(
            message.ends_with("exists but cannot be read; refusing to overwrite it"),
            "{message}"
        ),
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert_eq!(fs::read(store.state_path()).unwrap(), tape_state);

    // A crop, byte for byte, and replaced whole.
    let jpeg: Vec<u8> = (0..=255).collect();
    let path = store.put_crop("a1b2-1", &jpeg).unwrap();
    assert_eq!(fs::read(&path).unwrap(), jpeg);
    store.put_crop("a1b2-1", &jpeg[..5]).unwrap();
    assert_eq!(fs::read(&path).unwrap(), &jpeg[..5]);

    // One reference for the drill: none before the first, then the last strip put, by any club.
    assert_eq!(store.last_line().unwrap(), None);
    let strip: Vec<u8> = (0..3 * 6 * 4).map(|i| (i * 11 % 256) as u8).collect();
    store.append_strike(&powder(1, ClubId::SevenIron)).unwrap();
    store.put_last_line(&strip).unwrap();
    assert_eq!(store.last_line().unwrap(), Some(strip.clone()));
    store
        .append_strike(&powder(2, ClubId::PitchingWedge))
        .unwrap();
    store.put_last_line(&strip[..9]).unwrap();
    assert_eq!(store.last_line().unwrap(), Some(strip[..9].to_vec()));
    assert_eq!(
        store.reference(LINE_REFERENCE).unwrap(),
        store.last_line().unwrap()
    );
    let last: Vec<_> = fs::read_dir(store.dir().join("last"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(last, ["line.rgb"]);
}

/// Rule 11 beside the powder drill: in one data root, the tape's store still writes the bytes it
/// wrote before the store was generic, each drill reads only its own, and the tape's references
/// are untouched by the line's. `DrillStore::open(..)` here still infers the tape's store, which is
/// what naming the powder constructors apart from it keeps (the module doc).
#[test]
fn the_powder_store_sits_beside_the_tapes_and_leaves_the_tapes_bytes_as_they_were() {
    let root = tempfile::tempdir().unwrap();
    let tape = DrillStore::open(root.path(), PLAYER).unwrap();
    let powder_store = open_powder(root.path());
    assert_eq!(
        powder_store.dir().parent().unwrap().parent(),
        tape.dir().parent().unwrap().parent()
    );

    for (one, theirs) in written_before_p4().iter().zip(1..) {
        tape.append_strike(one).unwrap();
        powder_store
            .append_strike(&powder(theirs, ClubId::SevenIron))
            .unwrap();
    }
    tape.put_state(&state()).unwrap();
    powder_store.put_state(&powder_state()).unwrap();
    tape.put_last(ClubId::SevenIron, &[7, 7, 7]).unwrap();
    powder_store.put_last_line(&[1, 2, 3]).unwrap();

    assert_eq!(
        fs::read_to_string(tape.strikes_path()).unwrap(),
        STRIKES_BEFORE_P4
    );
    assert_eq!(
        fs::read_to_string(tape.state_path()).unwrap(),
        STATE_BEFORE_P4
    );
    let tape_log = tape.all_strikes().unwrap();
    assert_eq!(tape_log.strikes, written_before_p4());
    assert_eq!(tape_log.skipped, 0);
    let powder_log = powder_store.all_strikes().unwrap();
    assert_eq!(powder_log.strikes.len(), written_before_p4().len());
    assert_eq!(powder_log.skipped, 0);
    assert_eq!(tape.state().unwrap(), Some(state()));
    assert_eq!(powder_store.state().unwrap(), Some(powder_state()));
    assert_eq!(tape.last(ClubId::SevenIron).unwrap(), Some(vec![7, 7, 7]));
    assert_eq!(powder_store.last_line().unwrap(), Some(vec![1, 2, 3]));

    let files = files_under(root.path());
    let tape_files: Vec<_> = files
        .iter()
        .filter(|name| name.starts_with("drills/aaron/impact/strike_tape/"))
        .collect();
    assert_eq!(
        tape_files,
        [
            "drills/aaron/impact/strike_tape/last/7i.rgb",
            "drills/aaron/impact/strike_tape/state.json",
            "drills/aaron/impact/strike_tape/strikes.jsonl",
        ]
    );
    assert!(files
        .iter()
        .all(|name| name.starts_with("drills/aaron/impact/strike_tape/")
            || name.starts_with("drills/aaron/low_point/foot_powder/")));
}

// --- The low-point drill by towel (M54 P4) --------------------------------------------------------

/// The `n`th towel strike, contacted 1.5 in behind the ball. The others vary the flag.
fn towel_contacted(n: i64, club: ClubId) -> TowelStrike {
    TowelStrike {
        strike_id: strike_id(INSTALL, n),
        player_id: PLAYER.into(),
        club,
        category: category_of(club),
        captured_at: when(),
        flag: TowelFlag::Contacted,
        low_point_in: Some(-1.5),
        source: TowelSource::Reader,
        reader_version: TOWEL_READER_VERSION,
    }
}

/// Cleared, and the inches ahead of the ball.
fn towel_cleared(n: i64, club: ClubId) -> TowelStrike {
    TowelStrike {
        flag: TowelFlag::Cleared,
        low_point_in: Some(0.5),
        ..towel_contacted(n, club)
    }
}

/// Cleared with no inches: the flag stands without a number, and the golfer set it.
fn towel_cleared_blank(n: i64, club: ClubId) -> TowelStrike {
    TowelStrike {
        flag: TowelFlag::Cleared,
        low_point_in: None,
        source: TowelSource::Golfer,
        ..towel_contacted(n, club)
    }
}

/// Unclear: no inches, and it still counts.
fn towel_unclear(n: i64, club: ClubId) -> TowelStrike {
    TowelStrike {
        flag: TowelFlag::Unclear,
        low_point_in: None,
        ..towel_contacted(n, club)
    }
}

/// A seven iron on the ladder and a five wood in its first baseline. No line: a towel is not one.
fn towel_state() -> TowelState {
    let mut clubs = BTreeMap::new();
    clubs.insert(
        ClubId::SevenIron,
        TowelClubState {
            stage: TowelStage::Ladder,
            level: Some(3),
            block: vec![strike_id(INSTALL, 11)],
            history: vec![LevelEntry {
                at: when(),
                from: None,
                to: Some(3),
                block: (1..=10).map(|n| strike_id(INSTALL, n)).collect(),
            }],
        },
    );
    clubs.insert(
        ClubId::FiveWood,
        TowelClubState {
            stage: TowelStage::Baseline,
            level: None,
            block: Vec::new(),
            history: Vec::new(),
        },
    );
    TowelState {
        player_id: PLAYER.into(),
        strikes_issued: 11,
        clubs,
        updated_at: when(),
    }
}

fn open_towel(root: &Path) -> TowelStore {
    TowelStore::open_towel(root, PLAYER).unwrap()
}

/// Append raw text to a towel store's `strikes.jsonl`, as `append_raw_powder` does.
fn append_raw_towel(store: &TowelStore, text: &str) {
    fs::create_dir_all(store.dir()).unwrap();
    fs::File::options()
        .create(true)
        .append(true)
        .open(store.strikes_path())
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

/// The bytes of every file under `prefix`, in path order, so a later write can be shown not to
/// have touched them.
fn files_named(root: &Path, prefix: &str) -> Vec<(String, Vec<u8>)> {
    files_under(root)
        .into_iter()
        .filter(|name| name.starts_with(prefix))
        .map(|name| {
            let bytes = fs::read(root.join(&name)).unwrap();
            (name, bytes)
        })
        .collect()
}

/// D17: the towel drill's paths, its two constructors one directory, and nothing made until a
/// write. The directory segment is the method's wire name.
#[test]
fn the_towel_layout_is_low_point_towel_and_nothing_is_made_until_a_write() {
    let root = tempfile::tempdir().unwrap();
    let store = open_towel(root.path());
    let dir = root
        .path()
        .join("drills")
        .join("aaron")
        .join("low_point")
        .join("towel");
    assert_eq!(store.dir(), dir);
    assert_eq!(
        store.dir().file_name().unwrap(),
        PowderMethod::Towel.as_str()
    );
    assert_eq!(store.strikes_path(), dir.join("strikes.jsonl"));
    assert_eq!(store.state_path(), dir.join("state.json"));
    assert_eq!(
        store.clip_path("a1b2-1").as_os_str(),
        dir.join(CLIPS_DIR)
            .join(format!("a1b2-1{CLIP_SUFFIX}"))
            .as_os_str()
    );
    assert_eq!(
        TowelStore::towel_in_drills(root.path().join("drills"), PLAYER)
            .unwrap()
            .dir(),
        dir
    );
    for bad in ["../aaron", "Dave Smith", "", "aaron/../dave"] {
        assert!(matches!(
            TowelStore::open_towel(root.path(), bad),
            Err(StoreError::Invalid(_))
        ));
        assert!(matches!(
            TowelStore::towel_in_drills(root.path().join("drills"), bad),
            Err(StoreError::Invalid(_))
        ));
    }
    assert!(files_under(root.path()).is_empty());

    store
        .append_strike(&towel_contacted(1, ClubId::SevenIron))
        .unwrap();
    store.put_state(&towel_state()).unwrap();
    let clip = store.put_clip("a1b2-1", b"a clip").unwrap();
    assert_eq!(clip, store.clip_path("a1b2-1"));
    assert_eq!(
        files_under(root.path()),
        [
            "drills/aaron/low_point/towel/clips/a1b2-1.mp4",
            "drills/aaron/low_point/towel/state.json",
            "drills/aaron/low_point/towel/strikes.jsonl",
        ]
    );
}

/// The four flags round trip in the order appended, each club's apart, with absent inches an
/// absent key and no clip path on the line. A held id, a strike the contract refuses and another
/// golfer's are refused with the file untouched. A torn line and a powder strike's line are
/// skipped and counted, and neither swallows the strike after it.
#[test]
fn towel_strikes_round_trip_a_held_id_is_refused_and_a_torn_line_is_skipped() {
    let root = tempfile::tempdir().unwrap();
    let store = open_towel(root.path());
    assert_eq!(store.all_strikes().unwrap(), StrikeLog::default());

    let made = [
        towel_contacted(1, ClubId::SevenIron),
        towel_cleared(2, ClubId::SevenIron),
        towel_cleared_blank(3, ClubId::PitchingWedge),
        towel_unclear(4, ClubId::SevenIron),
    ];
    for one in &made {
        store.append_strike(one).unwrap();
    }
    let log = store.all_strikes().unwrap();
    assert_eq!(log.strikes, made);
    assert_eq!(log.skipped, 0);
    assert!(made.iter().all(|strike| strike.counts()));
    let seven = store.strikes(ClubId::SevenIron).unwrap();
    assert_eq!(
        seven.strikes,
        [made[0].clone(), made[1].clone(), made[3].clone()]
    );
    assert_eq!(seven.skipped, 0);
    assert_eq!(
        store.strikes(ClubId::PitchingWedge).unwrap().strikes,
        [made[2].clone()]
    );

    let text = fs::read_to_string(store.strikes_path()).unwrap();
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 4);
    assert!(text.ends_with('\n'));
    assert_eq!(lines[0]["flag"], "contacted");
    assert_eq!(lines[0]["low_point_in"], -1.5);
    assert_eq!(lines[0]["reader_version"], TOWEL_READER_VERSION);
    assert_eq!(lines[1]["flag"], "cleared");
    assert_eq!(lines[1]["low_point_in"], 0.5);
    assert_eq!(lines[2]["source"], "golfer");
    assert_eq!(lines[3]["flag"], "unclear");
    for key in ["low_point_in", "clip", "crop", "line_id", "counts"] {
        assert!(lines[2].get(key).is_none(), "{key}");
        assert!(lines[3].get(key).is_none(), "{key}");
    }

    let before = fs::read(store.strikes_path()).unwrap();
    match store.append_strike(&towel_contacted(1, ClubId::PitchingWedge)) {
        Err(StoreError::Refused(message)) => assert_eq!(
            message,
            "strike 'a1b2-1' is already stored; refusing to store it twice"
        ),
        other => panic!("expected a refusal, got {other:?}"),
    }
    let behind = TowelStrike {
        flag: TowelFlag::Cleared,
        low_point_in: Some(-0.5),
        ..towel_contacted(5, ClubId::SevenIron)
    };
    assert!(matches!(
        store.append_strike(&behind),
        Err(StoreError::Invalid(_))
    ));
    let dave = TowelStrike {
        player_id: "dave".into(),
        ..towel_contacted(5, ClubId::SevenIron)
    };
    assert!(matches!(
        store.append_strike(&dave),
        Err(StoreError::Refused(_))
    ));
    assert_eq!(fs::read(store.strikes_path()).unwrap(), before);

    let torn = serde_json::to_string(&towel_contacted(6, ClubId::Driver)).unwrap();
    append_raw_towel(
        &store,
        &format!(
            "{}\n",
            serde_json::to_string(&powder(7, ClubId::SevenIron)).unwrap()
        ),
    );
    append_raw_towel(&store, &torn[..torn.len() / 2]);
    store
        .append_strike(&towel_cleared(5, ClubId::PitchingWedge))
        .unwrap();
    let log = store.all_strikes().unwrap();
    assert_eq!(log.strikes.len(), 5);
    assert_eq!(log.strikes[4], towel_cleared(5, ClubId::PitchingWedge));
    assert_eq!(log.skipped, 2);
    let wedge = store.strikes(ClubId::PitchingWedge).unwrap();
    assert_eq!(wedge.strikes.len(), 2);
    assert_eq!(wedge.skipped, 2);
}

/// The state round trips and is absent before the first. A driver is refused, and the file is not
/// written over. The written state has no line. Each clip is the bytes stored for its strike id,
/// replaced whole, and an id that is not a file name is refused.
#[test]
fn the_towel_state_round_trips_and_a_clip_is_addressed_by_its_strike_id() {
    let root = tempfile::tempdir().unwrap();
    let store = open_towel(root.path());

    assert_eq!(store.state().unwrap(), None);
    assert_eq!(store.clip("a1b2-1").unwrap(), None);
    store.put_state(&towel_state()).unwrap();
    assert_eq!(store.state().unwrap(), Some(towel_state()));
    assert_eq!(
        store.parse_state(&fs::read(store.state_path()).unwrap()),
        Ok(towel_state())
    );
    let written: serde_json::Value =
        serde_json::from_slice(&fs::read(store.state_path()).unwrap()).unwrap();
    assert!(written.get("line").is_none());
    assert!(written.get("lines_issued").is_none());

    let mut with_driver = towel_state();
    with_driver
        .clubs
        .insert(ClubId::Driver, with_driver.clubs[&ClubId::FiveWood].clone());
    let held = fs::read(store.state_path()).unwrap();
    assert!(matches!(
        store.put_state(&with_driver),
        Err(StoreError::Invalid(_))
    ));
    assert_eq!(fs::read(store.state_path()).unwrap(), held);

    let first: Vec<u8> = (0..=255).collect();
    let path = store.put_clip("a1b2-1", &first).unwrap();
    assert_eq!(fs::read(&path).unwrap(), first);
    assert_eq!(store.clip("a1b2-1").unwrap(), Some(first.clone()));
    store.put_clip("a1b2-1", &first[..5]).unwrap();
    assert_eq!(store.clip("a1b2-1").unwrap(), Some(first[..5].to_vec()));
    let second = b"second clip".to_vec();
    store.put_clip("a1b2-2", &second).unwrap();
    assert_eq!(store.clip("a1b2-2").unwrap(), Some(second));
    assert_eq!(store.clip("a1b2-1").unwrap(), Some(first[..5].to_vec()));

    let files = files_under(root.path());
    match store.put_clip("../a1b2-1", b"nope") {
        Err(StoreError::Refused(message)) => assert_eq!(
            message,
            "strike id '../a1b2-1' is not a file name; refusing to store it"
        ),
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert!(matches!(
        store.clip("../a1b2-1"),
        Err(StoreError::Refused(_))
    ));
    assert_eq!(files_under(root.path()), files);
    assert_eq!(store.clip("a1b2-3").unwrap(), None);
}

/// Opening the powder store and the tape store still reads and writes those drills' own bytes.
/// Writing the towel, and writing them again after it, leaves the other drill's files as they were.
#[test]
fn the_towel_store_leaves_powder_and_tape_bytes_unchanged() {
    let root = tempfile::tempdir().unwrap();
    let tape = DrillStore::open(root.path(), PLAYER).unwrap();
    let powder_store = open_powder(root.path());
    let tape_made = [strike(1, ClubId::SevenIron), not_read(2, ClubId::Driver)];
    for one in &tape_made {
        tape.append_strike(one).unwrap();
    }
    tape.put_state(&state()).unwrap();
    tape.put_last(ClubId::SevenIron, &[7, 7, 7]).unwrap();
    powder_store
        .append_strike(&powder(1, ClubId::SevenIron))
        .unwrap();
    powder_store.put_state(&powder_state()).unwrap();
    powder_store.put_crop("a1b2-1", b"\xff\xd8 strip").unwrap();
    powder_store.put_last_line(&[1, 2, 3]).unwrap();

    let tape_before = files_named(root.path(), "drills/aaron/impact/strike_tape/");
    let powder_before = files_named(root.path(), "drills/aaron/low_point/foot_powder/");

    let towel = open_towel(root.path());
    towel
        .append_strike(&towel_contacted(1, ClubId::SevenIron))
        .unwrap();
    towel.put_state(&towel_state()).unwrap();
    towel.put_clip("a1b2-1", b"h264-bytes").unwrap();

    assert_eq!(
        files_named(root.path(), "drills/aaron/impact/strike_tape/"),
        tape_before
    );
    assert_eq!(
        files_named(root.path(), "drills/aaron/low_point/foot_powder/"),
        powder_before
    );
    assert_eq!(towel.clip("a1b2-1").unwrap(), Some(b"h264-bytes".to_vec()));

    let tape = DrillStore::open(root.path(), PLAYER).unwrap();
    let powder_store = open_powder(root.path());
    let tape_log = tape.all_strikes().unwrap();
    assert_eq!(tape_log.strikes, tape_made);
    assert_eq!(tape_log.skipped, 0);
    assert_eq!(tape.state().unwrap(), Some(state()));
    assert_eq!(tape.last(ClubId::SevenIron).unwrap(), Some(vec![7, 7, 7]));
    let powder_log = powder_store.all_strikes().unwrap();
    assert_eq!(powder_log.strikes, vec![powder(1, ClubId::SevenIron)]);
    assert_eq!(powder_log.skipped, 0);
    assert_eq!(powder_store.state().unwrap(), Some(powder_state()));
    assert_eq!(powder_store.last_line().unwrap(), Some(vec![1, 2, 3]));

    let towel_before = files_named(root.path(), "drills/aaron/low_point/towel/");
    tape.append_strike(&strike(3, ClubId::SevenIron)).unwrap();
    powder_store
        .append_strike(&powder(2, ClubId::PitchingWedge))
        .unwrap();
    assert_eq!(
        files_named(root.path(), "drills/aaron/low_point/towel/"),
        towel_before
    );

    // A towel strike's line is not a powder strike: the powder reader skips it and keeps its own.
    append_raw_powder(
        &powder_store,
        &format!(
            "{}\n",
            serde_json::to_string(&towel_contacted(9, ClubId::SevenIron)).unwrap()
        ),
    );
    let powder_log = powder_store.all_strikes().unwrap();
    assert_eq!(powder_log.strikes.len(), 2);
    assert_eq!(powder_log.strikes[1], powder(2, ClubId::PitchingWedge));
    assert_eq!(powder_log.skipped, 1);
    assert_eq!(
        files_named(root.path(), "drills/aaron/low_point/towel/"),
        towel_before
    );
}
