//! "Can't find it? Ask the lab" through the facade, driven as Dart drives it: strings in, views out,
//! against a scratch data root and the database the app carries. [M45 P23]
//!
//! What the M45 plan's P23 asks of the phone's half (D6): `request_gear` keeps a request and a copy
//! of its photo where the export walks (`storage::request_store::REQUESTS_DIR`), and `gear_requests`
//! lists a golfer's requests with what the database the phone reads now holds for each
//! (`crate::gear`'s module doc, *A request*). The export carrying them and the lab's import are
//! `tests/export_roundtrip.rs`' gear cases.

use std::fs;
use std::path::Path;

use app::api::gear::{gear_requests, request_gear, GearAsk, GearKind, GearRequestView};
use contracts::gear::{finding_id, Finding};
use storage::findings::{read_bundle, GearDatabase, PUSHED_FILE};
use storage::request_store::{RequestStore, REQUESTS_DIR};
use tempfile::TempDir;

const BUNDLED: &str = include_str!("../gear_db.json");

const NOW: &str = "2026-11-04T20:42:00-05:00";
const LATER: &str = "2026-11-04T20:50:00-05:00";

const T150: &str = "club-set-titleist-t150-2023";

fn scratch() -> (TempDir, String) {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let root = dir.path().join("processed").display().to_string();
    (dir, root)
}

fn ask(root: &str, make: &str, model: &str, model_year: Option<i64>) -> GearAsk {
    GearAsk {
        root: root.to_string(),
        player_id: "aaron".to_string(),
        kind: GearKind::ClubSet,
        make: make.to_string(),
        model: model.to_string(),
        model_year,
        notes: String::new(),
        photo: None,
        now: NOW.to_string(),
    }
}

fn bundled(id: &str) -> Finding {
    read_bundle(BUNDLED)
        .expect("the bundled database reads (tests/gear_bundle.rs pins it)")
        .get(id)
        .cloned()
        .unwrap_or_else(|| panic!("the bundled database holds {id}"))
}

/// A copy of `finding` as the same model of another year, its id and every spec's year with it.
fn of_year(finding: &Finding, year: i64) -> Finding {
    let mut copy = finding.clone();
    copy.model_year = Some(year);
    copy.finding_id = finding_id(copy.kind, &copy.make, &copy.model, Some(year));
    copy.raw_dir = format!("raw/{}", copy.finding_id);
    for spec in copy.clubs.iter_mut().chain(
        copy.variants
            .iter_mut()
            .flat_map(|variant| variant.clubs.iter_mut()),
    ) {
        spec.model_year = Some(year);
    }
    copy
}

fn push(root: &str, findings: Vec<Finding>) {
    let path = Path::new(root).join(PUSHED_FILE);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let database = GearDatabase::new(1_000, findings).unwrap();
    fs::write(&path, serde_json::to_string_pretty(&database).unwrap()).unwrap();
}

fn found(view: &GearRequestView) -> Vec<&str> {
    view.found
        .iter()
        .map(|hit| hit.finding_id.as_str())
        .collect()
}

#[test]
fn a_request_is_kept_with_a_copy_of_its_photo_and_waits_for_the_lab() {
    let (dir, root) = scratch();
    let picked = dir.path().join("picked").join("IMG_0042.HEIC");
    fs::create_dir_all(picked.parent().unwrap()).unwrap();
    fs::write(&picked, b"a photo of the club").unwrap();

    let view = request_gear(GearAsk {
        notes: "the one with the blue badge".to_string(),
        photo: Some(picked.display().to_string()),
        ..ask(&root, "Titleist", "T200", Some(2024))
    })
    .unwrap();

    // 20:42 in New York is 01:42 UTC the next day, which is what the id is minted in.
    assert_eq!(view.request_id, "20261105-014200-aaron");
    assert_eq!(view.kind, GearKind::ClubSet);
    assert_eq!(view.title, "Titleist T200 (2024)");
    assert_eq!(view.notes, "the one with the blue badge");
    assert_eq!(view.requested_at, NOW);
    assert_eq!(view.status, "Asked 2026-11-04 20:42, waiting for the lab");
    assert!(view.found.is_empty());

    let requests = Path::new(&root).join(REQUESTS_DIR);
    let kept = requests.join("20261105-014200-aaron.heic");
    assert_eq!(view.photo, Some(kept.display().to_string()));
    assert_eq!(fs::read(&kept).unwrap(), b"a photo of the club");
    assert!(picked.is_file(), "copied, never moved");
    let stored = RequestStore::new(&requests)
        .get(&view.request_id)
        .expect("kept where the export walks");
    assert_eq!(stored.answered_by, None);

    assert_eq!(gear_requests(root, "aaron".to_string()).unwrap(), [view]);
}

#[test]
fn a_request_for_what_the_database_holds_names_the_finding() {
    let (_dir, root) = scratch();
    let view = request_gear(ask(&root, "titleist", "t150", Some(2023))).unwrap();
    assert_eq!(found(&view), [T150]);
    assert_eq!(
        view.status,
        "In the gear database now: Titleist T150 (2023)"
    );
    assert_eq!(view.title, "titleist t150 (2023)", "the golfer's own words");

    // The id as asked is folded as a finding's is, so a model spelled with another break is
    // another id, and waits: the search finds it (`tests/gear_choose.rs`), and the lab answers it.
    let spelled = request_gear(GearAsk {
        now: "2026-11-04T20:43:00-05:00".to_string(),
        ..ask(&root, "Titleist", "T-150", Some(2023))
    })
    .unwrap();
    assert!(spelled.found.is_empty(), "{spelled:?}");

    // With no year, every dated finding of the id is named, since which one is theirs to say.
    let t150 = bundled(T150);
    push(&root, vec![t150.clone(), of_year(&t150, 2025)]);
    let undated = request_gear(GearAsk {
        now: LATER.to_string(),
        ..ask(&root, "Titleist", "T150", None)
    })
    .unwrap();
    assert_eq!(
        found(&undated),
        [T150, "club-set-titleist-t150-2025"],
        "{undated:?}"
    );
    assert_eq!(
        undated.status,
        "In the gear database now, 2 models by that name: Titleist T150 (2023), Titleist T150 \
         (2025)"
    );
}

#[test]
fn a_request_naming_no_model_waits_and_is_titled_by_what_it_came_with() {
    let (dir, root) = scratch();
    let picked = dir.path().join("badge.jpg");
    fs::write(&picked, b"a photo").unwrap();
    let pictured = request_gear(GearAsk {
        photo: Some(picked.display().to_string()),
        ..ask(&root, "Titleist", "", None)
    })
    .unwrap();
    assert_eq!(pictured.title, "Titleist");
    assert!(pictured.found.is_empty(), "no model, so nothing can say");
    assert!(pictured.status.ends_with("waiting for the lab"));

    let worded = request_gear(GearAsk {
        kind: GearKind::Bag,
        notes: "grey, with a red stand".to_string(),
        now: LATER.to_string(),
        ..ask(&root, "", "", None)
    })
    .unwrap();
    assert_eq!(worded.title, "A bag, from your notes");
    let photo_only = request_gear(GearAsk {
        kind: GearKind::Ball,
        photo: Some(picked.display().to_string()),
        now: "2026-11-04T20:55:00-05:00".to_string(),
        ..ask(&root, "", "", None)
    })
    .unwrap();
    assert_eq!(photo_only.title, "A ball, from your photo");
}

#[test]
fn a_request_asking_for_nothing_or_with_a_photo_it_cannot_name_keeps_nothing() {
    let (dir, root) = scratch();
    let nameless = dir.path().join("photo");
    fs::write(&nameless, b"a photo").unwrap();
    for refused in [
        ask(&root, "", "", None),
        GearAsk {
            photo: Some(nameless.display().to_string()),
            ..ask(&root, "Titleist", "T200", None)
        },
        GearAsk {
            now: "2026-11-04T20:42:00".to_string(),
            ..ask(&root, "Titleist", "T200", None)
        },
    ] {
        assert!(request_gear(refused.clone()).is_err(), "{refused:?}");
    }
    assert!(!Path::new(&root).join(REQUESTS_DIR).exists());
    assert!(gear_requests(root, "aaron".to_string()).unwrap().is_empty());
}

#[test]
fn each_golfer_sees_their_own_requests_the_newest_first() {
    let (_dir, root) = scratch();
    let first = request_gear(ask(&root, "Titleist", "T200", None)).unwrap();
    let second = request_gear(GearAsk {
        now: LATER.to_string(),
        ..ask(&root, "PING", "Blueprint T", None)
    })
    .unwrap();
    let theirs = request_gear(GearAsk {
        player_id: "sam".to_string(),
        ..ask(&root, "Mizuno", "Pro 245", None)
    })
    .unwrap();

    assert_eq!(
        gear_requests(root.clone(), "aaron".to_string()).unwrap(),
        [second, first]
    );
    assert_eq!(
        gear_requests(root.clone(), "sam".to_string()).unwrap(),
        [theirs]
    );
    assert!(gear_requests(root, "nobody".to_string())
        .unwrap()
        .is_empty());
}
