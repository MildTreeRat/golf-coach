//! `store_towel_clip` judged by `impact::towel::read_towel`: a synthetic clip's frames pack in,
//! the reader's flag out, against a scratch data root [M54 P23].
//!
//! What is pinned is D1 on the store: a contacted clip stores the reader's flag and inches,
//! source reader, and the current version; replacing that flag stores source golfer and leaves
//! the version; an unclear clip stores no flag until the review answers it. Record still does
//! not move the ladder. Continuous treats a sure stored flag as P17's sure result, which is
//! what `TowelStored.flag` answers here.

use std::collections::BTreeMap;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::api::setup::{create_golfer, init_state, Handedness as Hand};
use app::api::towel::{
    rewrite_towel_strike, store_towel_clip, TowelClipIn, TowelFlag, TowelRewrite, TowelSource,
    TowelStored,
};
use contracts::club::ClubId;
use contracts::drill::{strike_id, LevelEntry};
use contracts::low_point::TOWEL_READER_VERSION;
use contracts::towel::{
    TowelClubState, TowelFlag as StoredFlag, TowelSource as StoredSource, TowelStage, TowelState,
    TowelStrike,
};
use contracts::Timestamp;
use impact::towel::BALL_DIAMETER_IN;
use impact::Frame;
use storage::drill_store::TowelStore;
use tempfile::TempDir;

const INSTALL: &str = "a1b2";
const TAKEN: &str = "2026-11-14T09:00:00-05:00";
const NOW: &str = "2026-11-14T09:00:05-05:00";

static CLIPS: AtomicUsize = AtomicUsize::new(0);

const WIDTH: usize = 640;
const HEIGHT: usize = 360;
const MAT: [u8; 3] = [36, 92, 42];
const BALL_RGB: [u8; 3] = [250, 250, 250];
const TOWEL_RGB: [u8; 3] = [196, 42, 42];
const CLUB_RGB: [u8; 3] = [176, 176, 176];
const D: f64 = 40.0;
const BALL: [f64; 2] = [400.0, 280.0];
const TOWEL_BEHIND_IN: f64 = 3.0;
const TOWEL_WIDTH_IN: f64 = 2.0;
const TOWEL_HEIGHT_IN: f64 = 0.40;
const CLUB_LENGTH: f64 = 56.0;
const CLUB_WIDTH: f64 = 12.0;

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

    /// The recorder's file plus the frames pack the reader judges: `tmp/towel/<name>.mp4` and
    /// `<name>.frames`. The walk still passes Unclear; the store fills the flag from the pack.
    fn clip(&self, frames: &[Frame]) -> String {
        let n = CLIPS.fetch_add(1, Ordering::Relaxed);
        let dir = self._dir.path().join("tmp").join("towel");
        fs::create_dir_all(&dir).expect("tmp/towel");
        let path = dir.join(format!("clip-{n}.mp4"));
        fs::write(&path, b"h264-placeholder").expect("a clip");
        fs::write(path.with_extension("frames"), pack(frames)).expect("the frames pack");
        path.display().to_string()
    }

    fn record(&self, frames: &[Frame]) -> Result<TowelStored, String> {
        let path = self.clip(frames);
        store_towel_clip(TowelClipIn {
            root: self.root.clone(),
            player_id: "aaron".to_string(),
            club: "7i".to_string(),
            flag: TowelFlag::Unclear,
            low_point_in: None,
            source: TowelSource::Golfer,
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

fn pack(frames: &[Frame]) -> Vec<u8> {
    let width = frames.first().map(|frame| frame.width).unwrap_or(0) as u32;
    let height = frames.first().map(|frame| frame.height).unwrap_or(0) as u32;
    let mut out = b"TOWELFRM".to_vec();
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.extend_from_slice(&(frames.len() as u32).to_le_bytes());
    for frame in frames {
        out.extend_from_slice(&frame.rgb);
    }
    out
}

fn px_per_in() -> f64 {
    D / BALL_DIAMETER_IN
}

fn px(inches: f64) -> f64 {
    inches * px_per_in()
}

fn field() -> Frame {
    Frame {
        width: WIDTH,
        height: HEIGHT,
        rgb: MAT.repeat(WIDTH * HEIGHT),
    }
}

fn set(frame: &mut Frame, x: usize, y: usize, rgb: [u8; 3]) {
    let at = (y * frame.width + x) * 3;
    frame.rgb[at..at + 3].copy_from_slice(&rgb);
}

fn paint(
    frame: &mut Frame,
    center: [f64; 2],
    reach: f64,
    rgb: [u8; 3],
    inside: impl Fn(f64, f64) -> bool,
) {
    let span = |c: f64, limit: usize| {
        let low = (c - reach).floor().max(0.0) as usize;
        let high = ((c + reach).ceil().max(0.0) as usize).min(limit);
        low..high
    };
    for y in span(center[1], frame.height) {
        for x in span(center[0], frame.width) {
            if inside(x as f64 + 0.5 - center[0], y as f64 + 0.5 - center[1]) {
                set(frame, x, y, rgb);
            }
        }
    }
}

fn draw_ball(frame: &mut Frame, center: [f64; 2]) {
    let radius = D / 2.0;
    paint(frame, center, radius + 1.0, BALL_RGB, |dx, dy| {
        dx * dx + dy * dy <= radius * radius
    });
}

fn draw_towel(frame: &mut Frame, center: [f64; 2]) {
    let half_w = px(TOWEL_WIDTH_IN) / 2.0;
    let half_h = px(TOWEL_HEIGHT_IN) / 2.0;
    paint(frame, center, half_w + half_h + 1.0, TOWEL_RGB, |dx, dy| {
        dx.abs() <= half_w && dy.abs() <= half_h
    });
}

fn draw_club(frame: &mut Frame, center: [f64; 2]) {
    paint(
        frame,
        center,
        (CLUB_LENGTH + CLUB_WIDTH) / 2.0 + 1.0,
        CLUB_RGB,
        |dx, dy| dx.abs() <= CLUB_LENGTH / 2.0 && dy.abs() <= CLUB_WIDTH / 2.0,
    );
}

fn ground_y() -> f64 {
    BALL[1] + D / 2.0
}

fn towel_center() -> [f64; 2] {
    [
        BALL[0] - px(TOWEL_BEHIND_IN),
        ground_y() - px(TOWEL_HEIGHT_IN) / 2.0,
    ]
}

fn scene(with_ball: bool, with_towel: bool, club: Option<[f64; 2]>) -> Frame {
    let mut frame = field();
    if with_towel {
        draw_towel(&mut frame, towel_center());
    }
    if with_ball {
        draw_ball(&mut frame, BALL);
    }
    if let Some(club) = club {
        draw_club(&mut frame, club);
    }
    frame
}

fn club_on_towel() -> [f64; 2] {
    let towel = towel_center();
    [towel[0], towel[1] - CLUB_WIDTH / 2.0]
}

fn club_on_ball() -> [f64; 2] {
    [BALL[0], BALL[1] - D / 2.0 - CLUB_WIDTH / 2.0]
}

fn club_high() -> [f64; 2] {
    [BALL[0] - px(1.0), 80.0]
}

fn contacted() -> [Frame; 3] {
    [
        scene(true, true, Some(club_high())),
        scene(true, true, Some(club_on_towel())),
        scene(true, true, Some(club_on_towel())),
    ]
}

fn cleared() -> [Frame; 3] {
    [
        scene(true, true, Some(club_high())),
        scene(true, true, Some(club_on_ball())),
        scene(true, true, Some(club_on_ball())),
    ]
}

fn no_ball() -> [Frame; 1] {
    [scene(false, true, Some(club_on_towel()))]
}

/// A synthetic contacted clip stores the reader's flag and inches, source reader, current version.
/// The walk passed Unclear; the store filled the flag. The ladder stays.
#[test]
fn towel_read_stores_a_contacted_clip_as_the_reader() {
    let phone = Phone::new();
    let ladder = phone.seed_ladder();
    let outcome = phone
        .record(&contacted())
        .unwrap_or_else(|refused| panic!("{refused}"));
    let strike = phone.stored(&outcome.strike_id);
    assert_eq!(outcome.strike_id, strike_id(INSTALL, 5));
    assert_eq!(outcome.flag, TowelFlag::Contacted);
    let inches = outcome
        .low_point_in
        .expect("the drawn ball scales the contact");
    assert!(inches < 0.0, "a towel hit is behind the ball, got {inches}");
    assert_eq!(strike.flag, StoredFlag::Contacted);
    assert_eq!(strike.low_point_in, Some(inches));
    assert_eq!(strike.source, StoredSource::Reader);
    assert_eq!(strike.reader_version, TOWEL_READER_VERSION);
    assert_eq!(TOWEL_READER_VERSION, 2);
    let state = phone.state().expect("the counter");
    assert_eq!(state.strikes_issued, 5);
    assert_eq!(
        state.clubs.get(&ClubId::SevenIron),
        Some(&ladder),
        "Record still does not move the ladder"
    );
}

/// A sure stored flag is what continuous treats as P17's sure result. A clear is sure, inches blank.
#[test]
fn towel_read_stores_a_cleared_clip_as_the_sure_result() {
    let phone = Phone::new();
    let outcome = phone
        .record(&cleared())
        .unwrap_or_else(|refused| panic!("{refused}"));
    assert_eq!(outcome.flag, TowelFlag::Cleared);
    assert_eq!(outcome.low_point_in, None);
    let strike = phone.stored(&outcome.strike_id);
    assert_eq!(strike.flag, StoredFlag::Cleared);
    assert_eq!(strike.source, StoredSource::Reader);
    assert_eq!(strike.reader_version, TOWEL_READER_VERSION);
}

/// Replacing the flag stores source golfer and leaves the version.
#[test]
fn towel_read_rewrite_is_the_golfer_and_keeps_the_version() {
    let phone = Phone::new();
    let outcome = phone
        .record(&contacted())
        .unwrap_or_else(|refused| panic!("{refused}"));
    let id = outcome.strike_id.clone();
    assert_eq!(phone.stored(&id).source, StoredSource::Reader);
    let rewritten = rewrite_towel_strike(TowelRewrite {
        root: phone.root.clone(),
        player_id: "aaron".to_string(),
        strike_id: id.clone(),
        flag: TowelFlag::Cleared,
        low_point_in: Some(0.5),
    })
    .unwrap_or_else(|refused| panic!("{refused}"));
    let strike = phone.stored(&id);
    assert_eq!(rewritten.flag, TowelFlag::Cleared);
    assert_eq!(strike.flag, StoredFlag::Cleared);
    assert_eq!(strike.source, StoredSource::Golfer);
    assert_eq!(strike.reader_version, TOWEL_READER_VERSION);
    assert_eq!(strike.low_point_in, Some(0.5));
}

/// An unclear clip stores no flag until the review answers it. Continuous treats that as the pause.
#[test]
fn towel_read_leaves_an_unclear_clip_until_the_review() {
    let phone = Phone::new();
    let outcome = phone
        .record(&no_ball())
        .unwrap_or_else(|refused| panic!("{refused}"));
    assert_eq!(outcome.flag, TowelFlag::Unclear);
    assert_eq!(outcome.low_point_in, None);
    let strike = phone.stored(&outcome.strike_id);
    assert_eq!(strike.flag, StoredFlag::Unclear);
    assert_eq!(strike.low_point_in, None);
    assert_eq!(strike.source, StoredSource::Golfer);
    assert_eq!(strike.reader_version, TOWEL_READER_VERSION);

    let rewritten = rewrite_towel_strike(TowelRewrite {
        root: phone.root.clone(),
        player_id: "aaron".to_string(),
        strike_id: outcome.strike_id.clone(),
        flag: TowelFlag::Contacted,
        low_point_in: Some(-1.5),
    })
    .unwrap_or_else(|refused| panic!("{refused}"));
    let strike = phone.stored(&outcome.strike_id);
    assert_eq!(rewritten.flag, TowelFlag::Contacted);
    assert_eq!(strike.flag, StoredFlag::Contacted);
    assert_eq!(strike.source, StoredSource::Golfer);
    assert_eq!(strike.reader_version, TOWEL_READER_VERSION);
}
