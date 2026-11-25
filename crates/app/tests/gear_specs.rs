//! The club view's left drawer, driven as Dart drives it: clubs chosen through the picker's calls
//! or typed in through setup, then `club_view_specs` with the key the bag screen hands out, against
//! a scratch data root and the database the app carries. [M45 P25]
//!
//! What the M45 plan's P25 asks for: **one row per known field of the spec and the finding, none
//! for a blank, and the C21 line when the drawing used a typical value**. So these hold that a row
//! is a value the bag's spec or the finding's look states (never a blank, never the drawing's
//! typical figure), that each is cited to the pages that said it while the finding still says it
//! and to the bag's own provenance once it does not, that a variant's values are cited under the
//! variant, that the key opens the club the bag draws (on the shelf, or joined to the one in the
//! bag), and that the drawer writes nothing.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use app::api::gear::{
    bag_scene, choose_club, club_view_specs, confirm_same_club, gear_database, ClubSpecsView,
    SpecRowView,
};
use app::api::setup::set_bag_slot;
use contracts::club::ClubId;
use contracts::gear::{Colour, Finding, Finish, Source, Variant};
use storage::findings::{read_bundle, GearDatabase, PUSHED_FILE};
use tempfile::TempDir;

const BUNDLED: &str = include_str!("../gear_db.json");

const EARLY: &str = "2026-10-01T09:00:00-04:00";
const NOW: &str = "2026-11-04T20:42:00-05:00";
const LATER: &str = "2026-11-04T20:50:00-05:00";

const T150: &str = "club-set-titleist-t150-2023";
const R9: &str = "club-set-taylormade-r9-460-2009";

fn scratch() -> (TempDir, String) {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let root = dir.path().join("processed").display().to_string();
    (dir, root)
}

fn bundled() -> GearDatabase {
    read_bundle(BUNDLED).expect("the bundled database reads (tests/gear_bundle.rs pins it)")
}

fn finding(database: &GearDatabase, id: &str) -> Finding {
    database
        .get(id)
        .unwrap_or_else(|| panic!("the bundle holds {id}"))
        .clone()
}

fn choose(root: &str, club: &str, id: &str, variant: Option<&str>, now: &str) {
    choose_club(
        root.to_string(),
        "aaron".to_string(),
        club.to_string(),
        id.to_string(),
        variant.map(str::to_string),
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

fn specs(root: &str, club: &str, recorded_at: &str) -> ClubSpecsView {
    club_view_specs(
        root.to_string(),
        "aaron".to_string(),
        club.to_string(),
        recorded_at.to_string(),
    )
    .unwrap_or_else(|refused| panic!("{refused}"))
}

fn rows(view: &ClubSpecsView) -> Vec<&SpecRowView> {
    view.sections
        .iter()
        .flat_map(|section| &section.rows)
        .collect()
}

fn row<'a>(view: &'a ClubSpecsView, field: &str) -> &'a SpecRowView {
    rows(view)
        .into_iter()
        .find(|row| row.field == field)
        .unwrap_or_else(|| panic!("no {field} row in {view:#?}"))
}

fn has(view: &ClubSpecsView, field: &str) -> bool {
    rows(view).iter().any(|row| row.field == field)
}

/// Each section's title and its rows' labels and displays, as the drawer shows them.
fn shown(view: &ClubSpecsView) -> Vec<(String, Vec<(String, String)>)> {
    view.sections
        .iter()
        .map(|section| {
            let rows = section
                .rows
                .iter()
                .map(|row| (row.label.clone(), row.display.clone()))
                .collect();
            (section.title.clone(), rows)
        })
        .collect()
}

/// What a finding's sources say of one path, as a row cites it: the first's title, and a count.
fn cited(finding: &Finding, path: &str) -> String {
    let sources: Vec<&Source> = finding.sources_for(path);
    assert!(!sources.is_empty(), "no source lists {path}");
    match sources.len() {
        1 => sources[0].title.clone(),
        2 => format!("{}, and 1 more source", sources[0].title),
        n => format!("{}, and {} more sources", sources[0].title, n - 1),
    }
}

/// `database` pushed at the next revision, so the phone reads it.
fn push(root: &str, findings: Vec<Finding>) {
    let path = Path::new(root).join(PUSHED_FILE);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let pushed = GearDatabase::new(bundled().revision + 1, findings).unwrap();
    fs::write(&path, serde_json::to_string_pretty(&pushed).unwrap()).unwrap();
    let read = gear_database(root.to_string()).unwrap();
    assert!(
        read.pushed,
        "the pushed copy was passed over: {:?}",
        read.passed_over
    );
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

// --- A row per known value, and none for a blank ---

/// The T150's 7 iron as the committed finding gives it: every value it states is a row in its
/// section, cited to the source that said it, and the eighteen fields it leaves blank are not
/// there at all. Its loft, lie and length are known, so the drawing says nothing.
#[test]
fn a_chosen_club_shows_every_value_it_states_cited_to_its_finding_and_no_blank() {
    let (_dir, root) = scratch();
    choose(&root, "7i", T150, None, NOW);
    let view = specs(&root, "7i", NOW);
    let t150 = finding(&bundled(), T150);

    assert_eq!((view.club.as_str(), view.recorded_at.as_str()), ("7i", NOW));
    assert_eq!(view.title, "Titleist T150 (2023)");
    let pairs = |rows: &[(&str, &str)]| -> Vec<(String, String)> {
        rows.iter()
            .map(|(label, display)| (label.to_string(), display.to_string()))
            .collect()
    };
    assert_eq!(
        shown(&view),
        [
            (
                "Model".to_string(),
                pairs(&[
                    ("Head type", "forged cavity back / players distance iron"),
                    (
                        "Set",
                        "Available 4-PW plus W48; 7i is a mid-iron in the set"
                    ),
                ])
            ),
            (
                "Head".to_string(),
                pairs(&[("Loft", "32°"), ("Lie", "62°"), ("Adjustable hosel", "No")])
            ),
            (
                "Shaft".to_string(),
                pairs(&[
                    ("Model", "True Temper AMT Tour White (stock steel)"),
                    ("Material", "Steel"),
                    ("Flex", "Stiff"),
                ])
            ),
            (
                "Assembly".to_string(),
                pairs(&[("Length", "37 in"), ("Grip", "Golf Pride Tour Velvet 360")])
            ),
            (
                "Performance".to_string(),
                pairs(&[("USGA conforming", "Yes")])
            ),
        ]
    );
    for row in rows(&view) {
        assert_eq!(
            row.source,
            cited(&t150, &format!("clubs.7i.{}", row.field)),
            "{}",
            row.field
        );
        assert!(row.swatches.is_empty(), "{}", row.field);
    }
    assert_eq!(row(&view, "loft_deg").unit.as_deref(), Some("°"));
    assert_eq!(row(&view, "length_in").unit.as_deref(), Some("in"));
    assert_eq!(row(&view, "shaft_flex").unit, None);
    // The bundled T150 gives no look, so there is no `Look` section rather than an empty one.
    assert!(view.sections.iter().all(|section| section.title != "Look"));
    assert_eq!(view.drawing_note, None);
}

/// C21: the T150's 5 iron publishes no loft, lie or length, so it is drawn at the 5-iron's typical
/// three and the club view says so, while the drawer states none of them.
#[test]
fn a_club_drawn_at_a_typical_loft_lie_and_length_says_so_and_has_no_row_for_them() {
    let (_dir, root) = scratch();
    choose(&root, "5i", T150, None, NOW);
    let view = specs(&root, "5i", NOW);

    for blank in ["loft_deg", "lie_deg", "length_in"] {
        assert!(!has(&view, blank), "{blank}");
    }
    assert!(has(&view, "shaft_model"));
    assert_eq!(
        view.drawing_note.as_deref(),
        Some(
            "Drawn with a typical 5-iron loft, lie and length: this club's loft, lie and length \
             are not known"
        )
    );
}

/// A club typed in at the phone states its loft and nothing else, cited to the golfer, and the
/// drawing says which two it took from the table.
#[test]
fn a_typed_club_shows_its_loft_cited_to_the_golfer() {
    let (_dir, root) = scratch();
    typed(&root, "driver", Some(10.5), NOW);
    let view = specs(&root, "driver", NOW);

    assert_eq!(view.title, "Typed in at 10.5°");
    assert_eq!(
        shown(&view),
        [(
            "Head".to_string(),
            vec![("Loft".to_string(), "10.5°".to_string())]
        )]
    );
    assert_eq!(row(&view, "loft_deg").source, "Typed in on 2026-11-04");
    assert_eq!(
        view.drawing_note.as_deref(),
        Some(
            "Drawn with a typical driver lie and length: this club's lie and length are not known"
        )
    );

    // A slot typed with no loft states nothing at all, and the drawer has no section.
    typed(&root, "putter", None, NOW);
    let bare = specs(&root, "putter", NOW);
    assert!(bare.sections.is_empty(), "{:?}", bare.sections);
    assert_eq!(bare.title, "Typed in, with no loft");
}

/// The shapes refuse a 340° 7 iron, so the club is not drawn and the line says so rather than
/// speak of a typical value. The loft is still the bag's, and still a row.
#[test]
fn a_club_the_shapes_refuse_is_said_not_drawn_and_its_values_stay() {
    let (_dir, root) = scratch();
    typed(&root, "7i", Some(340.0), NOW);
    let view = specs(&root, "7i", NOW);

    let note = view.drawing_note.as_deref().unwrap();
    assert!(note.starts_with("Not drawn: "), "{note}");
    assert!(!note.contains("typical"), "{note}");
    assert_eq!(row(&view, "loft_deg").display, "340°");
}

// --- Variants and the look ---

/// The R9 460 is sold in four lofts, each a variant with its own driver: the 10.5° one's values are
/// the variant's, cited under the variant, and the finding's look is a row cited under the base.
#[test]
fn a_variants_own_club_is_cited_under_the_variant() {
    let (_dir, root) = scratch();
    choose(&root, "driver", R9, Some("10-5"), NOW);
    let view = specs(&root, "driver", NOW);
    let r9 = finding(&bundled(), R9);

    assert_eq!(view.title, "TaylorMade R9 460 (2009), 10.5°");
    assert_eq!(row(&view, "loft_deg").display, "10.5°");
    assert_eq!(row(&view, "length_in").display, "45.75 in");
    assert_eq!(row(&view, "shaft_material").display, "Graphite");
    for field in [
        "loft_deg",
        "lie_deg",
        "adjustable_hosel",
        "shaft_material",
        "length_in",
        "swing_weight",
        "grip",
    ] {
        assert_eq!(
            row(&view, field).source,
            cited(&r9, &format!("variants.10-5.clubs.driver.{field}")),
            "{field}"
        );
    }
    let shape = row(&view, "head_shape");
    assert_eq!(
        (shape.label.as_str(), shape.display.as_str()),
        ("Head shape", "Driver")
    );
    assert_eq!(shape.source, cited(&r9, "appearance.head_shape"));
    assert_eq!(view.sections.last().unwrap().title, "Look");
    assert_eq!(view.drawing_note, None);
}

/// A colourway's look lays over the base's field by field, so a field it gives is cited under it
/// and one it does not is cited under the base, and a colour comes with its swatch.
#[test]
fn a_look_is_cited_under_the_variant_where_it_gives_the_field() {
    let (_dir, root) = scratch();
    let database = bundled();
    let mut t150 = finding(&database, T150);
    t150.appearance.finish = Some(Finish::Chrome);
    t150.appearance.head_colours = vec![Colour::parse("#c0c4c8").unwrap()];
    t150.variants.push(Variant {
        id: "black".into(),
        name: "Black".into(),
        clubs: Vec::new(),
        appearance: contracts::gear::Appearance {
            head_colours: vec![
                Colour::parse("#111111").unwrap(),
                Colour::parse("#c0c4c8").unwrap(),
            ],
            ..Default::default()
        },
    });
    t150.sources[1]
        .fields
        .extend(["appearance.finish", "appearance.head_colours"].map(String::from));
    t150.sources.push(Source {
        url: Some("https://www.titleist.com/t150-black".into()),
        title: "T150 Black | Titleist".into(),
        retrieved_at: t150.retrieved_at,
        fields: ["variants.black", "variants.black.appearance.head_colours"]
            .map(String::from)
            .to_vec(),
    });
    let mut findings: Vec<Finding> = database
        .findings
        .iter()
        .filter(|finding| finding.finding_id != T150)
        .cloned()
        .collect();
    findings.push(t150);
    push(&root, findings);

    choose(&root, "7i", T150, Some("black"), NOW);
    let view = specs(&root, "7i", NOW);
    assert_eq!(view.title, "Titleist T150 (2023), Black");
    let look = view.sections.last().unwrap();
    assert_eq!(look.title, "Look");
    let colours = row(&view, "head_colours");
    assert_eq!(colours.display, "#111111, #c0c4c8");
    assert_eq!(
        colours.swatches,
        [vec![0x11, 0x11, 0x11], vec![0xc0, 0xc4, 0xc8]]
    );
    assert_eq!(colours.source, "T150 Black | Titleist");
    let finish = row(&view, "finish");
    assert_eq!(finish.display, "Chrome");
    assert_eq!(
        finish.source,
        "club_catalogue.json's T150 7i row, whose provenance is typed"
    );
    // The variant owns no 7 iron, so the spec's values are still the base's, cited there.
    assert_eq!(
        row(&view, "loft_deg").source,
        "club_catalogue.json's T150 7i row, whose provenance is typed"
    );
}

// --- What a value is cited to once the finding does not say it ---

/// A finding corrected at the lab after the club was chosen changes no bag entry, so the drawer
/// still states the bag's 32°, and cites it to how the bag's entry was made, not to a page that
/// now says 33°. A value the finding still says stays cited to it.
#[test]
fn a_value_the_finding_no_longer_says_is_cited_to_the_bags_own_provenance() {
    let (_dir, root) = scratch();
    choose(&root, "7i", T150, None, NOW);
    let database = bundled();
    let mut corrected = finding(&database, T150);
    let seven = corrected
        .clubs
        .iter_mut()
        .find(|spec| spec.club == ClubId::SevenIron)
        .unwrap();
    seven.loft_deg = Some(33.0);
    let mut findings: Vec<Finding> = database
        .findings
        .iter()
        .filter(|finding| finding.finding_id != T150)
        .cloned()
        .collect();
    findings.push(corrected.clone());
    push(&root, findings);

    let view = specs(&root, "7i", NOW);
    let loft = row(&view, "loft_deg");
    assert_eq!(loft.display, "32°");
    // The T150 is a catalogue finding, so choosing it wrote `catalogue` and the finding's time.
    assert_eq!(loft.source, "The lab's club catalogue, 2026-09-01");
    assert_eq!(
        row(&view, "lie_deg").source,
        cited(&corrected, "clubs.7i.lie_deg")
    );
}

/// A finding the database read no longer holds: the bag's values stay, each cited to the bag's
/// provenance, the look is gone with the finding, and the title says the database lacks it.
#[test]
fn a_finding_the_database_does_not_hold_leaves_the_bags_values_cited_to_the_bag() {
    let (_dir, root) = scratch();
    choose(&root, "driver", R9, Some("10-5"), NOW);
    let database = bundled();
    let kept: Vec<Finding> = database
        .findings
        .iter()
        .filter(|finding| finding.finding_id != R9)
        .cloned()
        .collect();
    push(&root, kept);

    let view = specs(&root, "driver", NOW);
    assert_eq!(
        view.title,
        format!("{R9}, which this gear database does not hold, 10-5")
    );
    assert!(!has(&view, "head_shape"));
    let retrieved = finding(&database, R9).retrieved_at.date_ymd();
    for row in rows(&view) {
        assert_eq!(
            row.source,
            format!("Looked up on the web with claude-code, {retrieved}"),
            "{}",
            row.field
        );
    }
    assert_eq!(row(&view, "loft_deg").display, "10.5°");
}

// --- Which club a key opens ---

/// A club a choice retired is on the shelf and opens with its own values. Once the golfer says the
/// new club is that one, the earlier key opens the club in the bag, as the bag screen shows it.
#[test]
fn a_shelf_club_opens_its_own_values_and_a_joined_one_opens_the_club_in_the_bag() {
    let (_dir, root) = scratch();
    typed(&root, "7i", Some(34.0), EARLY);
    choose(&root, "7i", T150, None, NOW);

    let scene = bag_scene(root.to_string(), "aaron".to_string()).unwrap();
    let shelved = &scene.shelf_clubs[0];
    let old = specs(&root, &shelved.club, &shelved.recorded_at);
    assert_eq!(old.recorded_at, EARLY);
    assert_eq!(old.title, "Typed in at 34°");
    assert_eq!(row(&old, "loft_deg").display, "34°");
    assert_eq!(row(&old, "loft_deg").source, "Typed in on 2026-10-01");
    let in_bag = &scene.clubs[0];
    assert_eq!(
        row(&specs(&root, "7i", &in_bag.recorded_at), "loft_deg").display,
        "32°"
    );

    confirm_same_club(
        root.to_string(),
        "aaron".to_string(),
        "7i".to_string(),
        EARLY.to_string(),
        LATER.to_string(),
    )
    .unwrap();
    let joined = specs(&root, "7i", EARLY);
    assert_eq!(joined.recorded_at, NOW);
    assert_eq!(joined, specs(&root, "7i", NOW));
    assert_eq!(row(&joined, "loft_deg").display, "32°");
}

#[test]
fn a_key_the_bag_does_not_hold_is_refused() {
    let (_dir, root) = scratch();
    let refused = |club: &str, at: &str| {
        club_view_specs(
            root.to_string(),
            "aaron".to_string(),
            club.to_string(),
            at.to_string(),
        )
        .unwrap_err()
    };
    assert_eq!(
        refused("7i", NOW),
        "\"aaron\"'s bag holds no 7i declared at 2026-11-04T20:42:00-05:00"
    );
    choose(&root, "7i", T150, None, NOW);
    assert_eq!(
        refused("7i", LATER),
        "\"aaron\"'s bag holds no 7i declared at 2026-11-04T20:50:00-05:00"
    );
    assert_eq!(
        refused("8i", NOW),
        "\"aaron\"'s bag holds no 8i declared at 2026-11-04T20:42:00-05:00"
    );
    assert!(refused("seven", NOW).contains("is not a club"));
}

/// The drawer reads the bag, the gear file and the database, and writes nothing: no mesh into the
/// cache, since it draws nothing for Swift, and no file else.
#[test]
fn the_drawer_writes_nothing() {
    let (_dir, root) = scratch();
    choose(&root, "5i", T150, None, NOW);
    let before = files(&root);
    specs(&root, "5i", NOW);
    assert_eq!(files(&root), before);
}
