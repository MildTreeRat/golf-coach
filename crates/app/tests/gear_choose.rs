//! The gear picker's facade, driven as Dart drives it: strings in, views out, against a scratch data
//! root and the database the app carries. [M45 P22]
//!
//! What the M45 plan's P22 asks for: the database searched by kind and words, one finding read for
//! choosing, and a bag, a set, a club and a ball chosen, each written through `BagStore` and
//! `GearStore` (C7). **Its Done line is
//! `choosing_a_different_7_iron_retires_the_old_entry_and_keeps_its_link`**, and the case P1's
//! finding 3 named, a finding chosen over M38's loft-only entry, is
//! `a_finding_chosen_over_a_loft_typed_by_hand_asks_and_a_yes_makes_them_one_club`, with the
//! user's decision of 2026-11-24 (option (b)) asked and answered.
//!
//! The committed database is read as the phone reads it, so these name findings by id and read
//! their specs from it rather than copying a loft here: a later sweep may correct a value, and
//! must move no assertion. Where an exact list is pinned, a pushed copy of known findings stands in.

use std::fs;
use std::path::{Path, PathBuf};

use analysis::gear::{past_clubs, stints};
use app::api::gear::{
    choose_bag, choose_ball, choose_club, choose_set, confirm_same_club, gear_choices,
    gear_database, gear_finding, gear_search, ChosenClub, GearChoices, GearKind,
};
use app::api::setup::set_bag_slot;
use app::Dirs;
use contracts::bag::Bag;
use contracts::club::ClubId;
use contracts::gear::{finding_id, EntryKey, Finding, PlayerGear};
use contracts::Timestamp;
use storage::bag_store::BagStore;
use storage::findings::{read_bundle, GearDatabase, PUSHED_FILE};
use storage::gear_store::GearStore;
use tempfile::TempDir;

const BUNDLED: &str = include_str!("../gear_db.json");

const NOW: &str = "2026-11-04T20:42:00-05:00";
const LATER: &str = "2026-11-04T20:50:00-05:00";

const T150: &str = "club-set-titleist-t150-2023";
const T250: &str = "club-set-titleist-t250-2025";
const I230: &str = "club-set-ping-i230-2022";
const R9: &str = "club-set-taylormade-r9-460-2009";
const HOOFER: &str = "bag-ping-hoofer-14";
const PRO_V1: &str = "ball-titleist-pro-v1-2025";

fn scratch() -> (TempDir, String) {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let root = dir.path().join("processed").display().to_string();
    (dir, root)
}

fn bundled() -> GearDatabase {
    read_bundle(BUNDLED).expect("the bundled database reads (tests/gear_bundle.rs pins it)")
}

fn finding(id: &str) -> Finding {
    bundled()
        .get(id)
        .unwrap_or_else(|| panic!("the bundled database holds {id}"))
        .clone()
}

fn at(text: &str) -> Timestamp {
    Timestamp::parse(text).unwrap()
}

fn golfers(root: &str) -> PathBuf {
    Dirs::of(root).golfers
}

fn bag(root: &str) -> Bag {
    BagStore::new(golfers(root)).get("aaron").expect("a bag")
}

fn gear(root: &str) -> PlayerGear {
    GearStore::new(golfers(root))
        .get("aaron")
        .expect("a gear file")
}

fn file(root: &str, name: &str) -> Option<Vec<u8>> {
    fs::read(golfers(root).join(name)).ok()
}

fn club(root: &str, club: &str, finding_id: &str, variant: Option<&str>, now: &str) -> GearChoices {
    choose_club(
        root.to_string(),
        "aaron".to_string(),
        club.to_string(),
        finding_id.to_string(),
        variant.map(str::to_string),
        now.to_string(),
    )
    .unwrap_or_else(|refused| panic!("{refused}"))
}

fn refused_club(root: &str, club: &str, finding_id: &str, variant: Option<&str>) -> String {
    choose_club(
        root.to_string(),
        "aaron".to_string(),
        club.to_string(),
        finding_id.to_string(),
        variant.map(str::to_string),
        NOW.to_string(),
    )
    .expect_err("a choice the finding cannot give")
}

fn search(root: &str, kind: GearKind, query: &str) -> Vec<String> {
    gear_search(root.to_string(), kind, query.to_string())
        .unwrap()
        .into_iter()
        .map(|hit| hit.finding_id)
        .collect()
}

fn the_spec(id: &str, variant: Option<&str>, club: ClubId) -> contracts::club_spec::ClubSpec {
    finding(id)
        .clubs_for(variant)
        .unwrap()
        .into_iter()
        .find(|spec| spec.club == club)
        .unwrap()
        .clone()
}

fn key(club: ClubId, at_text: &str) -> EntryKey {
    EntryKey {
        club,
        recorded_at: at(at_text),
    }
}

/// A copy of the T150 as if a later year had been found, its id and every spec moved with it.
fn t150_of(year: i64) -> Finding {
    let mut later = finding(T150);
    later.model_year = Some(year);
    for spec in &mut later.clubs {
        spec.model_year = Some(year);
    }
    later.finding_id = finding_id(later.kind, &later.make, &later.model, later.model_year);
    later.raw_dir = format!("raw/{}", later.finding_id);
    later
}

/// Push a database holding `findings` at `revision` to where the phone reads a pushed copy.
fn push(root: &str, revision: u64, findings: Vec<Finding>) -> PathBuf {
    let path = Path::new(root).join(PUSHED_FILE);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let database = GearDatabase::new(revision, findings).unwrap();
    fs::write(&path, serde_json::to_string_pretty(&database).unwrap()).unwrap();
    path
}

// --- The database, and searching it ---

#[test]
fn a_search_finds_every_word_in_any_case_and_keeps_to_its_kind() {
    let (_dir, root) = scratch();
    let t150 = search(&root, GearKind::ClubSet, "TITLEIST t150");
    assert!(t150.contains(&T150.to_string()), "{t150:?}");
    assert!(
        t150.contains(&"club-set-titleist-t150-2025".to_string()),
        "{t150:?}"
    );
    assert!(!t150.contains(&T250.to_string()), "{t150:?}");
    // The year keeps the hyphenated query on that year's finding. The 2025 T150 is a second hit of
    // the unyear'd query, so the two searches are not the same list.
    assert_eq!(
        search(&root, GearKind::ClubSet, "t-150 2023"),
        vec![T150.to_string()]
    );

    let balls = search(&root, GearKind::Ball, "titleist");
    assert!(balls.contains(&PRO_V1.to_string()), "{balls:?}");
    for id in &balls {
        assert!(id.starts_with("ball-"), "{id} in a ball search");
    }
    let clubs = search(&root, GearKind::ClubSet, "titleist");
    assert!(!clubs.contains(&PRO_V1.to_string()), "{clubs:?}");

    // A variant's name is the finding's words too: a colourway finds its bag.
    assert!(search(&root, GearKind::Bag, "navy").contains(&HOOFER.to_string()));
    assert_eq!(
        search(&root, GearKind::ClubSet, "t150 nothing"),
        Vec::<String>::new()
    );
}

#[test]
fn a_hit_is_titled_and_says_what_tells_it_apart() {
    let (_dir, root) = scratch();
    let hit = |kind, id: &str| {
        gear_search(root.clone(), kind, String::new())
            .unwrap()
            .into_iter()
            .find(|hit| hit.finding_id == id)
            .unwrap()
    };
    let t150 = hit(GearKind::ClubSet, T150);
    assert_eq!(t150.title, "Titleist T150 (2023)");
    assert_eq!(t150.kind, GearKind::ClubSet);
    let slots: Vec<&str> = finding(T150)
        .clubs
        .iter()
        .map(|spec| spec.club.as_str())
        .collect();
    assert_eq!(
        t150.detail.as_deref(),
        Some(format!("{} clubs: {}", slots.len(), slots.join(", ")).as_str())
    );
    let r9 = hit(GearKind::ClubSet, R9);
    assert_eq!(r9.detail.as_deref(), Some("1 club: driver; in 4 variants"));
    let hoofer = hit(GearKind::Bag, HOOFER);
    assert_eq!(hoofer.title, "PING Hoofer 14", "no year was established");
    assert_eq!(hoofer.detail.as_deref(), Some("stand bag; in 6 colourways"));
    let pro_v1 = hit(GearKind::Ball, PRO_V1);
    assert_eq!(
        pro_v1.detail.as_deref(),
        Some("3-piece, cast Urethane Elastomer; in 2 colours")
    );
}

/// The order an empty query lists, pinned on a pushed copy of known findings: make, then model,
/// then the newest year first.
#[test]
fn an_empty_query_lists_the_kind_by_make_model_and_newest_year() {
    let (_dir, root) = scratch();
    let revision = bundled().revision + 1;
    push(
        &root,
        revision,
        vec![
            finding(T250),
            finding(T150),
            t150_of(2026),
            finding(R9),
            finding(PRO_V1),
        ],
    );
    assert_eq!(
        search(&root, GearKind::ClubSet, ""),
        vec![
            R9.to_string(),
            "club-set-titleist-t150-2026".to_string(),
            T150.to_string(),
            T250.to_string(),
        ]
    );
    assert_eq!(search(&root, GearKind::Ball, " "), vec![PRO_V1.to_string()]);
}

/// C6 through the facade, at the path P22 chose (`storage::findings::PUSHED_FILE`): the pushed copy
/// is read only when it reads and is newer, and the view says which is read and why one was not.
#[test]
fn a_pushed_database_is_read_only_when_it_is_newer_and_reads() {
    let (_dir, root) = scratch();
    let built_in = bundled();
    let view = gear_database(root.clone()).unwrap();
    assert!(!view.pushed);
    assert_eq!(view.revision, i64::try_from(built_in.revision).unwrap());
    assert_eq!(
        view.findings,
        i64::try_from(built_in.findings.len()).unwrap()
    );
    assert_eq!(
        view.summary,
        format!(
            "Gear database revision {}, {} findings, built into the app",
            built_in.revision,
            built_in.findings.len()
        )
    );
    assert_eq!(view.passed_over, None);

    let path = push(&root, built_in.revision + 1, vec![finding(T150)]);
    let view = gear_database(root.clone()).unwrap();
    assert!(view.pushed);
    assert_eq!(
        view.summary,
        format!(
            "Gear database revision {}, 1 finding, pushed from the lab",
            built_in.revision + 1
        )
    );
    assert_eq!(
        search(&root, GearKind::ClubSet, "titleist"),
        vec![T150.to_string()]
    );

    push(&root, built_in.revision, vec![finding(T150)]);
    let view = gear_database(root.clone()).unwrap();
    assert!(!view.pushed);
    let why = view.passed_over.expect("an equal revision is passed over");
    assert!(why.contains("no newer than the bundled"), "{why}");

    fs::write(&path, "not json").unwrap();
    let view = gear_database(root.clone()).unwrap();
    assert!(!view.pushed);
    assert!(view.passed_over.is_some());
    assert!(search(&root, GearKind::ClubSet, "t250").contains(&T250.to_string()));
}

#[test]
fn a_finding_answers_its_variants_and_the_clubs_each_sells() {
    let (_dir, root) = scratch();
    let r9 = gear_finding(root.clone(), R9.to_string()).unwrap();
    assert_eq!(r9.title, "TaylorMade R9 460 (2009)");
    assert_eq!(r9.model_year, Some(2009));
    assert_eq!(r9.clubs, Vec::<String>::new(), "sold only in its lofts");
    let lofts: Vec<(&str, &str, Vec<&str>)> = r9
        .variants
        .iter()
        .map(|variant| {
            let clubs = variant.clubs.iter().map(String::as_str).collect();
            (variant.id.as_str(), variant.name.as_str(), clubs)
        })
        .collect();
    assert_eq!(
        lofts,
        vec![
            ("8-5", "8.5°", vec!["driver"]),
            ("9-5", "9.5°", vec!["driver"]),
            ("10-5", "10.5°", vec!["driver"]),
            ("11-5", "11.5°", vec!["driver"]),
        ]
    );

    let hoofer = gear_finding(root.clone(), HOOFER.to_string()).unwrap();
    assert_eq!(hoofer.kind, GearKind::Bag);
    assert_eq!(hoofer.model_year, None);
    assert!(hoofer
        .variants
        .iter()
        .all(|variant| variant.clubs.is_empty()));

    assert_eq!(
        gear_finding(root, "club-set-nobody-nothing".to_string()),
        Err("the gear database holds no finding \"club-set-nobody-nothing\"".to_string())
    );
}

// --- Choosing ---

/// C7: the finding's spec as it stands, its method as the provenance's source and its id in the
/// notes, and the gear file's link naming the entry the bag recorded.
#[test]
fn a_club_chosen_is_its_findings_spec_in_the_bag_with_the_method_and_the_id() {
    let (_dir, root) = scratch();
    let choices = club(&root, "7i", T150, None, NOW);

    let entry = &bag(&root).entries[&ClubId::SevenIron];
    assert_eq!(entry.spec, the_spec(T150, None, ClubId::SevenIron));
    let provenance = entry.provenance.as_ref().unwrap();
    assert_eq!(provenance.source, "catalogue");
    assert_eq!(provenance.retrieved_at, finding(T150).retrieved_at);
    assert_eq!(provenance.notes, format!("gear finding {T150}"));
    assert_eq!(entry.recorded_at, at(NOW));

    let link = gear(&root)
        .link_for(key(ClubId::SevenIron, NOW))
        .unwrap()
        .clone();
    assert_eq!((link.finding_id.as_str(), link.variant), (T150, None));
    assert_eq!(choices.ask, vec![], "an empty slot retires nothing");
    let chosen = choices.clubs[0].chosen.as_ref().unwrap();
    assert_eq!(choices.clubs[0].club, "7i");
    assert_eq!(chosen.title, "Titleist T150 (2023)");
    assert_eq!(chosen.variant_name, None);
    assert_eq!(
        gear_choices(root, "aaron".to_string()).unwrap(),
        GearChoices {
            ask: vec![],
            ..choices
        }
    );
}

/// The plan's Done line: a different 7 iron retires the old entry, which keeps its own link, and
/// the golfer is asked whether it is the same club. Unanswered, the old one is a past club.
#[test]
fn choosing_a_different_7_iron_retires_the_old_entry_and_keeps_its_link() {
    let (_dir, root) = scratch();
    club(&root, "7i", T150, None, NOW);
    let choices = club(&root, "7i", T250, None, LATER);

    let bag = bag(&root);
    assert_eq!(
        bag.entries[&ClubId::SevenIron].spec,
        the_spec(T250, None, ClubId::SevenIron)
    );
    let shelf = bag.retired_for(ClubId::SevenIron);
    assert_eq!(shelf.len(), 1);
    assert_eq!(shelf[0].spec, the_spec(T150, None, ClubId::SevenIron));
    assert_eq!(
        (shelf[0].recorded_at, shelf[0].retired_at),
        (at(NOW), Some(at(LATER)))
    );

    let gear = gear(&root);
    let old = gear.link_for(key(ClubId::SevenIron, NOW)).unwrap();
    assert_eq!((old.finding_id.as_str(), old.continues), (T150, None));
    let new = gear.link_for(key(ClubId::SevenIron, LATER)).unwrap();
    assert_eq!((new.finding_id.as_str(), new.continues), (T250, None));

    assert_eq!(choices.ask.len(), 1);
    let ask = &choices.ask[0];
    assert_eq!((ask.club.as_str(), ask.earlier.as_str()), ("7i", NOW));
    assert_eq!(
        ask.question,
        "Is this Titleist T250 (2025) the 7i that was already in your bag, the Titleist T150 (2023)?"
    );
    assert_eq!(
        choices.clubs[0].chosen.as_ref().unwrap().title,
        "Titleist T250 (2025)"
    );

    let shelf = past_clubs(&bag, Some(&gear));
    assert_eq!(shelf.len(), 1);
    assert_eq!(shelf[0].key(), key(ClubId::SevenIron, NOW));
}

/// P1's finding 3, and the user's option (b): the T150 chosen over a 7 iron typed with only its
/// loft retires that entry, the phone asks, and a yes joins the two into one club, so the shots hit
/// under the loft stay with the T150 and nothing sits on the shelf.
#[test]
fn a_finding_chosen_over_a_loft_typed_by_hand_asks_and_a_yes_makes_them_one_club() {
    let (_dir, root) = scratch();
    set_bag_slot(
        root.clone(),
        "aaron".to_string(),
        "7i".to_string(),
        Some(34.0),
        NOW.to_string(),
    )
    .unwrap();
    let choices = club(&root, "7i", T150, None, LATER);
    let ask = &choices.ask[0];
    assert_eq!(choices.ask.len(), 1);
    assert_eq!(
        ask.question,
        "Is this Titleist T150 (2023) the 7i that was already in your bag, the one at 34°?"
    );
    assert_eq!(
        ask.explanation,
        "Yes keeps that 7i's shots and strikes with this one, as one club. No puts it on the \
         past-clubs shelf with its own."
    );
    assert_eq!(
        (ask.yes.as_str(), ask.no.as_str()),
        ("Yes, the same club", "No, a different club")
    );
    assert_eq!(past_clubs(&bag(&root), Some(&gear(&root))).len(), 1);

    let answered = confirm_same_club(
        root.clone(),
        "aaron".to_string(),
        ask.club.clone(),
        ask.earlier.clone(),
        LATER.to_string(),
    )
    .unwrap();
    assert_eq!(answered.ask, vec![]);
    let (bag, gear) = (bag(&root), gear(&root));
    let link = gear.link_for(key(ClubId::SevenIron, LATER)).unwrap();
    assert_eq!(link.continues, Some(at(NOW)));
    assert_eq!(past_clubs(&bag, Some(&gear)), vec![]);
    let one = stints(&bag, Some(&gear), ClubId::SevenIron);
    assert_eq!(one.len(), 1);
    assert_eq!(
        one[0].keys(),
        vec![key(ClubId::SevenIron, NOW), key(ClubId::SevenIron, LATER)]
    );
}

#[test]
fn the_same_club_chosen_again_writes_nothing_and_asks_nothing() {
    let (_dir, root) = scratch();
    club(&root, "7i", T150, None, NOW);
    let (bag_file, gear_file) = (
        file(&root, "aaron.bag.json"),
        file(&root, "aaron.gear.json"),
    );
    let again = club(&root, "7i", T150, None, LATER);
    assert_eq!(again.ask, vec![]);
    assert_eq!(file(&root, "aaron.bag.json"), bag_file);
    assert_eq!(file(&root, "aaron.gear.json"), gear_file);
}

/// Every refusal is said before the bag is touched, so none leaves a bag entry with no link.
#[test]
fn a_choice_the_finding_cannot_give_is_refused_and_writes_nothing() {
    let (_dir, root) = scratch();
    assert_eq!(
        refused_club(&root, "driver", T150, None),
        format!("{T150:?} sells no driver")
    );
    assert_eq!(
        refused_club(&root, "driver", R9, None),
        format!("{R9:?} sells no driver"),
        "the base sells nothing: the R9 is chosen by its loft"
    );
    assert_eq!(
        refused_club(&root, "7i", T150, Some("10-5")),
        format!("{T150:?} is sold in no variant \"10-5\"")
    );
    assert_eq!(
        refused_club(&root, "7i", PRO_V1, None),
        format!("{PRO_V1:?} is a ball finding, and a club is chosen from a club_set finding")
    );
    assert_eq!(
        refused_club(&root, "7i", "club-set-nobody-nothing", None),
        "the gear database holds no finding \"club-set-nobody-nothing\""
    );
    assert!(refused_club(&root, "7 iron", T150, None).contains("'7 iron' is not a club"));
    let set = |clubs: &[&str]| {
        choose_set(
            root.clone(),
            "aaron".to_string(),
            T150.to_string(),
            None,
            clubs.iter().map(|club| club.to_string()).collect(),
            NOW.to_string(),
        )
    };
    assert_eq!(
        set(&["4i", "driver"]),
        Err(format!("{T150:?} sells no driver"))
    );
    assert_eq!(
        set(&[]),
        Err("choose at least one club of the set".to_string())
    );
    assert_eq!(file(&root, "aaron.bag.json"), None);
    assert_eq!(file(&root, "aaron.gear.json"), None);
}

#[test]
fn a_set_chosen_writes_each_club_in_bag_order_from_its_variant() {
    let (_dir, root) = scratch();
    let choices = choose_set(
        root.clone(),
        "aaron".to_string(),
        I230.to_string(),
        Some("power-spec".to_string()),
        vec!["pw".to_string(), "4i".to_string(), "7i".to_string()],
        NOW.to_string(),
    )
    .unwrap();
    let clubs: Vec<&str> = choices
        .clubs
        .iter()
        .map(|chosen| chosen.club.as_str())
        .collect();
    assert_eq!(clubs, vec!["4i", "7i", "pw"]);
    for ChosenClub { chosen, .. } in &choices.clubs {
        let chosen = chosen.as_ref().unwrap();
        assert_eq!(chosen.title, "PING i230 (2022)");
        assert_eq!(chosen.variant.as_deref(), Some("power-spec"));
        assert_eq!(chosen.variant_name.as_deref(), Some("Power Spec"));
    }
    let bag = bag(&root);
    for club in [ClubId::FourIron, ClubId::SevenIron, ClubId::PitchingWedge] {
        let entry = &bag.entries[&club];
        assert_eq!(entry.spec, the_spec(I230, Some("power-spec"), club));
        assert_eq!(
            entry.provenance.as_ref().unwrap().notes,
            format!("gear finding {I230}, variant power-spec")
        );
    }
    assert_eq!(gear(&root).slots.len(), 3);
}

/// `choose_bag` and `choose_ball`, which take the same arguments.
type ChooseOne = fn(String, String, String, Option<String>, String) -> Result<GearChoices, String>;

#[test]
fn a_bag_and_a_ball_are_chosen_and_a_new_ball_ends_the_one_in_play() {
    let (_dir, root) = scratch();
    let choose = |which: ChooseOne, id: &str, variant: Option<&str>, now: &str| {
        which(
            root.clone(),
            "aaron".to_string(),
            id.to_string(),
            variant.map(str::to_string),
            now.to_string(),
        )
    };
    let carried = choose(choose_bag, HOOFER, Some("navy-grey"), NOW).unwrap();
    let chosen = carried.bag.unwrap();
    assert_eq!(chosen.title, "PING Hoofer 14");
    assert_eq!(chosen.variant_name.as_deref(), Some("Navy/Grey"));
    assert_eq!(
        choose(choose_bag, HOOFER, Some("plaid"), NOW),
        Err(format!("{HOOFER:?} is sold in no variant \"plaid\""))
    );
    assert!(choose(choose_bag, PRO_V1, None, NOW)
        .unwrap_err()
        .contains("is a ball finding"));

    choose(choose_ball, PRO_V1, Some("white"), NOW).unwrap();
    let played = choose(choose_ball, PRO_V1, Some("high-optic-yellow"), LATER).unwrap();
    assert_eq!(
        played.ball.unwrap().variant_name.as_deref(),
        Some("High Optic Yellow")
    );
    let balls = gear(&root).balls;
    assert_eq!(balls.len(), 2);
    assert_eq!((balls[0].from, balls[0].to), (at(NOW), Some(at(LATER))));
    assert_eq!((balls[1].from, balls[1].to), (at(LATER), None));
    assert_eq!(gear(&root).bag.unwrap().finding_id, HOOFER);
}

/// A yes needs a link to hold it, and a club typed by hand has none (P21's finding 6), so two lofts
/// typed one after the other stay two clubs. An empty slot has nothing to say it of.
#[test]
fn a_yes_is_refused_for_a_club_typed_by_hand_and_for_an_empty_slot() {
    let (_dir, root) = scratch();
    for (loft, now) in [(33.0, NOW), (34.0, LATER)] {
        set_bag_slot(
            root.clone(),
            "aaron".to_string(),
            "7i".to_string(),
            Some(loft),
            now.to_string(),
        )
        .unwrap();
    }
    let yes = |club: &str| {
        confirm_same_club(
            root.clone(),
            "aaron".to_string(),
            club.to_string(),
            NOW.to_string(),
            LATER.to_string(),
        )
    };
    let refused = yes("7i").unwrap_err();
    assert!(refused.contains("declared by hand"), "{refused}");
    assert_eq!(yes("pw"), Err("\"aaron\"'s bag holds no pw".to_string()));
}
