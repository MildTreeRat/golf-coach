//! A club head's scans through the facade, driven as Dart drives it: strings in, views out, against
//! a scratch data root, with this test writing the files Swift's capture would. [M45 P36]
//!
//! What the M45 plan's P36 asks of Rust's half (C14, and P4's finding 8): a capture is begun with
//! its folders made and nothing recorded, and kept only once its model and its images are where the
//! slot said, so no scan ever names a file that is not there; a USDZ picked in Files is copied, never
//! moved, and kept with no images; a file that is not a USDZ is refused with nothing kept; and every
//! scan is the club's the bag screen names, an earlier entry joined to it included. The export
//! carrying a scan's model and images is `tests/export_roundtrip.rs`' P23 case.

use std::fs;
use std::path::{Path, PathBuf};

use app::api::gear::{
    begin_scan, choose_club, club_scans, confirm_same_club, import_scan, keep_scan, ClubScansView,
    ScanSlotView,
};
use app::api::setup::set_bag_slot;
use contracts::gear::{PlayerGear, Scan};
use tempfile::TempDir;

const EARLY: &str = "2026-10-01T09:00:00-04:00";
const NOW: &str = "2026-11-04T20:42:00-05:00";
const LATER: &str = "2026-11-04T20:50:00-05:00";

const T150: &str = "club-set-titleist-t150-2023";

fn scratch() -> (TempDir, String) {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let root = dir.path().join("processed").display().to_string();
    (dir, root)
}

fn typed(root: &str, club: &str, now: &str) {
    set_bag_slot(
        root.to_string(),
        "aaron".to_string(),
        club.to_string(),
        Some(34.0),
        now.to_string(),
    )
    .unwrap();
}

fn s(text: &str) -> String {
    text.to_string()
}

fn begin(root: &str, club: &str, recorded_at: &str, now: &str) -> Result<ScanSlotView, String> {
    begin_scan(s(root), s("aaron"), s(club), s(recorded_at), s(now))
}

fn keep(root: &str, slot: &ScanSlotView, now: &str) -> Result<ClubScansView, String> {
    keep_scan(
        s(root),
        s("aaron"),
        s("7i"),
        s(NOW),
        slot.scan_id.clone(),
        slot.captured_at.clone(),
        s(now),
    )
}

fn import(
    root: &str,
    recorded_at: &str,
    picked: &Path,
    now: &str,
) -> Result<ClubScansView, String> {
    import_scan(
        s(root),
        s("aaron"),
        s("7i"),
        s(recorded_at),
        picked.display().to_string(),
        s(now),
    )
}

fn scans(root: &str, club: &str, recorded_at: &str) -> ClubScansView {
    club_scans(s(root), s("aaron"), s(club), s(recorded_at))
        .unwrap_or_else(|refused| panic!("{refused}"))
}

/// The gear file as it is on disk, read as the lab reads it.
fn gear_file(root: &str) -> Option<PlayerGear> {
    let path = Path::new(root).join("golfers/aaron.gear.json");
    let text = fs::read_to_string(path).ok()?;
    Some(serde_json::from_str(&text).expect("the gear file reads"))
}

/// The bytes of a package as `usdzip` lays one out: a zip whose first entry is a stored USD layer.
/// Only the first local header is what the facade reads, so the rest is a token.
fn usdz_bytes() -> Vec<u8> {
    let name = b"head.usdc";
    let mut bytes = b"PK\x03\x04".to_vec();
    bytes.extend_from_slice(&[20, 0, 0, 0, 0, 0]); // the version needed, the flags, stored
    bytes.extend_from_slice(&[0; 16]); // the time, the date, the CRC and the two sizes
    bytes.extend_from_slice(&[name.len() as u8, 0, 0, 0]);
    bytes.extend_from_slice(name);
    bytes.extend_from_slice(b"PXR-USDC and the rest of a model");
    bytes
}

/// What Swift's capture leaves: `photos` images in the slot's folder, and the model when `model`.
fn capture(slot: &ScanSlotView, photos: usize, model: bool) {
    for n in 1..=photos {
        fs::write(
            Path::new(&slot.images_dir).join(format!("IMG_{n:04}.HEIC")),
            b"a photo",
        )
        .unwrap();
    }
    if model {
        fs::write(&slot.usdz, usdz_bytes()).unwrap();
    }
}

fn picked(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join("picked").join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, bytes).unwrap();
    path
}

// --- A capture ---

#[test]
fn a_capture_is_kept_only_once_its_model_and_its_photos_are_where_its_slot_said() {
    let (_dir, root) = scratch();
    typed(&root, "7i", NOW);
    let none = scans(&root, "7i", NOW);
    assert!(none.scans.is_empty());
    assert_eq!(none.none.as_deref(), Some("No scan of this club yet."));
    assert!(none.about.starts_with("Only the head is scanned"));

    let slot = begin(&root, "7i", NOW, LATER).unwrap();
    assert_eq!(slot.scan_id, "20261105-015000-aaron-7i");
    assert_eq!(
        Path::new(&slot.images_dir),
        Path::new(&root).join(Scan::images_path(&slot.scan_id))
    );
    assert_eq!(
        Path::new(&slot.usdz),
        Path::new(&root).join(Scan::usdz_path(&slot.scan_id))
    );
    assert_eq!(slot.captured_at, LATER);
    let made: Vec<_> = fs::read_dir(&slot.images_dir).unwrap().collect();
    assert!(
        made.is_empty(),
        "Object Capture refuses a folder that holds anything"
    );
    assert!(Path::new(&slot.usdz).parent().unwrap().is_dir());
    assert!(!Path::new(&slot.usdz).exists());
    assert_eq!(gear_file(&root), None, "a capture begun records nothing");

    // Cut off before the model: the photos stay, and nothing is recorded.
    capture(&slot, 3, false);
    let refused = keep(&root, &slot, LATER).unwrap_err();
    assert!(
        refused.ends_with(
            "is not kept as a scan: there is no such file. Its photos stay on the phone, and ride \
             the next export"
        ),
        "{refused}"
    );
    assert_eq!(gear_file(&root), None);
    assert_eq!(fs::read_dir(&slot.images_dir).unwrap().count(), 3);

    capture(&slot, 0, true);
    let kept = keep(&root, &slot, LATER).unwrap();
    assert_eq!(kept.recorded_at, NOW);
    assert_eq!(kept.none, None);
    let scan = &kept.scans[0];
    assert_eq!(scan.scan_id, slot.scan_id);
    assert_eq!(scan.usdz, slot.usdz);
    assert_eq!(scan.captured_at, LATER);
    assert_eq!(scan.images, 3);
    assert!(!scan.fitted && !scan.drawn);
    assert_eq!(scan.title, "Scanned on 2026-11-04 at 20:50, 3 photos kept");
    assert_eq!(scan.status, "Not fitted yet, so the drawn head is shown.");
    assert_eq!(kept, scans(&root, "7i", NOW));

    let gear = gear_file(&root).expect("the scan is in the gear file");
    let stored = &gear.scans[0];
    assert_eq!(stored.scan_id, slot.scan_id);
    assert_eq!(stored.usdz, Scan::usdz_path(&slot.scan_id));
    assert_eq!(stored.images_dir, Some(Scan::images_path(&slot.scan_id)));
    assert_eq!(stored.fit, None);
    assert!(
        gear.active_scans.is_empty(),
        "an unfitted scan is not drawn"
    );

    let again = keep(&root, &slot, LATER).unwrap_err();
    assert!(again.contains("a scan is added once"), "{again}");
}

#[test]
fn a_capture_with_no_photo_is_not_kept_though_its_model_is_there() {
    let (_dir, root) = scratch();
    typed(&root, "7i", NOW);
    let slot = begin(&root, "7i", NOW, LATER).unwrap();
    capture(&slot, 0, true);
    let refused = keep(&root, &slot, LATER).unwrap_err();
    assert_eq!(
        refused,
        format!(
            "the capture kept no photo in {}, so its model is not kept as a scan",
            slot.images_dir
        )
    );
    assert_eq!(gear_file(&root), None);
    // A dotted file is Object Capture's own and not a photo.
    fs::write(Path::new(&slot.images_dir).join(".DS_Store"), b"").unwrap();
    assert!(keep(&root, &slot, LATER).is_err());
}

#[test]
fn a_second_capture_begun_in_the_same_second_is_refused_rather_than_handed_the_first_ones_folder() {
    let (_dir, root) = scratch();
    typed(&root, "7i", NOW);
    let first = begin(&root, "7i", NOW, LATER).unwrap();
    capture(&first, 2, false);
    let refused = begin(&root, "7i", NOW, LATER).unwrap_err();
    assert_eq!(
        refused,
        format!(
            "a scan of this 7i was begun this second already, as {}; begin again in a moment",
            first.scan_id
        )
    );
    assert_eq!(fs::read_dir(&first.images_dir).unwrap().count(), 2);
    let next = begin(&root, "7i", NOW, "2026-11-04T20:50:01-05:00").unwrap();
    assert_ne!(next.scan_id, first.scan_id);
}

#[test]
fn a_model_that_is_not_a_usdz_is_not_kept_as_a_scan() {
    let (_dir, root) = scratch();
    typed(&root, "7i", NOW);
    let slot = begin(&root, "7i", NOW, LATER).unwrap();
    capture(&slot, 1, false);
    fs::write(&slot.usdz, b"half a model").unwrap();
    let refused = keep(&root, &slot, LATER).unwrap_err();
    assert!(
        refused.contains("is not kept as a scan: it is not a package of files, which a USDZ is"),
        "{refused}"
    );
    assert_eq!(gear_file(&root), None);
}

// --- An import ---

#[test]
fn an_imported_usdz_is_copied_never_moved_and_kept_with_no_images() {
    let (dir, root) = scratch();
    typed(&root, "7i", NOW);
    let file = picked(dir.path(), "head.usdz", &usdz_bytes());
    let kept = import(&root, NOW, &file, LATER).unwrap();
    let scan = &kept.scans[0];
    assert_eq!(scan.title, "Imported on 2026-11-04 at 20:50");
    assert_eq!(scan.images, 0);
    assert_eq!(scan.status, "Not fitted yet, so the drawn head is shown.");
    assert_eq!(fs::read(&scan.usdz).unwrap(), usdz_bytes());
    assert!(file.exists(), "the picked file is left where it was");
    let stored = &gear_file(&root).unwrap().scans[0];
    assert_eq!(stored.images_dir, None);
    assert_eq!(stored.captured_at.to_string(), LATER);

    // Two in one second are two scans, the newest first.
    let second = import(&root, NOW, &file, LATER).unwrap();
    assert_eq!(second.scans.len(), 2);
    assert_eq!(second.scans[0].scan_id, format!("{}-2", scan.scan_id));
    assert_eq!(second.scans[1].scan_id, scan.scan_id);
}

#[test]
fn a_picked_file_that_is_not_a_usdz_is_refused_and_nothing_is_kept() {
    let (dir, root) = scratch();
    typed(&root, "7i", NOW);
    for (name, bytes, why) in [
        (
            "IMG_0001.HEIC",
            b"\0\0\0\x18ftypheic".to_vec(),
            "it is not a package of files, which a USDZ is",
        ),
        (
            "notes.usdz",
            {
                let mut zip = usdz_bytes();
                zip[30..39].copy_from_slice(b"notes.txt");
                zip
            },
            "its first file is notes.txt, not a USD layer",
        ),
    ] {
        let file = picked(dir.path(), name, &bytes);
        assert_eq!(
            import(&root, NOW, &file, LATER).unwrap_err(),
            format!("{name} is not a USDZ model: {why}")
        );
    }
    assert_eq!(
        import(&root, NOW, &dir.path().join("gone.usdz"), LATER).unwrap_err(),
        "gone.usdz is not a USDZ model: there is no such file"
    );
    assert_eq!(gear_file(&root), None);
    assert!(!Path::new(&root).join("gear/scans").exists());
}

// --- Which club ---

#[test]
fn a_key_the_bag_does_not_hold_is_refused_and_writes_nothing() {
    let (dir, root) = scratch();
    typed(&root, "7i", NOW);
    let refusal = "\"aaron\"'s bag holds no 7i declared at 2026-11-04T20:50:00-05:00";
    assert_eq!(
        club_scans(s(&root), s("aaron"), s("7i"), s(LATER)).unwrap_err(),
        refusal
    );
    assert_eq!(begin(&root, "7i", LATER, LATER).unwrap_err(), refusal);
    let file = picked(dir.path(), "head.usdz", &usdz_bytes());
    assert_eq!(import(&root, LATER, &file, LATER).unwrap_err(), refusal);
    assert_eq!(
        begin(&root, "7 iron", NOW, LATER).unwrap_err(),
        "'7 iron' is not a club, e.g. 7i or pw"
    );
    assert!(!Path::new(&root).join("gear").exists());
    assert!(!Path::new(&root).join(".app/scans").exists());
}

#[test]
fn a_scan_is_one_clubs_and_a_joined_entry_scans_the_club_in_the_bag() {
    let (dir, root) = scratch();
    typed(&root, "7i", EARLY);
    typed(&root, "8i", EARLY);
    let file = picked(dir.path(), "head.usdz", &usdz_bytes());
    let before = import(&root, EARLY, &file, EARLY).unwrap();
    assert_eq!(before.recorded_at, EARLY);
    choose_club(s(&root), s("aaron"), s("7i"), s(T150), None, s(NOW)).unwrap();

    // Retired and not joined, the first 7 iron keeps its scan, and the new one has none.
    assert_eq!(scans(&root, "7i", EARLY), before);
    assert_eq!(scans(&root, "7i", NOW).scans, []);

    confirm_same_club(s(&root), s("aaron"), s("7i"), s(EARLY), s(LATER)).unwrap();
    // Joined, the earlier key opens the club in the bag, a new scan is kept under that club's key,
    // and the scan kept before the join is listed with it, since it is of the same club.
    let kept = import(&root, EARLY, &file, LATER).unwrap();
    assert_eq!(kept.recorded_at, NOW);
    let stored = &gear_file(&root).unwrap().scans;
    assert_eq!(stored[0].recorded_at.to_string(), EARLY);
    assert_eq!(stored[1].recorded_at.to_string(), NOW);
    let listed: Vec<&str> = kept
        .scans
        .iter()
        .map(|scan| scan.scan_id.as_str())
        .collect();
    assert_eq!(
        listed,
        [stored[1].scan_id.as_str(), stored[0].scan_id.as_str()]
    );
    assert_eq!(scans(&root, "7i", NOW), kept);
    assert_eq!(scans(&root, "8i", EARLY).scans, []);
}

#[test]
fn a_scan_id_that_is_not_one_is_refused_before_any_path_is_made_of_it() {
    let (_dir, root) = scratch();
    typed(&root, "7i", NOW);
    let refused = keep_scan(
        s(&root),
        s("aaron"),
        s("7i"),
        s(NOW),
        s("../../golfers/aaron"),
        s(LATER),
        s(LATER),
    )
    .unwrap_err();
    assert_eq!(refused, "\"../../golfers/aaron\" is not a scan id");
}
