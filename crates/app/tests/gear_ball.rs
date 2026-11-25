//! The ball view, driven as Dart drives it: a ball chosen through the picker, a club typed in through
//! setup, shots read from the spike's captures, then `ball_view` with the `from` the bag screen hands
//! out, against a scratch data root and the database the app carries. [M45 P27]
//!
//! What the M45 plan's P27 asks for: the spec's rows and the launch numbers within the ball's
//! windows. So the pins are that the rows are the finding's, each cited to it, under the title the
//! bag screen gives the ball, with the drawing's one line where its dimple count is typical (P19's
//! finding 6); that the numbers are each physical club's over the shots it hit while the ball was in
//! play, as that club's right drawer shows them, so a shot before or after the ball is not its own
//! and two 7 irons are two clubs (D12, D13, C8); and that a `from` two balls share opens the one
//! that was played. Where a look is pinned, a pushed copy of the database stands in, since the
//! committed Pro V1 gives no colour.
//!
//! Everything read off the captures is provisional: pasted copies, as `tests/profile.rs` says.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use app::api::gear::{
    bag_scene, ball_view, choose_ball, club_view_stats, BallView, SpecSectionView,
};
use app::api::profile::graded_profile;
use app::api::record::{record_photo, PhotoIn, RecordStatus};
use app::api::setup::{create_golfer, get_state, init_state, set_bag_slot, set_state, Handedness};
use contracts::gear::{Colour, Finding};
use storage::findings::{read_bundle, GearDatabase, PUSHED_FILE};
use tempfile::TempDir;

const BUNDLED: &str = include_str!("../gear_db.json");

const INSTALL: &str = "a1b2";
const PRO_V1: &str = "ball-titleist-pro-v1-2025";

/// The 7 iron is typed in, and the white ball put in play, at the first. The second swaps the ball
/// or the 7 iron.
const FIRST: &str = "2026-11-13T09:00:00-05:00";
const SWAP: &str = "2026-11-13T10:00:00-05:00";
const EARLY: &str = "2026-11-01T09:00:00-05:00";

const UNDER_FIRST: u32 = 9;
const UNDER_SWAP: u32 = 10;

const CAPTURES: [&str; 6] = [
    "IMG_2889",
    "IMG_2891",
    "IMG_2892",
    "IMG_2893",
    "IMG_2894",
    "2026-10-07-1",
];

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
            EARLY.to_string(),
        )
        .expect("a golfer");
        let mut state = get_state(root.clone());
        state.player_id = Some("aaron".to_string());
        state.club = Some("7i".to_string());
        set_state(root.clone(), state).expect("a state");
        Phone { dir, root }
    }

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

    fn ball(&self, variant: &str, now: &str) {
        choose_ball(
            self.root.clone(),
            "aaron".into(),
            PRO_V1.into(),
            Some(variant.into()),
            now.into(),
        )
        .expect("a ball");
    }

    fn view(&self, from: &str) -> BallView {
        ball_view(self.root.clone(), "aaron".into(), from.into())
            .unwrap_or_else(|refused| panic!("{refused}"))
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
            let taken = format!("2026-11-13T{hour:02}:00:{:02}-05:00", i + 1 + 10 * copy);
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

    /// The bundled database with `edit` made to the Pro V1, pushed at the next revision so the phone
    /// reads it, or without the Pro V1 when `edit` answers false.
    fn push(&self, edit: impl Fn(&mut Finding) -> bool) {
        let database = read_bundle(BUNDLED).expect("the bundled database");
        let findings: Vec<Finding> = database
            .findings
            .iter()
            .cloned()
            .filter_map(|mut finding| {
                (finding.finding_id != PRO_V1 || edit(&mut finding)).then_some(finding)
            })
            .collect();
        let path = Path::new(&self.root).join(PUSHED_FILE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let pushed = GearDatabase::new(database.revision + 1, findings).unwrap();
        fs::write(&path, serde_json::to_string_pretty(&pushed).unwrap()).unwrap();
    }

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

/// Each row as (section, field, display, source).
fn rows(sections: &[SpecSectionView]) -> Vec<(String, String, String, String)> {
    sections
        .iter()
        .flat_map(|section| {
            section.rows.iter().map(|row| {
                (
                    section.title.clone(),
                    row.field.clone(),
                    row.display.clone(),
                    row.source.clone(),
                )
            })
        })
        .collect()
}

fn row(
    section: &str,
    field: &str,
    display: &str,
    source: &str,
) -> (String, String, String, String) {
    (section.into(), field.into(), display.into(), source.into())
}

const MEDIA_CENTER: &str =
    "Titleist Media Center: Titleist Introduces New Pro V1 and Pro V1x Golf \
                            Balls (13 January 2025)";

/// The committed Pro V1, as the phone carries it: its spec's rows, each cited to the pages that
/// said it, under the title and dates the bag screen gives the ball, no look (it gives none), no
/// line about the drawing (its dimple count is known), and no club (no shot yet).
#[test]
fn the_ball_view_is_the_findings_rows_under_the_bag_screens_title() {
    let phone = Phone::new();
    phone.ball("white", FIRST);
    let view = phone.view(FIRST);
    let scene = bag_scene(phone.root.clone(), "aaron".into()).unwrap();
    assert_eq!(view.title, scene.ball.title);
    assert_eq!(view.title, "Titleist Pro V1 (2025), White");
    assert_eq!(Some(&view.dates), scene.ball.dates.as_ref());
    assert_eq!(
        (view.from.as_str(), view.dates.as_str()),
        (FIRST, "In play since 2026-11-13")
    );
    assert_eq!(
        rows(&view.sections),
        [
            row(
                "Ball",
                "pieces",
                "3",
                "review: Golfalot, Titleist Pro V1 2025 Golf Ball Review, and 1 more source"
            ),
            row(
                "Ball",
                "cover",
                "cast Urethane Elastomer",
                &format!("{MEDIA_CENTER}, and 1 more source")
            ),
            row(
                "Ball",
                "dimples",
                "388",
                &format!("{MEDIA_CENTER}, and 2 more sources")
            ),
        ]
    );
    assert_eq!(view.drawing_note, None);
    assert!(view.clubs.is_empty());
}

/// A look the finding gives is a row, the variant's colour over the base's, and a dimple count it
/// does not give is no row and the drawing's one line. A finding the database no longer holds has
/// no row, says so in its title, and is drawn plain.
#[test]
fn a_look_a_typical_count_and_a_finding_not_held_are_each_said() {
    let phone = Phone::new();
    phone.ball("high-optic-yellow", FIRST);
    phone.push(|finding| {
        finding.ball.as_mut().unwrap().dimples = None;
        finding.appearance.print_text = "Pro V1".into();
        let yellow = finding
            .variants
            .iter_mut()
            .find(|variant| variant.id == "high-optic-yellow")
            .unwrap();
        yellow.appearance.cover_colour = Some(Colour::parse("#e5f03c").unwrap());
        for source in &mut finding.sources {
            source.fields.retain(|field| field != "ball.dimples");
        }
        finding.sources[0].fields.extend([
            "appearance.print_text".to_string(),
            "variants.high-optic-yellow.appearance.cover_colour".to_string(),
        ]);
        true
    });
    let view = phone.view(FIRST);
    let shown = rows(&view.sections);
    assert!(!shown.iter().any(|(_, field, _, _)| field == "dimples"));
    assert_eq!(
        &shown[shown.len() - 2..],
        [
            row("Look", "cover_colour", "#e5f03c", MEDIA_CENTER),
            row("Look", "print_text", "Pro V1", MEDIA_CENTER),
        ]
    );
    assert_eq!(
        view.drawing_note.as_deref(),
        Some("Drawn with a typical dimple count: this ball's dimple count is not known")
    );

    phone.push(|_| false);
    let gone = phone.view(FIRST);
    assert!(gone.sections.is_empty());
    assert_eq!(
        gone.title,
        format!("{PRO_V1}, which this gear database does not hold, high-optic-yellow")
    );
    assert_eq!(
        gone.drawing_note.as_deref(),
        Some("A plain ball is drawn in its place")
    );
}

/// The numbers are each physical club's over the shots it hit with the ball, as that club's right
/// drawer shows them: a 7 iron that hit twelve shots with the one ball in play answers the drawer's
/// numbers section, keyed to open that club, and titled as the bag screen titles it.
#[test]
fn a_clubs_numbers_with_the_ball_are_its_drawers_over_those_shots() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.ball("white", FIRST);
    phone.shots(UNDER_FIRST, 0);
    phone.shots(UNDER_FIRST, 1);
    let view = phone.view(FIRST);
    assert_eq!(view.clubs.len(), 1, "{:#?}", view.clubs);
    let club = &view.clubs[0];
    assert_eq!(
        (
            club.club.as_str(),
            club.recorded_at.as_str(),
            club.title.as_str()
        ),
        ("7i", FIRST, "Typed in at 34°")
    );
    let drawer = club_view_stats(
        phone.root.clone(),
        "aaron".into(),
        "7i".into(),
        FIRST.into(),
    )
    .unwrap()
    .numbers
    .expect("the drawer's numbers");
    assert_eq!(club.numbers, drawer);
    assert_eq!(club.numbers.n_shots, 12);
}

/// D13 and C8 by time alone: six shots before the ball was swapped and six after are each ball's,
/// so neither shows a spread, though the club's drawer pools all twelve. Six more under the second
/// ball are its twelve, and the first ball still has six. A shot before the first ball is no ball's.
#[test]
fn a_shot_is_the_balls_only_while_it_was_in_play() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, EARLY);
    phone.shots(8, 3);
    phone.ball("white", FIRST);
    phone.shots(UNDER_FIRST, 0);
    phone.ball("high-optic-yellow", SWAP);
    phone.shots(UNDER_SWAP, 1);
    assert!(phone.view(FIRST).clubs.is_empty());
    assert!(phone.view(SWAP).clubs.is_empty());
    let drawer = club_view_stats(
        phone.root.clone(),
        "aaron".into(),
        "7i".into(),
        EARLY.into(),
    )
    .unwrap();
    assert_eq!(drawer.numbers.map(|numbers| numbers.n_shots), Some(18));

    phone.shots(UNDER_SWAP, 2);
    let yellow = phone.view(SWAP);
    assert_eq!(yellow.title, "Titleist Pro V1 (2025), High Optic Yellow");
    assert_eq!(
        yellow
            .clubs
            .iter()
            .map(|club| club.numbers.n_shots)
            .collect::<Vec<_>>(),
        [12]
    );
    assert!(phone.view(FIRST).clubs.is_empty());
    assert_eq!(phone.view(FIRST).dates, "Played 2026-11-13 to 2026-11-13");
}

/// D12 under one ball: two 7 irons that each hit twelve shots with it are two clubs, each with its
/// own twelve and its own key, where the Profile tab pools the slot's twenty-four.
#[test]
fn two_7_irons_that_hit_the_ball_are_two_clubs() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.ball("white", FIRST);
    phone.shots(UNDER_FIRST, 0);
    phone.shots(UNDER_FIRST, 1);
    phone.typed("7i", 33.0, SWAP);
    phone.shots(UNDER_SWAP, 2);
    phone.shots(UNDER_SWAP, 3);
    let view = phone.view(FIRST);
    let clubs: Vec<(&str, &str, i64)> = view
        .clubs
        .iter()
        .map(|club| {
            (
                club.recorded_at.as_str(),
                club.title.as_str(),
                club.numbers.n_shots,
            )
        })
        .collect();
    assert_eq!(
        clubs,
        [
            (FIRST, "Typed in at 34°", 12),
            (SWAP, "Typed in at 33°", 12)
        ]
    );
    let tab = graded_profile(phone.root.clone(), "aaron".into()).unwrap();
    assert_eq!(
        tab.clubs
            .iter()
            .find(|club| club.club == "7i")
            .map(|club| club.n_shots),
        Some(24)
    );
}

/// A ball replaced at the instant it began shares its `from` with the one that replaced it, and the
/// `from` opens the ball that was played. The view writes nothing, and a `from` no ball began at is
/// refused.
#[test]
fn a_from_two_balls_share_opens_the_one_played_and_the_view_writes_nothing() {
    let phone = Phone::new();
    phone.ball("white", EARLY);
    phone.ball("high-optic-yellow", FIRST);
    phone.ball("white", FIRST);
    let before = phone.files();
    let now = phone.view(FIRST);
    assert_eq!(phone.files(), before);
    assert_eq!(phone.view(FIRST), now);
    assert_eq!(
        (now.title.as_str(), now.dates.as_str()),
        ("Titleist Pro V1 (2025), White", "In play since 2026-11-13")
    );
    assert_eq!(phone.view(EARLY).dates, "Played 2026-11-01 to 2026-11-13");

    let refused = |player: &str, from: &str| {
        ball_view(phone.root.clone(), player.into(), from.into()).expect_err("refused")
    };
    assert!(refused("aaron", SWAP).contains("put no ball in play at"));
    assert!(refused("nobody", FIRST).contains("put no ball in play at"));
    assert!(refused("aaron", "today").contains("today"));
}
