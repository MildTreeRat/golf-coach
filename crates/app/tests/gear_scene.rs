//! The bag scene's facade, driven as Dart drives it: choices made through the picker's calls, then
//! `bag_scene` against a scratch data root and the database the app carries. [M45 P24]
//!
//! What the M45 plan's P24 asks for: every mesh made or found in the cache (C18), and C2's scene
//! answered with the past-clubs shelf and the ball. **Its pin is
//! `a_second_call_writes_no_file`**: the cache is keyed by what a mesh is built from, so a second
//! call finds every file and writes none, and `a_mesh_gone_from_the_cache_is_made_again_and_only_it`
//! is the other half, a missing file made again. The rest hold what the scene is drawn from: the
//! bag, the set and the ball chosen, in their findings' colours; a club retired by a choice on the
//! shelf under a name of its own until the golfer's yes joins it to the club in the bag; a past ball
//! on the shelf; and what was not chosen, or is not in the database read, drawn plain and said.
//!
//! The committed database is read as the phone reads it, and where colours are pinned a pushed copy
//! of it stands in, the same findings with a look added and sourced, since no committed finding
//! gives a colour yet.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use app::api::gear::{
    bag_scene, choose_bag, choose_ball, choose_club, choose_set, confirm_same_club, gear_database,
    set_club_hand, BagSceneView, GearFinish, GearNodeView,
};
use app::api::setup::Handedness;
use app::api::setup::{all_clubs, set_bag_slot};
use contracts::club::ClubId;
use contracts::gear::{Colour, Finding, Finish};
use contracts::Timestamp;
use gear::{read_gmesh, Shelf, MESH_VERSION};
use storage::findings::{read_bundle, GearDatabase, PUSHED_FILE};
use tempfile::TempDir;

const BUNDLED: &str = include_str!("../gear_db.json");

const EARLY: &str = "2026-10-01T09:00:00-04:00";
const NOW: &str = "2026-11-04T20:42:00-05:00";
const LATER: &str = "2026-11-04T20:50:00-05:00";

const T150: &str = "club-set-titleist-t150-2023";
const T250: &str = "club-set-titleist-t250-2025";
const HOOFER: &str = "bag-ping-hoofer-14";
const PRO_V1: &str = "ball-titleist-pro-v1-2025";

const T150_IRONS: [&str; 7] = ["4i", "5i", "6i", "7i", "8i", "9i", "pw"];

fn scratch() -> (TempDir, String) {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let root = dir.path().join("processed").display().to_string();
    (dir, root)
}

fn bundled() -> GearDatabase {
    read_bundle(BUNDLED).expect("the bundled database reads (tests/gear_bundle.rs pins it)")
}

fn at(text: &str) -> Timestamp {
    Timestamp::parse(text).unwrap()
}

fn scene(root: &str) -> BagSceneView {
    bag_scene(root.to_string(), "aaron".to_string()).unwrap_or_else(|refused| panic!("{refused}"))
}

type ChooseOne = fn(
    String,
    String,
    String,
    Option<String>,
    String,
) -> Result<app::api::gear::GearChoices, String>;

fn one(which: ChooseOne, root: &str, id: &str, variant: Option<&str>, now: &str) {
    which(
        root.to_string(),
        "aaron".to_string(),
        id.to_string(),
        variant.map(str::to_string),
        now.to_string(),
    )
    .unwrap_or_else(|refused| panic!("{refused}"));
}

fn club(root: &str, club: &str, id: &str, now: &str) {
    choose_club(
        root.to_string(),
        "aaron".to_string(),
        club.to_string(),
        id.to_string(),
        None,
        now.to_string(),
    )
    .unwrap_or_else(|refused| panic!("{refused}"));
}

fn typed(root: &str, club: &str, loft: Option<f64>, now: &str) {
    set_bag_slot(
        root.to_string(),
        "aaron".to_string(),
        club.to_string(),
        loft,
        now.to_string(),
    )
    .unwrap();
}

/// The player's hand is the gear file's, right when it does not say, and a left-handed player
/// gets a different club mesh with the same bag (M45 P45b).
#[test]
fn a_left_handed_player_draws_the_clubs_mirrored_and_the_bag_as_it_was() {
    let (_dir, root) = scratch();
    typed(&root, "7i", Some(34.0), NOW);
    let right = scene(&root);
    assert_eq!(right.handedness, Handedness::Right);
    assert_eq!(right.hand_line, "Clubs drawn right-handed");
    set_club_hand(
        root.clone(),
        "aaron".to_string(),
        Handedness::Left,
        LATER.to_string(),
    )
    .unwrap();
    let left = scene(&root);
    assert_eq!(left.handedness, Handedness::Left);
    assert_eq!(left.hand_line, "Clubs drawn left-handed");
    assert_ne!(
        node(&right, "club.7i.head").gmesh,
        node(&left, "club.7i.head").gmesh
    );
    assert_eq!(node(&right, "bag").gmesh, node(&left, "bag").gmesh);
}

/// A bag, the T150's seven irons, a driver typed in by hand, and a ball.
fn a_whole_bag(root: &str) {
    one(choose_bag, root, HOOFER, Some("navy-grey"), NOW);
    choose_set(
        root.to_string(),
        "aaron".to_string(),
        T150.to_string(),
        None,
        T150_IRONS.iter().map(|club| club.to_string()).collect(),
        NOW.to_string(),
    )
    .unwrap();
    typed(root, "driver", Some(10.5), NOW);
    one(choose_ball, root, PRO_V1, Some("white"), NOW);
}

/// Every file under `root`, by its path below it, with its size and when it was last written.
fn files(root: &str) -> BTreeMap<PathBuf, (u64, SystemTime)> {
    fn walk(dir: &Path, root: &Path, out: &mut BTreeMap<PathBuf, (u64, SystemTime)>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let meta = entry.metadata().unwrap();
            if meta.is_dir() {
                walk(&path, root, out);
            } else {
                let below = path.strip_prefix(root).unwrap().to_path_buf();
                out.insert(below, (meta.len(), meta.modified().unwrap()));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(Path::new(root), Path::new(root), &mut out);
    out
}

fn cache_dir(root: &str) -> PathBuf {
    Path::new(root)
        .join(".app")
        .join("meshes")
        .join(MESH_VERSION.to_string())
}

fn node<'a>(view: &'a BagSceneView, name: &str) -> &'a GearNodeView {
    view.nodes
        .iter()
        .find(|node| node.name == name)
        .unwrap_or_else(|| panic!("no node {name}"))
}

/// The bundled findings with a look given, each value named in the finding's first source as the
/// contract asks, pushed at the next revision so the phone reads it.
fn push_with_colours(root: &str, keep: impl Fn(&Finding) -> bool) {
    let colour = |hex: &str| Colour::parse(hex).unwrap();
    let database = bundled();
    let mut findings: Vec<Finding> = database
        .findings
        .iter()
        .filter(|finding| keep(finding))
        .cloned()
        .collect();
    for finding in &mut findings {
        let mut sourced = Vec::new();
        match finding.finding_id.as_str() {
            T150 => {
                finding.appearance.head_colours = vec![colour("#c0c4c8")];
                finding.appearance.finish = Some(Finish::Chrome);
                finding.appearance.badge_text = "T150".to_string();
                sourced.extend([
                    "appearance.head_colours",
                    "appearance.finish",
                    "appearance.badge_text",
                ]);
            }
            HOOFER => {
                let navy = finding
                    .variants
                    .iter_mut()
                    .find(|variant| variant.id == "navy-grey")
                    .unwrap();
                navy.appearance.panel_colours = vec![colour("#1f2a44"), colour("#8a8d91")];
                sourced.push("variants.navy-grey.appearance.panel_colours");
            }
            _ => {}
        }
        finding.sources[0]
            .fields
            .extend(sourced.into_iter().map(str::to_string));
    }
    let path = Path::new(root).join(PUSHED_FILE);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let pushed = GearDatabase::new(database.revision + 1, findings).unwrap();
    fs::write(&path, serde_json::to_string_pretty(&pushed).unwrap()).unwrap();
    let read = gear_database(root.to_string()).unwrap();
    assert!(
        read.pushed,
        "the pushed copy was passed over: {:?}",
        read.passed_over
    );
}

// --- The cache ---

#[test]
fn a_second_call_writes_no_file() {
    let (_dir, root) = scratch();
    a_whole_bag(&root);
    let before = files(&root);
    let first = scene(&root);
    let after_first = files(&root);

    // The first call wrote meshes into the cache and nothing else: every file there before is as
    // it was, and every new one is a mesh in the cache.
    for (path, written) in &before {
        assert_eq!(after_first.get(path), Some(written), "{}", path.display());
    }
    let cache = cache_dir(&root);
    let made: Vec<&PathBuf> = after_first
        .keys()
        .filter(|path| !before.contains_key(*path))
        .collect();
    assert!(!made.is_empty());
    for path in &made {
        let full = Path::new(&root).join(path);
        assert_eq!(full.parent(), Some(cache.as_path()), "{}", path.display());
        assert_eq!(full.extension().and_then(|e| e.to_str()), Some("gmesh"));
    }
    // Every node's file is there and reads, and every file made is some node's.
    for node in &first.nodes {
        let bytes = fs::read(&node.gmesh).unwrap_or_else(|_| panic!("{}", node.gmesh));
        let mesh = read_gmesh(&bytes).unwrap_or_else(|refused| panic!("{refused}"));
        assert!(mesh.triangle_count() > 0, "{}", node.name);
    }
    let named: Vec<PathBuf> = first
        .nodes
        .iter()
        .map(|n| PathBuf::from(&n.gmesh))
        .collect();
    for path in &made {
        assert!(
            named.contains(&Path::new(&root).join(path)),
            "{}",
            path.display()
        );
    }

    let second = scene(&root);
    assert_eq!(files(&root), after_first, "the second call wrote a file");
    assert_eq!(second, first);
}

#[test]
fn a_mesh_gone_from_the_cache_is_made_again_and_only_it() {
    let (_dir, root) = scratch();
    a_whole_bag(&root);
    let view = scene(&root);
    let gone = PathBuf::from(&node(&view, "club.7i.head").gmesh);
    let bytes = fs::read(&gone).unwrap();
    fs::remove_file(&gone).unwrap();
    let mut others = files(&root);

    assert_eq!(scene(&root), view);
    let mut now = files(&root);
    let back = gone.strip_prefix(&root).unwrap().to_path_buf();
    assert!(now.remove(&back).is_some(), "the mesh was not made again");
    others.remove(&back);
    assert_eq!(now, others, "a file other than the missing one was written");
    assert_eq!(fs::read(&gone).unwrap(), bytes, "made again, byte for byte");
}

// --- What is drawn ---

#[test]
fn the_scene_is_the_bag_the_set_and_the_ball_chosen_in_their_findings_colours() {
    let (_dir, root) = scratch();
    push_with_colours(&root, |_| true);
    a_whole_bag(&root);
    let view = scene(&root);

    assert_eq!(view.player_id, "aaron");
    assert_eq!(view.bag.title, "PING Hoofer 14, Navy/Grey");
    assert_eq!(
        (view.bag.node.as_deref(), &view.bag.note),
        (Some("bag"), &None)
    );
    assert_eq!(view.ball.title, "Titleist Pro V1 (2025), White");
    assert_eq!(view.ball.from.as_deref(), Some(NOW));
    assert_eq!(view.ball.dates.as_deref(), Some("In play since 2026-11-04"));
    assert_eq!(
        (view.ball.node.as_deref(), &view.ball.note),
        (Some("ball"), &None)
    );
    assert!(view.shelf_clubs.is_empty() && view.shelf_balls.is_empty());

    // Every club in the bag, in bag order, by its own entry, each drawn in both states.
    let order: Vec<&str> = view.clubs.iter().map(|club| club.club.as_str()).collect();
    let mut expected = vec!["driver"];
    expected.extend(T150_IRONS);
    assert_eq!(order, expected);
    let bag_order: Vec<String> = all_clubs()
        .into_iter()
        .filter(|club| expected.contains(&club.as_str()))
        .collect();
    assert_eq!(order, bag_order);
    for club in &view.clubs {
        assert_eq!(club.recorded_at, NOW, "{}", club.club);
        assert_eq!(club.dates, "In the bag since 2026-11-04");
        assert_eq!(club.note, None, "{}", club.club);
        for name in [&club.head_node, &club.shaft_node] {
            let drawn = node(&view, name.as_deref().unwrap());
            assert!(drawn.in_bag.as_ref().is_some_and(|m| m.len() == 16));
            assert!(drawn.fanned.as_ref().is_some_and(|m| m.len() == 16));
            assert_eq!(drawn.shelved, None);
        }
        let title = if club.club == "driver" {
            "Typed in at 10.5°"
        } else {
            "Titleist T150 (2023)"
        };
        assert_eq!(club.title, title);
    }
    let names: Vec<&str> = view.nodes.iter().map(|node| node.name.as_str()).collect();
    assert_eq!(names.len(), 2 + 2 * 8, "{names:?}");
    let mut unique = names.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), names.len());

    // The colourway's panels, the maker's name round the collar, the set's head in its chrome and
    // its badge's words, and the club typed in by hand in no colour at all.
    let bag = node(&view, "bag");
    let panel = bag.paints.iter().find(|p| p.material == "panel").unwrap();
    assert_eq!(panel.rgb, Some(vec![0x1f, 0x2a, 0x44]));
    let accent = bag.paints.iter().find(|p| p.material == "accent").unwrap();
    assert_eq!(accent.rgb, Some(vec![0x8a, 0x8d, 0x91]));
    let maker: Vec<&str> = bag.words.iter().map(|w| w.text.as_str()).collect();
    assert_eq!(maker, ["PING"]);
    let seven = node(&view, "club.7i.head");
    let face = seven.paints.iter().find(|p| p.material == "face").unwrap();
    assert_eq!(
        (face.rgb.clone(), face.finish),
        (Some(vec![0xc0, 0xc4, 0xc8]), Some(GearFinish::Chrome))
    );
    let mut texts: Vec<&str> = seven.words.iter().map(|w| w.text.as_str()).collect();
    texts.sort_unstable();
    assert_eq!(texts, ["7", "T150"]);
    for words in &seven.words {
        assert_eq!((words.uv_min.len(), words.uv_max.len()), (2, 2));
        assert!(words.width_mm > 0.0 && words.height_mm > 0.0);
    }
    for paint in &node(&view, "club.driver.head").paints {
        assert_eq!(
            (&paint.rgb, paint.finish),
            (&None, None),
            "{}",
            paint.material
        );
    }
}

#[test]
fn a_club_retired_by_a_choice_is_on_the_shelf_under_its_own_name_until_a_yes_joins_it() {
    let (_dir, root) = scratch();
    club(&root, "7i", T150, EARLY);
    club(&root, "7i", T250, NOW);
    let view = scene(&root);

    assert_eq!(view.clubs.len(), 1);
    let in_bag = &view.clubs[0];
    assert_eq!(
        (in_bag.title.as_str(), in_bag.recorded_at.as_str()),
        ("Titleist T250 (2025)", NOW)
    );
    assert_eq!(view.shelf_clubs.len(), 1);
    let shelved = &view.shelf_clubs[0];
    assert_eq!(shelved.club, "7i");
    assert_eq!(shelved.title, "Titleist T150 (2023)");
    assert_eq!(shelved.recorded_at, EARLY);
    assert_eq!(shelved.dates, "In the bag 2026-10-01 to 2026-11-04");
    let head = Shelf::head_node(ClubId::SevenIron, at(EARLY));
    assert_eq!(shelved.head_node.as_deref(), Some(head.as_str()));
    for name in [&shelved.head_node, &shelved.shaft_node] {
        let drawn = node(&view, name.as_deref().unwrap());
        assert_eq!((&drawn.in_bag, &drawn.fanned), (&None, &None));
        assert!(drawn.shelved.as_ref().is_some_and(|m| m.len() == 16));
    }
    // The shelf's 7 iron is its own mesh, the bag's another.
    assert_ne!(node(&view, &head).gmesh, node(&view, "club.7i.head").gmesh);

    confirm_same_club(
        root.to_string(),
        "aaron".to_string(),
        "7i".to_string(),
        EARLY.to_string(),
        LATER.to_string(),
    )
    .unwrap();
    let joined = scene(&root);
    assert!(joined.shelf_clubs.is_empty(), "{:?}", joined.shelf_clubs);
    assert!(joined.nodes.iter().all(|node| node.shelved.is_none()));
    assert_eq!(joined.clubs[0].recorded_at, NOW);
    assert_eq!(joined.clubs[0].dates, "In the bag since 2026-10-01");
}

#[test]
fn a_ball_no_longer_in_play_is_on_the_shelf_and_one_replaced_as_it_began_is_not() {
    let (_dir, root) = scratch();
    one(choose_ball, &root, PRO_V1, Some("white"), EARLY);
    one(choose_ball, &root, PRO_V1, Some("high-optic-yellow"), NOW);
    // Changed back at the same instant, so the yellow was played for no instant at all.
    one(choose_ball, &root, PRO_V1, Some("white"), NOW);
    let view = scene(&root);

    assert_eq!(view.ball.title, "Titleist Pro V1 (2025), White");
    assert_eq!(view.ball.from.as_deref(), Some(NOW));
    assert_eq!(view.shelf_balls.len(), 1, "{:?}", view.shelf_balls);
    let past = &view.shelf_balls[0];
    assert_eq!(past.title, "Titleist Pro V1 (2025), White");
    assert_eq!(past.from.as_deref(), Some(EARLY));
    assert_eq!(
        past.dates.as_deref(),
        Some("Played 2026-10-01 to 2026-11-04")
    );
    assert_eq!(past.note, None);
    let name = Shelf::ball_node(at(EARLY));
    assert_eq!(past.node.as_deref(), Some(name.as_str()));
    let drawn = node(&view, &name);
    assert!(drawn.shelved.is_some() && drawn.in_bag.is_none() && drawn.fanned.is_none());
    // The same ball in the same colour is the same mesh, so the shelf's shares the bag's file.
    assert_eq!(drawn.gmesh, node(&view, "ball").gmesh);
}

#[test]
fn nothing_chosen_draws_a_plain_bag_and_ball_and_says_so() {
    let (_dir, root) = scratch();
    let view = scene(&root);
    assert_eq!(view.bag.title, "No bag chosen");
    assert_eq!(
        view.bag.note.as_deref(),
        Some("A plain stand bag is drawn until you choose yours")
    );
    assert_eq!(view.ball.title, "No ball chosen");
    assert_eq!(
        view.ball.note.as_deref(),
        Some("A plain ball is drawn until you choose yours")
    );
    assert_eq!(
        (view.ball.from.clone(), view.ball.dates.clone()),
        (None, None)
    );
    assert!(view.clubs.is_empty() && view.shelf_clubs.is_empty() && view.shelf_balls.is_empty());
    let names: Vec<&str> = view.nodes.iter().map(|node| node.name.as_str()).collect();
    assert_eq!(names, ["bag", "ball"]);
    // A read: no golfer's file is made for a golfer who has none.
    assert!(files(&root)
        .keys()
        .all(|path| Path::new(&root).join(path).starts_with(cache_dir(&root))));
}

/// A colour from anywhere but the finding chosen would be a claim, so a finding the database read
/// no longer holds draws its club, bag or ball plain, and the screen is told.
#[test]
fn what_the_database_read_does_not_hold_is_drawn_plain_and_said() {
    let (_dir, root) = scratch();
    push_with_colours(&root, |_| true);
    one(choose_bag, &root, HOOFER, Some("navy-grey"), NOW);
    club(&root, "7i", T150, NOW);
    one(choose_ball, &root, PRO_V1, None, NOW);
    let coloured = scene(&root);
    let face = |view: &BagSceneView| {
        node(view, "club.7i.head")
            .paints
            .iter()
            .find(|p| p.material == "face")
            .unwrap()
            .rgb
            .clone()
    };
    assert!(face(&coloured).is_some());

    // A newer copy without them: the choices stand, and nothing is drawn in their colours.
    let database = bundled();
    let path = Path::new(&root).join(PUSHED_FILE);
    let kept: Vec<Finding> = database
        .findings
        .into_iter()
        .filter(|finding| ![T150, HOOFER, PRO_V1].contains(&finding.finding_id.as_str()))
        .collect();
    let newer = GearDatabase::new(database.revision + 2, kept).unwrap();
    fs::write(&path, serde_json::to_string_pretty(&newer).unwrap()).unwrap();
    let plain = scene(&root);

    assert_eq!(face(&plain), None);
    assert_eq!(
        plain.clubs[0].title,
        format!("{T150}, which this gear database does not hold")
    );
    assert_eq!(
        plain.bag.note.as_deref(),
        Some("A plain stand bag is drawn in its place")
    );
    assert_eq!(
        plain.ball.note.as_deref(),
        Some("A plain ball is drawn in its place")
    );
    assert_eq!(
        plain.ball.from.as_deref(),
        Some(NOW),
        "still the ball in play"
    );
    let panel = node(&plain, "bag")
        .paints
        .iter()
        .find(|p| p.material == "panel")
        .unwrap()
        .rgb
        .clone();
    assert_eq!(panel, None);
}

/// Nothing limits a bag to fourteen clubs, and the bag's mouth seats fourteen, so the fifteenth in
/// bag order stands only in the row and the screen says why.
#[test]
fn a_fifteenth_club_stands_only_in_the_row_and_is_told_so() {
    let (_dir, root) = scratch();
    let fifteen: Vec<String> = all_clubs().into_iter().take(15).collect();
    // No loft, so each is drawn at its slot's typical numbers, which P20's pins draw.
    for club in &fifteen {
        typed(&root, club, None, NOW);
    }
    let view = scene(&root);
    assert_eq!(view.clubs.len(), 15);
    for club in &view.clubs[..14] {
        assert_eq!(club.note, None, "{}", club.club);
        assert!(node(&view, club.head_node.as_deref().unwrap())
            .in_bag
            .is_some());
    }
    let last = &view.clubs[14];
    assert_eq!(
        last.note.as_deref(),
        Some("A bag holds 14 clubs, so this one stands only in the row")
    );
    let drawn = node(&view, last.head_node.as_deref().unwrap());
    assert!(drawn.in_bag.is_none() && drawn.fanned.is_some());
}
