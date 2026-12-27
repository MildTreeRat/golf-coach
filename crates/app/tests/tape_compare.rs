//! Tape compares two named windows: each side's pattern spread and the change, withheld when
//! either side has fewer than 10 placed strikes aimed at centre. [M55 P7]
//!
//! Photos are stood in through `app::drill::record_tape_photo_with`, as `drill_progress.rs` does.

use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};

use analysis::drill::pattern;
use app::api::drill::{category_compare, drill_compare, TapeCompareView, TapeIn};
use app::api::profile::NamedWindow;
use app::api::setup::{create_golfer, init_state, set_bag_slot, Handedness};
use app::drill::{record_tape_photo_with, Reading};
use app::Dirs;
use contracts::drill::TapeStrike;
use feedback::drill_rules::{compare_side_line, compare_withheld, spread_change_line};
use impact::tape::{
    self, Crop, CropGrid, FoundLabel, LabelType, Orientation, TapeMark, TapeReading,
    CROP_PX_PER_MM, STRIKEPRO_IRON,
};
use impact::Frame;
use storage::drill_store::DrillStore;
use tempfile::TempDir;

const INSTALL: &str = "a1b2";
const NOW: &str = "2026-11-13T09:00:05-05:00";
const OFFSET: i64 = -300;

/// Ten baseline strikes along the heel-toe axis: a wide pattern.
const WIDE: [f64; 10] = [3.0, -4.0, 5.0, -8.5, 9.5, -11.0, 11.5, -13.0, 15.0, -20.0];

/// A tight pattern on centre.
const TIGHT: [(f64, f64); 2] = [(0.5, -0.5), (-0.5, 0.5)];

struct Phone {
    _dir: TempDir,
    root: String,
}

static PHOTOS: AtomicUsize = AtomicUsize::new(0);

impl Phone {
    fn new(bag: &[&str]) -> Phone {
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
        for club in bag {
            set_bag_slot(
                root.clone(),
                "aaron".into(),
                club.to_string(),
                None,
                NOW.into(),
            )
            .expect("a bag slot");
        }
        Phone { _dir: dir, root }
    }

    fn photo_at(&self, club: &str, captured_at: &str, at: (f64, f64)) {
        let n = PHOTOS.fetch_add(1, Ordering::Relaxed);
        let tmp = Dirs::of(&self.root).app.join("tmp");
        fs::create_dir_all(&tmp).expect("tmp");
        let raw = tmp.join(format!("photo-{n}.rgba"));
        fs::write(&raw, [200u8; 4 * 2 * 4]).expect("a raw photo");
        let input = TapeIn {
            root: self.root.clone(),
            player_id: "aaron".into(),
            club: club.into(),
            raw_path: raw.display().to_string(),
            width: 4,
            height: 2,
            captured_at: captured_at.into(),
            now: NOW.into(),
            call: None,
        };
        record_tape_photo_with(input, &mut |_: &Frame,
                                            _: Option<&Frame>,
                                            _: &LabelType,
                                            _| {
            read(at)
        })
        .unwrap_or_else(|refused| panic!("{refused}"));
    }

    fn strikes(&self) -> Vec<TapeStrike> {
        DrillStore::open(&self.root, "aaron")
            .expect("a drill store")
            .all_strikes()
            .expect("readable strikes")
            .strikes
    }

    fn compare(&self, club: &str, left: NamedWindow, right: NamedWindow) -> TapeCompareView {
        drill_compare(
            self.root.clone(),
            "aaron".into(),
            club.into(),
            left,
            right,
            NOW.into(),
            OFFSET,
        )
        .unwrap_or_else(|refused| panic!("{refused}"))
    }

    fn compare_category(
        &self,
        category: &str,
        left: NamedWindow,
        right: NamedWindow,
    ) -> TapeCompareView {
        category_compare(
            self.root.clone(),
            "aaron".into(),
            category.into(),
            left,
            right,
            NOW.into(),
            OFFSET,
        )
        .unwrap_or_else(|refused| panic!("{refused}"))
    }
}

fn found() -> FoundLabel {
    let grid = CropGrid::new(&STRIKEPRO_IRON, CROP_PX_PER_MM);
    let pixels = grid.width * grid.height;
    FoundLabel {
        corners: [[10.0, 10.0], [90.0, 10.0], [90.0, 50.0], [10.0, 50.0]],
        crop: Crop {
            grid,
            frame: Frame {
                width: grid.width,
                height: grid.height,
                rgb: vec![236; pixels * 3],
            },
            outside: vec![false; pixels],
        },
    }
}

const SIDES: Orientation = Orientation {
    toe_printed_right: false,
    top_line_printed_top: true,
};

fn read((h, v): (f64, f64)) -> Reading {
    Reading {
        outcome: tape::TapeOutcome::Read(TapeReading {
            found: found(),
            orientation: SIDES,
            new_label: false,
            marks: vec![TapeMark {
                centroid_px: [0.0, 0.0],
                offset_h_mm: h,
                offset_v_mm: v,
                area_mm2: 78.5,
            }],
        }),
        sides: Some(SIDES),
    }
}

fn spread_of(strikes: &[TapeStrike]) -> f64 {
    pattern(strikes.iter())
        .expect("ten placed strikes aimed at centre")
        .spread
}

/// Yesterday's wide pattern against today's tight one: spread drops. [M55 P7]
#[test]
fn tape_compare_pins_a_drop_in_spread() {
    let phone = Phone::new(&["7i"]);
    for n in 0..10 {
        phone.photo_at(
            "7i",
            &format!("2026-11-12T18:{:02}:00-05:00", n),
            (WIDE[n], 0.0),
        );
    }
    for n in 0..10 {
        phone.photo_at(
            "7i",
            &format!("2026-11-13T08:{:02}:00-05:00", n),
            TIGHT[n % 2],
        );
    }

    let strikes = phone.strikes();
    let tight = spread_of(&strikes[10..]);
    let all_spread = spread_of(&strikes);
    assert!(
        tight < all_spread,
        "today is tighter than all time: {tight} vs {all_spread}"
    );

    // All time holds yesterday's wide ten and today's tight ten; This day holds today's.
    let view = phone.compare("7i", NamedWindow::AllTime, NamedWindow::ThisDay);
    assert_eq!(view.left_window, "All time");
    assert_eq!(view.right_window, "This day");
    assert_eq!(view.left_spread, Some(all_spread));
    assert_eq!(view.right_spread, Some(tight));
    assert_eq!(
        view.left_line.as_deref(),
        Some(compare_side_line("All time", all_spread).as_str())
    );
    assert_eq!(
        view.right_line.as_deref(),
        Some(compare_side_line("This day", tight).as_str())
    );
    assert_eq!(view.change, Some(tight - all_spread));
    assert!(view.change.unwrap() < 0.0, "spread dropped");
    assert_eq!(
        view.change_line.as_deref(),
        Some(spread_change_line(all_spread, tight).as_str())
    );
    assert_eq!(view.withheld, None);
}

/// The same window twice is allowed, and the change is zero. [M55 P7]
#[test]
fn tape_compare_same_window_twice() {
    let phone = Phone::new(&["7i"]);
    for n in 0..10 {
        phone.photo_at(
            "7i",
            &format!("2026-11-13T08:{:02}:00-05:00", n),
            TIGHT[n % 2],
        );
    }
    let spread = spread_of(&phone.strikes());

    let view = phone.compare("7i", NamedWindow::ThisDay, NamedWindow::ThisDay);
    assert_eq!(view.left_window, "This day");
    assert_eq!(view.right_window, "This day");
    assert_eq!(view.left_spread, Some(spread));
    assert_eq!(view.right_spread, Some(spread));
    assert_eq!(view.change, Some(0.0));
    assert_eq!(view.change_line.as_deref(), Some("Spread is unchanged."));
    assert_eq!(view.withheld, None);

    let all = phone.compare("7i", NamedWindow::AllTime, NamedWindow::AllTime);
    assert_eq!(all.change, Some(0.0));
    assert_eq!(all.left_spread, Some(spread));
}

/// Nine placed strikes today withhold the comparison and name This day. Last week still has
/// yesterday's ten, so only the short side is named. [M55 P7]
#[test]
fn tape_compare_withhold_names_the_short_side() {
    let phone = Phone::new(&["7i"]);
    for n in 0..10 {
        phone.photo_at(
            "7i",
            &format!("2026-11-12T18:{:02}:00-05:00", n),
            (WIDE[n], 0.0),
        );
    }
    for n in 0..9 {
        phone.photo_at(
            "7i",
            &format!("2026-11-13T08:{:02}:00-05:00", n),
            TIGHT[n % 2],
        );
    }

    let view = phone.compare("7i", NamedWindow::LastWeek, NamedWindow::ThisDay);
    assert_eq!(view.left_window, "Last week");
    assert_eq!(view.right_window, "This day");
    assert!(view.left_spread.is_some(), "last week has yesterday's ten");
    assert_eq!(view.right_spread, None);
    assert_eq!(view.change, None);
    assert_eq!(view.change_line, None);
    assert_eq!(
        view.withheld.as_deref(),
        compare_withheld(("Last week", 19), ("This day", 9)).as_deref()
    );
    assert_eq!(
        view.withheld.as_deref(),
        Some("This day has 9 placed strikes aimed at centre; the comparison needs 10.")
    );
}

/// A category comparison pools both clubs' strikes inside each window. [M55 P7]
#[test]
fn tape_compare_category_pools_strikes_inside_each_window() {
    let phone = Phone::new(&["6i", "7i"]);
    for n in 0..10 {
        let club = if n % 2 == 0 { "7i" } else { "6i" };
        phone.photo_at(
            club,
            &format!("2026-11-12T18:{:02}:00-05:00", n),
            (WIDE[n], 0.0),
        );
    }
    for n in 0..10 {
        let club = if n % 2 == 0 { "7i" } else { "6i" };
        phone.photo_at(
            club,
            &format!("2026-11-13T08:{:02}:00-05:00", n),
            TIGHT[n % 2],
        );
    }

    let view = phone.compare_category("mid_iron", NamedWindow::AllTime, NamedWindow::ThisDay);
    assert!(view.left_spread.is_some());
    assert!(view.right_spread.is_some());
    assert!(
        view.right_spread.unwrap() < view.left_spread.unwrap(),
        "today's pooled pattern is tighter"
    );
    assert_eq!(view.withheld, None);

    let short = Phone::new(&["6i", "7i"]);
    for n in 0..10 {
        let club = if n % 2 == 0 { "7i" } else { "6i" };
        short.photo_at(
            club,
            &format!("2026-11-12T18:{:02}:00-05:00", n),
            (WIDE[n], 0.0),
        );
    }
    for n in 0..9 {
        let club = if n % 2 == 0 { "7i" } else { "6i" };
        short.photo_at(
            club,
            &format!("2026-11-13T08:{:02}:00-05:00", n),
            TIGHT[n % 2],
        );
    }
    let withheld = short.compare_category("mid_iron", NamedWindow::LastWeek, NamedWindow::ThisDay);
    assert_eq!(
        withheld.withheld.as_deref(),
        Some("This day has 9 placed strikes aimed at centre; the comparison needs 10.")
    );
}
