//! `store_towel_clip`, driven as Dart drives it: a file under `tmp/towel/`, a flag in and the
//! strike's sentence out, against a scratch data root [M54 P14].
//!
//! What is pinned is the store Record keeps: the three flags write the strike and the clip bytes,
//! the club's level stays, inches survive only when the strike accepts them, and an id the file
//! already holds is the store's refusal, with the clip it already had left in place. The sentence
//! is `flag_sentence`. No block is judged.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::api::setup::{create_golfer, init_state, Handedness as Hand};
use app::api::towel::{
    rewrite_towel_strike, store_towel_clip, towel_clip_path, TowelClipIn, TowelFlag, TowelRewrite,
    TowelSource, TowelStored,
};
use contracts::club::{category_of, ClubId};
use contracts::drill::{strike_id, LevelEntry};
use contracts::low_point::TOWEL_READER_VERSION;
use contracts::towel::{
    TowelClubState, TowelFlag as StoredFlag, TowelSource as StoredSource, TowelStage, TowelState,
    TowelStrike,
};
use contracts::Timestamp;
use feedback::powder_rules::NOT_OFFERED;
use feedback::towel_rules::flag_sentence;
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

    /// The 7 iron already on its ladder, so a store can be seen to leave that level.
    fn seed_ladder(&self) -> TowelClubState {
        let club = TowelClubState {
            stage: TowelStage::Ladder,
            level: Some(2),
            block: vec!["a1b2-3".to_string()],
            history: vec![LevelEntry {
                at: Timestamp::parse(TAKEN).expect("an instant"),
                from: Some(0),
                to: Some(2),
                block: vec!["a1b2-1".to_string(), "a1b2-2".to_string()],
            }],
        };
        let mut clubs = BTreeMap::new();
        clubs.insert(ClubId::SevenIron, club.clone());
        self.store()
            .put_state(&TowelState {
                player_id: "aaron".to_string(),
                strikes_issued: 4,
                clubs,
                updated_at: Timestamp::parse(TAKEN).expect("an instant"),
            })
            .expect("the ladder seeded");
        club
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

    fn record(
        &self,
        flag: TowelFlag,
        low_point_in: Option<f64>,
        source: TowelSource,
        bytes: &[u8],
    ) -> Result<TowelStored, String> {
        let path = self.clip(bytes);
        store_towel_clip(TowelClipIn {
            root: self.root.clone(),
            player_id: "aaron".to_string(),
            club: "7i".to_string(),
            flag,
            low_point_in,
            source,
            clip_path: path,
            captured_at: TAKEN.to_string(),
            now: NOW.to_string(),
        })
    }

    fn stored(&self, id: &str) -> TowelStrike {
        self.store()
            .all_strikes()
            .expect("strikes read")
            .strikes
            .into_iter()
            .find(|strike| strike.strike_id == id)
            .unwrap_or_else(|| panic!("no strike {id}"))
    }
}

/// The three flags each write a strike and the clip's own bytes, and the 7 iron's level, block
/// and history stay. The sentence is the flag's.
#[test]
fn towel_record_stores_a_flag_and_leaves_the_level() {
    let phone = Phone::new();
    let ladder = phone.seed_ladder();
    let cases = [
        (
            TowelFlag::Contacted,
            Some(-1.5),
            TowelSource::Golfer,
            &b"contact"[..],
            StoredFlag::Contacted,
            StoredSource::Golfer,
        ),
        (
            TowelFlag::Cleared,
            Some(0.5),
            TowelSource::Reader,
            &b"clear"[..],
            StoredFlag::Cleared,
            StoredSource::Reader,
        ),
        (
            TowelFlag::Unclear,
            None,
            TowelSource::Golfer,
            &b"whole take, not a trim"[..],
            StoredFlag::Unclear,
            StoredSource::Golfer,
        ),
    ];
    for (n, (flag, inches, source, bytes, stored_flag, stored_source)) in
        cases.into_iter().enumerate()
    {
        let outcome = phone
            .record(flag, inches, source, bytes)
            .unwrap_or_else(|refused| panic!("{refused}"));
        let strike = phone.stored(&outcome.strike_id);
        assert_eq!(outcome.strike_id, strike_id(INSTALL, 5 + n as i64));
        assert_eq!(outcome.sentence, flag_sentence(&strike));
        assert_eq!(outcome.flag, flag);
        assert_eq!(outcome.low_point_in, inches);
        assert_eq!(strike.flag, stored_flag);
        assert_eq!(strike.source, stored_source);
        assert_eq!(strike.low_point_in, inches);
        assert_eq!(strike.club, ClubId::SevenIron);
        assert_eq!(strike.category, category_of(ClubId::SevenIron));
        assert_eq!(strike.reader_version, TOWEL_READER_VERSION);
        assert_eq!(strike.player_id, "aaron");
        assert_eq!(
            phone
                .store()
                .clip(&strike.strike_id)
                .expect("the clip reads"),
            Some(bytes.to_vec()),
            "the stored clip is the file's bytes"
        );
        let state = phone.state().expect("the counter was written");
        assert_eq!(state.strikes_issued, 5 + n as i64);
        assert_eq!(
            state.clubs.get(&ClubId::SevenIron),
            Some(&ladder),
            "the level, the block and the history stay"
        );
    }
}

/// A first clip writes the counter and no club, so a level is not invented for one that had none.
#[test]
fn towel_record_writes_no_level_for_a_club_that_had_none() {
    let phone = Phone::new();
    assert!(phone.state().is_none(), "nothing stored yet");
    let outcome = phone
        .record(TowelFlag::Cleared, None, TowelSource::Golfer, b"no level")
        .unwrap_or_else(|refused| panic!("{refused}"));
    assert_eq!(
        outcome.sentence,
        flag_sentence(&phone.stored(&outcome.strike_id))
    );
    assert_eq!(outcome.low_point_in, None);
    let state = phone.state().expect("the counter");
    assert_eq!(state.strikes_issued, 1);
    assert!(
        state.clubs.is_empty(),
        "a club with no ladder is not given one: {state:?}"
    );
}

/// Inches are kept when the flag allows them, and a number it does not allow stores nothing.
#[test]
fn towel_record_keeps_inches_only_when_the_flag_allows_them() {
    let phone = Phone::new();
    let ladder = phone.seed_ladder();
    let kept = [
        (TowelFlag::Contacted, None),
        (TowelFlag::Cleared, None),
        (TowelFlag::Contacted, Some(-0.25)),
        (TowelFlag::Cleared, Some(2.0)),
    ];
    for (flag, inches) in kept {
        let outcome = phone
            .record(flag, inches, TowelSource::Golfer, b"kept")
            .unwrap_or_else(|refused| panic!("{flag:?} {inches:?}: {refused}"));
        assert_eq!(outcome.low_point_in, inches);
        assert_eq!(phone.stored(&outcome.strike_id).low_point_in, inches);
    }

    let before = phone.state().expect("the stores so far");
    let refused = [
        (TowelFlag::Contacted, Some(1.0)),
        (TowelFlag::Contacted, Some(0.0)),
        (TowelFlag::Cleared, Some(-1.0)),
        (TowelFlag::Cleared, Some(0.0)),
        (TowelFlag::Unclear, Some(0.5)),
        (TowelFlag::Cleared, Some(f64::NAN)),
        (TowelFlag::Contacted, Some(f64::INFINITY)),
    ];
    for (flag, inches) in refused {
        let path = phone.clip(b"still here");
        let error = store_towel_clip(TowelClipIn {
            root: phone.root.clone(),
            player_id: "aaron".to_string(),
            club: "7i".to_string(),
            flag,
            low_point_in: inches,
            source: TowelSource::Golfer,
            clip_path: path.clone(),
            captured_at: TAKEN.to_string(),
            now: NOW.to_string(),
        })
        .expect_err("inches the flag does not allow");
        assert!(
            error.contains("low_point_in"),
            "{flag:?} {inches:?}: {error}"
        );
        assert!(
            fs::read(&path).is_ok(),
            "a refusal leaves the recorder's file"
        );
        assert_eq!(phone.state().as_ref(), Some(&before), "{flag:?} wrote");
        assert_eq!(
            phone.state().unwrap().clubs.get(&ClubId::SevenIron),
            Some(&ladder)
        );
    }
}

/// An id the file already holds is the store's refusal, and the clip already stored is not replaced.
#[test]
fn towel_record_refuses_a_strike_id_it_already_holds() {
    let phone = Phone::new();
    let ladder = phone.seed_ladder();
    let id = strike_id(INSTALL, 5);
    phone
        .store()
        .append_strike(&TowelStrike {
            strike_id: id.clone(),
            player_id: "aaron".to_string(),
            club: ClubId::SevenIron,
            category: category_of(ClubId::SevenIron),
            captured_at: Timestamp::parse(TAKEN).expect("an instant"),
            flag: StoredFlag::Cleared,
            low_point_in: None,
            source: StoredSource::Golfer,
            reader_version: TOWEL_READER_VERSION,
        })
        .expect("the id is already held");
    phone
        .store()
        .put_clip(&id, b"the clip already there")
        .expect("its clip");
    let before = phone.state().expect("the seeded ladder");

    let path = phone.clip(b"a second file");
    let error = store_towel_clip(TowelClipIn {
        root: phone.root.clone(),
        player_id: "aaron".to_string(),
        club: "7i".to_string(),
        flag: TowelFlag::Contacted,
        low_point_in: Some(-1.0),
        source: TowelSource::Golfer,
        clip_path: path,
        captured_at: TAKEN.to_string(),
        now: NOW.to_string(),
    })
    .expect_err("the same id");
    assert!(
        error.contains("already stored"),
        "the store's own refusal: {error}"
    );
    assert_eq!(phone.state().as_ref(), Some(&before));
    assert_eq!(
        phone.state().unwrap().clubs.get(&ClubId::SevenIron),
        Some(&ladder)
    );
    assert_eq!(
        phone.store().clip(&id).expect("the clip reads"),
        Some(b"the clip already there".to_vec()),
        "put_clip was not called, so the clip stays"
    );
    assert_eq!(phone.store().all_strikes().unwrap().strikes.len(), 1);
}

/// The driver and the putter are not offered, and nothing is written for one.
#[test]
fn towel_record_refuses_a_club_the_drill_does_not_offer() {
    let phone = Phone::new();
    for club in [ClubId::Driver, ClubId::Putter] {
        let path = phone.clip(b"not offered");
        let error = store_towel_clip(TowelClipIn {
            root: phone.root.clone(),
            player_id: "aaron".to_string(),
            club: club.as_str().to_string(),
            flag: TowelFlag::Cleared,
            low_point_in: None,
            source: TowelSource::Golfer,
            clip_path: path,
            captured_at: TAKEN.to_string(),
            now: NOW.to_string(),
        })
        .expect_err("not offered");
        assert!(error.contains(NOT_OFFERED), "{club}: {error}");
    }
    assert!(phone.state().is_none());
    assert!(phone.store().all_strikes().unwrap().strikes.is_empty());
}

/// A file that is not the recorder's `tmp/towel/<name>.mp4` is refused, and so is one that is not there.
#[test]
fn towel_record_refuses_a_clip_that_is_not_under_tmp_towel() {
    let phone = Phone::new();
    let elsewhere = phone._dir.path().join("elsewhere.mp4");
    fs::write(&elsewhere, b"no").unwrap();
    let missing = phone
        ._dir
        .path()
        .join("tmp")
        .join("towel")
        .join("missing.mp4");
    for path in [elsewhere, missing, PathBuf::from("/tmp/towel/../nope.mp4")] {
        let error = store_towel_clip(TowelClipIn {
            root: phone.root.clone(),
            player_id: "aaron".to_string(),
            club: "7i".to_string(),
            flag: TowelFlag::Unclear,
            low_point_in: None,
            source: TowelSource::Golfer,
            clip_path: path.display().to_string(),
            captured_at: TAKEN.to_string(),
            now: NOW.to_string(),
        })
        .expect_err("not the recorder's file");
        assert!(
            error.contains("tmp/towel/") || error.contains("could not read"),
            "{path:?}: {error}"
        );
    }
    assert!(phone.state().is_none());
}

/// Changing a flag rewrites that line. The clip stays, the level stays, and a second store of the
/// id is still refused. Inches the new flag does not allow write nothing.
#[test]
fn towel_record_rewrites_a_flag_and_leaves_the_clip() {
    let phone = Phone::new();
    let ladder = phone.seed_ladder();
    let outcome = phone
        .record(
            TowelFlag::Contacted,
            Some(-1.5),
            TowelSource::Reader,
            b"the clip",
        )
        .unwrap_or_else(|refused| panic!("{refused}"));
    let id = outcome.strike_id.clone();
    let played = towel_clip_path(phone.root.clone(), "aaron".to_string(), id.clone())
        .unwrap_or_else(|refused| panic!("{refused}"));
    assert!(
        played.ends_with(&format!("clips/{id}.mp4")),
        "playback is the stored clip: {played}"
    );
    assert!(
        !played.contains("tmp/towel"),
        "the scratch file is not the clip: {played}"
    );
    assert_eq!(
        fs::read(&played).expect("the clip file"),
        b"the clip",
        "the path is the file that was stored"
    );

    let before = phone.state().expect("the counter");
    let rewritten = rewrite_towel_strike(TowelRewrite {
        root: phone.root.clone(),
        player_id: "aaron".to_string(),
        strike_id: id.clone(),
        flag: TowelFlag::Cleared,
        low_point_in: Some(0.5),
    })
    .unwrap_or_else(|refused| panic!("{refused}"));
    let strike = phone.stored(&id);
    assert_eq!(rewritten.strike_id, id);
    assert_eq!(rewritten.flag, TowelFlag::Cleared);
    assert_eq!(rewritten.low_point_in, Some(0.5));
    assert_eq!(rewritten.sentence, flag_sentence(&strike));
    assert_eq!(strike.flag, StoredFlag::Cleared);
    assert_eq!(strike.low_point_in, Some(0.5));
    assert_eq!(
        strike.source,
        StoredSource::Golfer,
        "a change is the golfer's"
    );
    assert_eq!(strike.reader_version, TOWEL_READER_VERSION);
    assert_eq!(strike.club, ClubId::SevenIron);
    assert_eq!(phone.store().all_strikes().unwrap().strikes.len(), 1);
    assert_eq!(
        phone.state().as_ref(),
        Some(&before),
        "the ladder is not written"
    );
    assert_eq!(
        phone.state().unwrap().clubs.get(&ClubId::SevenIron),
        Some(&ladder)
    );
    assert_eq!(
        phone.store().clip(&id).expect("the clip reads"),
        Some(b"the clip".to_vec()),
        "put_clip was not called"
    );
    assert_eq!(
        towel_clip_path(phone.root.clone(), "aaron".to_string(), id.clone()).unwrap(),
        played
    );

    let strikes = fs::read(phone.store().strikes_path()).expect("the lines");
    let error = rewrite_towel_strike(TowelRewrite {
        root: phone.root.clone(),
        player_id: "aaron".to_string(),
        strike_id: id.clone(),
        flag: TowelFlag::Unclear,
        low_point_in: Some(0.5),
    })
    .expect_err("unclear holds no inches");
    assert!(error.contains("low_point_in"), "{error}");
    assert_eq!(fs::read(phone.store().strikes_path()).unwrap(), strikes);
    assert_eq!(phone.stored(&id).flag, StoredFlag::Cleared);

    let missing = rewrite_towel_strike(TowelRewrite {
        root: phone.root.clone(),
        player_id: "aaron".to_string(),
        strike_id: "a1b2-99".to_string(),
        flag: TowelFlag::Cleared,
        low_point_in: None,
    })
    .expect_err("no such strike");
    assert!(missing.contains("not stored"), "{missing}");
    assert_eq!(phone.store().all_strikes().unwrap().strikes.len(), 1);
    assert_eq!(phone.store().clip(&id).unwrap(), Some(b"the clip".to_vec()));
}
