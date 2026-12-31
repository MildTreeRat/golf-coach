//! `count_towel_strike`, driven as Improve's prompted walk drives it: a clip stored, then counted,
//! against a scratch data root [M54 P18].
//!
//! What is pinned is the ladder Improve moves: ten baseline strikes set the start level, a later
//! block moves in, out, or holds by P6, and the sheet's sentence is P7's `block_result`. The same
//! store with no count, which is Record and continuous, leaves the level. Powder's files are not
//! written.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::api::setup::{create_golfer, init_state, Handedness as Hand};
use app::api::towel::{
    count_towel_strike, store_towel_clip, TowelClipIn, TowelCountIn, TowelCounted, TowelFlag,
    TowelSource, TowelStored,
};
use contracts::club::ClubId;
use contracts::drill::{strike_id, BASELINE_HOLDS, BLOCK_SIZE, MOVE_IN_AT, MOVE_OUT_AT};
use contracts::towel::{window_in, TowelClubState, TowelStage, TowelState, TOWEL_WINDOWS_IN};
use contracts::Timestamp;
use feedback::powder_rules::NOT_OFFERED;
use feedback::towel_rules::block_result;
use storage::drill_store::TowelStore;
use tempfile::TempDir;

const INSTALL: &str = "a1b2";
const TAKEN: &str = "2026-11-14T09:00:00-05:00";
const NOW: &str = "2026-11-14T09:00:05-05:00";

static CLIPS: AtomicUsize = AtomicUsize::new(0);

/// A scratch data root with an install id and a right-handed golfer, as first-run setup leaves it.
struct Phone {
    _dir: TempDir,
    root: String,
}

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

    fn store(&self) -> TowelStore {
        TowelStore::open_towel(&self.root, "aaron").expect("a towel store")
    }

    fn state(&self) -> Option<TowelState> {
        self.store().state().expect("a readable state")
    }

    fn club(&self) -> TowelClubState {
        self.state()
            .expect("the ladder")
            .clubs
            .get(&ClubId::SevenIron)
            .cloned()
            .expect("the 7 iron")
    }

    /// The recorder's file: `<scratch>/tmp/towel/<name>.mp4`, beside the data root.
    fn clip(&self, bytes: &[u8]) -> String {
        let n = CLIPS.fetch_add(1, Ordering::Relaxed);
        let dir = self._dir.path().join("tmp").join("towel");
        fs::create_dir_all(&dir).expect("tmp/towel");
        let path = dir.join(format!("clip-{n}.mp4"));
        fs::write(&path, bytes).expect("a clip");
        path.display().to_string()
    }

    fn record(&self, flag: TowelFlag, low_point_in: Option<f64>) -> TowelStored {
        let path = self.clip(b"clip");
        store_towel_clip(TowelClipIn {
            root: self.root.clone(),
            player_id: "aaron".to_string(),
            club: "7i".to_string(),
            flag,
            low_point_in,
            source: TowelSource::Golfer,
            clip_path: path,
            captured_at: TAKEN.to_string(),
            now: NOW.to_string(),
        })
        .unwrap_or_else(|refused| panic!("{refused}"))
    }

    fn count(&self, strike_id: &str) -> TowelCounted {
        count_towel_strike(TowelCountIn {
            root: self.root.clone(),
            player_id: "aaron".to_string(),
            strike_id: strike_id.to_string(),
            now: NOW.to_string(),
        })
        .unwrap_or_else(|refused| panic!("{refused}"))
    }

    fn store_and_count(&self, flag: TowelFlag, low_point_in: Option<f64>) -> TowelCounted {
        let stored = self.record(flag, low_point_in);
        self.count(&stored.strike_id)
    }

    fn powder_dir(&self) -> PathBuf {
        PathBuf::from(&self.root)
            .join("drills")
            .join("aaron")
            .join("low_point")
            .join("foot_powder")
    }
}

/// Ten clears set the tightest window, because a clear is inside every window.
#[test]
fn towel_ladder_ten_baseline_clears_set_the_tightest_level() {
    let phone = Phone::new();
    assert_eq!((BLOCK_SIZE, BASELINE_HOLDS), (10, 5));
    let mut last = None;
    for n in 1..=BLOCK_SIZE {
        let counted = phone.store_and_count(TowelFlag::Cleared, None);
        assert_eq!(counted.strike_id, strike_id(INSTALL, n as i64));
        assert_eq!(counted.window_line, None, "a baseline has no window");
        last = Some(counted);
    }
    let last = last.expect("ten counted");
    assert_eq!(
        last.block_result, None,
        "a judged baseline has no P7 sentence"
    );
    let club = phone.club();
    assert_eq!(club.stage, TowelStage::Ladder);
    assert_eq!(club.level, Some(TOWEL_WINDOWS_IN.len() - 1));
    assert!(club.block.is_empty());
    assert_eq!(club.history.len(), 1);
    assert_eq!(club.history[0].from, None);
    assert_eq!(club.history[0].to, club.level);
    assert!(
        !phone.powder_dir().exists(),
        "counting a towel strike does not write powder"
    );
}

/// Ten contacts with no inches are outside every window, so the club starts at the widest.
#[test]
fn towel_ladder_a_baseline_the_widest_cannot_hold_starts_at_the_widest() {
    let phone = Phone::new();
    for _ in 0..BLOCK_SIZE {
        phone.store_and_count(TowelFlag::Contacted, None);
    }
    let club = phone.club();
    assert_eq!(club.stage, TowelStage::Ladder);
    assert_eq!(club.level, Some(0));
    assert_eq!(window_in(0), Some(TOWEL_WINDOWS_IN[0]));
}

/// A later block of seven inside moves in, and the sentence is P7's.
#[test]
fn towel_ladder_a_block_of_seven_inside_moves_in() {
    let phone = Phone::new();
    for _ in 0..BLOCK_SIZE {
        phone.store_and_count(TowelFlag::Cleared, None);
    }
    let from = phone.club().level.expect("the start level");
    assert_eq!(from, TOWEL_WINDOWS_IN.len() - 1);
    // Already at the tightest: seven inside stay, and the sentence says why.
    let mut last = None;
    for n in 0..BLOCK_SIZE {
        let flag = if n < MOVE_IN_AT {
            TowelFlag::Cleared
        } else {
            TowelFlag::Contacted
        };
        last = Some(phone.store_and_count(flag, None));
    }
    let last = last.expect("ten counted");
    let from_in = window_in(from).expect("the window");
    assert_eq!(
        last.block_result.as_deref(),
        Some(block_result(MOVE_IN_AT, BLOCK_SIZE, from_in, from_in, true, false).as_str())
    );
    assert_eq!(phone.club().level, Some(from));
}

/// From a wider start, seven inside move in a level.
#[test]
fn towel_ladder_seven_inside_from_the_widest_move_in() {
    let phone = Phone::new();
    for _ in 0..BLOCK_SIZE {
        phone.store_and_count(TowelFlag::Contacted, None);
    }
    assert_eq!(phone.club().level, Some(0));
    let mut last = None;
    for n in 0..BLOCK_SIZE {
        let flag = if n < MOVE_IN_AT {
            TowelFlag::Cleared
        } else {
            TowelFlag::Unclear
        };
        let counted = phone.store_and_count(flag, None);
        if n == 0 {
            assert_eq!(
                counted.window_line.as_deref(),
                Some("Inside 4.0 in behind the ball")
            );
        }
        last = Some(counted);
    }
    let last = last.expect("ten counted");
    let from_in = window_in(0).expect("the widest");
    let to_in = window_in(1).expect("the next");
    assert_eq!(
        last.block_result.as_deref(),
        Some(block_result(MOVE_IN_AT, BLOCK_SIZE, from_in, to_in, false, false).as_str())
    );
    assert_eq!(phone.club().level, Some(1));
}

/// Three or fewer inside move out. Four to six stay.
#[test]
fn towel_ladder_a_block_moves_out_or_holds() {
    let phone = Phone::new();
    for _ in 0..BLOCK_SIZE {
        phone.store_and_count(TowelFlag::Contacted, None);
    }
    // Move in once so a move out has somewhere to go.
    for n in 0..BLOCK_SIZE {
        let flag = if n < MOVE_IN_AT {
            TowelFlag::Cleared
        } else {
            TowelFlag::Unclear
        };
        phone.store_and_count(flag, None);
    }
    assert_eq!(phone.club().level, Some(1));

    let mut last = None;
    for n in 0..BLOCK_SIZE {
        let flag = if n < MOVE_OUT_AT {
            TowelFlag::Cleared
        } else {
            TowelFlag::Unclear
        };
        last = Some(phone.store_and_count(flag, None));
    }
    let last = last.expect("ten counted");
    let from_in = window_in(1).expect("level 1");
    let to_in = window_in(0).expect("the widest");
    assert_eq!(
        last.block_result.as_deref(),
        Some(block_result(MOVE_OUT_AT, BLOCK_SIZE, from_in, to_in, false, false).as_str())
    );
    assert_eq!(phone.club().level, Some(0));

    let mut held = None;
    for n in 0..BLOCK_SIZE {
        let flag = if n < 5 {
            TowelFlag::Cleared
        } else {
            TowelFlag::Unclear
        };
        held = Some(phone.store_and_count(flag, None));
    }
    let held = held.expect("ten counted");
    let widest = window_in(0).expect("the widest");
    assert_eq!(
        held.block_result.as_deref(),
        Some(block_result(5, BLOCK_SIZE, widest, widest, false, false).as_str())
    );
    assert_eq!(phone.club().level, Some(0));
}

/// Store without a count leaves the club where it was: Record and continuous.
#[test]
fn towel_ladder_store_without_a_count_leaves_the_level() {
    let phone = Phone::new();
    for _ in 0..BLOCK_SIZE {
        phone.store_and_count(TowelFlag::Cleared, None);
    }
    let before = phone.club();
    phone.record(TowelFlag::Contacted, Some(-1.5));
    assert_eq!(phone.club(), before, "store_towel_clip does not count");
    assert_eq!(
        phone.state().expect("the counter").strikes_issued,
        (BLOCK_SIZE as i64) + 1
    );
}

/// A strike already counted is refused, and so is one that is not stored.
#[test]
fn towel_ladder_refuses_a_second_count_and_an_unknown_id() {
    let phone = Phone::new();
    let stored = phone.record(TowelFlag::Cleared, None);
    phone.count(&stored.strike_id);
    let again = count_towel_strike(TowelCountIn {
        root: phone.root.clone(),
        player_id: "aaron".to_string(),
        strike_id: stored.strike_id.clone(),
        now: NOW.to_string(),
    })
    .expect_err("already counted");
    assert!(again.contains("already counted"), "{again}");
    assert_eq!(phone.club().block, vec![stored.strike_id]);

    let missing = count_towel_strike(TowelCountIn {
        root: phone.root.clone(),
        player_id: "aaron".to_string(),
        strike_id: "a1b2-99".to_string(),
        now: NOW.to_string(),
    })
    .expect_err("not stored");
    assert!(missing.contains("not stored"), "{missing}");
}

/// The driver is not offered. Store already refuses it, so a count of a driver strike cannot
/// arrive from the walk; a count of a missing id is the refusal the walk would see.
#[test]
fn towel_ladder_the_driver_is_not_offered() {
    let phone = Phone::new();
    let path = phone.clip(b"driver");
    let error = store_towel_clip(TowelClipIn {
        root: phone.root.clone(),
        player_id: "aaron".to_string(),
        club: "driver".to_string(),
        flag: TowelFlag::Cleared,
        low_point_in: None,
        source: TowelSource::Golfer,
        clip_path: path,
        captured_at: TAKEN.to_string(),
        now: NOW.to_string(),
    })
    .expect_err("not offered");
    assert!(error.contains(NOT_OFFERED), "{error}");
    assert!(phone.state().is_none());
}

/// A first counted strike writes the club at its baseline. Store alone still writes no club.
#[test]
fn towel_ladder_the_first_count_starts_the_club() {
    let phone = Phone::new();
    phone.record(TowelFlag::Cleared, None);
    assert!(
        phone.state().expect("the counter").clubs.is_empty(),
        "store writes no club"
    );
    let stored = phone.record(TowelFlag::Contacted, Some(-2.0));
    let counted = phone.count(&stored.strike_id);
    assert_eq!(counted.window_line, None);
    assert_eq!(counted.block_result, None);
    let club = phone.club();
    assert_eq!(club.stage, TowelStage::Baseline);
    assert_eq!(club.level, None);
    assert_eq!(club.block, vec![stored.strike_id]);
}

/// Seed a ladder so a count can be seen against a known window, and powder stays untouched.
#[test]
fn towel_ladder_counts_against_the_seeded_window() {
    let phone = Phone::new();
    let mut clubs = BTreeMap::new();
    clubs.insert(
        ClubId::SevenIron,
        TowelClubState {
            stage: TowelStage::Ladder,
            level: Some(2),
            block: vec![],
            history: vec![],
        },
    );
    phone
        .store()
        .put_state(&TowelState {
            player_id: "aaron".to_string(),
            strikes_issued: 0,
            clubs,
            updated_at: Timestamp::parse(TAKEN).expect("an instant"),
        })
        .expect("the ladder seeded");
    let counted = phone.store_and_count(TowelFlag::Contacted, Some(-2.0));
    assert_eq!(window_in(2), Some(2.5));
    assert_eq!(
        counted.window_line.as_deref(),
        Some("Inside 2.5 in behind the ball")
    );
    let outside = phone.store_and_count(TowelFlag::Contacted, Some(-3.0));
    assert_eq!(
        outside.window_line.as_deref(),
        Some("Outside 2.5 in behind the ball")
    );
    assert!(!phone.powder_dir().exists());
}
