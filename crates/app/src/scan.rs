//! A club head's scans: where a capture writes, and a model captured or imported kept in the gear
//! file. [M45 P36]
//!
//! Outside `api` because the codegen binds what is `pub` there (rule 7). It adds no store: each scan
//! is `GearStore`'s (`mint_scan_id`, `add_scan`), its files are where `contracts::gear::Scan` puts
//! them (`usdz_path`, `images_path`, which `crate::gear`'s tests hold to the export's folders), and
//! what this holds is the order, the checks before a record, and the words.
//!
//! # The files first, the record second
//!
//! The M45 plan's P4 finding 8: a capture is begun ([`begin`]) by minting the scan's id and making
//! its folders, and nothing is recorded. Swift's capture writes every image into the images folder
//! as it is taken and then builds the model where the slot says, which takes minutes on the phone.
//! Only then is it kept ([`keep`]), and only if the model is there and is a USDZ and an image is in
//! the folder. So a capture the golfer cancels, or one the app is closed in, leaves files no scan
//! names, which ride the next export all the same (C17), and never a scan naming no file. The
//! images are never deleted here, not even on a refusal: they are the raw facts the desk can build a
//! better model from (D11).
//!
//! **The images folder is made empty, and made only once.** `ObjectCaptureSession.start` refuses a
//! folder that holds anything (`directoryNotEmpty`, in the iOS 26.2 SDK), and an id is minted
//! against the gear file alone, which holds no record of a capture begun and not yet kept. So
//! [`begin`] makes the folder with `create_dir`, which fails if it exists, and a second capture of
//! one club begun in the same second is refused rather than handed the first one's folder.
//!
//! # An import
//!
//! A USDZ picked in Files ([`import`]) came with no images. It is copied under the data root, never
//! moved (the picked file is Swift's copy under `tmp/`), then recorded, and a copy whose record is
//! refused is removed again, since this module made it. It is held under `one_writer()` from the
//! mint to the record, so an export never walks a model half copied and two imports in one second
//! mint two ids.
//!
//! # What is checked of a model
//!
//! Only what a USDZ's first bytes say, so a photo, a document or an ordinary zip picked by mistake
//! is refused with a reason rather than kept as a head: a USDZ is a zip archive whose entries are
//! stored, never compressed, and whose first entry is a USD layer (`.usdc`, `.usda` or `.usd`), as
//! Pixar's USDZ specification and Apple's `usdzip` lay it out. Whether RealityKit can draw it is
//! P37's to find when it fits it, since only Swift can load one.
//!
//! # Which club
//!
//! The key the bag screen handed out names the club as the club view does (`bag_scene::stint_named`):
//! an earlier entry the golfer joined to the club in the bag opens that club, and a scan is kept
//! under the key of the entry that stands for it, so the scene finds it by `active_scan_for` of the
//! stint's key (P24's finding 8). **The list holds every scan of the club's entries**, since a scan
//! kept under an entry before the golfer joined it to the club in the bag is a scan of that same
//! physical club.
//!
//! # Fitted, and drawn [M45 P37]
//!
//! A scan is fitted against **the head drawn for the entry that stands for the club**
//! (`stint.key()`'s spec and look, as the bag draws it), whichever entry it was kept under, so its
//! fit stands on the head the golfer sees. `gear::fit` works every number: the automatic fit from the
//! box Swift measured, and each nudge composed into it, which is kept as it is made, so the fit
//! screen has nothing to save and a golfer who leaves it leaves the fit as it stands.
//!
//! **One scan is drawn for a club, whichever of its entries it is kept under** (the plan's P36
//! finding 6): the store holds at most one drawn scan per entry and refuses to draw a scan for any
//! entry but its own, so drawing one ([`draw`]) puts back the drawn head for every other entry of
//! the club first, and the scene looks for the drawn scan over all of them
//! ([`active_for`]). Putting the drawn head back is the same, for every entry. No scan is deleted.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use ::gear::{automatic_fit, fit_matrix, nudged, ClubDrawing, FaceFrame, Nudge, ScanBox};
use analysis::gear::Stint;
use contracts::gear::{gear_slug, EntryKey, Fit, PlayerGear, Scan};
use contracts::Timestamp;

use crate::api::gear::{
    ClubScansView, GearScanView, ScanControlView, ScanFitView, ScanNudge, ScanSlotView,
    ScanStepView, ScanView,
};
use crate::bag_scene::{entry_named, look_of, stint_named};
use crate::gear::{database, stores};
use crate::record::one_writer;
use crate::{club_id, parse_now};

/// What the scan screen says a scan is, at its top. The reasons are D3's: Object Capture draws a
/// thin, shiny shaft poorly, and the head is what usually looks wrong.
const ABOUT: &str = "Only the head is scanned, and it is fitted onto the drawn shaft and grip, \
     since a scan draws a thin, shiny shaft poorly and the head is what usually looks wrong. \
     Every photo a scan takes is kept, and rides the next export, so the lab can build the model \
     again in more detail.";

/// The list's place when a club has no scan.
const NONE: &str = "No scan of this club yet.";

/// The entry the scans of `club` declared at `recorded_at` are kept under, and every entry joined
/// into that club, whose scans are its too (the module doc's *Which club*), or the club view's
/// refusal.
fn scanned_key(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
) -> Result<(EntryKey, Vec<EntryKey>), String> {
    let asked = EntryKey {
        club: club_id(club)?,
        recorded_at: parse_now(recorded_at)?,
    };
    let (bags, gears) = stores(root);
    let held_nowhere = || {
        format!(
            "{player_id:?}'s bag holds no {} declared at {}",
            asked.club, asked.recorded_at
        )
    };
    let bag = bags.get(player_id).ok_or_else(held_nowhere)?;
    let gear = gears.get(player_id);
    let stint = stint_named(&bag, gear.as_ref(), asked).ok_or_else(held_nowhere)?;
    Ok((stint.key(), stint.keys()))
}

/// `club_scans`' body: the gear file's scans of the entry, the newest first.
pub(crate) fn club_scans(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
) -> Result<ClubScansView, String> {
    let club = scanned_key(root, player_id, club, recorded_at)?;
    let (_, gears) = stores(root);
    Ok(scans_view(root, gears.get(player_id).as_ref(), &club))
}

fn scans_view(
    root: &str,
    gear: Option<&PlayerGear>,
    (key, keys): &(EntryKey, Vec<EntryKey>),
) -> ClubScansView {
    let scans: Vec<ScanView> = gear
        .map(|gear| {
            // The file keeps them in the order they were added, which is the order they were
            // minted, so turned round it is the newest first, a scan added this second included.
            gear.scans
                .iter()
                .rev()
                .filter(|scan| keys.contains(&scan.key()))
                .map(|scan| scan_view(root, gear, scan))
                .collect()
        })
        .unwrap_or_default();
    ClubScansView {
        club: key.club.as_str().to_string(),
        recorded_at: key.recorded_at.to_string(),
        about: ABOUT.to_string(),
        none: scans.is_empty().then(|| NONE.to_string()),
        scans,
    }
}

fn scan_view(root: &str, gear: &PlayerGear, scan: &Scan) -> ScanView {
    let images = scan
        .images_dir
        .as_ref()
        .map_or(0, |dir| images_in(&Path::new(root).join(dir)));
    let drawn = gear.active_scans.contains(&scan.scan_id);
    let when = at_words(scan.captured_at);
    let title = match (&scan.images_dir, images) {
        (None, _) => format!("Imported on {when}"),
        (Some(_), 0) => format!("Scanned on {when}, its photos not on this phone"),
        (Some(_), 1) => format!("Scanned on {when}, 1 photo kept"),
        (Some(_), n) => format!("Scanned on {when}, {n} photos kept"),
    };
    let status = match (scan.fit.is_some(), drawn) {
        (false, _) => "Not fitted yet, so the drawn head is shown.",
        (true, true) => "Fitted, and shown in place of the drawn head.",
        (true, false) => "Fitted. The drawn head is shown.",
    };
    ScanView {
        scan_id: scan.scan_id.clone(),
        usdz: Path::new(root).join(&scan.usdz).display().to_string(),
        captured_at: scan.captured_at.to_string(),
        images: i64::try_from(images).unwrap_or(i64::MAX),
        fitted: scan.fit.is_some(),
        drawn,
        title,
        status: status.to_string(),
    }
}

/// What the fit screen says under the club, before the automatic fit and after it.
const HOW_UNFITTED: &str =
    "Not fitted yet. It is fitted from its size as soon as it is drawn here.";
const HOW: &str = "Fitted from its size alone: as long heel to toe as the drawn head, its top up, \
     and set where the drawn head was. Turn and slide it until its hosel meets the shaft and its \
     face looks at you square. Each move is kept as it is made.";

/// The four controls and their buttons (C15's three rotations and a slide), in whole degrees and
/// millimetres. Provisional, P37's, chosen for the Simulator's fixture: a fine step to square a
/// face by eye and a coarse one, and for the face angle a quarter turn, since a box cannot say
/// which way a toe points (`gear::fit`'s module doc). The first real scan on the iPhone is what
/// would revise them.
/// A control's name, its nudge, and its four buttons, each a step and its label.
type Control = (&'static str, ScanNudge, [(i64, &'static str); 4]);

const CONTROLS: [Control; 4] = [
    (
        "Face angle",
        ScanNudge::FaceAngle,
        [
            (-90, "Shut 90°"),
            (-2, "Shut 2°"),
            (2, "Open 2°"),
            (90, "Open 90°"),
        ],
    ),
    (
        "Loft",
        ScanNudge::Loft,
        [
            (-5, "Less 5°"),
            (-1, "Less 1°"),
            (1, "More 1°"),
            (5, "More 5°"),
        ],
    ),
    (
        "Lie",
        ScanNudge::Lie,
        [
            (-5, "Flatter 5°"),
            (-1, "Flatter 1°"),
            (1, "Upright 1°"),
            (5, "Upright 5°"),
        ],
    ),
    (
        "Along the shaft",
        ScanNudge::Slide,
        [
            (-5, "Down 5 mm"),
            (-1, "Down 1 mm"),
            (1, "Up 1 mm"),
            (5, "Up 5 mm"),
        ],
    ),
];

fn controls() -> Vec<ScanControlView> {
    CONTROLS
        .iter()
        .map(|(name, nudge, steps)| ScanControlView {
            name: (*name).to_string(),
            steps: steps
                .iter()
                .map(|(by, label)| ScanStepView {
                    nudge: *nudge,
                    by: *by,
                    label: (*label).to_string(),
                })
                .collect(),
        })
        .collect()
}

/// The scan drawn for a club, kept under any of its entries (the module doc's *Fitted, and
/// drawn*). `pub(crate)` for the scene.
pub(crate) fn active_for<'a>(gear: Option<&'a PlayerGear>, stint: &Stint) -> Option<&'a Scan> {
    let gear = gear?;
    stint
        .keys()
        .into_iter()
        .find_map(|key| gear.active_scan_for(key))
}

/// A scan as a head node draws it, on the head whose face frame is `face`, with no fit for a scan
/// not fitted yet. `pub(crate)` for the scene.
pub(crate) fn drawn_as(root: &str, scan: &Scan, face: &FaceFrame) -> GearScanView {
    GearScanView {
        usdz: Path::new(root).join(&scan.usdz).display().to_string(),
        fit: scan.fit.as_ref().map(|fit| matrix(face, fit)),
    }
}

fn matrix(face: &FaceFrame, fit: &Fit) -> Vec<f64> {
    fit_matrix(face, fit).into_iter().flatten().collect()
}

/// The scene's line for a club drawn with its scan. `pub(crate)` for the scene.
pub(crate) fn drawn_line(scan: &Scan) -> String {
    let how = if scan.images_dir.is_some() {
        "scanned"
    } else {
        "imported"
    };
    format!(
        "Its head is your scan, {how} on {}, fitted on the drawn shaft. Strikes are painted on \
         the drawn head only.",
        at_words(scan.captured_at)
    )
}

/// One scan of one club, and the head it is fitted on.
struct Fitting {
    key: EntryKey,
    gear: PlayerGear,
    scan: Scan,
    face: FaceFrame,
    head: ::gear::DrawnHead,
    lie_deg: f64,
}

/// The club a key names, the scan `scan_id` of it, and the head drawn for the entry that stands
/// for it (the module doc's *Fitted, and drawn*), or why not.
fn fitting(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
    scan_id: &str,
) -> Result<Fitting, String> {
    checked_id(scan_id)?;
    let (key, keys) = scanned_key(root, player_id, club, recorded_at)?;
    let (bags, gears) = stores(root);
    let not_held = || format!("{key} holds no scan {scan_id:?}");
    let gear = gears.get(player_id).ok_or_else(not_held)?;
    let scan = gear
        .scans
        .iter()
        .find(|scan| scan.scan_id == scan_id && keys.contains(&scan.key()))
        .cloned()
        .ok_or_else(not_held)?;
    let bag = bags
        .get(player_id)
        .ok_or_else(|| format!("{player_id:?} has no bag"))?;
    let entry = entry_named(&bag, key).ok_or_else(|| format!("the bag holds no {key}"))?;
    let database = database(root)?;
    let drawing = ClubDrawing::new(&entry.spec, &look_of(&database, Some(&gear), key));
    let drawn = drawing.drawn().map_err(|refused| {
        format!("{key} is not drawn, so its scan cannot be fitted: {refused}")
    })?;
    Ok(Fitting {
        key,
        face: drawn.head.face,
        head: drawn.head,
        lie_deg: drawing.shaft.lie_deg,
        gear,
        scan,
    })
}

fn fit_view(root: &str, fitting: &Fitting) -> ScanFitView {
    let fitted = fitting.scan.fit.is_some();
    ScanFitView {
        club: fitting.key.club.as_str().to_string(),
        recorded_at: fitting.key.recorded_at.to_string(),
        scan: scan_view(root, &fitting.gear, &fitting.scan),
        model: drawn_as(root, &fitting.scan, &fitting.face),
        how: if fitted { HOW } else { HOW_UNFITTED }.to_string(),
        controls: if fitted { controls() } else { Vec::new() },
    }
}

/// `scan_fit`'s body.
pub(crate) fn fit_view_of(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
    scan_id: &str,
) -> Result<ScanFitView, String> {
    let fitting = fitting(root, player_id, club, recorded_at, scan_id)?;
    Ok(fit_view(root, &fitting))
}

/// `fit` kept as `fitting`'s scan's, and the fit screen's answer after it.
fn kept(
    root: &str,
    player_id: &str,
    mut fitting: Fitting,
    fit: Fit,
    now: Timestamp,
) -> Result<ScanFitView, String> {
    let (_, gears) = stores(root);
    let gear = {
        let _one_at_a_time = one_writer();
        gears
            .set_fit(player_id, &fitting.scan.scan_id, fit.clone(), now)
            .map_err(|refused| refused.to_string())?
    };
    fitting.scan.fit = Some(fit);
    fitting.gear = gear;
    Ok(fit_view(root, &fitting))
}

/// `fit_scan`'s body: the automatic fit, kept.
pub(crate) fn fit_automatically(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
    scan_id: &str,
    bounds: &[f64],
    now: &str,
) -> Result<ScanFitView, String> {
    let now = parse_now(now)?;
    let fitting = fitting(root, player_id, club, recorded_at, scan_id)?;
    let [x0, y0, z0, x1, y1, z1] = bounds else {
        return Err(format!(
            "a scan's box is six numbers, its low corner and its high one, not {}",
            bounds.len()
        ));
    };
    let measured = ScanBox {
        low: [*x0, *y0, *z0],
        high: [*x1, *y1, *z1],
    };
    let fit = automatic_fit(&fitting.head, &measured).ok_or_else(|| {
        format!(
            "the scan measured {bounds:?} has no size along one of its sides, so it cannot be fitted \
             by it"
        )
    })?;
    kept(root, player_id, fitting, fit, now)
}

/// `nudge_scan`'s body: one step composed into the fit, kept.
pub(crate) fn nudge(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
    scan_id: &str,
    step: &ScanStepView,
    now: &str,
) -> Result<ScanFitView, String> {
    let now = parse_now(now)?;
    let fitting = fitting(root, player_id, club, recorded_at, scan_id)?;
    let Some(fit) = &fitting.scan.fit else {
        return Err(format!(
            "{scan_id:?} is not fitted yet, so there is no fit to move: it is fitted from its size first"
        ));
    };
    let how = match step.nudge {
        ScanNudge::FaceAngle => Nudge::FaceAngle,
        ScanNudge::Loft => Nudge::Loft,
        ScanNudge::Lie => Nudge::Lie,
        ScanNudge::Slide => Nudge::Slide,
    };
    // Whole degrees and millimetres, which `f64` holds exactly far past any step offered.
    #[allow(clippy::cast_precision_loss)]
    let by = step.by as f64;
    let moved = nudged(fit, &fitting.face, fitting.lie_deg, how, by)
        .ok_or_else(|| format!("{} by {} leaves no fit", step.label, step.by))?;
    kept(root, player_id, fitting, moved, now)
}

/// `draw_scan`'s body (the module doc's *Fitted, and drawn*).
pub(crate) fn draw(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
    scan_id: Option<&str>,
    now: &str,
) -> Result<ClubScansView, String> {
    let now = parse_now(now)?;
    let club = scanned_key(root, player_id, club, recorded_at)?;
    let (key, keys) = &club;
    let (_, gears) = stores(root);
    let _one_at_a_time = one_writer();
    let held = gears.get(player_id);
    let chosen = match scan_id {
        None => None,
        Some(id) => {
            checked_id(id)?;
            let scan = held
                .as_ref()
                .and_then(|gear| {
                    gear.scans
                        .iter()
                        .find(|scan| scan.scan_id == id && keys.contains(&scan.key()))
                })
                .ok_or_else(|| format!("{key} holds no scan {id:?}"))?;
            if scan.fit.is_none() {
                return Err(format!(
                    "{id:?} is not fitted yet, and only a scan fitted on the shaft is drawn"
                ));
            }
            Some((scan.key(), id))
        }
    };
    let mut gear = held;
    let refused = |refused: storage::StoreError| refused.to_string();
    for entry in keys {
        let drawn_here = gear
            .as_ref()
            .and_then(|gear| gear.active_scan_for(*entry))
            .is_some();
        let keeps_it = chosen.is_some_and(|(of, _)| of == *entry);
        if drawn_here && !keeps_it {
            gear = Some(
                gears
                    .set_active_scan(player_id, *entry, None, now)
                    .map_err(refused)?,
            );
        }
    }
    if let Some((of, id)) = chosen {
        gear = Some(
            gears
                .set_active_scan(player_id, of, Some(id), now)
                .map_err(refused)?,
        );
    }
    Ok(scans_view(root, gear.as_ref(), &club))
}

/// `2026-11-25 at 19:40`, in the time's own offset, as the golfer's clock said it.
fn at_words(at: Timestamp) -> String {
    let iso = at.isoformat();
    format!(
        "{} at {}",
        at.date_ymd(),
        iso.get(11..16).unwrap_or_default()
    )
}

/// The capture images in `dir`: every file but a dotted one, since what Object Capture writes
/// beside each photo is its own to name. 0 when the folder is gone.
fn images_in(dir: &Path) -> usize {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
                .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
                .count()
        })
        .unwrap_or(0)
}

/// `begin_scan`'s body (the module doc's *The files first*).
pub(crate) fn begin(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
    now: &str,
) -> Result<ScanSlotView, String> {
    let at = parse_now(now)?;
    let (key, _) = scanned_key(root, player_id, club, recorded_at)?;
    let (_, gears) = stores(root);
    let _one_at_a_time = one_writer();
    let scan_id = gears.mint_scan_id(player_id, key.club, at);
    let usdz = Path::new(root).join(Scan::usdz_path(&scan_id));
    let images = Path::new(root).join(Scan::images_path(&scan_id));
    let made = |what: &str, path: &Path, error: io::Error| {
        format!("the {what} {} could not be made: {error}", path.display())
    };
    for folder in [usdz.parent(), images.parent()].into_iter().flatten() {
        fs::create_dir_all(folder).map_err(|error| made("folder", folder, error))?;
    }
    fs::create_dir(&images).map_err(|error| match error.kind() {
        io::ErrorKind::AlreadyExists => format!(
            "a scan of this {} was begun this second already, as {scan_id}; begin again in a moment",
            key.club
        ),
        _ => made("images folder", &images, error),
    })?;
    Ok(ScanSlotView {
        scan_id,
        images_dir: images.display().to_string(),
        usdz: usdz.display().to_string(),
        captured_at: now.to_string(),
    })
}

/// A scan id that crosses from Dart is the gear file's kind of id, so it cannot name a path outside
/// its folders.
fn checked_id(scan_id: &str) -> Result<(), String> {
    if !scan_id.is_empty() && gear_slug(scan_id) == scan_id {
        return Ok(());
    }
    Err(format!("{scan_id:?} is not a scan id"))
}

/// `keep_scan`'s body (the module doc's *The files first*).
pub(crate) fn keep(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
    scan_id: &str,
    captured_at: &str,
    now: &str,
) -> Result<ClubScansView, String> {
    let now = parse_now(now)?;
    let captured_at = parse_now(captured_at)?;
    checked_id(scan_id)?;
    let club = scanned_key(root, player_id, club, recorded_at)?;
    let key = club.0;
    let usdz = Path::new(root).join(Scan::usdz_path(scan_id));
    if let Some(why) = not_usdz(&usdz) {
        return Err(format!(
            "the capture's model {} is not kept as a scan: {why}. Its photos stay on the phone, and \
             ride the next export",
            usdz.display()
        ));
    }
    let images = Path::new(root).join(Scan::images_path(scan_id));
    if images_in(&images) == 0 {
        return Err(format!(
            "the capture kept no photo in {}, so its model is not kept as a scan",
            images.display()
        ));
    }
    let (_, gears) = stores(root);
    let gear = {
        let _one_at_a_time = one_writer();
        gears
            .add_scan(player_id, key, scan_id, true, captured_at, now)
            .map_err(|refused| refused.to_string())?
    };
    Ok(scans_view(root, Some(&gear), &club))
}

/// `import_scan`'s body (the module doc's *An import*).
pub(crate) fn import(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
    picked: &str,
    now: &str,
) -> Result<ClubScansView, String> {
    let at = parse_now(now)?;
    let club = scanned_key(root, player_id, club, recorded_at)?;
    let key = club.0;
    let picked = Path::new(picked);
    let name = picked.file_name().map_or_else(
        || picked.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    if let Some(why) = not_usdz(picked) {
        return Err(format!("{name} is not a USDZ model: {why}"));
    }
    let (_, gears) = stores(root);
    let _one_at_a_time = one_writer();
    let scan_id = gears.mint_scan_id(player_id, key.club, at);
    let usdz = Path::new(root).join(Scan::usdz_path(&scan_id));
    if let Some(folder) = usdz.parent() {
        fs::create_dir_all(folder).map_err(|error| {
            format!("the folder {} could not be made: {error}", folder.display())
        })?;
    }
    // A model already at the minted id's place is a capture of the same second, never recorded:
    // its file is the capture's, so it is not written over.
    if usdz.exists() {
        return Err(format!(
            "a scan of this {} was begun this second already, as {scan_id}; import again in a moment",
            key.club
        ));
    }
    fs::copy(picked, &usdz).map_err(|error| {
        let _ = fs::remove_file(&usdz);
        format!("{name} could not be copied to {}: {error}", usdz.display())
    })?;
    match gears.add_scan(player_id, key, &scan_id, false, at, at) {
        Ok(gear) => Ok(scans_view(root, Some(&gear), &club)),
        Err(refused) => {
            let _ = fs::remove_file(&usdz);
            Err(refused.to_string())
        }
    }
}

/// Why the file at `path` is not a USDZ, or `None` when its first entry says it is one (the module
/// doc's *What is checked of a model*).
fn not_usdz(path: &Path) -> Option<String> {
    /// A zip's local file header: its signature, then 26 bytes, the name's length at 26.
    const HEADER: usize = 30;
    const SIGNATURE: &[u8; 4] = b"PK\x03\x04";
    let mut head = Vec::new();
    let read = File::open(path).and_then(|file| {
        file.take(HEADER as u64 + u64::from(u16::MAX))
            .read_to_end(&mut head)
    });
    if let Err(error) = read {
        return Some(match error.kind() {
            io::ErrorKind::NotFound => "there is no such file".to_string(),
            _ => format!("it could not be read ({error})"),
        });
    }
    if head.len() < HEADER || &head[..4] != SIGNATURE {
        return Some("it is not a package of files, which a USDZ is".to_string());
    }
    let method = u16::from_le_bytes([head[8], head[9]]);
    let name_length = usize::from(u16::from_le_bytes([head[26], head[27]]));
    let Some(first) = head.get(HEADER..HEADER + name_length) else {
        return Some("its first file's name is cut short".to_string());
    };
    let first = String::from_utf8_lossy(first);
    let layer = Path::new(first.as_ref())
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase());
    if !matches!(layer.as_deref(), Some("usdc" | "usda" | "usd")) {
        return Some(format!("its first file is {first}, not a USD layer"));
    }
    if method != 0 {
        return Some(format!(
            "its first file, {first}, is compressed, which a USDZ's never is"
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A zip's first local header for one entry named `name`, stored or not, and its bytes.
    fn package(name: &str, method: u16, body: &[u8]) -> Vec<u8> {
        let mut bytes = b"PK\x03\x04".to_vec();
        bytes.extend_from_slice(&20u16.to_le_bytes()); // the version needed
        bytes.extend_from_slice(&0u16.to_le_bytes()); // the flags
        bytes.extend_from_slice(&method.to_le_bytes());
        bytes.extend_from_slice(&[0; 16]); // the time, the date, the CRC and the two sizes
        bytes.extend_from_slice(&u16::try_from(name.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes()); // the extra field's length
        bytes.extend_from_slice(name.as_bytes());
        bytes.extend_from_slice(body);
        bytes
    }

    fn written(dir: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn a_usdz_is_a_package_whose_first_file_is_a_stored_usd_layer() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        for layer in ["head.usdc", "head.usda", "HEAD.USD"] {
            let path = written(dir, "ok.usdz", &package(layer, 0, b"PXR-USDC"));
            assert_eq!(not_usdz(&path), None, "{layer}");
        }
        let photo = written(dir, "IMG_0001.usdz", b"\xff\xd8\xff\xe0 a JPEG");
        assert_eq!(
            not_usdz(&photo).as_deref(),
            Some("it is not a package of files, which a USDZ is")
        );
        let zip = written(dir, "notes.usdz", &package("notes.txt", 0, b"text"));
        assert_eq!(
            not_usdz(&zip).as_deref(),
            Some("its first file is notes.txt, not a USD layer")
        );
        let deflated = written(dir, "deflated.usdz", &package("head.usdc", 8, b"x"));
        assert_eq!(
            not_usdz(&deflated).as_deref(),
            Some("its first file, head.usdc, is compressed, which a USDZ's never is")
        );
        let mut short = package("head.usdc", 0, b"");
        short.truncate(33);
        let short = written(dir, "short.usdz", &short);
        assert_eq!(
            not_usdz(&short).as_deref(),
            Some("its first file's name is cut short")
        );
        assert_eq!(
            not_usdz(&dir.join("gone.usdz")).as_deref(),
            Some("there is no such file")
        );
    }

    #[test]
    fn a_scan_id_from_dart_names_no_path_outside_its_folders() {
        assert!(checked_id("20261125-194000-aaron-7i").is_ok());
        for bad in ["", "../aaron", "a/b", "Aaron 7i"] {
            assert_eq!(
                checked_id(bad),
                Err(format!("{bad:?} is not a scan id")),
                "{bad}"
            );
        }
    }

    #[test]
    fn a_scan_is_dated_in_the_offset_it_was_taken_under() {
        let at = Timestamp::parse("2026-11-25T19:40:12-06:00").unwrap();
        assert_eq!(at_words(at), "2026-11-25 at 19:40");
    }
}
