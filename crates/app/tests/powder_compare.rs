//! Powder compares two named windows: each side's low-point spread and the change, withheld when
//! either side has fewer than 10 divots. [M55 P10]
//!
//! Photos are stood in through `app::powder::record_powder_photo_with`, as `powder_progress.rs`
//! does.

use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};

use analysis::powder::low_point_spread;
use app::api::powder::{powder_category_compare, powder_compare, PowderCompareView, PowderIn};
use app::api::profile::NamedWindow;
use app::api::setup::{create_golfer, init_state, set_bag_slot, Handedness};
use app::powder::{record_powder_photo_with, Reading, SeenDivot, Strip};
use app::Dirs;
use contracts::powder::PowderStrike;
use feedback::powder_rules::{compare_side_line, compare_withheld, spread_change_line};
use impact::Frame;
use storage::drill_store::PowderStore;
use tempfile::TempDir;

const INSTALL: &str = "a1b2";
const NOW: &str = "2026-11-14T09:30:00-05:00";
const OFFSET: i64 = -300;

const STRIP_W: usize = 40;
const STRIP_H: usize = 16;
const LINE_X: f64 = 8.0;
const PX_PER_IN: f64 = 8.0;

/// Ten baseline starts, each divot ending 2.0 in after it: a wide set of low points.
const WIDE: [f64; 10] = [0.5, 1.2, 1.4, 1.5, 1.3, 3.5, 3.5, 3.5, 3.5, 3.5];

/// A tight set: every divot from 1.0 to 3.0, so every low point is 2.0.
const TIGHT: (f64, f64) = (1.0, 3.0);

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

    fn photo_at(&self, club: &str, captured_at: &str, divot: (f64, f64)) {
        let tmp = Dirs::of(&self.root).app.join("tmp");
        fs::create_dir_all(&tmp).expect("tmp");
        let raw = tmp.join(format!(
            "powder-{}.rgba",
            PHOTOS.fetch_add(1, Ordering::Relaxed)
        ));
        fs::write(&raw, [200u8; 4 * 2 * 4]).expect("a raw photo");
        let photo = PowderIn {
            root: self.root.clone(),
            player_id: "aaron".into(),
            club: club.into(),
            raw_path: raw.display().to_string(),
            width: 4,
            height: 2,
            captured_at: captured_at.into(),
            now: NOW.into(),
            toward: None,
        };
        record_powder_photo_with(
            photo,
            &mut |_: &Frame, _: Option<&[u8]>, _: Option<[f64; 2]>| Reading::Read {
                strip: strip(),
                new_line: false,
                divots: vec![SeenDivot {
                    start_in: divot.0,
                    end_in: divot.1,
                }],
            },
        )
        .unwrap_or_else(|refused| panic!("{refused}"));
    }

    fn strikes(&self) -> Vec<PowderStrike> {
        PowderStore::open_powder(&self.root, "aaron")
            .expect("a powder store")
            .all_strikes()
            .expect("readable strikes")
            .strikes
    }

    fn compare(&self, club: &str, left: NamedWindow, right: NamedWindow) -> PowderCompareView {
        powder_compare(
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
    ) -> PowderCompareView {
        powder_category_compare(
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

fn strip() -> Strip {
    Strip {
        frame: Frame {
            width: STRIP_W,
            height: STRIP_H,
            rgb: vec![10; STRIP_W * STRIP_H * 3],
        },
        reference: vec![11; STRIP_W * STRIP_H * 3],
        line_x_px: LINE_X,
        px_per_in: PX_PER_IN,
    }
}

fn spread_of(strikes: &[PowderStrike]) -> f64 {
    low_point_spread(strikes.iter()).expect("ten divots")
}

/// Yesterday's wide low points against today's tight ones: spread drops. [M55 P10]
#[test]
fn powder_compare_pins_a_drop_in_spread() {
    let phone = Phone::new(&["7i"]);
    for n in 0..10 {
        phone.photo_at(
            "7i",
            &format!("2026-11-13T18:{:02}:00-05:00", n),
            (WIDE[n], WIDE[n] + 2.0),
        );
    }
    for n in 0..10 {
        phone.photo_at("7i", &format!("2026-11-14T08:{:02}:00-05:00", n), TIGHT);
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

/// The same window twice is allowed, and the change is zero. [M55 P10]
#[test]
fn powder_compare_same_window_twice() {
    let phone = Phone::new(&["7i"]);
    for n in 0..10 {
        phone.photo_at("7i", &format!("2026-11-14T08:{:02}:00-05:00", n), TIGHT);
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

/// Nine divots today withhold the comparison and name This day. Last week still has yesterday's
/// ten, so only the short side is named. [M55 P10]
#[test]
fn powder_compare_withhold_names_the_short_side() {
    let phone = Phone::new(&["7i"]);
    for n in 0..10 {
        phone.photo_at(
            "7i",
            &format!("2026-11-13T18:{:02}:00-05:00", n),
            (WIDE[n], WIDE[n] + 2.0),
        );
    }
    for n in 0..9 {
        phone.photo_at("7i", &format!("2026-11-14T08:{:02}:00-05:00", n), TIGHT);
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
        Some("This day has 9 divots; the comparison needs 10.")
    );
}

/// A category comparison pools both clubs' divots inside each window. [M55 P10]
#[test]
fn powder_compare_category_pools_divots_inside_each_window() {
    let phone = Phone::new(&["6i", "7i"]);
    for n in 0..10 {
        let club = if n % 2 == 0 { "7i" } else { "6i" };
        phone.photo_at(
            club,
            &format!("2026-11-13T18:{:02}:00-05:00", n),
            (WIDE[n], WIDE[n] + 2.0),
        );
    }
    for n in 0..10 {
        let club = if n % 2 == 0 { "7i" } else { "6i" };
        phone.photo_at(club, &format!("2026-11-14T08:{:02}:00-05:00", n), TIGHT);
    }

    let view = phone.compare_category("mid_iron", NamedWindow::AllTime, NamedWindow::ThisDay);
    assert!(view.left_spread.is_some());
    assert!(view.right_spread.is_some());
    assert!(
        view.right_spread.unwrap() < view.left_spread.unwrap(),
        "today's pooled low points are tighter"
    );
    assert_eq!(view.withheld, None);

    let short = Phone::new(&["6i", "7i"]);
    for n in 0..10 {
        let club = if n % 2 == 0 { "7i" } else { "6i" };
        short.photo_at(
            club,
            &format!("2026-11-13T18:{:02}:00-05:00", n),
            (WIDE[n], WIDE[n] + 2.0),
        );
    }
    for n in 0..9 {
        let club = if n % 2 == 0 { "7i" } else { "6i" };
        short.photo_at(club, &format!("2026-11-14T08:{:02}:00-05:00", n), TIGHT);
    }
    let withheld = short.compare_category("mid_iron", NamedWindow::LastWeek, NamedWindow::ThisDay);
    assert_eq!(
        withheld.withheld.as_deref(),
        Some("This day has 9 divots; the comparison needs 10.")
    );
}
