//! The club view's face map, driven as Dart drives it: a club typed in through setup, its tape strikes
//! stood in through the drill's reader seam, then `face_map` with the key the bag screen hands out,
//! against a scratch data root. [M45 P27]
//!
//! What the M45 plan's P27 asks for, C10: each strike's two offsets placed on the head's face
//! frame, as dots and a heat map painted as raw RGBA with its size, and the toggle offered only when
//! C9's impact rule holds. So the pins are that the map is offered exactly when the right drawer's
//! impact section is (P26's finding 8), that each dot lands where the drawn head's own face frame
//! puts the strike and carries the impact section's number for it, that the images span the face's
//! UV box with the heat map painted exactly when the section shows one, that a strike off the face
//! is counted and not painted, and that a club swapped out keeps its own strikes (D12).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::SystemTime;

use app::api::drill::{drill_progress, TapeIn};
use app::api::gear::{club_view_specs, club_view_stats, face_map, FaceMapView};
use app::api::setup::{create_golfer, get_state, init_state, set_bag_slot, set_state, Handedness};
use app::drill::{record_tape_photo_with, Reading as TapeReadingStub};
use app::Dirs;
use contracts::club::ClubId;
use contracts::gear::Appearance;
use gear::{ClubDrawing, FaceFrame};
use impact::tape::{
    self, Crop, CropGrid, FoundLabel, LabelType, Orientation, TapeMark, TapeReading,
    CROP_PX_PER_MM, STRIKEPRO_IRON,
};
use impact::Frame;
use storage::bag_store::BagStore;
use tempfile::TempDir;

const INSTALL: &str = "a1b2";

/// The 7 iron is typed in at the first and swapped at the second.
const FIRST: &str = "2026-11-13T09:00:00-05:00";
const SWAP: &str = "2026-11-13T10:00:00-05:00";

const UNDER_FIRST: u32 = 9;
const UNDER_SWAP: u32 = 10;

/// Ten strikes about the centre on both axes, within the iron label's printed area: a baseline.
const SPREAD: [(f64, f64); 10] = [
    (3.0, 2.0),
    (-4.0, -1.5),
    (5.0, 4.0),
    (-8.5, 0.5),
    (9.5, -3.0),
    (-11.0, 6.0),
    (11.5, -5.5),
    (-13.0, 1.0),
    (15.0, 8.0),
    (-6.0, -7.0),
];

static PHOTOS: AtomicUsize = AtomicUsize::new(0);

/// A scratch data root with an install id and a golfer, as setup leaves it, and no bag yet.
struct Phone {
    _dir: TempDir,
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
        let mut state = get_state(root.clone());
        state.player_id = Some("aaron".to_string());
        state.club = Some("7i".to_string());
        set_state(root.clone(), state).expect("a state");
        Phone { _dir: dir, root }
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

    fn map(&self, club: &str, recorded_at: &str) -> Option<FaceMapView> {
        face_map(
            self.root.clone(),
            "aaron".into(),
            club.into(),
            recorded_at.into(),
        )
        .unwrap_or_else(|refused| panic!("{refused}"))
    }

    fn impact(&self, club: &str, recorded_at: &str) -> Option<app::api::drill::ProgressView> {
        club_view_stats(
            self.root.clone(),
            "aaron".into(),
            club.into(),
            recorded_at.into(),
        )
        .unwrap_or_else(|refused| panic!("{refused}"))
        .impact
    }

    /// Tape photos of `club`, the `i`th landing at `at[i]`, taken at `hour` and `i + 1` seconds.
    fn tape(&self, club: &str, hour: u32, at: &[(f64, f64)]) {
        for (i, &(h, v)) in at.iter().enumerate() {
            let taken = format!("2026-11-13T{hour:02}:00:{:02}-05:00", i + 1);
            let reading = tape_read(h, v);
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

    /// A raw photo file the stood-in reader never looks at.
    fn raw(&self) -> String {
        let n = PHOTOS.fetch_add(1, Ordering::Relaxed);
        let tmp = Dirs::of(&self.root).app.join("tmp");
        fs::create_dir_all(&tmp).expect("tmp");
        let raw = tmp.join(format!("photo-{n}.rgba"));
        fs::write(&raw, [200u8; 4 * 2 * 4]).expect("a raw photo");
        raw.display().to_string()
    }

    /// The drawn head's face frame for the bag's entry declared at `recorded_at`, built here from
    /// the bag's own spec, as the bag screen draws a club typed in.
    fn face(&self, club: ClubId, recorded_at: &str) -> FaceFrame {
        let bag = BagStore::new(Dirs::of(&self.root).golfers)
            .get("aaron")
            .expect("a bag");
        let spec = bag
            .entries
            .get(&club)
            .filter(|entry| entry.recorded_at.to_string() == recorded_at)
            .or_else(|| {
                bag.retired_for(club)
                    .into_iter()
                    .find(|entry| entry.recorded_at.to_string() == recorded_at)
            })
            .expect("the entry")
            .spec
            .clone();
        ClubDrawing::new(&spec, &Appearance::default())
            .drawn()
            .expect("a drawn club")
            .head
            .face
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

/// One mark read `h` mm toward the toe and `v` mm toward the top line, on a right-handed club's label
/// stuck logo-up.
fn tape_read(h: f64, v: f64) -> TapeReadingStub {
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
                offset_v_mm: v,
                area_mm2: 78.5,
            }],
        }),
        sides: Some(sides),
    }
}

fn close(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9)
}

/// The toggle is offered exactly when the right drawer's impact section is (C10, P26's finding 8):
/// nine strikes are no pattern and neither, the tenth draws both. A club no label fits, the putter,
/// has neither.
#[test]
fn the_face_map_is_offered_exactly_when_the_impact_section_is() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.typed("putter", 3.0, FIRST);
    phone.tape("7i", UNDER_FIRST, &SPREAD[..9]);
    assert!(phone.impact("7i", FIRST).is_none());
    assert!(
        phone.map("7i", FIRST).is_none(),
        "offered with no impact section"
    );

    phone.tape("7i", UNDER_FIRST + 1, &SPREAD[9..]);
    assert!(phone.impact("7i", FIRST).is_some());
    let map = phone.map("7i", FIRST).expect("the face map");
    assert_eq!((map.club.as_str(), map.recorded_at.as_str()), ("7i", FIRST));
    assert!(phone.map("putter", FIRST).is_none(), "offered on a putter");
}

/// C10: each strike lands where the drawn head's own face frame puts its two offsets, in the
/// head's frame and in the face's UVs, and carries the number the impact section's dot carries.
#[test]
fn each_strike_lands_where_the_drawn_heads_face_frame_puts_it_numbered_as_its_dot() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.tape("7i", UNDER_FIRST, &SPREAD);
    let map = phone.map("7i", FIRST).expect("the face map");
    let face = phone.face(ClubId::SevenIron, FIRST);

    assert_eq!(map.group, "face");
    assert_eq!(
        (map.width_mm, map.height_mm),
        (face.uv_size_mm()[0], face.uv_size_mm()[1])
    );
    let frame: Vec<f64> = face.transform().matrix().into_iter().flatten().collect();
    assert_eq!(map.frame, frame);

    assert_eq!(map.dots.len(), SPREAD.len());
    for (dot, &(h, v)) in map.dots.iter().zip(&SPREAD) {
        let at = face.strike(h, v);
        assert!(close(&dot.at_mm, &[at.x, at.y, at.z]), "{dot:?}");
        assert!(close(&dot.uv, &face.strike_uv(h, v)), "{dot:?}");
        assert!(dot.on_face, "{dot:?}");
    }
    // The tape's `+` is toward the toe and the face's `u` runs toe to heel, so the strike furthest
    // toward the toe has the smallest `u`, and the highest the largest `v`.
    let (toe, high) = (8, 8);
    assert!(map.dots.iter().all(|dot| dot.uv[0] >= map.dots[toe].uv[0]));
    assert!(map.dots.iter().all(|dot| dot.uv[1] <= map.dots[high].uv[1]));

    let impact = phone.impact("7i", FIRST).unwrap();
    let mut numbers: Vec<i64> = map.dots.iter().map(|dot| dot.number).collect();
    let mut drawn: Vec<i64> = impact.dots.iter().map(|dot| dot.number).collect();
    numbers.sort_unstable();
    drawn.sort_unstable();
    assert_eq!(numbers, drawn);
    assert_eq!(numbers, (1..=10).collect::<Vec<i64>>());
}

/// Both images span the face's UV box at the same size, as raw RGBA, and the heat map is painted
/// exactly when the impact section shows one, with the section's own sentence otherwise.
#[test]
fn the_images_are_raw_rgba_over_the_faces_box_and_the_heat_map_is_the_sections() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.tape("7i", UNDER_FIRST, &SPREAD);
    let map = phone.map("7i", FIRST).expect("the face map");
    let dots = &map.dots_image;
    assert_eq!(dots.width, (map.width_mm * 4.0).ceil() as i64);
    assert_eq!(dots.height, (map.height_mm * 4.0).ceil() as i64);
    assert_eq!(dots.rgba.len() as i64, dots.width * dots.height * 4);

    let impact = phone.impact("7i", FIRST).unwrap();
    assert!(impact.heat_map.is_some());
    let heat = map.heat_image.as_ref().expect("the heat map");
    assert_eq!((heat.width, heat.height), (dots.width, dots.height));
    assert_eq!(heat.rgba.len(), dots.rgba.len());
    assert_eq!(map.heat_map_needs, impact.heat_map_needs);

    // Each dot's own pixel is painted opaque, and a pixel far from every strike is left clear.
    let pixel = |image: &app::api::gear::FaceImageView, uv: &[f64]| {
        let column = ((uv[0] * image.width as f64) as i64).clamp(0, image.width - 1);
        let row = (((1.0 - uv[1]) * image.height as f64) as i64).clamp(0, image.height - 1);
        let at = ((row * image.width + column) * 4) as usize;
        image.rgba[at..at + 4].to_vec()
    };
    for dot in &map.dots {
        assert_eq!(pixel(dots, &dot.uv)[3], 255, "{dot:?}");
    }
    assert_eq!(pixel(dots, &[0.0, 0.0])[3], 0);
    assert_eq!(pixel(heat, &[0.0, 0.0])[3], 0);
    assert_eq!(map.off_face, None);
}

/// A strike off the face's box keeps its dot and its number, is painted nowhere, and is counted
/// in one line, so a dot missing from the face is never read as a strike missing from the record.
#[test]
fn a_strike_off_the_face_is_counted_and_not_painted() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    let mut strikes = SPREAD;
    strikes[4] = (70.0, 0.0);
    phone.tape("7i", UNDER_FIRST, &strikes);
    let map = phone.map("7i", FIRST).expect("the face map");
    assert_eq!(map.dots.len(), 10);
    let off: Vec<_> = map.dots.iter().filter(|dot| !dot.on_face).collect();
    assert_eq!(off.len(), 1);
    assert!(off[0].uv[0] < 0.0, "past the toe: {:?}", off[0]);
    assert_eq!(
        map.off_face.as_deref(),
        Some("1 strike landed off the drawn face, so it is not painted on it")
    );
}

/// D12: a 7 iron swapped out keeps its own strikes on its face and the new one shows only its own,
/// each numbered from 1, while the drill tab still pools the slot.
#[test]
fn a_swapped_7_iron_keeps_its_own_strikes_on_its_face() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.tape("7i", UNDER_FIRST, &SPREAD);
    phone.typed("7i", 33.0, SWAP);
    let toe: Vec<(f64, f64)> = SPREAD.iter().map(|&(h, v)| (h + 6.0, v)).collect();
    phone.tape("7i", UNDER_SWAP, &toe);

    let old = phone.map("7i", FIRST).expect("the old club's face");
    let new = phone.map("7i", SWAP).expect("the new club's face");
    let tab = drill_progress(phone.root.clone(), "aaron".into(), "7i".into()).unwrap();
    assert_eq!(tab.dots.len(), 20, "the drill tab pools the slot");
    for (map, at, strikes) in [(&old, FIRST, SPREAD.to_vec()), (&new, SWAP, toe)] {
        let face = phone.face(ClubId::SevenIron, at);
        assert_eq!(map.dots.len(), 10);
        for (dot, &(h, v)) in map.dots.iter().zip(&strikes) {
            assert!(close(&dot.uv, &face.strike_uv(h, v)), "{at}: {dot:?}");
        }
        assert_eq!(map.dots.last().map(|dot| dot.number), Some(10));
    }
    assert!(old.dots_image != new.dots_image, "one image for two clubs");
}

/// A club the shapes refuse has no face to paint, so no toggle, though its drawer's impact section
/// stands, and its left drawer says why it is not drawn.
#[test]
fn a_club_the_shapes_refuse_has_no_face_map_though_it_has_impact() {
    let phone = Phone::new();
    phone.typed("7i", 70.0, FIRST);
    phone.tape("7i", UNDER_FIRST, &SPREAD);
    assert!(phone.impact("7i", FIRST).is_some());
    assert!(
        phone.map("7i", FIRST).is_none(),
        "offered on a club not drawn"
    );
    let specs = club_view_specs(
        phone.root.clone(),
        "aaron".into(),
        "7i".into(),
        FIRST.into(),
    )
    .unwrap();
    assert!(specs
        .drawing_note
        .is_some_and(|note| note.starts_with("Not drawn: ")));
}

/// The face map writes nothing and answers the same twice, and a key the bag holds no entry for
/// is refused in the drawers' words.
#[test]
fn the_face_map_writes_nothing_and_refuses_a_key_the_bag_does_not_hold() {
    let phone = Phone::new();
    phone.typed("7i", 34.0, FIRST);
    phone.tape("7i", UNDER_FIRST, &SPREAD);
    let before = phone.files();
    let first = phone.map("7i", FIRST);
    assert!(first.is_some());
    assert_eq!(phone.files(), before);
    assert!(
        phone.map("7i", FIRST) == first,
        "a second call answered otherwise"
    );

    let refused = |player: &str, club: &str, at: &str| {
        face_map(phone.root.clone(), player.into(), club.into(), at.into()).expect_err("refused")
    };
    assert!(refused("aaron", "7i", SWAP).contains("holds no 7i declared at"));
    assert!(refused("aaron", "8i", FIRST).contains("holds no 8i declared at"));
    assert!(refused("aaron", "7x", FIRST).contains("7x"));
    assert!(refused("nobody", "7i", FIRST).contains("holds no 7i"));
}
