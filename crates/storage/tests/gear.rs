//! `storage::{findings, gear_store, request_store}`: the player's gear on disk. [M45 P4]
//!
//! **No vector and no Python twin** (each module's doc), so this is the three stores' gate, on a
//! scratch directory per test. It pins what the M45 plan's P4 asks for, and what its findings
//! asked of P4:
//!
//! - **the findings tree** read whole and sorted, a missing tree an empty database, and a file
//!   refused by name when it is not `findings/<kind>/<finding_id>.json` of the finding it holds or
//!   the contract refuses it; **the bundle** round-tripping, refused by its schema version and for
//!   a duplicate id; and **newer wins** (C6): a pushed copy read only when it is newer, so one with
//!   a lower revision loses, and one this build cannot read loses too (P2's finding 6);
//! - **the gear file**: written on the first change and stamped `now`, the same change again
//!   writing nothing, every write held to the bag and the findings it names (a variant sold, a slot
//!   sold, a finding of the place's kind, an entry the bag holds by the instant the bag recorded,
//!   P3's finding 5), a re-link keeping the earlier entry it continues (P21), `set_continues`
//!   joining two entries of a slot or refusing to (P22), balls ending at the instant the next
//!   begins and a clock gone back refused, scans added, fitted, drawn and put back, and a file it
//!   cannot read never written over;
//! - **the request store**: an id minted by time and golfer, the photo copied beside the request,
//!   a request that asks for nothing writing nothing, a listing oldest first, and an answer of the
//!   request's kind.

use std::fs;
use std::path::{Path, PathBuf};

use contracts::bag::BagEntry;
use contracts::club::ClubId;
use contracts::club_spec::{ClubSpec, SpecProvenance};
use contracts::gear::{
    Appearance, BagChoice, BagSpec, BagType, BallSpec, Colour, EntryKey, Finding, Fit, GearKind,
    LookupMethod, MethodKind, PlayerGear, Source, Variant,
};
use contracts::golfer::Handedness;
use contracts::Timestamp;
use serde_json::{json, Value};
use storage::bag_store::BagStore;
use storage::findings::{
    check_tree, file_for, newer, path_in_tree, read_bundle, read_finding, read_tree, GearDatabase,
    Origin, FINDINGS_DIR, SCHEMA_VERSION,
};
use storage::gear_store::GearStore;
use storage::request_store::{NewRequest, RequestStore, REQUESTS_DIR};
use storage::StoreError;

fn at(text: &str) -> Timestamp {
    Timestamp::parse(text).unwrap()
}

fn minute(m: u32) -> Timestamp {
    at(&format!("2026-11-18T12:{m:02}:00Z"))
}

fn page(fields: &[&str]) -> Source {
    Source {
        url: Some("https://www.titleist.com/golf-clubs".into()),
        title: "Specifications".into(),
        retrieved_at: minute(0),
        fields: fields.iter().map(|field| field.to_string()).collect(),
    }
}

fn agent() -> LookupMethod {
    LookupMethod {
        kind: MethodKind::Agent,
        tool: "claude-code".into(),
        model: "claude-opus-5-5".into(),
    }
}

/// A Titleist iron set of these slots and lofts, every loft on one page's table.
fn club_set(model: &str, year: i64, lofts: &[(ClubId, f64)]) -> Finding {
    let finding_id = contracts::gear::finding_id(GearKind::ClubSet, "Titleist", model, Some(year));
    Finding {
        raw_dir: format!("raw/{finding_id}"),
        finding_id,
        kind: GearKind::ClubSet,
        make: "Titleist".into(),
        model: model.into(),
        model_year: Some(year),
        variants: vec![],
        clubs: lofts
            .iter()
            .map(|&(club, loft)| ClubSpec {
                make: "Titleist".into(),
                model: model.into(),
                model_year: Some(year),
                loft_deg: Some(loft),
                ..ClubSpec::blank(club)
            })
            .collect(),
        bag: None,
        ball: None,
        appearance: Appearance::default(),
        sources: vec![page(&["clubs.*", "clubs.*.loft_deg"])],
        method: agent(),
        retrieved_at: minute(0),
        notes: String::new(),
    }
}

fn t150() -> Finding {
    club_set(
        "T150",
        2023,
        &[(ClubId::SevenIron, 33.0), (ClubId::EightIron, 37.0)],
    )
}

fn t250() -> Finding {
    club_set("T250", 2025, &[(ClubId::SevenIron, 30.0)])
}

/// A stand bag in one colourway.
fn stand_bag() -> Finding {
    Finding {
        finding_id: "bag-titleist-players-4-stadry-2024".into(),
        kind: GearKind::Bag,
        make: "Titleist".into(),
        model: "Players 4 StaDry".into(),
        model_year: Some(2024),
        variants: vec![Variant {
            id: "black-red".into(),
            name: "Black/Red".into(),
            clubs: vec![],
            appearance: Appearance {
                panel_colours: vec![Colour::parse("#000000").unwrap()],
                ..Appearance::default()
            },
        }],
        clubs: vec![],
        bag: Some(BagSpec {
            bag_type: Some(BagType::Stand),
            ..BagSpec::default()
        }),
        ball: None,
        appearance: Appearance::default(),
        sources: vec![page(&[
            "bag.bag_type",
            "variants.black-red",
            "variants.black-red.appearance.panel_colours",
        ])],
        method: agent(),
        retrieved_at: minute(0),
        raw_dir: "raw/bag-titleist-players-4-stadry-2024".into(),
        notes: String::new(),
    }
}

/// A ball in two colours.
fn ball() -> Finding {
    let cover = |name: &str, id: &str, hex: &str| Variant {
        id: id.into(),
        name: name.into(),
        clubs: vec![],
        appearance: Appearance {
            cover_colour: Some(Colour::parse(hex).unwrap()),
            ..Appearance::default()
        },
    };
    Finding {
        finding_id: "ball-titleist-pro-v1-2025".into(),
        kind: GearKind::Ball,
        make: "Titleist".into(),
        model: "Pro V1".into(),
        model_year: Some(2025),
        variants: vec![
            cover("White", "white", "#ffffff"),
            cover("Yellow", "yellow", "#e5ff00"),
        ],
        clubs: vec![],
        bag: None,
        ball: Some(BallSpec {
            pieces: Some(3),
            ..BallSpec::default()
        }),
        appearance: Appearance::default(),
        sources: vec![page(&[
            "ball.pieces",
            "variants.white",
            "variants.white.appearance.cover_colour",
            "variants.yellow",
            "variants.yellow.appearance.cover_colour",
        ])],
        method: agent(),
        retrieved_at: minute(0),
        raw_dir: "raw/ball-titleist-pro-v1-2025".into(),
        notes: String::new(),
    }
}

fn write_json(path: &Path, value: &impl serde::Serialize) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, serde_json::to_string_pretty(value).unwrap()).unwrap();
}

/// A finding's file where the tree keeps it.
fn plant(tree: &Path, finding: &Finding) -> PathBuf {
    let path = path_in_tree(tree, finding);
    write_json(&path, finding);
    path
}

fn refusal(result: Result<impl std::fmt::Debug, StoreError>) -> String {
    match result {
        Err(StoreError::Refused(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn invalid(result: Result<impl std::fmt::Debug, StoreError>) -> String {
    match result {
        Err(StoreError::Invalid(error)) => error.to_string(),
        other => panic!("expected the contract's refusal, got {other:?}"),
    }
}

fn unreadable(result: Result<impl std::fmt::Debug, StoreError>) -> String {
    match result {
        Err(StoreError::Unreadable { reason, .. }) => reason,
        other => panic!("expected an unreadable file, got {other:?}"),
    }
}

// --- The findings tree ------------------------------------------------------------------------

#[test]
fn a_tree_is_read_whole_sorted_by_id_and_what_is_not_a_finding_is_passed_over() {
    let dir = tempfile::tempdir().unwrap();
    let tree = dir.path().join("gear");
    for finding in [t150(), ball(), stand_bag()] {
        plant(&tree, &finding);
    }
    let findings = tree.join(FINDINGS_DIR);
    fs::write(findings.join(".DS_Store"), "Finder").unwrap();
    fs::write(findings.join("club_set").join(".DS_Store"), "Finder").unwrap();
    fs::write(findings.join("README.md"), "# not a finding").unwrap();

    let read = read_tree(&tree).unwrap();
    let ids: Vec<&str> = read.iter().map(|f| f.finding_id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "bag-titleist-players-4-stadry-2024",
            "ball-titleist-pro-v1-2025",
            "club-set-titleist-t150-2023",
        ]
    );
    assert_eq!(read[2], t150());
    assert_eq!(check_tree(&tree).unwrap().len(), 3);
    assert_eq!(
        file_for(&t150()),
        Path::new("club_set/club-set-titleist-t150-2023.json")
    );
}

/// The tree before P6 seeds it, which git cannot hold as an empty folder.
#[test]
fn no_tree_is_an_empty_database() {
    let dir = tempfile::tempdir().unwrap();
    assert!(read_tree(&dir.path().join("gear")).unwrap().is_empty());
    assert!(check_tree(&dir.path().join("gear")).unwrap().is_empty());
    fs::create_dir_all(dir.path().join("gear").join(FINDINGS_DIR)).unwrap();
    assert!(read_tree(&dir.path().join("gear")).unwrap().is_empty());
}

/// A file whose id is not its name, in another kind's folder, at the top or a folder too deep, is
/// refused by name, and the files beside it still pass.
#[test]
fn a_findings_file_is_its_id_in_its_kinds_folder_or_it_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let tree = dir.path().join("gear");
    plant(&tree, &ball());
    let findings = tree.join(FINDINGS_DIR);
    let strays = [
        findings.join("club_set").join("t150-draft.json"),
        findings
            .join("ball")
            .join("club-set-titleist-t150-2023.json"),
        findings.join("club-set-titleist-t150-2023.json"),
        findings
            .join("club_set")
            .join("club_set")
            .join("club-set-titleist-t150-2023.json"),
    ];
    for stray in &strays {
        write_json(stray, &t150());
    }

    let checks = check_tree(&tree).unwrap();
    assert_eq!(checks.len(), 5);
    for check in &checks {
        if check.path.ends_with("ball/ball-titleist-pro-v1-2025.json") {
            assert_eq!(check.outcome.as_ref().unwrap(), &ball());
            continue;
        }
        assert!(strays.contains(&check.path), "{}", check.path.display());
        let message = match &check.outcome {
            Err(StoreError::Refused(message)) => message.clone(),
            other => panic!("{}: {other:?}", check.path.display()),
        };
        assert!(
            message.ends_with(
                "holds \"club-set-titleist-t150-2023\", a club_set finding, whose file is \
                 findings/club_set/club-set-titleist-t150-2023.json"
            ),
            "{message}"
        );
        assert!(message.starts_with(&check.path.display().to_string()));
    }
    assert!(refusal(read_tree(&tree)).contains("whose file is"));

    // Read alone, a file is held to its name and its kind's folder, not to a tree.
    assert!(refusal(read_finding(&strays[0])).contains("whose file is"));
    assert!(refusal(read_finding(&strays[1])).contains("whose file is"));
    assert_eq!(read_finding(&strays[3]).unwrap(), t150());
}

/// What `gear-check` will print for a model's file that the contract refuses: the file, and the
/// path that lacks a source.
#[test]
fn a_file_the_contract_refuses_is_named_with_the_contracts_reason() {
    let dir = tempfile::tempdir().unwrap();
    let tree = dir.path().join("gear");
    let mut unsourced = t150();
    unsourced.clubs[0].lie_deg = Some(62.5);
    let path = path_in_tree(&tree, &unsourced);
    write_json(&path, &serde_json::to_value(&unsourced).unwrap());

    let checks = check_tree(&tree).unwrap();
    match &checks[0].outcome {
        Err(StoreError::Unreadable {
            path: named,
            reason,
        }) => {
            assert_eq!(named, &path);
            assert!(
                reason.contains("no source supports \"clubs.7i.lie_deg\""),
                "{reason}"
            );
        }
        other => panic!("{other:?}"),
    }
    assert!(unreadable(read_tree(&tree)).contains("no source supports"));
}

// --- The bundle, and newer wins ----------------------------------------------------------------

fn bundle(revision: u64) -> String {
    let database = GearDatabase::new(revision, vec![t150(), ball(), stand_bag()]).unwrap();
    serde_json::to_string_pretty(&database).unwrap()
}

#[test]
fn a_bundle_round_trips_sorted_by_id() {
    let database = GearDatabase::new(3, vec![t150(), ball(), stand_bag()]).unwrap();
    assert_eq!(database.schema_version, SCHEMA_VERSION);
    let ids: Vec<&str> = database
        .findings
        .iter()
        .map(|f| f.finding_id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "bag-titleist-players-4-stadry-2024",
            "ball-titleist-pro-v1-2025",
            "club-set-titleist-t150-2023",
        ]
    );
    assert_eq!(read_bundle(&bundle(3)).unwrap(), database);
    assert_eq!(
        database.get("ball-titleist-pro-v1-2025"),
        Some(&database.findings[1])
    );
    assert_eq!(database.get("ball-titleist-pro-v1-2024"), None);
}

/// Two models whose names fold to one id are refused in a list, where a tree cannot hold them.
#[test]
fn a_duplicate_id_is_refused_in_a_bundle() {
    let twice = refusal(GearDatabase::new(1, vec![ball(), t150(), ball()]));
    assert_eq!(
        twice,
        "\"ball-titleist-pro-v1-2025\" appears twice, and the database holds a finding once"
    );
    let text = json!({
        "schema_version": 1,
        "revision": 1,
        "findings": [ball(), ball()],
    })
    .to_string();
    assert_eq!(refusal(read_bundle(&text)), twice);
}

#[test]
fn a_bundle_of_another_schema_is_refused_by_its_version() {
    let newer_schema = json!({
        "schema_version": 2,
        "revision": 1,
        "findings": [],
        "lettering": {},
    })
    .to_string();
    assert_eq!(
        refusal(read_bundle(&newer_schema)),
        "the gear database's schema_version is 2, and this build reads 1"
    );
    let unversioned = json!({"revision": 1, "findings": []}).to_string();
    assert!(refusal(read_bundle(&unversioned)).contains("schema_version is missing"));
    assert!(refusal(read_bundle("{not json")).starts_with("the gear database is not JSON"));
}

#[test]
fn the_pushed_copy_is_read_only_when_its_revision_is_higher() {
    let dir = tempfile::tempdir().unwrap();
    let pushed = dir.path().join("gear").join("findings.json");
    let bundled = bundle(5);

    let none = newer(&bundled, &pushed).unwrap();
    assert_eq!(
        (none.origin, none.database.revision, none.passed_over),
        (Origin::Bundled, 5, None)
    );

    fs::create_dir_all(pushed.parent().unwrap()).unwrap();
    fs::write(&pushed, bundle(6)).unwrap();
    let won = newer(&bundled, &pushed).unwrap();
    assert_eq!(
        (won.origin, won.database.revision, won.passed_over),
        (Origin::Pushed, 6, None)
    );

    for (revision, why) in [
        (
            5,
            "the pushed copy is revision 5, no newer than the bundled revision 5",
        ),
        (
            4,
            "the pushed copy is revision 4, no newer than the bundled revision 5",
        ),
    ] {
        fs::write(&pushed, bundle(revision)).unwrap();
        let lost = newer(&bundled, &pushed).unwrap();
        assert_eq!(lost.origin, Origin::Bundled);
        assert_eq!(lost.database, read_bundle(&bundled).unwrap());
        assert_eq!(lost.passed_over.as_deref(), Some(why));
    }
}

/// A database pushed by a newer lab holds a key this build's contract refuses, and loses to the
/// bundled copy however high its revision (P2's finding 6).
#[test]
fn a_pushed_copy_this_build_cannot_read_loses_to_the_bundled_one() {
    let dir = tempfile::tempdir().unwrap();
    let pushed = dir.path().join("findings.json");
    let bundled = bundle(5);

    let mut from_a_newer_lab: Value = serde_json::from_str(&bundle(9)).unwrap();
    from_a_newer_lab["findings"][0]["lettering"] = json!("STADRY");
    fs::write(&pushed, from_a_newer_lab.to_string()).unwrap();
    let lost = newer(&bundled, &pushed).unwrap();
    assert_eq!((lost.origin, lost.database.revision), (Origin::Bundled, 5));
    let why = lost.passed_over.unwrap();
    assert!(why.starts_with(&pushed.display().to_string()), "{why}");
    assert!(why.contains("unknown field `lettering`"), "{why}");

    fs::write(&pushed, "{half a push").unwrap();
    let torn = newer(&bundled, &pushed).unwrap();
    assert_eq!(torn.origin, Origin::Bundled);
    assert!(torn.passed_over.unwrap().contains("is not JSON"));

    assert!(refusal(newer("{", &pushed)).contains("is not JSON"));
}

// --- The gear file ------------------------------------------------------------------------------

fn stores() -> (tempfile::TempDir, BagStore, GearStore) {
    let dir = tempfile::tempdir().unwrap();
    let golfers = dir.path().join("golfers");
    (dir, BagStore::new(&golfers), GearStore::new(&golfers))
}

/// Choose `finding`'s spec for `club` into the bag through `BagStore`, as the facade will (C7),
/// and name the entry the bag then holds.
fn declare(bags: &BagStore, finding: &Finding, club: ClubId, now: Timestamp) -> EntryKey {
    let spec = finding
        .clubs_for(None)
        .unwrap()
        .into_iter()
        .find(|spec| spec.club == club)
        .unwrap()
        .clone();
    let entry = BagEntry {
        spec,
        recorded_at: now,
        retired_at: None,
        provenance: Some(SpecProvenance {
            source: finding.method.provenance_source(),
            retrieved_at: finding.retrieved_at,
            notes: finding.finding_id.clone(),
        }),
    };
    let bag = bags.set_entry("aaron", &entry, now).unwrap();
    EntryKey {
        club,
        recorded_at: bag.entries[&club].recorded_at,
    }
}

fn fitted() -> Fit {
    Fit {
        scale: 0.98,
        rotation: [0.0, 0.0, 0.0, 1.0],
        translation_mm: [0.0, 1.5, -2.0],
    }
}

/// A gear file written before handedness reads as right, and setting right again writes nothing.
/// Left is stored, because that is what the clubs are then drawn for (M45 P45b).
#[test]
fn handedness_defaults_to_right_and_left_is_what_gets_written() {
    let (_dir, _bags, gear) = stores();
    let path = gear.path_for("aaron");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        r#"{"player_id":"aaron","updated_at":"2026-11-18T12:00:00Z"}"#,
    )
    .unwrap();
    let read = gear.get("aaron").unwrap();
    assert_eq!(read.handedness, Handedness::Right);
    let same = gear
        .set_handedness("aaron", Handedness::Right, minute(2))
        .unwrap();
    assert_eq!(same.updated_at, read.updated_at);
    let left = gear
        .set_handedness("aaron", Handedness::Left, minute(3))
        .unwrap();
    assert_eq!(left.handedness, Handedness::Left);
    assert_eq!(left.updated_at, minute(3));
    assert!(fs::read_to_string(&path).unwrap().contains("left"));
}

#[test]
fn the_first_choice_writes_the_file_and_the_same_choice_again_writes_nothing() {
    let (_dir, _bags, gear) = stores();
    assert_eq!(gear.get("aaron"), None);
    assert!(matches!(gear.read("aaron"), Ok(None)));

    let chosen = gear
        .choose_bag("aaron", &stand_bag(), Some("black-red"), minute(1))
        .unwrap();
    assert_eq!(
        chosen.bag,
        Some(BagChoice {
            finding_id: "bag-titleist-players-4-stadry-2024".into(),
            variant: Some("black-red".into()),
            chosen_at: minute(1),
        })
    );
    assert_eq!(chosen.updated_at, minute(1));
    assert_eq!(gear.get("aaron"), Some(chosen.clone()));
    let written = fs::read_to_string(gear.path_for("aaron")).unwrap();
    assert!(gear.path_for("aaron").ends_with("golfers/aaron.gear.json"));

    let again = gear
        .choose_bag("aaron", &stand_bag(), Some("black-red"), minute(2))
        .unwrap();
    assert_eq!(again, chosen);
    assert_eq!(fs::read_to_string(gear.path_for("aaron")).unwrap(), written);

    let base = gear
        .choose_bag("aaron", &stand_bag(), None, minute(3))
        .unwrap();
    let choice = base.bag.unwrap();
    assert_eq!(
        (choice.variant, choice.chosen_at, base.updated_at),
        (None, minute(3), minute(3))
    );
}

#[test]
fn a_variant_not_sold_and_a_finding_of_another_kind_are_refused_and_nothing_is_written() {
    let (_dir, bags, gear) = stores();
    let key = declare(&bags, &t150(), ClubId::SevenIron, minute(0));
    assert_eq!(
        refusal(gear.choose_bag("aaron", &stand_bag(), Some("green"), minute(1))),
        "\"bag-titleist-players-4-stadry-2024\" is sold in no variant \"green\""
    );
    assert_eq!(
        refusal(gear.choose_bag("aaron", &ball(), None, minute(1))),
        "\"ball-titleist-pro-v1-2025\" is a ball finding, and the bag carried is chosen from a \
         bag finding"
    );
    assert!(
        refusal(gear.start_ball("aaron", &stand_bag(), None, minute(1)))
            .contains("a ball played is chosen from a ball finding")
    );
    assert!(
        refusal(gear.link_slot("aaron", key, &ball(), None, minute(1)))
            .contains("a bag entry is chosen from a club_set finding")
    );
    assert!(
        refusal(gear.start_ball("aaron", &ball(), Some("orange"), minute(1)))
            .contains("sold in no variant \"orange\"")
    );
    assert!(!gear.path_for("aaron").exists());
}

/// P3's finding 5: a link names the entry by the instant the bag recorded, which a re-choice of
/// the same club keeps, and a retired club keeps its own link beside the one that replaced it.
#[test]
fn a_slot_links_the_entry_the_bag_recorded_and_a_retired_entry_keeps_its_own() {
    let (_dir, bags, gear) = stores();
    let first = declare(&bags, &t150(), ClubId::SevenIron, minute(0));
    gear.link_slot("aaron", first, &t150(), None, minute(1))
        .unwrap();

    let again = declare(&bags, &t150(), ClubId::SevenIron, minute(5));
    assert_eq!(again, first, "the same club keeps its recorded_at");
    let callers_clock = EntryKey {
        club: ClubId::SevenIron,
        recorded_at: minute(5),
    };
    assert_eq!(
        refusal(gear.link_slot("aaron", callers_clock, &t150(), None, minute(5))),
        format!("{callers_clock} is not in \"aaron\"'s bag, live or retired")
    );
    let unchanged = gear
        .link_slot("aaron", first, &t150(), None, minute(6))
        .unwrap();
    assert_eq!(
        unchanged.updated_at,
        minute(1),
        "an existing link, unwritten"
    );

    let replaced = declare(&bags, &t250(), ClubId::SevenIron, minute(10));
    assert_eq!(replaced.recorded_at, minute(10));
    let linked = gear
        .link_slot("aaron", replaced, &t250(), None, minute(11))
        .unwrap();
    assert_eq!(linked.slots.len(), 2);
    assert_eq!(
        linked.link_for(first).unwrap().finding_id,
        "club-set-titleist-t150-2023"
    );
    assert_eq!(
        linked.link_for(replaced).unwrap().finding_id,
        "club-set-titleist-t250-2025"
    );
    assert_eq!(
        bags.get("aaron")
            .unwrap()
            .retired_for(ClubId::SevenIron)
            .len(),
        1
    );

    // An entry is linked once: linking it to another set replaces its link.
    let relinked = gear
        .link_slot("aaron", first, &t250(), None, minute(12))
        .unwrap();
    assert_eq!(relinked.slots.len(), 2);
    assert_eq!(
        relinked.link_for(first).unwrap().finding_id,
        "club-set-titleist-t250-2025"
    );
}

/// M45 P21's decision: a loft typed by hand and the T150 chosen over it are one 7 iron, which the
/// link says by naming the earlier entry. Linking the T150's entry to another set answers which
/// finding it came from, and leaves which club it is as it was.
#[test]
fn a_relink_keeps_the_earlier_entry_it_continues() {
    let (_dir, bags, gear) = stores();
    let by_hand = BagEntry {
        spec: ClubSpec {
            loft_deg: Some(33.0),
            ..ClubSpec::blank(ClubId::SevenIron)
        },
        recorded_at: minute(0),
        retired_at: None,
        provenance: None,
    };
    bags.set_entry("aaron", &by_hand, minute(0)).unwrap();
    let chosen = declare(&bags, &t150(), ClubId::SevenIron, minute(10));
    let mut same_club = gear
        .link_slot("aaron", chosen, &t150(), None, minute(11))
        .unwrap();
    assert_eq!(same_club.slots[0].continues, None);
    same_club.slots[0].continues = Some(minute(0));
    gear.put(&same_club).unwrap();

    let relinked = gear
        .link_slot("aaron", chosen, &t250(), None, minute(12))
        .unwrap();
    let link = relinked.link_for(chosen).unwrap();
    assert_eq!(link.finding_id, "club-set-titleist-t250-2025");
    assert_eq!(link.continues, Some(minute(0)));
}

/// M45 P22: the write half of P21's decision. The golfer says the T150 chosen over a loft typed by
/// hand is the 7 iron that was already in the slot, so the link names the earlier entry. Saying it
/// again writes nothing, and `None` makes the T150 a club of its own again, its finding kept.
#[test]
fn set_continues_joins_a_chosen_entry_to_an_earlier_entry_of_its_slot() {
    let (_dir, bags, gear) = stores();
    bags.set_entry("aaron", &typed_seven(minute(0)), minute(0))
        .unwrap();
    let chosen = declare(&bags, &t150(), ClubId::SevenIron, minute(10));
    gear.link_slot("aaron", chosen, &t150(), None, minute(10))
        .unwrap();

    let joined = gear
        .set_continues("aaron", chosen, Some(minute(0)), minute(11))
        .unwrap();
    assert_eq!(joined.link_for(chosen).unwrap().continues, Some(minute(0)));
    assert_eq!(joined.updated_at, minute(11));
    let again = gear
        .set_continues("aaron", chosen, Some(minute(0)), minute(12))
        .unwrap();
    assert_eq!(again.updated_at, minute(11), "the same answer, unwritten");

    let apart = gear
        .set_continues("aaron", chosen, None, minute(13))
        .unwrap();
    let link = apart.link_for(chosen).unwrap();
    assert_eq!(link.continues, None);
    assert_eq!(link.finding_id, "club-set-titleist-t150-2023");
}

/// An entry typed by hand has no link to hold `continues` (P21's finding 6), an instant the bag never
/// recorded is no entry, and an entry cannot continue itself. Each is refused, and nothing is written.
#[test]
fn set_continues_refuses_a_hand_typed_entry_an_unheld_instant_and_the_entry_itself() {
    let (_dir, bags, gear) = stores();
    bags.set_entry("aaron", &typed_seven(minute(0)), minute(0))
        .unwrap();
    let chosen = declare(&bags, &t150(), ClubId::SevenIron, minute(10));
    gear.link_slot("aaron", chosen, &t150(), None, minute(10))
        .unwrap();
    let typed = EntryKey {
        club: ClubId::SevenIron,
        recorded_at: minute(0),
    };
    assert_eq!(
        refusal(gear.set_continues("aaron", typed, None, minute(11))),
        format!(
            "{typed} was declared by hand and chosen from no finding, so nothing can say it is \
             the same club as an earlier one"
        )
    );
    let unheld = EntryKey {
        club: ClubId::SevenIron,
        recorded_at: minute(5),
    };
    assert_eq!(
        refusal(gear.set_continues("aaron", chosen, Some(minute(5)), minute(11))),
        format!("{unheld} is not in \"aaron\"'s bag, live or retired")
    );
    let itself = invalid(gear.set_continues("aaron", chosen, Some(minute(10)), minute(11)));
    assert!(
        itself.contains("is not before this entry was declared"),
        "{itself}"
    );
    assert_eq!(gear.get("aaron").unwrap().updated_at, minute(10));
}

fn typed_seven(now: Timestamp) -> BagEntry {
    BagEntry {
        spec: ClubSpec {
            loft_deg: Some(33.0),
            ..ClubSpec::blank(ClubId::SevenIron)
        },
        recorded_at: now,
        retired_at: None,
        provenance: None,
    }
}

#[test]
fn a_slot_the_set_does_not_sell_is_refused() {
    let (_dir, bags, gear) = stores();
    let three = BagEntry {
        spec: ClubSpec {
            loft_deg: Some(21.0),
            ..ClubSpec::blank(ClubId::ThreeIron)
        },
        recorded_at: minute(0),
        retired_at: None,
        provenance: None,
    };
    bags.set_entry("aaron", &three, minute(0)).unwrap();
    let key = EntryKey {
        club: ClubId::ThreeIron,
        recorded_at: minute(0),
    };
    assert_eq!(
        refusal(gear.link_slot("aaron", key, &t150(), None, minute(1))),
        format!(
            "\"club-set-titleist-t150-2023\" sells no 3i, so it cannot be the finding {key} was \
             chosen from"
        )
    );
    assert!(!gear.path_for("aaron").exists());
}

#[test]
fn a_new_ball_ends_the_one_in_play_at_the_instant_it_begins() {
    let (_dir, _bags, gear) = stores();
    gear.start_ball("aaron", &ball(), Some("white"), minute(0))
        .unwrap();
    let both = gear
        .start_ball("aaron", &ball(), Some("yellow"), minute(10))
        .unwrap();
    let windows: Vec<_> = both
        .balls
        .iter()
        .map(|stint| (stint.variant.as_deref(), stint.from, stint.to))
        .collect();
    assert_eq!(
        windows,
        [
            (Some("white"), minute(0), Some(minute(10))),
            (Some("yellow"), minute(10), None),
        ]
    );
    assert_eq!(
        both.ball_in_play().unwrap().variant.as_deref(),
        Some("yellow")
    );

    let again = gear
        .start_ball("aaron", &ball(), Some("yellow"), minute(20))
        .unwrap();
    assert_eq!(
        again, both,
        "the ball in play, started again, is not written"
    );
}

#[test]
fn a_clock_gone_back_starts_no_ball() {
    let (_dir, _bags, gear) = stores();
    gear.start_ball("aaron", &ball(), Some("white"), minute(10))
        .unwrap();
    let written = fs::read_to_string(gear.path_for("aaron")).unwrap();
    let message = refusal(gear.start_ball("aaron", &ball(), Some("yellow"), minute(5)));
    assert!(message.contains("the clock has gone back"), "{message}");
    assert_eq!(fs::read_to_string(gear.path_for("aaron")).unwrap(), written);
}

#[test]
fn a_scan_is_added_fitted_drawn_and_the_drawn_head_put_back() {
    let (_dir, bags, gear) = stores();
    let key = declare(&bags, &t150(), ClubId::SevenIron, minute(0));

    let first = gear.mint_scan_id("aaron", ClubId::SevenIron, minute(30));
    assert_eq!(first, "20261118-123000-aaron-7i");
    let added = gear
        .add_scan("aaron", key, &first, true, minute(29), minute(30))
        .unwrap();
    let scan = &added.scans[0];
    assert_eq!(
        (scan.key(), scan.usdz.as_str(), scan.images_dir.as_deref()),
        (
            key,
            "gear/scans/20261118-123000-aaron-7i.usdz",
            Some(".app/scans/20261118-123000-aaron-7i/images")
        )
    );
    assert_eq!((scan.captured_at, scan.fit.as_ref()), (minute(29), None));

    let written = fs::read_to_string(gear.path_for("aaron")).unwrap();
    let unfitted = invalid(gear.set_active_scan("aaron", key, Some(&first), minute(31)));
    assert!(unfitted.contains("has no fit"), "{unfitted}");
    assert_eq!(fs::read_to_string(gear.path_for("aaron")).unwrap(), written);

    gear.set_fit("aaron", &first, fitted(), minute(31)).unwrap();
    let drawn = gear
        .set_active_scan("aaron", key, Some(&first), minute(32))
        .unwrap();
    assert_eq!(drawn.active_scan_for(key).unwrap().scan_id, first);

    let second = gear.mint_scan_id("aaron", ClubId::SevenIron, minute(33));
    gear.add_scan("aaron", key, &second, false, minute(33), minute(33))
        .unwrap();
    gear.set_fit("aaron", &second, fitted(), minute(34))
        .unwrap();
    let swapped = gear
        .set_active_scan("aaron", key, Some(&second), minute(35))
        .unwrap();
    assert_eq!(swapped.active_scans, std::slice::from_ref(&second));
    assert_eq!(swapped.scans[1].images_dir, None, "imported with no images");

    let drawn_head = gear
        .set_active_scan("aaron", key, None, minute(40))
        .unwrap();
    assert!(drawn_head.active_scans.is_empty());
    assert_eq!(drawn_head.scans.len(), 2, "no scan is deleted");
    assert_eq!(drawn_head.active_scan_for(key), None);
    let again = gear
        .set_active_scan("aaron", key, None, minute(41))
        .unwrap();
    assert_eq!(again.updated_at, minute(40));
}

#[test]
fn a_scan_is_of_an_entry_the_bag_holds_and_drawn_only_on_its_own() {
    let (_dir, bags, gear) = stores();
    let seven = declare(&bags, &t150(), ClubId::SevenIron, minute(0));
    let eight = declare(&bags, &t150(), ClubId::EightIron, minute(1));
    let nowhere = EntryKey {
        club: ClubId::NineIron,
        recorded_at: minute(0),
    };
    assert!(
        refusal(gear.add_scan("aaron", nowhere, "s-9i", true, minute(2), minute(2)))
            .contains("is not in \"aaron\"'s bag")
    );

    gear.add_scan("aaron", seven, "s-7i", true, minute(2), minute(2))
        .unwrap();
    assert_eq!(
        refusal(gear.add_scan("aaron", seven, "s-7i", true, minute(3), minute(3))),
        "\"s-7i\" is already one of \"aaron\"'s scans, and a scan is added once"
    );
    assert_eq!(
        refusal(gear.set_fit("aaron", "s-8i", fitted(), minute(3))),
        "\"aaron\" has no scan \"s-8i\""
    );
    gear.set_fit("aaron", "s-7i", fitted(), minute(3)).unwrap();
    assert_eq!(
        refusal(gear.set_active_scan("aaron", eight, Some("s-7i"), minute(4))),
        format!("\"s-7i\" is a scan of {seven}, not of {eight}")
    );

    let written = fs::read_to_string(gear.path_for("aaron")).unwrap();
    let not_a_number = Fit {
        scale: f64::NAN,
        ..fitted()
    };
    assert!(
        invalid(gear.set_fit("aaron", "s-7i", not_a_number, minute(5)))
            .contains("is not a finite number")
    );
    assert_eq!(fs::read_to_string(gear.path_for("aaron")).unwrap(), written);
}

/// The same second, spelled in another offset, is the same id, so the second scan takes `-2`.
#[test]
fn a_minted_scan_id_is_unique_in_the_gear_file() {
    let (_dir, bags, gear) = stores();
    let key = declare(&bags, &t150(), ClubId::SevenIron, minute(0));
    let id = gear.mint_scan_id("aaron", ClubId::SevenIron, minute(30));
    gear.add_scan("aaron", key, &id, true, minute(30), minute(30))
        .unwrap();
    let in_new_york = at("2026-11-18T07:30:00-05:00");
    assert_eq!(
        gear.mint_scan_id("aaron", ClubId::SevenIron, in_new_york),
        format!("{id}-2")
    );
    assert_eq!(
        gear.mint_scan_id("aaron", ClubId::Driver, in_new_york),
        "20261118-123000-aaron-driver"
    );
}

/// A newer build's file, or a damaged one, reads as absent and is never written over.
#[test]
fn a_gear_file_the_store_cannot_read_is_never_written_over() {
    let (_dir, bags, gear) = stores();
    let key = declare(&bags, &t150(), ClubId::SevenIron, minute(0));
    let mut from_a_newer_build = serde_json::to_value(PlayerGear::new("aaron", minute(0))).unwrap();
    from_a_newer_build["putter_cover"] = json!("red");
    for text in [from_a_newer_build.to_string(), "{not json".to_string()] {
        fs::write(gear.path_for("aaron"), &text).unwrap();
        assert_eq!(gear.get("aaron"), None);
        unreadable(gear.read("aaron"));
        unreadable(gear.choose_bag("aaron", &stand_bag(), None, minute(1)));
        unreadable(gear.start_ball("aaron", &ball(), None, minute(1)));
        unreadable(gear.link_slot("aaron", key, &t150(), None, minute(1)));
        unreadable(gear.add_scan("aaron", key, "s", true, minute(1), minute(1)));
        unreadable(gear.set_fit("aaron", "s", fitted(), minute(1)));
        unreadable(gear.set_active_scan("aaron", key, None, minute(1)));
        assert_eq!(fs::read_to_string(gear.path_for("aaron")).unwrap(), text);
    }
}

#[test]
fn a_gear_file_holding_another_golfer_is_not_written_over() {
    let (_dir, _bags, gear) = stores();
    write_json(&gear.path_for("aaron"), &PlayerGear::new("gina", minute(0)));
    assert!(
        refusal(gear.choose_bag("aaron", &stand_bag(), None, minute(1)))
            .ends_with("holds \"gina\"'s gear, not \"aaron\"'s; refusing to overwrite it")
    );
    assert_eq!(gear.get("aaron").unwrap().player_id, "gina");
}

#[test]
fn put_writes_the_file_as_given_and_refuses_one_the_contract_refuses() {
    let (dir, _bags, gear) = stores();
    let mut given = PlayerGear::new("aaron", minute(0));
    given.bag = Some(BagChoice {
        finding_id: "bag-titleist-players-4-stadry-2024".into(),
        variant: None,
        chosen_at: minute(0),
    });
    gear.put(&given).unwrap();
    assert_eq!(gear.get("aaron"), Some(given));
    assert!(!gear.path_for("aaron").with_extension("tmp").exists());

    let escaping = PlayerGear::new("../aaron", minute(0));
    assert!(invalid(gear.put(&escaping)).contains("PlayerGear"));
    assert!(!dir.path().join("aaron.gear.json").exists());
}

// --- Requests -----------------------------------------------------------------------------------

fn requests() -> (tempfile::TempDir, RequestStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = RequestStore::new(dir.path().join("processed").join(REQUESTS_DIR));
    (dir, store)
}

fn takomo() -> NewRequest {
    NewRequest {
        player_id: "aaron".into(),
        kind: GearKind::ClubSet,
        make: "Takomo".into(),
        model: "201 MKII".into(),
        model_year: None,
        notes: "the irons in my bag".into(),
    }
}

#[test]
fn a_request_is_kept_under_a_minted_id_with_its_photo_copied_beside_it() {
    let (dir, store) = requests();
    let picked = dir.path().join("picked").join("IMG_0001.HEIC");
    fs::create_dir_all(picked.parent().unwrap()).unwrap();
    fs::write(&picked, b"the photo's bytes").unwrap();

    let request = store.submit(&takomo(), Some(&picked), minute(0)).unwrap();
    assert_eq!(request.request_id, "20261118-120000-aaron");
    assert_eq!(request.photo.as_deref(), Some("20261118-120000-aaron.heic"));
    assert_eq!(
        (request.requested_at, request.answered_by.as_deref()),
        (minute(0), None)
    );
    assert_eq!(
        (request.make.as_str(), request.model.as_str(), request.kind),
        ("Takomo", "201 MKII", GearKind::ClubSet)
    );
    let photo = store.photo_path(&request).unwrap();
    assert_eq!(photo, store.dir().join("20261118-120000-aaron.heic"));
    assert_eq!(fs::read(&photo).unwrap(), b"the photo's bytes");
    assert!(picked.exists(), "the photo is copied, not moved");
    assert_eq!(store.get(&request.request_id), Some(request.clone()));

    let mut names: Vec<String> = fs::read_dir(store.dir())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["20261118-120000-aaron.heic", "20261118-120000-aaron.json"]
    );
}

#[test]
fn two_requests_in_one_second_get_two_ids() {
    let (_dir, store) = requests();
    let ids: Vec<String> = [minute(0), minute(0), at("2026-11-18T07:00:00-05:00")]
        .into_iter()
        .map(|now| store.submit(&takomo(), None, now).unwrap().request_id)
        .collect();
    assert_eq!(
        ids,
        [
            "20261118-120000-aaron",
            "20261118-120000-aaron-2",
            "20261118-120000-aaron-3",
        ]
    );
}

#[test]
fn a_request_that_asks_for_nothing_writes_nothing() {
    let (dir, store) = requests();
    let nothing = NewRequest {
        make: String::new(),
        model: "  ".into(),
        notes: "\n".into(),
        ..takomo()
    };
    assert!(invalid(store.submit(&nothing, None, minute(0))).contains("asks the lab for nothing"));

    let no_extension = dir.path().join("photo");
    fs::write(&no_extension, b"bytes").unwrap();
    assert!(
        refusal(store.submit(&takomo(), Some(&no_extension), minute(0)))
            .contains("has no extension of letters and digits")
    );

    let not_a_golfer = NewRequest {
        player_id: "../gina".into(),
        ..takomo()
    };
    invalid(store.submit(&not_a_golfer, None, minute(0)));
    assert!(!store.dir().exists());
}

#[test]
fn requests_list_oldest_first_and_pass_over_a_file_that_does_not_read() {
    let (_dir, store) = requests();
    let later = store.submit(&takomo(), None, minute(5)).unwrap();
    let earlier = store
        .submit(
            &NewRequest {
                player_id: "gina".into(),
                ..takomo()
            },
            None,
            minute(1),
        )
        .unwrap();
    fs::write(store.dir().join("torn.json"), "{half").unwrap();
    fs::write(store.dir().join(".DS_Store"), "Finder").unwrap();
    fs::copy(
        store.path_for(&later.request_id),
        store.dir().join("copy.json"),
    )
    .unwrap();

    assert_eq!(store.list_all(), [earlier, later.clone()]);
    assert_eq!(store.get("copy"), None);
    assert!(refusal(store.read("copy")).ends_with(&format!(
        "holds request {:?}, whose file is \"{}.json\"",
        later.request_id, later.request_id
    )));
    unreadable(store.read("torn"));
    assert!(matches!(store.read("nobody"), Ok(None)));
    assert!(RequestStore::new("/nonexistent/gear/requests")
        .list_all()
        .is_empty());
}

#[test]
fn a_request_is_answered_by_a_finding_of_its_kind() {
    let (_dir, store) = requests();
    let asked = store.submit(&takomo(), None, minute(0)).unwrap();
    let id = asked.request_id.as_str();

    let answered = store.answer(id, &t150()).unwrap();
    assert_eq!(
        answered.answered_by.as_deref(),
        Some("club-set-titleist-t150-2023")
    );
    assert_eq!(store.get(id), Some(answered.clone()));
    let written = fs::read_to_string(store.path_for(id)).unwrap();
    assert_eq!(store.answer(id, &t150()).unwrap(), answered);
    assert_eq!(fs::read_to_string(store.path_for(id)).unwrap(), written);

    assert_eq!(
        refusal(store.answer(id, &ball())),
        format!("{id:?} asks for a club_set, and \"ball-titleist-pro-v1-2025\" is a ball finding")
    );
    assert!(refusal(store.answer("20261118-000000-nobody", &t150()))
        .starts_with("there is no request \"20261118-000000-nobody\""));

    let corrected = store.answer(id, &t250()).unwrap();
    assert_eq!(
        corrected.answered_by.as_deref(),
        Some("club-set-titleist-t250-2025")
    );
}
