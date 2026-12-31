//! `powder_clubs`, `start_powder`, `fresh_powder_baseline`, `powder_progress` and
//! `powder_category_progress`, driven as Dart drives them, against a scratch data root [M44 P12].
//!
//! Every photo is stood in, through `app::powder::record_powder_photo_with`, as in
//! `powder_record.rs`: a tiny raw file and a reader that answers what the test says. What is pinned
//! is what the facade adds over the record path: the bag as the picker lists it, a club opened and
//! restarted, and the progress views' words and diagram, whose shares are worked by hand.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use app::api::powder::{
    declare_no_divot, fresh_powder_baseline, pick_divot, powder_category_progress,
    powder_category_progress_for_window, powder_clubs, powder_progress, powder_progress_for_window,
    start_powder, PowderBar, PowderClubRow, PowderClubView, PowderHistoryRow, PowderIn,
    PowderOutcome, PowderProgressView, PowderStage as StageView, PowderStatus, PowderView,
    StripSpan, StripView,
};
use app::api::profile::NamedWindow;
use app::api::setup::{create_golfer, init_state, set_bag_slot, Handedness as Hand};
use app::powder::{
    record_powder_photo_with, Reading, SeenDivot, Strip, DIAGRAM_AFTER_IN, DIAGRAM_BEFORE_IN,
    PENDING_DIR,
};
use app::Dirs;
use contracts::club::ClubId;
use contracts::powder::{PowderClubState, PowderNotRead, PowderStage, PowderStrike, WINDOWS_IN};
use contracts::Timestamp;
use feedback::drill_rules::NO_LEVEL_YET;
use feedback::powder_rules::{
    ESTIMATE_NOTE, GUESSTIMATE_NOTE, LINE_LABEL, NOT_OFFERED, TARGET_SIDE,
};
use impact::Frame;
use storage::drill_store::PowderStore;
use tempfile::TempDir;

const INSTALL: &str = "a1b2";
const NOW: &str = "2026-11-14T09:30:00-05:00";
const LATER: &str = "2026-11-14T10:15:00-05:00";

/// The stood-in strip, `powder_record.rs`' own: 40 pixels across with the line 8 in from the left,
/// at 8 pixels an inch. Only a pick reads it here, so a tap at a quarter of the way across is a
/// quarter inch after the line, and at half way 1.5 in.
const STRIP_W: usize = 40;
const STRIP_H: usize = 16;
const LINE_X: f64 = 8.0;
const PX_PER_IN: f64 = 8.0;

/// Ten baseline starts, each divot ending 2.0 in after its start, so none ends past the diagram's
/// least span: the 1.5 in window holds five and the 1.0 in window one, so the club starts at its
/// fifth level, 1.5 in (index 4).
const BASELINE: [f64; 10] = [0.5, 1.2, 1.4, 1.5, 1.3, 3.5, 3.5, 3.5, 3.5, 3.5];

/// A ladder block at 1.5 in with seven inside, which moves the club in to 1.0 in (index 5).
const SEVEN_IN: [f64; 10] = [0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 2.5, 2.5, 2.5];

/// A scratch data root with an install id, a golfer and a bag, as setup leaves it.
struct Phone {
    _dir: TempDir,
    root: String,
}

static PHOTOS: AtomicUsize = AtomicUsize::new(0);

impl Phone {
    fn new(hand: Hand, bag: &[&str]) -> Phone {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let root = dir.path().join("processed").display().to_string();
        init_state(root.clone(), INSTALL.to_string()).expect("an install id");
        create_golfer(root.clone(), "Aaron".to_string(), hand, NOW.to_string()).expect("a golfer");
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

    /// One stood-in photo of `club`, taken at `taken`: the reader answers `reading`.
    fn photo_at(&self, club: &str, taken: &str, reading: Reading) -> PowderOutcome {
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
            captured_at: taken.into(),
            now: NOW.into(),
            toward: None,
        };
        record_powder_photo_with(
            photo,
            &mut |_: &Frame, _: Option<&[u8]>, _: Option<[f64; 2]>| reading.clone(),
        )
        .unwrap_or_else(|refused| panic!("{refused}"))
    }

    fn photo(&self, club: &str, reading: Reading) -> PowderOutcome {
        self.photo_at(club, NOW, reading)
    }

    /// One read divot per start, each ending 2.0 in after it. Answers the last card.
    fn divots(&self, club: &str, starts: &[f64]) -> PowderOutcome {
        let mut last = None;
        for &start in starts {
            last = Some(self.photo(club, read(&[(start, start + 2.0)])));
        }
        last.expect("at least one start")
    }

    fn start(&self, club: &str) -> Result<PowderView, String> {
        start_powder(self.root.clone(), "aaron".into(), club.into(), NOW.into())
    }

    fn fresh(&self, club: &str) -> Result<PowderView, String> {
        fresh_powder_baseline(self.root.clone(), "aaron".into(), club.into(), LATER.into())
    }

    fn clubs(&self) -> Vec<PowderClubView> {
        powder_clubs(self.root.clone(), "aaron".into()).expect("the clubs")
    }

    fn club_view(&self, club: &str) -> PowderProgressView {
        powder_progress(self.root.clone(), "aaron".into(), club.into()).expect("a club's view")
    }

    fn club_window(&self, club: &str, window: NamedWindow) -> PowderProgressView {
        powder_progress_for_window(
            self.root.clone(),
            "aaron".into(),
            club.into(),
            window,
            NOW.into(),
            -300,
        )
        .expect("a club's windowed view")
    }

    fn category_view(&self, category: &str) -> PowderProgressView {
        powder_category_progress(self.root.clone(), "aaron".into(), category.into())
            .expect("a category's view")
    }

    fn category_window(&self, category: &str, window: NamedWindow) -> PowderProgressView {
        powder_category_progress_for_window(
            self.root.clone(),
            "aaron".into(),
            category.into(),
            window,
            NOW.into(),
            -300,
        )
        .expect("a category's windowed view")
    }

    fn store(&self) -> PowderStore {
        PowderStore::open_powder(&self.root, "aaron").expect("a powder store")
    }

    fn club(&self, club: ClubId) -> PowderClubState {
        self.store()
            .state()
            .expect("a readable state")
            .expect("a stored state")
            .clubs[&club]
            .clone()
    }

    fn strikes(&self) -> Vec<PowderStrike> {
        self.store()
            .all_strikes()
            .expect("readable strikes")
            .strikes
    }

    /// Everything the drill has written, by path, to show that a call changed none of it.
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

fn read(divots: &[(f64, f64)]) -> Reading {
    Reading::Read {
        strip: strip(),
        new_line: false,
        divots: divots
            .iter()
            .map(|&(start_in, end_in)| SeenDivot { start_in, end_in })
            .collect(),
    }
}

fn needs_pick() -> Reading {
    Reading::NeedsPick { strip: strip() }
}

fn refused(reason: PowderNotRead, cut: bool) -> Reading {
    Reading::NotRead {
        reason,
        strip: cut.then(strip),
    }
}

/// Inches from the line across a diagram from `from` to `to` inches, worked by hand.
fn across(from: f64, to: f64, inches: f64) -> f64 {
    (inches - from) / (to - from)
}

/// Inches across the diagram's least span, -2 to 6 in, which every divot here but one stays inside.
fn least(inches: f64) -> f64 {
    across(-2.0, 6.0, inches)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

/// What the worked cases take as given: C5's table and this phase's diagram.
#[test]
fn the_worked_cases_premise_c5s_table_and_the_diagrams_least_span() {
    assert_eq!(WINDOWS_IN, [4.0, 3.0, 2.5, 2.0, 1.5, 1.0]);
    assert_eq!((DIAGRAM_BEFORE_IN, DIAGRAM_AFTER_IN), (2.0, 6.0));
}

// --- The clubs ------------------------------------------------------------------------------------

/// The bag in bag order, the driver and the putter listed and not offered (D9), and a club listed
/// as started only once a strike is stored, then at its level once its baseline is judged.
#[test]
fn powder_clubs_lists_the_bag_with_the_driver_and_the_putter_not_offered() {
    let phone = Phone::new(Hand::Right, &["putter", "7i", "driver", "3w", "pw"]);
    let offered = |club: &str, category: &str, name: &str| PowderClubView {
        club: club.into(),
        category: category.into(),
        category_name: name.into(),
        can_start: true,
        stage: None,
        stage_name: None,
        line: NO_LEVEL_YET.into(),
    };
    let not_offered = |club: &str, name: &str| PowderClubView {
        club: club.into(),
        category: club.into(),
        category_name: name.into(),
        can_start: false,
        stage: None,
        stage_name: None,
        line: NOT_OFFERED.into(),
    };
    let fresh = vec![
        not_offered("driver", "Driver"),
        offered("3w", "wood", "Fairway woods"),
        offered("7i", "mid_iron", "Mid irons"),
        offered("pw", "wedge", "Wedges"),
        not_offered("putter", "Putter"),
    ];
    assert_eq!(phone.clubs(), fresh);

    phone.start("7i").expect("the 7 iron opens");
    assert_eq!(phone.clubs(), fresh, "opening a club writes nothing");

    phone.divots("7i", &[1.0]);
    assert_eq!(
        phone.clubs()[2],
        PowderClubView {
            stage: Some(StageView::Baseline),
            stage_name: Some("Baseline".into()),
            ..offered("7i", "mid_iron", "Mid irons")
        }
    );
    phone.divots("7i", &BASELINE[1..]);
    assert_eq!(
        phone.clubs()[2],
        PowderClubView {
            stage: Some(StageView::Ladder),
            stage_name: Some("Ladder".into()),
            line: "Level 5 of 6: 1.5 in".into(),
            ..offered("7i", "mid_iron", "Mid irons")
        }
    );
    assert_eq!(phone.clubs()[4], not_offered("putter", "Putter"));

    for club in ["driver", "putter"] {
        let wanted = format!("{NOT_OFFERED} ({club}).");
        assert_eq!(phone.start(club), Err(wanted.clone()), "{club}");
        assert_eq!(phone.fresh(club), Err(wanted), "{club}");
    }

    let no_bag = Phone::new(Hand::Right, &[]);
    assert_eq!(no_bag.clubs(), Vec::new());
}

// --- Opening a club -------------------------------------------------------------------------------

/// A club with no drill opens at the start of its baseline with nothing written, and resumes where
/// it stands: its block so far, then its level and the window its next strike is judged against.
#[test]
fn start_powder_opens_a_club_at_its_baseline_and_resumes_it_where_it_stands() {
    let phone = Phone::new(Hand::Right, &["7i"]);
    let opened = phone.start("7i").expect("the 7 iron opens");
    assert_eq!(
        opened,
        PowderView {
            club: "7i".into(),
            stage: StageView::Baseline,
            stage_name: "Baseline".into(),
            level_line: NO_LEVEL_YET.into(),
            window_line: None,
            block_line: "Baseline: 0 of 10".into(),
        }
    );
    assert!(!phone.store().state_path().exists(), "nothing is written");
    assert_eq!(phone.written(), Vec::new());

    phone.divots("7i", &BASELINE[..3]);
    let before = phone.written();
    assert_eq!(phone.start("7i").unwrap().block_line, "Baseline: 3 of 10");
    assert_eq!(phone.written(), before, "resuming writes nothing");

    phone.divots("7i", &BASELINE[3..]);
    phone.divots("7i", &[0.5, 2.5]);
    assert_eq!(
        phone.start("7i").unwrap(),
        PowderView {
            club: "7i".into(),
            stage: StageView::Ladder,
            stage_name: "Ladder".into(),
            level_line: "Level 5 of 6: 1.5 in".into(),
            window_line: Some(
                "Window: the divot starts between the line and 1.5 in after it".into()
            ),
            block_line: "Block: 2 of 10, 1 inside".into(),
        }
    );

    let refusal = |result: Result<PowderView, String>| result.expect_err("refused");
    assert!(refusal(start_powder(
        phone.root.clone(),
        "nobody".into(),
        "7i".into(),
        NOW.into()
    ))
    .contains("is not on this phone"));
    assert!(refusal(phone.start("7x")).contains("7x"));
    assert!(refusal(start_powder(
        phone.root.clone(),
        "aaron".into(),
        "7i".into(),
        "2026-11-14T09:30:00".into()
    ))
    .contains("2026-11-14T09:30:00"));
}

// --- The fresh baseline ---------------------------------------------------------------------------

/// The golfer's restart from the ladder (C6): the block in progress abandoned and never judged, its
/// strikes kept, the level kept until the new baseline's tenth sets the next, and the line where it
/// was. Nothing of the tape's is written.
#[test]
fn a_fresh_baseline_abandons_the_block_and_keeps_the_level_until_its_tenth() {
    let phone = Phone::new(Hand::Right, &["7i"]);
    phone.divots("7i", &BASELINE);
    phone.divots("7i", &[0.5, 0.5, 2.5]);
    let abandoned: Vec<String> = phone.club(ClubId::SevenIron).block;
    assert_eq!(abandoned.len(), 3);
    let line = phone.store().state().unwrap().unwrap().line;

    let view = phone.fresh("7i").expect("a fresh baseline");
    assert_eq!(
        view,
        PowderView {
            club: "7i".into(),
            stage: StageView::Baseline,
            stage_name: "Baseline".into(),
            level_line: "Level 5 of 6: 1.5 in".into(),
            window_line: None,
            block_line: "Baseline: 0 of 10".into(),
        }
    );
    let club = phone.club(ClubId::SevenIron);
    assert_eq!(
        (club.stage, club.level, club.block.len(), club.history.len()),
        (PowderStage::Baseline, Some(4), 0, 1)
    );
    let state = phone.store().state().unwrap().unwrap();
    assert_eq!(state.updated_at, Timestamp::parse(LATER).unwrap());
    assert_eq!(state.line, line, "the line is the drill's, and stays");
    assert_eq!(
        phone.strikes().len(),
        13,
        "the abandoned strikes stay stored"
    );

    // The new baseline is hit with no window and sets the level from its own ten.
    let card = phone.photo("7i", read(&[(0.5, 2.5)]));
    assert_eq!(
        card.strikes[0].verdict, None,
        "a baseline strike has no window"
    );
    phone.divots("7i", &[0.5; 9]);
    let club = phone.club(ClubId::SevenIron);
    assert_eq!((club.stage, club.level), (PowderStage::Ladder, Some(5)));
    let judged = &club.history[1];
    assert_eq!((judged.from, judged.to), (Some(4), Some(5)));
    assert_eq!(judged.block.len(), 10);
    for id in &abandoned {
        assert!(
            club.history.iter().all(|entry| !entry.block.contains(id)),
            "{id} was abandoned, and is never judged"
        );
    }
    assert!(!Path::new(&phone.root).join("drills/aaron/impact").exists());
}

/// A strike waiting for the golfer is stored as it stands by the restart, so that no pick or "No
/// divot" lands it in the new baseline: from the baseline the stage and window do not move, so the
/// resolve's own check would not catch it (the plan's P11 finding 4).
#[test]
fn a_fresh_baseline_stores_a_waiting_strike_and_leaves_nothing_to_resolve() {
    let phone = Phone::new(Hand::Right, &["7i"]);
    phone.divots("7i", &BASELINE[..2]);
    let waiting = phone.photo("7i", needs_pick());
    assert_eq!(waiting.status, PowderStatus::NeedsPick);
    let id = waiting.pending_id.expect("a strike waits");

    phone.fresh("7i").expect("a fresh baseline");
    let stored = phone
        .strikes()
        .into_iter()
        .find(|strike| strike.strike_id == id)
        .expect("the waiting strike is stored");
    assert_eq!(stored.not_read, Some(PowderNotRead::NotPicked));
    assert!(phone.store().crop_path(&id).exists(), "with its strip");
    assert_eq!(phone.club(ClubId::SevenIron).block, Vec::<String>::new());
    let picked = pick_divot(phone.root.clone(), id.clone(), 0.25, 0.5, LATER.into());
    assert_eq!(picked, Err(format!("no strike is waiting under '{id}'")));

    let nothing_new = phone.photo("7i", refused(PowderNotRead::NoNewDivot, true));
    assert_eq!(nothing_new.status, PowderStatus::NoNewDivot);
    let id = nothing_new.pending_id.expect("a strike waits");
    phone.fresh("7i").expect("a fresh baseline");
    let stored = phone
        .strikes()
        .into_iter()
        .find(|strike| strike.strike_id == id)
        .expect("the waiting strike is stored");
    assert_eq!(stored.not_read, Some(PowderNotRead::NoNewDivot));
    let declared = declare_no_divot(phone.root.clone(), id.clone(), LATER.into());
    assert_eq!(declared, Err(format!("no strike is waiting under '{id}'")));
    assert_eq!(
        phone
            .written()
            .iter()
            .filter(|(path, _)| path.starts_with(Dirs::of(&phone.root).app.join(PENDING_DIR)))
            .count(),
        0
    );
}

/// A restart with nothing to abandon leaves the state as it was: a club with no drill state still
/// has none, and one whose baseline has counted nothing keeps its `state.json` byte for byte.
#[test]
fn a_fresh_baseline_with_nothing_to_abandon_writes_nothing() {
    let phone = Phone::new(Hand::Right, &["7i"]);
    assert_eq!(phone.fresh("7i").unwrap().block_line, "Baseline: 0 of 10");
    assert_eq!(phone.written(), Vec::new());

    phone.photo("7i", refused(PowderNotRead::NoLine, false));
    let before = phone.written();
    assert_eq!(phone.fresh("7i").unwrap().block_line, "Baseline: 0 of 10");
    assert_eq!(phone.written(), before);
}

// --- The progress views ---------------------------------------------------------------------------

/// One club's diagram worked by hand: a read divot and a picked one each a bar with a dot at its
/// estimated low point, a "No divot" and a photo not read with no bar, across the diagram's least
/// span, -2 to 6 in, where the line is a quarter of the way across. Viewing writes nothing.
#[test]
fn a_club_view_draws_each_divot_across_the_diagram_worked_by_hand() {
    let phone = Phone::new(Hand::Right, &["7i"]);
    phone.photo("7i", read(&[(1.0, 3.5)]));
    let nothing_new = phone.photo("7i", refused(PowderNotRead::NoNewDivot, true));
    declare_no_divot(
        phone.root.clone(),
        nothing_new.pending_id.unwrap(),
        NOW.into(),
    )
    .expect("No divot");
    phone.photo("7i", refused(PowderNotRead::NoLine, false));
    let waiting = phone.photo("7i", needs_pick());
    // A quarter of the way across the stood-in strip is 0.25 in after the line, half way 1.5 in.
    pick_divot(
        phone.root.clone(),
        waiting.pending_id.unwrap(),
        0.25,
        0.5,
        NOW.into(),
    )
    .expect("a pick");

    let before = phone.written();
    let view = phone.club_view("7i");
    assert_eq!(phone.written(), before, "a view writes nothing");
    assert_eq!(
        view,
        PowderProgressView {
            title: "7i".into(),
            strip: StripView {
                line_at: 0.25,
                window: None,
                line_label: LINE_LABEL.into(),
                target_side: TARGET_SIDE.into(),
            },
            window_line: None,
            level_line: Some(NO_LEVEL_YET.into()),
            bars: vec![
                // 1.0 to 3.5 in: (1 + 2) / 8 to (3.5 + 2) / 8, its middle 2.25 in at 4.25 / 8.
                PowderBar {
                    strike_id: "a1b2-1".into(),
                    stage: StageView::Baseline,
                    bar: StripSpan {
                        from: 0.375,
                        to: 0.6875,
                    },
                    low_point_at: 0.53125,
                },
                // 0.25 to 1.5 in, its middle 0.875 in.
                PowderBar {
                    strike_id: "a1b2-4".into(),
                    stage: StageView::Baseline,
                    bar: StripSpan {
                        from: 0.28125,
                        to: 0.4375,
                    },
                    low_point_at: 0.359375,
                },
            ],
            guesstimate_note: Some(GUESSTIMATE_NOTE.into()),
            estimate_note: Some(ESTIMATE_NOTE.into()),
            history: Vec::new(),
            clubs: Vec::new(),
            record_note: None,
        }
    );
}

/// A divot past the least span widens the diagram to hold it rather than being clipped: a fat start
/// at 3.0 in before the line and an end 9.0 in after it span 12 in, the line at a quarter.
#[test]
fn the_diagram_widens_to_hold_a_fat_start_and_a_long_divot() {
    let phone = Phone::new(Hand::Right, &["7i"]);
    phone.photo("7i", read(&[(-3.0, 9.0), (1.0, 3.0)]));
    let view = phone.club_view("7i");
    assert_eq!(view.strip.line_at, 0.25);
    assert_eq!(
        view.bars
            .iter()
            .map(|bar| (bar.bar, bar.low_point_at))
            .collect::<Vec<_>>(),
        [
            (StripSpan { from: 0.0, to: 1.0 }, 0.5),
            (
                StripSpan {
                    from: across(-3.0, 9.0, 1.0),
                    to: across(-3.0, 9.0, 3.0)
                },
                across(-3.0, 9.0, 2.0)
            ),
        ]
    );
}

/// A club with a level draws its window as a band after the line and names it, and lists each
/// judged baseline and block by its windows. In a fresh baseline the band is still the level's, as
/// the level line is.
#[test]
fn a_club_with_a_level_draws_its_window_and_lists_its_history() {
    let phone = Phone::new(Hand::Right, &["7i"]);
    phone.divots("7i", &BASELINE);
    phone.divots("7i", &SEVEN_IN);
    phone.fresh("7i").expect("a fresh baseline");

    let view = phone.club_view("7i");
    assert_eq!(view.title, "7i");
    assert_eq!(view.level_line.as_deref(), Some("Level 6 of 6: 1.0 in"));
    assert_eq!(
        view.window_line.as_deref(),
        Some("Window: the divot starts between the line and 1.0 in after it")
    );
    assert_eq!(
        view.strip.window,
        Some(StripSpan {
            from: 0.25,
            to: 0.375
        })
    );
    assert_eq!(
        view.history,
        [
            PowderHistoryRow {
                date: "2026-11-14".into(),
                stage: Some("Baseline".into()),
                from: "no level".into(),
                to: "1.5 in".into(),
            },
            PowderHistoryRow {
                date: "2026-11-14".into(),
                stage: Some("Ladder".into()),
                from: "1.5 in".into(),
                to: "1.0 in".into(),
            },
        ]
    );
    let starts: Vec<f64> = BASELINE.iter().chain(&SEVEN_IN).copied().collect();
    assert_eq!(view.bars.len(), starts.len());
    for (n, (bar, start)) in view.bars.iter().zip(&starts).enumerate() {
        assert_eq!(bar.strike_id, format!("a1b2-{}", n + 1));
        let stage = if n < 10 {
            StageView::Baseline
        } else {
            StageView::Ladder
        };
        assert_eq!(bar.stage, stage, "strike {n}");
        assert!(close(bar.bar.from, least(*start)), "strike {n}");
        assert!(close(bar.bar.to, least(start + 2.0)), "strike {n}");
        assert!(close(bar.low_point_at, least(start + 1.0)), "strike {n}");
    }
    assert_eq!(view.clubs, Vec::new());
}

/// A club with no strikes shows the line alone, with no note about inches it does not show.
#[test]
fn a_club_with_no_divot_shows_the_line_alone() {
    let phone = Phone::new(Hand::Right, &["7i"]);
    let empty = phone.club_view("7i");
    phone.photo("7i", refused(PowderNotRead::NoScale, false));
    let unread = phone.club_view("7i");
    for view in [empty, unread] {
        assert_eq!(view.strip.line_at, 0.25);
        assert_eq!(view.bars, Vec::new());
        assert_eq!((view.guesstimate_note, view.estimate_note), (None, None));
        assert_eq!(view.level_line.as_deref(), Some(NO_LEVEL_YET));
        assert_eq!(view.history, Vec::new());
    }
}

/// A category pools its clubs' divots in the order their photos were taken, not the order they were
/// stored (a pick is stored when it is made, after another club's photo), and lists each of its
/// clubs with a drill, in bag order. A club of another category is in neither.
#[test]
fn a_category_pools_its_clubs_divots_in_photo_order_and_lists_each_clubs_level() {
    let phone = Phone::new(Hand::Right, &["6i", "7i", "8i"]);
    let waiting = phone.photo_at("7i", "2026-11-14T09:01:00-05:00", needs_pick());
    phone.photo_at("6i", "2026-11-14T09:02:00-05:00", read(&[(1.0, 3.0)]));
    pick_divot(
        phone.root.clone(),
        waiting.pending_id.clone().unwrap(),
        0.25,
        0.5,
        NOW.into(),
    )
    .expect("a pick");
    phone.photo_at("8i", "2026-11-14T09:03:00-05:00", read(&[(2.0, 4.0)]));
    let stored: Vec<String> = phone
        .strikes()
        .into_iter()
        .map(|strike| strike.strike_id)
        .collect();
    assert_eq!(stored, ["a1b2-2", "a1b2-1", "a1b2-3"], "store order");

    let view = phone.category_view("mid_iron");
    assert_eq!(view.title, "Mid irons");
    assert_eq!(
        view.bars
            .iter()
            .map(|bar| bar.strike_id.as_str())
            .collect::<Vec<_>>(),
        ["a1b2-1", "a1b2-2"],
        "photo order"
    );
    assert_eq!(
        view.bars[0].bar,
        StripSpan {
            from: 0.28125,
            to: 0.4375
        }
    );
    assert_eq!(
        (view.strip.window, view.window_line, view.level_line),
        (None, None, None)
    );
    assert_eq!(view.history, Vec::new());
    assert_eq!(
        view.clubs,
        [
            PowderClubRow {
                club: "6i".into(),
                stage_name: "Baseline".into(),
                level_line: NO_LEVEL_YET.into(),
            },
            PowderClubRow {
                club: "7i".into(),
                stage_name: "Baseline".into(),
                level_line: NO_LEVEL_YET.into(),
            },
        ]
    );
    assert_eq!(view.guesstimate_note.as_deref(), Some(GUESSTIMATE_NOTE));

    let short = phone.category_view("short_iron");
    assert_eq!(
        short
            .bars
            .iter()
            .map(|bar| bar.strike_id.as_str())
            .collect::<Vec<_>>(),
        ["a1b2-3"]
    );
    assert_eq!(
        phone.club_view("7i").bars.len(),
        1,
        "a club's view is its own"
    );
}

/// The strip is turned target-right whichever hand took the photo (C10), so a left-handed golfer's
/// view is drawn as a right-hander's: no side swaps.
#[test]
fn a_left_handed_golfers_view_is_drawn_as_a_right_handers() {
    let views: Vec<PowderProgressView> = [Hand::Right, Hand::Left]
        .into_iter()
        .map(|hand| {
            let phone = Phone::new(hand, &["7i"]);
            phone.photo("7i", read(&[(-0.5, 2.5), (1.0, 3.0)]));
            phone.club_view("7i")
        })
        .collect();
    assert_eq!(views[0], views[1]);
    assert_eq!(views[1].strip.target_side, TARGET_SIDE);
}

/// A line of the record that cannot be read is left out of both views and named.
#[test]
fn a_view_says_when_the_record_held_a_line_it_could_not_read() {
    let phone = Phone::new(Hand::Right, &["7i"]);
    phone.divots("7i", &[1.0, 2.0]);
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(phone.store().strikes_path())
        .unwrap();
    writeln!(file, "{{\"strike_id\": \"a1b2-9").unwrap();
    let view = phone.club_view("7i");
    assert_eq!(view.bars.len(), 2);
    assert_eq!(
        view.record_note.as_deref(),
        Some("1 line of the drill's record could not be read and is left out.")
    );
    assert_eq!(
        phone.category_view("mid_iron").record_note,
        view.record_note
    );
}

/// A club or category the drill does not offer, a category that is not one, a golfer not on the
/// phone, and a state that cannot be read, each refused, and the state never written over.
#[test]
fn a_view_is_refused_where_the_drill_is_not_offered_or_the_record_cannot_be_read() {
    let phone = Phone::new(Hand::Right, &["7i"]);
    let refusal = |result: Result<PowderProgressView, String>| result.expect_err("refused");
    for club in ["driver", "putter"] {
        assert_eq!(
            refusal(powder_progress(
                phone.root.clone(),
                "aaron".into(),
                club.into()
            )),
            format!("{NOT_OFFERED} ({club}).")
        );
    }
    for category in ["driver", "putter", "all"] {
        assert_eq!(
            refusal(powder_category_progress(
                phone.root.clone(),
                "aaron".into(),
                category.into()
            )),
            format!("{NOT_OFFERED} ({category}).")
        );
    }
    assert_eq!(
        refusal(powder_category_progress(
            phone.root.clone(),
            "aaron".into(),
            "irons".into()
        )),
        "'irons' is not a club category"
    );
    for result in [
        powder_progress(phone.root.clone(), "nobody".into(), "7i".into()),
        powder_category_progress(phone.root.clone(), "nobody".into(), "mid_iron".into()),
    ] {
        assert!(refusal(result).contains("is not on this phone"));
    }

    phone.divots("7i", &[1.0]);
    let state = phone.store().state_path();
    fs::write(&state, "{ not json").unwrap();
    for result in [
        powder_progress(phone.root.clone(), "aaron".into(), "7i".into()),
        powder_category_progress(phone.root.clone(), "aaron".into(), "mid_iron".into()),
    ] {
        assert!(refusal(result).starts_with("The drill's record on this phone cannot be read"));
    }
    assert!(powder_clubs(phone.root.clone(), "aaron".into()).is_err());
    assert!(phone.start("7i").is_err());
    assert!(phone.fresh("7i").is_err());
    assert_eq!(fs::read(&state).unwrap(), b"{ not json");
}

/// A divot outside This day is off the diagram; All time matches today's view. The progress view
/// never carried a baseline count, so All time matches exactly. The window, the level line and the
/// judged history stay current, because the ladder still scores the baseline. [M55 P8]
#[test]
fn powder_progress_this_day_drops_a_divot_outside_and_all_time_keeps_it() {
    let phone = Phone::new(Hand::Right, &["7i"]);
    phone.photo_at("7i", "2026-11-13T18:00:00-05:00", read(&[(1.0, 3.0)]));
    for (n, &start) in BASELINE.iter().enumerate() {
        phone.photo_at(
            "7i",
            &format!("2026-11-14T08:{:02}:00-05:00", n + 1),
            read(&[(start, start + 2.0)]),
        );
    }

    let all_time = phone.club_view("7i");
    assert_eq!(all_time.bars.len(), 11);
    assert_eq!(all_time.history.len(), 1);

    let named_all = phone.club_window("7i", NamedWindow::AllTime);
    assert_eq!(named_all, all_time, "All time is today's powder_progress");

    let today = phone.club_window("7i", NamedWindow::ThisDay);
    assert_eq!(today.bars.len(), 10, "yesterday is not a This day bar");
    assert!(
        today.bars.iter().all(|bar| bar.strike_id != "a1b2-1"),
        "yesterday's divot is off the diagram"
    );
    assert_eq!(
        today.level_line, all_time.level_line,
        "the ladder still scores the baseline"
    );
    assert_eq!(today.window_line, all_time.window_line);
    assert_eq!(today.history, all_time.history);
}

/// A category window pools only divots inside it. All time matches today's category view. Each
/// club's level row stays current, because the ladder still scores the baseline. [M55 P9]
#[test]
fn powder_progress_category_this_day_pools_only_divots_inside_and_all_time_keeps_them() {
    let phone = Phone::new(Hand::Right, &["6i", "7i"]);
    phone.photo_at("7i", "2026-11-13T18:00:00-05:00", read(&[(1.0, 3.0)]));
    for n in 1..10 {
        let club = if n % 2 == 0 { "7i" } else { "6i" };
        phone.photo_at(
            club,
            &format!("2026-11-14T08:{:02}:00-05:00", n),
            read(&[(1.0, 3.0)]),
        );
    }

    let all_time = phone.category_view("mid_iron");
    assert_eq!(all_time.bars.len(), 10);

    let named_all = phone.category_window("mid_iron", NamedWindow::AllTime);
    assert_eq!(
        named_all, all_time,
        "All time is today's powder_category_progress"
    );

    let today = phone.category_window("mid_iron", NamedWindow::ThisDay);
    assert_eq!(today.bars.len(), 9, "yesterday is not a This day bar");
    assert!(
        today.bars.iter().all(|bar| bar.strike_id != "a1b2-1"),
        "yesterday's divot is off the diagram"
    );
    assert_eq!(
        today.clubs, all_time.clubs,
        "each club's level row stays current"
    );
}
