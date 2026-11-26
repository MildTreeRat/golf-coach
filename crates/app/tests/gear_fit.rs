//! A scanned head fitted onto the drawn shaft and drawn in place of the drawn head, through the
//! facade as Dart drives it: strings in, views out, against a scratch data root, with this test
//! measuring the scan's box as Swift would. [M45 P37]
//!
//! What the M45 plan's P37 asks of Rust's half (C15): the automatic fit from the box alone puts a
//! scan of the drawn head back onto the head the bag draws; each nudge is composed into the fit and
//! kept as it is made; a fitted scan drawn replaces the head on its node in the bag, the row and
//! the shelf, with a line saying so; "use the drawn head" puts the drawn head back and deletes no
//! scan; and one scan is drawn for a club, whichever of its entries it is kept under. The
//! geometry's own pins are `crates/gear/src/fit.rs`'s.

use std::fs;
use std::path::{Path, PathBuf};

use app::api::gear::{
    bag_scene, choose_club, club_scans, confirm_same_club, draw_scan, fit_scan, import_scan,
    nudge_scan, scan_fit, BagSceneView, ClubScansView, GearNodeView, ScanFitView, ScanNudge,
    ScanStepView,
};
use app::api::setup::set_bag_slot;
use contracts::gear::PlayerGear;
use tempfile::TempDir;

const EARLY: &str = "2026-10-01T09:00:00-04:00";
const NOW: &str = "2026-11-04T20:42:00-05:00";
const LATER: &str = "2026-11-04T20:50:00-05:00";
const LATEST: &str = "2026-11-04T21:05:00-05:00";

const T150: &str = "club-set-titleist-t150-2023";

fn scratch() -> (TempDir, String) {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let root = dir.path().join("processed").display().to_string();
    (dir, root)
}

fn s(text: &str) -> String {
    text.to_string()
}

fn typed(root: &str, club: &str, now: &str) {
    set_bag_slot(s(root), s("aaron"), s(club), Some(34.0), s(now)).unwrap();
}

/// A package `import_scan` keeps: a zip whose first entry is a stored USD layer. Swift's half (the
/// model RealityKit reads) is the Simulator test's; here only its box crosses.
fn picked(dir: &Path) -> PathBuf {
    let name = b"head.usdc";
    let mut bytes = b"PK\x03\x04".to_vec();
    bytes.extend_from_slice(&[20, 0, 0, 0, 0, 0]);
    bytes.extend_from_slice(&[0; 16]);
    bytes.extend_from_slice(&[name.len() as u8, 0, 0, 0]);
    bytes.extend_from_slice(name);
    bytes.extend_from_slice(b"PXR-USDC");
    let path = dir.join("picked").join("head.usdz");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, bytes).unwrap();
    path
}

fn import(root: &str, dir: &Path, recorded_at: &str, now: &str) -> ClubScansView {
    import_scan(
        s(root),
        s("aaron"),
        s("7i"),
        s(recorded_at),
        picked(dir).display().to_string(),
        s(now),
    )
    .unwrap()
}

fn scene(root: &str) -> BagSceneView {
    bag_scene(s(root), s("aaron")).unwrap()
}

fn node<'a>(view: &'a BagSceneView, name: &str) -> &'a GearNodeView {
    view.nodes.iter().find(|node| node.name == name).unwrap()
}

fn gear_file(root: &str) -> PlayerGear {
    let text = fs::read_to_string(Path::new(root).join("golfers/aaron.gear.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// The 7 iron's drawn head as the bag scene drew it, read back from its `.gmesh` file in
/// millimetres: the head the Simulator's fixture is a scan of.
fn drawn_head(root: &str, recorded_at: &str) -> Vec<[f64; 3]> {
    let view = scene(root);
    let club = view
        .clubs
        .iter()
        .chain(&view.shelf_clubs)
        .find(|club| club.club == "7i" && club.recorded_at == recorded_at)
        .unwrap();
    let head = node(&view, club.head_node.as_deref().unwrap());
    let mesh = gear::read_gmesh(&fs::read(&head.gmesh).unwrap()).unwrap();
    mesh.positions
        .iter()
        .map(|[x, y, z]| [f64::from(*x), f64::from(*y), f64::from(*z)])
        .collect()
}

/// The box round `points` turned into metres, low corner then high, as Swift's `measure` answers.
fn metres_box(points: &[[f64; 3]]) -> Vec<f64> {
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    for p in points {
        for axis in 0..3 {
            low[axis] = low[axis].min(p[axis] / 1000.0);
            high[axis] = high[axis].max(p[axis] / 1000.0);
        }
    }
    low.into_iter().chain(high).collect()
}

fn placed(matrix: &[f64], p: [f64; 3]) -> [f64; 3] {
    let row = |r: usize| {
        matrix[4 * r] * p[0]
            + matrix[4 * r + 1] * p[1]
            + matrix[4 * r + 2] * p[2]
            + matrix[4 * r + 3]
    };
    [row(0), row(1), row(2)]
}

/// The furthest a scan of `drawn` in metres lands from `drawn` under `matrix`, in millimetres.
fn furthest(matrix: &[f64], drawn: &[[f64; 3]]) -> f64 {
    drawn
        .iter()
        .map(|p| {
            let at = placed(matrix, [p[0] / 1000.0, p[1] / 1000.0, p[2] / 1000.0]);
            ((at[0] - p[0]).powi(2) + (at[1] - p[1]).powi(2) + (at[2] - p[2]).powi(2)).sqrt()
        })
        .fold(0.0, f64::max)
}

fn fit(
    root: &str,
    recorded_at: &str,
    scan_id: &str,
    bounds: Vec<f64>,
    now: &str,
) -> Result<ScanFitView, String> {
    fit_scan(
        s(root),
        s("aaron"),
        s("7i"),
        s(recorded_at),
        s(scan_id),
        bounds,
        s(now),
    )
}

fn step(view: &ScanFitView, nudge: ScanNudge, by: i64) -> ScanStepView {
    view.controls
        .iter()
        .flat_map(|control| &control.steps)
        .find(|step| step.nudge == nudge && step.by == by)
        .cloned()
        .unwrap_or_else(|| panic!("no {nudge:?} step of {by}"))
}

fn draw(
    root: &str,
    recorded_at: &str,
    scan_id: Option<&str>,
    now: &str,
) -> Result<ClubScansView, String> {
    draw_scan(
        s(root),
        s("aaron"),
        s("7i"),
        s(recorded_at),
        scan_id.map(s),
        s(now),
    )
}

#[test]
fn an_imported_scan_of_the_drawn_head_is_fitted_from_its_box_back_onto_the_head_the_bag_draws() {
    let (dir, root) = scratch();
    typed(&root, "7i", NOW);
    let id = import(&root, dir.path(), NOW, NOW).scans[0].scan_id.clone();

    let unfitted = scan_fit(s(&root), s("aaron"), s("7i"), s(NOW), id.clone()).unwrap();
    assert_eq!(unfitted.model.fit, None);
    assert_eq!(
        unfitted.model.usdz,
        format!("{root}/gear/scans/{id}.usdz"),
        "the model Swift reads"
    );
    assert!(
        unfitted.controls.is_empty(),
        "nothing to nudge before a fit"
    );
    assert!(!unfitted.scan.fitted);
    assert!(unfitted.how.starts_with("Not fitted yet."));

    let drawn = drawn_head(&root, NOW);
    let fitted = fit(&root, NOW, &id, metres_box(&drawn), LATER).unwrap();
    let matrix = fitted.model.fit.clone().expect("a fit, as a matrix");
    assert_eq!(matrix.len(), 16);
    assert_eq!(&matrix[12..], [0.0, 0.0, 0.0, 1.0]);
    let off = furthest(&matrix, &drawn);
    assert!(off < 1e-3, "the fixture lands {off} mm off the drawn head");
    assert!(fitted.scan.fitted && !fitted.scan.drawn);
    assert_eq!(fitted.scan.status, "Fitted. The drawn head is shown.");
    assert!(fitted.how.starts_with("Fitted from its size alone"));
    let names: Vec<&str> = fitted.controls.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Face angle", "Loft", "Lie", "Along the shaft"]);
    assert!(fitted
        .controls
        .iter()
        .all(|control| control.steps.len() == 4));

    // Kept, and read back the same: the scale is metres to millimetres, the fit a whole transform.
    let kept = gear_file(&root).scans[0].fit.clone().unwrap();
    assert!((kept.scale - 1000.0).abs() < 1e-6, "{}", kept.scale);
    assert_eq!(gear_file(&root).updated_at.to_string(), LATER);
    assert_eq!(
        scan_fit(s(&root), s("aaron"), s("7i"), s(NOW), id).unwrap(),
        fitted
    );
}

#[test]
fn each_nudge_is_composed_into_the_fit_and_kept_and_an_unfitted_scan_has_none_to_move() {
    let (dir, root) = scratch();
    typed(&root, "7i", NOW);
    let id = import(&root, dir.path(), NOW, NOW).scans[0].scan_id.clone();
    let made_up = ScanStepView {
        nudge: ScanNudge::Loft,
        by: 1,
        label: s("More 1°"),
    };
    let refused = nudge_scan(
        s(&root),
        s("aaron"),
        s("7i"),
        s(NOW),
        id.clone(),
        made_up,
        s(LATER),
    )
    .unwrap_err();
    assert!(refused.contains("is not fitted yet"), "{refused}");
    assert!(gear_file(&root).scans[0].fit.is_none());

    let drawn = drawn_head(&root, NOW);
    let fitted = fit(&root, NOW, &id, metres_box(&drawn), LATER).unwrap();
    let nudge = |view: &ScanFitView, nudge: ScanNudge, by: i64, now: &str| {
        nudge_scan(
            s(&root),
            s("aaron"),
            s("7i"),
            s(NOW),
            id.clone(),
            step(view, nudge, by),
            s(now),
        )
        .unwrap()
    };
    let automatic = gear_file(&root).scans[0].fit.clone();
    let opened = nudge(&fitted, ScanNudge::FaceAngle, 2, LATEST);
    assert_ne!(opened.model.fit, fitted.model.fit);
    assert_ne!(
        gear_file(&root).scans[0].fit,
        automatic,
        "kept as it is made"
    );
    let back = nudge(&opened, ScanNudge::FaceAngle, -2, LATEST);
    let off = furthest(back.model.fit.as_ref().unwrap(), &drawn);
    assert!(off < 1e-3, "open 2° then shut 2° lands {off} mm off");
    let up = nudge(&back, ScanNudge::Slide, 5, LATEST);
    let moved = furthest(up.model.fit.as_ref().unwrap(), &drawn);
    assert!((moved - 5.0).abs() < 1e-3, "up 5 mm moved it {moved} mm");

    // "Fit it again" is the automatic fit once more, in place of every nudge.
    let again = fit(&root, NOW, &id, metres_box(&drawn), LATEST).unwrap();
    assert_eq!(again.model.fit, fitted.model.fit);
}

#[test]
fn a_fitted_scan_drawn_replaces_the_head_in_the_bag_and_the_drawn_head_comes_back_with_no_scan_deleted(
) {
    let (dir, root) = scratch();
    typed(&root, "7i", NOW);
    let id = import(&root, dir.path(), NOW, NOW).scans[0].scan_id.clone();
    let drawn = drawn_head(&root, NOW);
    let fitted = fit(&root, NOW, &id, metres_box(&drawn), LATER).unwrap();

    let before = scene(&root);
    let club = before.clubs.iter().find(|club| club.club == "7i").unwrap();
    assert_eq!(club.scan, None);
    assert!(
        before.nodes.iter().all(|node| node.scan.is_none()),
        "fitted is not drawn"
    );

    let listed = draw(&root, NOW, Some(&id), LATER).unwrap();
    assert!(listed.scans[0].drawn);
    assert_eq!(
        listed.scans[0].status,
        "Fitted, and shown in place of the drawn head."
    );
    let after = scene(&root);
    let club = after.clubs.iter().find(|club| club.club == "7i").unwrap();
    let head = node(&after, club.head_node.as_deref().unwrap());
    let scan = head.scan.as_ref().expect("the head node draws the scan");
    assert_eq!(scan.usdz, format!("{root}/gear/scans/{id}.usdz"));
    assert_eq!(scan.fit, fitted.model.fit, "the fit the fit screen showed");
    assert_eq!(
        head.gmesh,
        node(&before, &head.name).gmesh,
        "the drawn head is still made"
    );
    assert_eq!(
        club.scan.as_deref(),
        Some(
            "Its head is your scan, imported on 2026-11-04 at 20:42, fitted on the drawn shaft. \
             Strikes are painted on the drawn head only."
        )
    );
    let shaft = node(&after, club.shaft_node.as_deref().unwrap());
    assert_eq!(shaft.scan, None, "only the head is scanned (D3)");
    assert_eq!(gear_file(&root).active_scans, std::slice::from_ref(&id));

    let restored = draw(&root, NOW, None, LATEST).unwrap();
    assert!(!restored.scans[0].drawn && restored.scans[0].fitted);
    assert!(scene(&root).nodes.iter().all(|node| node.scan.is_none()));
    let gear = gear_file(&root);
    assert!(gear.active_scans.is_empty());
    assert_eq!(gear.scans.len(), 1, "no scan deleted");
    assert!(gear.scans[0].fit.is_some(), "and its fit kept");
    assert!(Path::new(&scan.usdz).exists());
}

#[test]
fn an_unfitted_scan_is_not_drawn_and_a_box_with_no_size_fits_nothing() {
    let (dir, root) = scratch();
    typed(&root, "7i", NOW);
    let id = import(&root, dir.path(), NOW, NOW).scans[0].scan_id.clone();
    let refused = draw(&root, NOW, Some(&id), LATER).unwrap_err();
    assert!(refused.contains("is not fitted yet"), "{refused}");
    for bounds in [
        vec![0.0, 0.0, 0.0, 0.07, 0.0, 0.03],
        vec![0.0, 0.0, 0.0, 0.07, 0.05],
        vec![0.0, 0.0, 0.0, f64::NAN, 0.05, 0.03],
    ] {
        assert!(
            fit(&root, NOW, &id, bounds.clone(), LATER).is_err(),
            "{bounds:?}"
        );
    }
    let gear = gear_file(&root);
    assert!(gear.scans[0].fit.is_none() && gear.active_scans.is_empty());
    assert_eq!(gear.updated_at.to_string(), NOW, "nothing written");
    let other = draw(&root, NOW, Some("20261104-204200-aaron-8i"), LATER).unwrap_err();
    assert!(other.contains("holds no scan"), "{other}");
}

#[test]
fn one_scan_is_drawn_for_a_club_whichever_entry_it_is_kept_under_and_the_shelf_draws_its_own() {
    let (dir, root) = scratch();
    typed(&root, "7i", EARLY);
    let early = import(&root, dir.path(), EARLY, EARLY).scans[0]
        .scan_id
        .clone();
    let drawn = drawn_head(&root, EARLY);
    fit(&root, EARLY, &early, metres_box(&drawn), EARLY).unwrap();
    draw(&root, EARLY, Some(&early), EARLY).unwrap();
    choose_club(s(&root), s("aaron"), s("7i"), s(T150), None, s(NOW)).unwrap();

    // Retired and not joined, the first 7 iron is on the shelf with its scan drawn on its head.
    let shelved = scene(&root);
    let old = shelved
        .shelf_clubs
        .iter()
        .find(|club| club.recorded_at == EARLY)
        .unwrap();
    assert!(old.scan.is_some());
    let head = node(&shelved, old.head_node.as_deref().unwrap());
    assert!(head.shelved.is_some() && head.scan.is_some());
    let new = shelved.clubs.iter().find(|club| club.club == "7i").unwrap();
    assert_eq!(new.scan, None, "the new 7 iron has no scan");

    // Joined, the scan kept under the earlier entry is the club in the bag's, and drawn on it.
    confirm_same_club(s(&root), s("aaron"), s("7i"), s(EARLY), s(LATER)).unwrap();
    let joined = scene(&root);
    let club = joined.clubs.iter().find(|club| club.club == "7i").unwrap();
    let head = node(&joined, club.head_node.as_deref().unwrap());
    assert!(head.in_bag.is_some() && head.scan.is_some());
    assert_eq!(
        head.scan.as_ref().unwrap().usdz,
        format!("{root}/gear/scans/{early}.usdz")
    );

    // A second scan of the club, kept under the entry in the bag, drawn: the first stops being
    // drawn, so the club has one head.
    let later = import(&root, dir.path(), NOW, LATER).scans[0]
        .scan_id
        .clone();
    let drawn_now = drawn_head(&root, NOW);
    fit(&root, NOW, &later, metres_box(&drawn_now), LATER).unwrap();
    let listed = draw(&root, EARLY, Some(&later), LATEST).unwrap();
    let drawn: Vec<(&str, bool)> = listed
        .scans
        .iter()
        .map(|scan| (scan.scan_id.as_str(), scan.drawn))
        .collect();
    assert_eq!(drawn, [(later.as_str(), true), (early.as_str(), false)]);
    assert_eq!(gear_file(&root).active_scans, std::slice::from_ref(&later));
    let head = node(&scene(&root), club.head_node.as_deref().unwrap()).clone();
    assert_eq!(
        head.scan.unwrap().usdz,
        format!("{root}/gear/scans/{later}.usdz")
    );

    // And the drawn head comes back for every entry of the club.
    draw(&root, NOW, None, LATEST).unwrap();
    assert!(gear_file(&root).active_scans.is_empty());
    assert_eq!(
        club_scans(s(&root), s("aaron"), s("7i"), s(NOW))
            .unwrap()
            .scans
            .len(),
        2
    );
}
