//! Profile compares two named windows: each side's blend, topic grades, carry and offline
//! dispersion, and the changes, withheld when either side is short of the floor that number
//! already uses. [M55 P11]
//!
//! Photos are the six captures `profile.rs` reads, copied with a unique trailing byte so the
//! store does not treat a second feed as a duplicate. Boxes stay the capture's.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use app::api::profile::{profile_club_compare, profile_compare, NamedWindow, ProfileCompareView};
use app::api::record::{record_photo, PhotoIn, RecordStatus};
use app::api::setup::{create_golfer, get_state, init_state, set_state, Handedness};
use feedback::profile_rules::{compare_withheld, share_change_line};
use tempfile::TempDir;

const INSTALL: &str = "a1b2";
const NOW: &str = "2026-11-13T09:00:05-05:00";
const OFFSET: i64 = -300;
const CAPTURES: [&str; 6] = [
    "IMG_2889",
    "IMG_2891",
    "IMG_2892",
    "IMG_2893",
    "IMG_2894",
    "2026-10-07-1",
];

struct Phone {
    dir: TempDir,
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
            Handedness::Right,
            NOW.to_string(),
        )
        .expect("a golfer");
        let mut state = get_state(root.clone());
        state.player_id = Some("aaron".to_string());
        state.club = Some("7i".to_string());
        set_state(root.clone(), state).expect("a state set_state takes");
        Phone { dir, root }
    }

    fn feed_at(&self, id: &str, captured_at: &str) {
        let n = PHOTOS.fetch_add(1, Ordering::Relaxed);
        let tmp = self.dir.path().join("tmp");
        fs::create_dir_all(&tmp).expect("tmp");
        let to = tmp.join(format!("{id}-{n}.jpg"));
        let mut bytes =
            fs::read(spike().join("captures").join(format!("{id}.jpg"))).expect("a capture");
        bytes.push(n as u8);
        fs::write(&to, bytes).expect("a unique photo");
        let boxes = spike().join("boxes/C0/raw").join(format!("{id}.json"));
        let outcome = record_photo(PhotoIn {
            root: self.root.clone(),
            path: to.display().to_string(),
            boxes_json: fs::read_to_string(boxes).expect("the capture's boxes"),
            captured_at: captured_at.to_string(),
            now: captured_at.to_string(),
            challenge_call: None,
        })
        .expect("a recorded photo");
        assert_ne!(outcome.status, RecordStatus::Failed, "{id}");
        assert_ne!(outcome.status, RecordStatus::Duplicate, "{id} {n}");
    }

    fn feed_n(&self, n: usize, day: &str, hour: u32) {
        for i in 0..n {
            let id = CAPTURES[i % CAPTURES.len()];
            self.feed_at(id, &format!("{day}T{hour:02}:{i:02}:00-05:00"));
        }
    }

    fn club_compare(&self, left: NamedWindow, right: NamedWindow) -> ProfileCompareView {
        profile_club_compare(
            self.root.clone(),
            "aaron".into(),
            "7i".into(),
            left,
            right,
            NOW.into(),
            OFFSET,
        )
        .unwrap_or_else(|refused| panic!("{refused}"))
    }

    fn player_compare(&self, left: NamedWindow, right: NamedWindow) -> ProfileCompareView {
        profile_compare(
            self.root.clone(),
            "aaron".into(),
            left,
            right,
            NOW.into(),
            OFFSET,
        )
        .unwrap_or_else(|refused| panic!("{refused}"))
    }
}

fn spike() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vision-ocr")
}

/// Yesterday's ten and today's ten: both sides clear the floor, and the comparison states
/// blend, topic grades, carry and offline. [M55 P11]
#[test]
fn profile_compare_pins_a_comparison() {
    let phone = Phone::new();
    phone.feed_n(10, "2026-11-12", 18);
    phone.feed_n(10, "2026-11-13", 8);

    let view = phone.club_compare(NamedWindow::AllTime, NamedWindow::ThisDay);
    assert_eq!(view.left_window, "All time");
    assert_eq!(view.right_window, "This day");
    assert_eq!(view.club.as_deref(), Some("7i"));
    assert_eq!(view.withheld, None);
    assert!(view.blend.left.is_some(), "all time grades a blend");
    assert!(view.blend.right.is_some(), "this day grades a blend");
    assert!(view.blend.change.is_some());
    assert!(view.blend.change_line.is_some());
    assert!(
        view.topics.iter().any(|topic| topic.left.is_some()),
        "at least one topic is graded: {:#?}",
        view.topics
    );
    let carry = view
        .carry
        .as_ref()
        .expect("a club comparison carries carry");
    assert!(carry.left.is_some(), "all time has a carry spread");
    assert!(carry.right.is_some(), "this day has a carry spread");
    assert!(carry.change.is_some());
    let offline = view
        .offline
        .as_ref()
        .expect("a club comparison carries offline");
    assert!(offline.left.is_some(), "all time has an offline spread");
    assert!(offline.right.is_some(), "this day has an offline spread");
    assert!(offline.change.is_some());

    let player = phone.player_compare(NamedWindow::AllTime, NamedWindow::ThisDay);
    assert_eq!(player.club, None);
    assert_eq!(player.withheld, None);
    assert!(player.blend.left.is_some());
    assert!(player.blend.right.is_some());
    assert!(player.carry.is_none(), "carry scales with the club");
    assert!(player.offline.is_none());
}

/// The same window twice is allowed, and every change is zero. [M55 P11]
#[test]
fn profile_compare_same_window_twice() {
    let phone = Phone::new();
    phone.feed_n(10, "2026-11-13", 8);

    let view = phone.club_compare(NamedWindow::ThisDay, NamedWindow::ThisDay);
    assert_eq!(view.left_window, "This day");
    assert_eq!(view.right_window, "This day");
    assert_eq!(view.withheld, None);
    assert_eq!(view.blend.left, view.blend.right);
    assert_eq!(view.blend.change, Some(0.0));
    assert_eq!(
        view.blend.change_line.as_deref(),
        Some(
            share_change_line("Blend", view.blend.left.unwrap(), view.blend.right.unwrap())
                .as_str()
        )
    );
    assert_eq!(
        view.blend.change_line.as_deref(),
        Some("Blend is unchanged.")
    );
    for topic in &view.topics {
        if topic.change.is_some() {
            assert_eq!(topic.change, Some(0.0), "{}", topic.name);
        }
    }
    let carry = view.carry.as_ref().expect("carry");
    assert_eq!(carry.change, Some(0.0));
    assert_eq!(
        carry.change_line.as_deref(),
        Some("Carry spread is unchanged.")
    );
    let offline = view.offline.as_ref().expect("offline");
    assert_eq!(offline.change, Some(0.0));
    assert_eq!(
        offline.change_line.as_deref(),
        Some("Offline spread is unchanged.")
    );

    let all = phone.club_compare(NamedWindow::AllTime, NamedWindow::AllTime);
    assert_eq!(all.blend.change, Some(0.0));
}

/// Nine shots today withhold the comparison and name This day. Last week still has yesterday's
/// ten, so only the short side is named. [M55 P11]
#[test]
fn profile_compare_withhold_names_the_short_side() {
    let phone = Phone::new();
    phone.feed_n(10, "2026-11-12", 18);
    phone.feed_n(9, "2026-11-13", 8);

    let view = phone.club_compare(NamedWindow::LastWeek, NamedWindow::ThisDay);
    assert_eq!(view.left_window, "Last week");
    assert_eq!(view.right_window, "This day");
    assert_eq!(
        view.withheld.as_deref(),
        compare_withheld(("Last week", 19), ("This day", 9)).as_deref()
    );
    assert_eq!(
        view.withheld.as_deref(),
        Some("This day has 9 shots; the comparison needs 10.")
    );
    assert!(view.blend.left.is_some(), "last week has yesterday's ten");
    assert_eq!(view.blend.right, None);
    assert_eq!(view.blend.change, None);
    let carry = view.carry.as_ref().expect("carry");
    assert!(carry.left.is_some());
    assert_eq!(carry.right, None);
    assert_eq!(carry.change, None);

    let player = phone.player_compare(NamedWindow::LastWeek, NamedWindow::ThisDay);
    assert_eq!(
        player.withheld.as_deref(),
        Some("This day has 9 shots; the comparison needs 10.")
    );
}
