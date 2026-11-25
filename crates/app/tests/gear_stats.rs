//! The club view's right drawer, driven as Dart drives it: a club typed in through setup or chosen
//! through the picker, its drill strikes stood in through each drill's reader seam and its shots read
//! from the spike's captures, then `club_view_stats` with the key the bag screen hands out, against
//! a scratch data root. [M45 P26]
//!
//! What the M45 plan's P26 asks for: **every existing view's output unchanged, and a club with only
//! a tape pattern answering only the impact section**. The first is the rest of `cargo test -p
//! app`, passing unedited, and here the stronger form of it: a club that never changed opens each
//! section as the tab that already builds it shows it, field for field. Then what the cut is for
//! (D12, C8): a 7 iron swapped out keeps its own strikes and shots and the new one starts with none,
//! a yes to "is this the same club?" keeps them together, and a strike before the slot was filled
//! is no club's. And C9's rules at their edges: nine strikes are no pattern, a baseline not yet
//! judged is no window, and six shots of a club are no shown spread and no grade.
//!
//! Everything read off the captures is provisional: pasted copies, as `tests/profile.rs` says.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::SystemTime;

use app::api::drill::{drill_progress, TapeIn};
use app::api::gear::{choose_club, club_view_stats, confirm_same_club, ClubStatsView};
use app::api::powder::{powder_progress, PowderIn};
use app::api::profile::{graded_profile, ClubView};
use app::api::record::{record_photo, PhotoIn, RecordStatus};
use app::api::setup::{create_golfer, get_state, init_state, set_bag_slot, set_state, Handedness};
use app::drill::{record_tape_photo_with, Reading as TapeReadingStub};
use app::powder::{record_powder_photo_with, Reading as PowderReading, SeenDivot, Strip};
use app::Dirs;
use contracts::intent::ClubCategory;
use feedback::drill_rules::level_line;
use impact::tape::{
    self, Crop, CropGrid, FoundLabel, LabelType, Orientation, TapeMark, TapeReading,
    CROP_PX_PER_MM, STRIKEPRO_IRON,
};
use impact::Frame;
use storage::drill_store::{DrillStore, PowderStore};
use tempfile::TempDir;

const INSTALL: &str = "a1b2";

/// The 7 iron is typed in at the first, swapped or chosen over at the second.
const FIRST: &str = "2026-11-13T09:00:00-05:00";
const SWAP: &str = "2026-11-13T10:00:00-05:00";

/// The hour before the bag held anything, and the two hours after each entry, when photos are taken.
const BEFORE: u32 = 8;
const UNDER_FIRST: u32 = 9;
const UNDER_SWAP: u32 = 10;

const T150: &str = "club-set-titleist-t150-2023";

/// `drill_progress.rs`' baseline along the heel-toe axis, which starts a mid iron at its third
/// level, 10 mm.
const BASELINE: [f64; 10] = [3.0, -4.0, 5.0, -8.5, 9.5, -11.0, 11.5, -13.0, 15.0, -20.0];

/// `powder_progress.rs`' baseline starts, each divot ending 2.0 in after its start.
const DIVOTS: [f64; 10] = [0.5, 1.2, 1.4, 1.5, 1.3, 3.5, 3.5, 3.5, 3.5, 3.5];

const CAPTURES: [&str; 6] = [
    "IMG_2889",
    "IMG_2891",
    "IMG_2892",
    "IMG_2893",
    "IMG_2894",
    "2026-10-07-1",
];

static PHOTOS: AtomicUsize = AtomicUsize::new(0);

/// A scratch data root with an install id and a golfer, as setup leaves it, and no bag yet.
struct Phone {
    dir: TempDir,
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
            Handedness::Right,
            FIRST.to_string(),
        )
        .expect("a golfer");
        let phone = Phone { dir, root };
        let mut state = get_state(phone.root.clone());
        state.player_id = Some("aaron".to_string());
        state.club = Some("7i".to_string());
        set_state(phone.root.clone(), state).expect("a state");
        phone
    }

    /// A club typed in at `now` with `loft`: a different loft retires the club there.
    fn typed(&self, club: &str, loft: f64, now: &str) {
        set_bag_slot(
            self.root.clone(),
            "aaron".into(),
            club.into(),
            Some(loft),
            now.into(),
        )
        .expect("a bag slot");
    }

    fn stats(&self, club: &str, recorded_at: &str) -> ClubStatsView {
        club_view_stats(
            self.root.clone(),
            "aaron".into(),
            club.into(),
            recorded_at.into(),
        )
        .unwrap_or_else(|refused| panic!("{refused}"))
    }

    /// A raw photo file the stood-in readers never look at.
    fn raw(&self) -> String {
        let n = PHOTOS.fetch_add(1, Ordering::Relaxed);
        let tmp = Dirs::of(&self.root).app.join("tmp");
        fs::create_dir_all(&tmp).expect("tmp");
        let raw = tmp.join(format!("photo-{n}.rgba"));
        fs::write(&raw, [200u8; 4 * 2 * 4]).expect("a raw photo");
        raw.display().to_string()
    }

    /// Tape photos of `club`, the `i`th landing at `at[i]` along the heel-toe axis and taken at
    /// `hour` and `i + 1` seconds.
    fn tape(&self, club: &str, hour: u32, at: &[f64]) {
        for (i, &h) in at.iter().enumerate() {
            let taken = taken(hour, i);
            let reading = tape_read(h);
            record_tape_photo_with(
                TapeIn {
                    root: self.root.clone(),
                    player_id: "aaron".into(),
                    club: club.into(),
                    raw_path: self.raw(),
                    width: 4,
                    height: 2,
                    captured_at: taken.clone(),
                    now: taken,
                    call: None,
                },
                &mut |_: &Frame, _: Option<&Frame>, _: &LabelType, _| reading.clone(),
            )
            .unwrap_or_else(|refused| panic!("{refused}"));
        }
    }

    /// Powder photos of `club`, one read divot per start, each ending 2.0 in after it.
    fn powder(&self, club: &str, hour: u32, starts: &[f64]) {
        for (i, &start) in starts.iter().enumerate() {
            let taken = taken(hour, i);
            let reading = powder_read(start);
            record_powder_photo_with(
                PowderIn {
                    root: self.root.clone(),
                    player_id: "aaron".into(),
                    club: club.into(),
                    raw_path: self.raw(),
                    width: 4,
                    height: 2,
                    captured_at: taken.clone(),
                    now: taken,
                    toward: None,
                },
                &mut |_: &Frame, _: Option<&[u8]>, _: Option<[f64; 2]>| reading.clone(),
            )
            .unwrap_or_else(|refused| panic!("{refused}"));
        }
    }

    /// The six captures as shots of the club the app is set to, taken at `hour`. `copy` tells one
    /// round of them from another: each copy is the capture with that many bytes after its end, so
    /// its digest is a photo of its own and the store keeps it as another shot.
    fn shots(&self, hour: u32, copy: usize) {
        let spike = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vision-ocr");
        let tmp = self.dir.path().join("tmp");
        fs::create_dir_all(&tmp).expect("tmp");
        for (i, id) in CAPTURES.iter().enumerate() {
            let to = tmp.join(format!("{id}-{copy}.jpg"));
            let mut bytes = fs::read(spike.join("captures").join(format!("{id}.jpg"))).unwrap();
            bytes.extend(std::iter::repeat_n(0u8, copy));
            fs::write(&to, bytes).expect("a capture");
            let boxes = spike.join("boxes/C0/raw").join(format!("{id}.json"));
            let taken = taken(hour, i + 10 * copy);
            let outcome = record_photo(PhotoIn {
                root: self.root.clone(),
                path: to.display().to_string(),
                boxes_json: fs::read_to_string(boxes).expect("the capture's boxes"),
                captured_at: taken.clone(),
                now: taken,
                challenge_call: None,
            })
            .expect("a recorded photo");
            assert!(
                matches!(outcome.status, RecordStatus::Read | RecordStatus::Flagged),
                "{id}, copy {copy}: {:?}",
                outcome.status
            );
        }
    }

    /// The Profile tab's 7 iron, over every shot of the slot.
    fn profile_seven(&self) -> Option<ClubView> {
        graded_profile(self.root.clone(), "aaron".into())
            .expect("a profile")
            .clubs
            .into_iter()
            .find(|club| club.club == "7i")
    }

    /// Every file under the data root, with its size and when it was last written.
    fn files(&self) -> Vec<(PathBuf, u64, SystemTime)> {
        fn walk(dir: &Path, into: &mut Vec<(PathBuf, u64, SystemTime)>) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for entry in entries {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, into);
                } else {
                    let meta = fs::metadata(&path).unwrap();
                    into.push((path, meta.len(), meta.modified().unwrap()));
                }
            }
        }
        let mut files = Vec::new();
        walk(Path::new(&self.root), &mut files);
        files.sort();
        files
    }
}

/// `hour` o'clock and `i + 1` seconds on the day the drills ran.
fn taken(hour: u32, i: usize) -> String {
    format!("2026-11-13T{hour:02}:00:{:02}-05:00", i + 1)
}

fn iron_label() -> FoundLabel {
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

/// One mark read `h` mm toward the toe, on a right-handed club's label stuck logo-up.
fn tape_read(h: f64) -> TapeReadingStub {
    let sides = Orientation {
        toe_printed_right: false,
        top_line_printed_top: true,
    };
    TapeReadingStub {
        outcome: tape::TapeOutcome::Read(TapeReading {
            found: iron_label(),
            orientation: sides,
            new_label: false,
            marks: vec![TapeMark {
                centroid_px: [0.0, 0.0],
                offset_h_mm: h,
                offset_v_mm: 0.0,
                area_mm2: 78.5,
            }],
        }),
        sides: Some(sides),
    }
}

/// One divot read from `start` to 2.0 in after it, on `powder_progress.rs`' stood-in strip.
fn powder_read(start: f64) -> PowderReading {
    const W: usize = 40;
    const H: usize = 16;
    PowderReading::Read {
        strip: Strip {
            frame: Frame {
                width: W,
                height: H,
                rgb: vec![10; W * H * 3],
            },
            reference: vec![11; W * H * 3],
            line_x_px: 8.0,
            px_per_in: 8.0,
        },
        new_line: false,
        divots: vec![SeenDivot {
            start_in: start,
            end_in: start + 2.0,
        }],
    }
}

fn no_section(view: &ClubStatsView) -> bool {
    view.impact.is_none()
        && view.low_point.is_none()
        && view.numbers.is_none()
        && view.grades.is_none()
}

fn tab(phone: &Phone) -> app::api::drill::ProgressView {
    drill_progress(phone.root.clone(), "aaron".into(), "7i".into()).expect("the drill tab")
}

fn powder_tab(phone: &Phone) -> app::api::powder::PowderProgressView {
    powder_progress(phone.root.clone(), "aaron".into(), "7i".into()).expect("the powder tab")
}

/// The plan's pin. Nine strikes are no pattern, so no section and no drawer (C9). The tenth draws
/// the pattern, and the drawer answers the impact section alone, which is the drill tab's view of
/// the club field for field, since the club never changed.
#[test]
fn a_club_with_only_a_tape_pattern_answers_only_the_impact_section() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.tape("7i", UNDER_FIRST, &BASELINE[..9]);
    assert!(no_section(&phone.stats("7i", FIRST)));

    phone.tape("7i", UNDER_FIRST + 1, &BASELINE[9..]);
    let view = phone.stats("7i", FIRST);
    let impact = view.impact.as_ref().expect("the impact section");
    assert!(impact.pattern.is_some());
    assert_eq!(
        (&view.low_point, &view.numbers, &view.grades),
        (&None, &None, &None),
        "{view:#?}"
    );
    assert_eq!(impact, &tab(&phone));
    assert_eq!(
        (view.club.as_str(), view.recorded_at.as_str()),
        ("7i", FIRST)
    );
}

/// C9's low-point rule: a baseline of nine divots sets no window, so no section. The tenth is
/// judged, and the section is the powder tab's view of the club, its window and history included.
#[test]
fn a_low_point_is_drawn_once_the_clubs_baseline_is_judged_and_is_the_drill_tabs() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.powder("7i", UNDER_FIRST, &DIVOTS[..9]);
    assert!(no_section(&phone.stats("7i", FIRST)));

    phone.powder("7i", UNDER_FIRST + 1, &DIVOTS[9..]);
    let view = phone.stats("7i", FIRST);
    let low_point = view.low_point.as_ref().expect("the low-point section");
    assert!(low_point.window_line.is_some());
    assert_eq!(low_point, &powder_tab(&phone));
    assert_eq!(low_point.history.len(), 1);
    assert_eq!((&view.impact, &view.numbers), (&None, &None));
}

/// D12: a 7 iron swapped for another keeps its own strikes, its own judged blocks and its own level,
/// opened from the shelf, and the new one shows only what it hit, while the drill tabs still pool
/// the slot as they always have.
#[test]
fn a_swapped_7_iron_keeps_its_own_strikes_and_the_new_one_only_what_it_hit() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.tape("7i", UNDER_FIRST, &BASELINE);
    phone.powder("7i", UNDER_FIRST, &DIVOTS);
    phone.typed("7i", 33.0, SWAP);
    let toe = [5.5, 6.5, 5.5, 6.5, 5.5, 6.5, 5.5, 6.5, 5.5, 6.5];
    phone.tape("7i", UNDER_SWAP, &toe);

    let old = phone.stats("7i", FIRST);
    let new = phone.stats("7i", SWAP);
    let tab = tab(&phone);
    let (old_impact, new_impact) = (old.impact.unwrap(), new.impact.unwrap());
    assert_eq!((old_impact.dots.len(), new_impact.dots.len()), (10, 10));
    assert_eq!(
        tab.dots.len(),
        20,
        "the drill tab pools the slot, as it always has"
    );
    assert_eq!(old_impact.history.len(), 1, "the baseline");
    assert_eq!(
        new_impact.history.len(),
        1,
        "the ladder block the new club hit"
    );
    assert_eq!(tab.history.len(), 2);
    assert_eq!(old_impact.level_line, level_line(2, ClubCategory::MidIron));
    assert_eq!(
        new_impact.level_line, tab.level_line,
        "its own block left the slot's level"
    );
    let centre = |view: &app::api::drill::ProgressView| {
        view.pattern
            .as_ref()
            .map(|pattern| pattern.centre_line.clone())
    };
    assert_ne!(centre(&old_impact), centre(&new_impact));
    assert_ne!(
        centre(&new_impact),
        centre(&tab),
        "the tab pools both clubs' strikes"
    );

    assert!(old.low_point.is_some(), "the baseline the old club hit");
    assert_eq!(new.low_point, None, "the new club has hit no divot");
}

/// The level rule (`crate::club_stats`' module doc): a club just swapped in is at no level of its
/// own until a block of its own is judged, though the slot's tab still shows the earlier club's
/// window.
#[test]
fn a_new_7_iron_has_no_window_until_a_block_of_its_own_though_the_tab_has_one() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.powder("7i", UNDER_FIRST, &DIVOTS);
    phone.typed("7i", 33.0, SWAP);
    phone.powder("7i", UNDER_SWAP, &DIVOTS[..3]);
    assert!(powder_tab(&phone).window_line.is_some());
    assert_eq!(phone.stats("7i", SWAP).low_point, None);

    phone.powder("7i", UNDER_SWAP + 1, &DIVOTS[3..]);
    let low_point = phone
        .stats("7i", SWAP)
        .low_point
        .expect("a block of its own");
    assert_eq!(low_point.bars.len(), 10);
    assert_eq!(low_point.history.len(), 1);
    assert_eq!(low_point.level_line, powder_tab(&phone).level_line);
}

/// The user's decision of 2026-11-24, as the drawer sees it: before the yes, a club chosen over the
/// typed 7 iron is a new club with nothing hit. After it, the strikes under the typed entry are the
/// club's, and either key opens the one club.
#[test]
fn a_yes_keeps_the_earlier_entrys_strikes_with_the_club() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.tape("7i", UNDER_FIRST, &BASELINE);
    choose_club(
        phone.root.clone(),
        "aaron".into(),
        "7i".into(),
        T150.into(),
        None,
        SWAP.into(),
    )
    .expect("a choice");
    let chosen = phone.files().len();
    assert!(no_section(&phone.stats("7i", SWAP)));
    assert!(phone.stats("7i", FIRST).impact.is_some());
    assert_eq!(phone.files().len(), chosen);

    confirm_same_club(
        phone.root.clone(),
        "aaron".into(),
        "7i".into(),
        FIRST.into(),
        SWAP.into(),
    )
    .expect("a yes");
    let joined = phone.stats("7i", SWAP);
    assert_eq!(joined.impact.as_ref().map(|view| view.dots.len()), Some(10));
    assert_eq!(phone.stats("7i", FIRST), joined);
    assert_eq!(joined.recorded_at, SWAP);
    assert_eq!(joined.impact.as_ref(), Some(&tab(&phone)));
}

/// A strike before the slot's first entry is no club's (C8, ADR-010 §2): the drill tab draws the
/// pattern, and the drawer draws none.
#[test]
fn a_strike_before_the_slot_was_filled_is_no_clubs() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.tape("7i", BEFORE, &BASELINE);
    assert!(tab(&phone).pattern.is_some());
    let view = phone.stats("7i", FIRST);
    assert!(no_section(&view), "{view:#?}");
}

/// C9's numbers and grades rules over the stores. Six shots of the 7 iron show every mean and no
/// spread and grade nothing, so neither section is drawn. Twelve show a spread, and the numbers
/// are the Profile tab's rows for the club. Six under each of two 7 irons are pooled by the tab
/// and by neither club (D12). provisional: pasted copies.
#[test]
fn six_shots_draw_no_numbers_and_twelve_draw_the_profile_tabs_rows() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.shots(UNDER_FIRST, 0);
    let six = phone.stats("7i", FIRST);
    assert!(no_section(&six), "{six:#?}");

    phone.shots(UNDER_FIRST, 1);
    let twelve = phone.stats("7i", FIRST);
    let club = phone.profile_seven().expect("the tab's 7 iron");
    let numbers = twelve.numbers.as_ref().expect("the numbers section");
    assert_eq!(numbers.numbers, club.numbers);
    assert_eq!(
        (numbers.n_shots, numbers.shots.as_str()),
        (12, "12 tracked shot photos")
    );
    assert!(numbers.numbers.iter().any(|row| !row.withheld));
    // Twelve copies of six photos grade one topic and list what they establish, so the grades are
    // drawn, and they are the tab's.
    let grades = twelve.grades.as_ref().expect("the grades section");
    assert!(club
        .topics
        .iter()
        .any(|topic| topic.grade.percent.is_some()));
    assert_eq!((&grades.topics, &grades.blend), (&club.topics, &club.blend));
    assert_eq!(
        (
            &grades.strengths,
            &grades.weaknesses,
            &grades.nothing_listed
        ),
        (&club.strengths, &club.weaknesses, &club.nothing_listed)
    );
    assert_eq!((grades.n_shots, &grades.no_topics), (12, &club.no_topics));

    let swapped = Phone::new();
    swapped.typed("7i", 34.0, FIRST);
    swapped.shots(UNDER_FIRST, 0);
    swapped.typed("7i", 33.0, SWAP);
    swapped.shots(UNDER_SWAP, 1);
    let pooled = swapped.profile_seven().expect("the tab's 7 iron");
    assert_eq!(pooled.n_shots, 12);
    assert!(pooled.numbers.iter().any(|row| !row.withheld));
    for key in [FIRST, SWAP] {
        let view = swapped.stats("7i", key);
        assert!(no_section(&view), "{key}: {view:#?}");
    }
}

/// The drawer reads and writes nothing, and a key the bag holds no entry for is refused, naming the
/// club and the instant, as the left drawer refuses it.
#[test]
fn the_drawer_writes_nothing_and_refuses_a_key_the_bag_does_not_hold() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.tape("7i", UNDER_FIRST, &BASELINE);
    phone.powder("7i", UNDER_FIRST, &DIVOTS);
    let before = phone.files();
    let first = phone.stats("7i", FIRST);
    assert_eq!(phone.files(), before);
    assert_eq!(phone.stats("7i", FIRST), first);

    let refused = |club: &str, at: &str| {
        club_view_stats(phone.root.clone(), "aaron".into(), club.into(), at.into())
            .expect_err("refused")
    };
    assert!(refused("7i", SWAP).contains("holds no 7i declared at"));
    assert!(refused("8i", FIRST).contains("holds no 8i declared at"));
    assert!(refused("7x", FIRST).contains("7x"));
    assert!(club_view_stats(
        phone.root.clone(),
        "nobody".into(),
        "7i".into(),
        FIRST.into()
    )
    .expect_err("no bag")
    .contains("holds no 7i"));
}

/// A drill whose record cannot be read is refused in the drill tab's words, never shown as no data.
/// A club that no label fits and the powder drill does not offer, the putter, reads neither record,
/// so the same broken file refuses nothing there.
#[test]
fn a_drill_record_that_cannot_be_read_is_refused_and_a_putter_reads_neither() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.typed("putter", 3.0, FIRST);
    phone.tape("7i", UNDER_FIRST, &BASELINE[..1]);
    phone.powder("7i", UNDER_FIRST, &DIVOTS[..1]);
    for state in [
        DrillStore::open(&phone.root, "aaron").unwrap().state_path(),
        PowderStore::open_powder(&phone.root, "aaron")
            .unwrap()
            .state_path(),
    ] {
        fs::write(state, "{ not json").unwrap();
    }
    let refused = club_view_stats(
        phone.root.clone(),
        "aaron".into(),
        "7i".into(),
        FIRST.into(),
    )
    .expect_err("refused");
    assert!(
        refused.starts_with("The drill's record on this phone cannot be read"),
        "{refused}"
    );
    assert!(no_section(&phone.stats("putter", FIRST)));
}
