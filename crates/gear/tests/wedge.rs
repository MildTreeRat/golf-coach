//! Wedges (the M45 plan's P16), measured off the mesh as `tests/iron.rs` measures an iron: the face
//! normal's angle to the shaft gives the loft within 0.1°, the sole line's angle to the shaft the
//! lie within 0.1°, the leading edge sits the offset behind the hosel's front within 0.2 mm, and
//! the sole leaves the ground at the bounce within 0.2°, under every sole a grind names. Each sole
//! is drawn as its name says, read off the mesh: its width, and the trailing flat lifted toward
//! the heel or the toe where it is relieved and nowhere else. Every head is a closed, sound solid
//! inside C19's budget with its shaft, with a face frame and the iron's two lettering regions.
//! [M45 P16]

mod common;

use common::{
    assert_sound, group_alone, group_points, group_triangles, groups_alone, groups_triangles,
    ray_hits, Stance,
};
use contracts::club_spec::ShaftMaterial;
use contracts::gear::HeadShape;
use gear::{
    read_gmesh, write_gmesh, DrawnHead, IronHead, IronShape, LetteringRole, Mesh, MeshError,
    ShaftAssembly, WedgeHead, WedgeSole, BOUNCE_RANGE_DEG, CLUB_TRIANGLES, HEAD_TRIANGLES,
    LIE_RANGE_DEG, OFFSET_RANGE_MM, V3, WEDGE_LOFT_RANGE_DEG,
};

const fn wedge(
    loft_deg: f64,
    lie_deg: f64,
    offset_mm: Option<f64>,
    bounce_deg: Option<f64>,
    sole: WedgeSole,
) -> WedgeHead {
    WedgeHead {
        loft_deg,
        lie_deg,
        offset_mm,
        bounce_deg,
        sole,
    }
}

/// A line of wedges for one sole, with the edges of every range: a gap, a sand and a lob wedge as
/// sold, one drawn at the typical offset and bounce, and the extremes (the lowest and highest
/// loft, no bounce and the most, onset and the most offset, the flattest and the most upright
/// lie).
fn line(sole: WedgeSole) -> Vec<(&'static str, WedgeHead)> {
    let (lo, hi) = WEDGE_LOFT_RANGE_DEG;
    vec![
        ("50 gap", wedge(50.0, 64.0, Some(2.5), Some(8.0), sole)),
        ("56 sand", wedge(56.0, 64.0, Some(2.0), Some(14.0), sole)),
        ("60 lob", wedge(60.0, 64.0, Some(1.5), Some(4.0), sole)),
        ("56, typical", wedge(56.0, 64.0, None, None, sole)),
        (
            "lowest loft, no bounce",
            wedge(lo, 63.0, Some(0.0), Some(BOUNCE_RANGE_DEG.0), sole),
        ),
        (
            "highest loft, most bounce, onset",
            wedge(
                hi,
                64.0,
                Some(OFFSET_RANGE_MM.0),
                Some(BOUNCE_RANGE_DEG.1),
                sole,
            ),
        ),
        (
            "flattest lie, most offset",
            wedge(
                54.0,
                LIE_RANGE_DEG.0,
                Some(OFFSET_RANGE_MM.1),
                Some(10.0),
                sole,
            ),
        ),
        (
            "most upright lie",
            wedge(58.0, LIE_RANGE_DEG.1, Some(3.0), Some(12.0), sole),
        ),
    ]
}

fn every_wedge() -> Vec<(String, WedgeHead)> {
    WedgeSole::ALL
        .iter()
        .flat_map(|&sole| {
            line(sole)
                .into_iter()
                .map(move |(name, head)| (format!("{sole:?} {name}"), head))
        })
        .collect()
}

const SAND: WedgeHead = wedge(56.0, 64.0, Some(2.0), Some(12.0), WedgeSole::Standard);

/// The tolerance the closed checks weld positions under, as the other shapes' tests have it.
const WELD_MM: f32 = 1e-3;

/// The blade's solid: the face, its grooves and the body, closed together (P14's and P15's pin).
const BLADE: [&str; 3] = [IronHead::FACE, IronHead::GROOVES, IronHead::BODY];

/// The shaft that fits a wedge: its lie and its hosel, a sand wedge's length.
fn shaft(head: &WedgeHead) -> Mesh {
    ShaftAssembly {
        length_in: 35.25,
        lie_deg: head.lie_deg,
        material: Some(ShaftMaterial::Steel),
        hosel: head.hosel(),
    }
    .mesh()
    .unwrap()
}

fn stance(head: &WedgeHead, mesh: &Mesh) -> Stance {
    Stance::of(
        mesh,
        IronHead::FACE,
        &[IronHead::BODY],
        &shaft(head),
        ShaftAssembly::SHAFT,
    )
}

#[test]
fn a_wedges_loft_lie_offset_and_bounce_are_read_off_the_mesh_under_every_sole() {
    for (name, head) in every_wedge() {
        let mesh = head.mesh().unwrap();
        let m = stance(&head, &mesh);
        let (loft, lie) = (m.loft_deg(), m.lie_deg());
        let offset = m.offset_mm(&mesh, IronHead::HOSEL, IronHead::FACE);
        let bounce = m.bounce_deg(&mesh, IronHead::FACE);
        let (spec_offset, spec_bounce) = (head.drawn_offset_mm(), head.drawn_bounce_deg());
        assert!(
            (loft - head.loft_deg).abs() <= 0.1,
            "{name}: the face is {loft}° to the shaft, for a {}° loft",
            head.loft_deg
        );
        assert!(
            (lie - head.lie_deg).abs() <= 0.1,
            "{name}: the sole line is {lie}° to the shaft, for a {}° lie",
            head.lie_deg
        );
        assert!(
            (offset - spec_offset).abs() <= 0.2,
            "{name}: the leading edge is {offset} mm behind the hosel, for {spec_offset} mm"
        );
        assert!(
            (bounce - spec_bounce).abs() <= 0.2,
            "{name}: the sole's front rises {bounce}° to the leading edge, for {spec_bounce}°"
        );
        // Not wide tolerances in use: the face is one plane and the sole rests on one line.
        assert!((loft - head.loft_deg).abs() < 1e-3, "{name}: {loft}");
        assert!((lie - head.lie_deg).abs() < 1e-3, "{name}: {lie}");
        assert!((offset - spec_offset).abs() < 1e-3, "{name}: {offset}");
        assert!((bounce - spec_bounce).abs() < 1e-2, "{name}: {bounce}");
        // The sole rests on one line along most of the face, whatever the grind lifts behind it.
        let run = m.ground.iter().map(|p| p.x).fold(f64::MIN, f64::max)
            - m.ground.iter().map(|p| p.x).fold(f64::MAX, f64::min);
        assert!(run > 40.0, "{name}: the sole rests on {run} mm");
    }
}

/// How high the head's underside is above the ground at `(x, z)`: the first crossing of a ray up
/// from below the ground there.
fn underside(solid: &[[V3; 3]], x: f64, z: f64) -> f64 {
    let from = V3::new(x, -1.0, z);
    ray_hits(solid, from, V3::Y)
        .first()
        .map(|d| d - 1.0)
        .unwrap_or_else(|| panic!("nothing above ({x}, {z})"))
}

/// The leading edge's `z`: the face's most forward point.
fn leading_z(mesh: &Mesh) -> f64 {
    group_points(mesh, IronHead::FACE)
        .iter()
        .map(|p| p.z)
        .fold(f64::MIN, f64::max)
}

#[test]
fn a_sole_is_lifted_toward_the_heel_and_the_toe_only_where_its_grind_relieves_it() {
    for sole in WedgeSole::ALL {
        for (name, head) in line(sole) {
            let name = format!("{sole:?} {name}");
            let DrawnHead { mesh, face, .. } = head.drawn().unwrap();
            let solid = groups_triangles(&mesh, &BLADE);
            // Under the trailing flat, nine tenths of the way back across the sole: at the
            // grooves' heel end, at the face's centre (between the grooves' ends, and in neither
            // end's relief), and at the grooves' toe end, where the toe starts to round. Each a
            // little off the sections, so no ray runs along an edge.
            let grooves = group_points(&mesh, IronHead::GROOVES);
            let heel = grooves.iter().map(|p| p.x).fold(f64::MIN, f64::max);
            let toe = grooves.iter().map(|p| p.x).fold(f64::MAX, f64::min);
            let z = leading_z(&mesh) - 0.9 * sole.width_mm() + 0.013;
            let [at_heel, middle, at_toe] =
                [heel - 0.37, face.centre().x + 0.29, toe + 0.41].map(|x| underside(&solid, x, z));
            assert!(middle > 0.0, "{name}: the sole rests on its trailing flat");
            if sole.relieves_heel() {
                assert!(
                    at_heel > middle + 0.5,
                    "{name}: the heel is {at_heel} mm up, the middle {middle} mm"
                );
            } else {
                assert!(
                    (at_heel - middle).abs() < 1e-3,
                    "{name}: {at_heel}, {middle}"
                );
            }
            if sole.relieves_toe() {
                assert!(
                    at_toe > middle + 0.5,
                    "{name}: the toe is {at_toe} mm up, the middle {middle} mm"
                );
            } else {
                assert!((at_toe - middle).abs() < 1e-3, "{name}: {at_toe}, {middle}");
            }
        }
    }
}

#[test]
fn a_soles_width_is_its_grinds_measured_across_the_sole() {
    // At a gap wedge's loft the back faces further from straight down than any sole's flats do,
    // so the triangles facing down are the sole's two flats and nothing else, and their run
    // along the target line is the sole's width.
    let mut widths = Vec::new();
    for sole in WedgeSole::ALL {
        let head = wedge(WEDGE_LOFT_RANGE_DEG.0, 64.0, Some(2.0), Some(10.0), sole);
        let mesh = head.mesh().unwrap();
        let downward: Vec<f64> = group_triangles(&mesh, IronHead::BODY)
            .iter()
            .filter(|[a, b, c]| {
                (*b - *a)
                    .cross(*c - *a)
                    .normalized()
                    .is_some_and(|n| n.y < -0.75)
            })
            .flat_map(|t| t.map(|p| p.z))
            .collect();
        let width = downward.iter().fold(f64::MIN, |a, &b| a.max(b))
            - downward.iter().fold(f64::MAX, |a, &b| a.min(b));
        assert!(
            (width - sole.width_mm()).abs() < 1e-3,
            "{sole:?}: {width} mm across, for {} mm",
            sole.width_mm()
        );
        widths.push(width);
    }
    let standard = widths[0];
    assert!(widths[2] > standard + 4.0, "the wide sole: {widths:?}");
    assert!(widths[5] < standard - 4.0, "the narrow sole: {widths:?}");
}

#[test]
fn an_unknown_grind_draws_the_standard_sole() {
    for (make, grind) in [("Titleist", ""), ("Edel", "SMS"), ("Callaway", "Z")] {
        let head = WedgeHead {
            sole: WedgeSole::for_grind(make, grind),
            ..SAND
        };
        assert_eq!(head.mesh().unwrap(), SAND.mesh().unwrap(), "{make} {grind}");
    }
    // And a named one draws its own.
    let m = WedgeHead {
        sole: WedgeSole::for_grind("Titleist", "M"),
        ..SAND
    };
    assert_ne!(m.mesh().unwrap(), SAND.mesh().unwrap());
}

#[test]
fn every_wedge_is_a_closed_sound_solid_inside_c19s_budget() {
    for (name, head) in every_wedge() {
        let mesh = head.mesh().unwrap();
        assert_sound(&mesh);
        let blade = groups_alone(&mesh, &BLADE);
        assert!(blade.is_closed(WELD_MM), "{name}: the blade is open");
        assert!(blade.volume() > 0.0, "{name}: {}", blade.volume());
        let hosel = group_alone(&mesh, IronHead::HOSEL);
        assert!(hosel.is_closed(WELD_MM) && hosel.volume() > 0.0, "{name}");
        for plate in [
            [IronHead::BADGE, IronHead::BADGE_LETTERING],
            [IronHead::TOE_PLATE, IronHead::TOE_LETTERING],
        ] {
            // Every wedge in these ranges has room for both plates.
            assert!(mesh.group(plate[0]).is_some(), "{name}: no {}", plate[0]);
            let solid = groups_alone(&mesh, &plate);
            assert!(solid.is_closed(WELD_MM), "{name}: {plate:?} is open");
            assert!(solid.volume() > 0.0, "{name}: {plate:?}");
        }
        let count = mesh.triangle_count();
        assert!(count <= HEAD_TRIANGLES, "{name}: {count} triangles");
        let club = count + shaft(&head).triangle_count();
        assert!(club <= CLUB_TRIANGLES, "{name}: {club} with its shaft");
    }
}

#[test]
fn a_wedge_has_an_irons_groups_its_face_frame_and_two_lettering_regions() {
    let DrawnHead {
        mesh,
        face,
        lettering,
    } = SAND.drawn().unwrap();
    let named: Vec<(&str, &str)> = mesh
        .groups
        .iter()
        .map(|g| (g.name.as_str(), g.material.as_str()))
        .collect();
    assert_eq!(
        named,
        [
            ("face", "face"),
            ("body", "head"),
            ("hosel", "head"),
            ("grooves", "groove"),
            ("badge", "badge"),
            ("badge-lettering", "badge"),
            ("toe-plate", "head"),
            ("toe-lettering", "head"),
        ]
    );
    let roles: Vec<LetteringRole> = lettering.iter().map(|l| l.role).collect();
    assert_eq!(roles, [LetteringRole::Badge, LetteringRole::Slot]);
    // The face frame is square to the face, its centre on it, and a strike + toward the toe lands
    // away from the heel.
    let normal = common::group_normal(&mesh, IronHead::FACE);
    assert!((face.out() - normal).length() < 1e-6);
    let on_face = group_points(&mesh, IronHead::FACE)[0];
    assert!((face.centre() - on_face).dot(normal).abs() < 1e-4);
    assert!((face.strike(10.0, 0.0) - face.centre()).x < -9.99);
}

#[test]
fn a_wedges_face_is_taller_than_any_irons() {
    // The same loft and lie drawn as each iron shape and as a wedge: the wedge's face reaches
    // furthest up its slope, where the toe is tallest.
    let height = |mesh: &Mesh| {
        let normal = common::group_normal(mesh, IronHead::FACE);
        let up = normal.cross(V3::X).normalized().unwrap();
        let along: Vec<f64> = group_points(mesh, IronHead::FACE)
            .iter()
            .map(|p| p.dot(up))
            .collect();
        along.iter().fold(f64::MIN, |a, &b| a.max(b))
            - along.iter().fold(f64::MAX, |a, &b| a.min(b))
    };
    let tallest_iron = IronShape::ALL
        .iter()
        .map(|&shape| {
            height(
                &IronHead {
                    shape,
                    loft_deg: 56.0,
                    lie_deg: 64.0,
                    offset_mm: Some(2.0),
                    bounce_deg: Some(12.0),
                }
                .mesh()
                .unwrap(),
            )
        })
        .fold(f64::MIN, f64::max);
    let wedge = height(&SAND.mesh().unwrap());
    assert!(wedge > tallest_iron, "{wedge} against {tallest_iron}");
}

#[test]
fn an_unknown_offset_and_bounce_are_drawn_at_the_typical_figures() {
    let unknown = wedge(56.0, 64.0, None, None, WedgeSole::Standard);
    let typical = wedge(
        56.0,
        64.0,
        Some(WedgeHead::TYPICAL_OFFSET_MM),
        Some(WedgeHead::TYPICAL_BOUNCE_DEG),
        WedgeSole::Standard,
    );
    assert_eq!(unknown.mesh().unwrap(), typical.mesh().unwrap());
    assert_ne!(
        unknown.content_hash().unwrap(),
        typical.content_hash().unwrap()
    );
}

#[test]
fn the_cache_key_moves_with_every_input_and_a_wedge_is_not_an_iron() {
    let key = |h: &WedgeHead| h.content_hash().unwrap();
    let base = key(&SAND);
    let changed = [
        WedgeHead {
            loft_deg: 56.5,
            ..SAND
        },
        WedgeHead {
            lie_deg: 63.5,
            ..SAND
        },
        WedgeHead {
            offset_mm: Some(2.5),
            ..SAND
        },
        WedgeHead {
            offset_mm: None,
            ..SAND
        },
        WedgeHead {
            bounce_deg: Some(10.0),
            ..SAND
        },
        WedgeHead {
            bounce_deg: None,
            ..SAND
        },
        WedgeHead {
            sole: WedgeSole::HeelRelief,
            ..SAND
        },
    ];
    for (i, other) in changed.iter().enumerate() {
        assert_ne!(key(other), base, "change {i} kept the key");
        for later in &changed[i + 1..] {
            assert_ne!(key(other), key(later));
        }
    }
    // The same numbers as an iron's head are another part and another key.
    assert_ne!(base, gear::content_hash(IronHead::PART, &SAND).unwrap());
    assert_eq!(WedgeHead::HEAD_SHAPE, HeadShape::Wedge);
    assert_eq!(IronShape::from_head_shape(HeadShape::Wedge), None);
}

#[test]
fn a_wedge_round_trips_through_a_gmesh_file() {
    let mesh = SAND.mesh().unwrap();
    assert_eq!(read_gmesh(&write_gmesh(&mesh).unwrap()).unwrap(), mesh);
}

#[test]
fn a_wedge_that_cannot_be_drawn_is_refused() {
    let refused = |head: WedgeHead, why: &str| match head.mesh() {
        Err(MeshError::Input(message)) => {
            assert!(message.contains(why), "{message:?} does not say {why:?}")
        }
        other => panic!("{why}: {other:?}"),
    };
    let (lo, hi) = WEDGE_LOFT_RANGE_DEG;
    for loft in [lo - 0.1, hi + 0.1, f64::NAN] {
        refused(
            WedgeHead {
                loft_deg: loft,
                ..SAND
            },
            "a loft of",
        );
    }
    for lie in [LIE_RANGE_DEG.0 - 0.1, LIE_RANGE_DEG.1 + 0.1, f64::INFINITY] {
        refused(
            WedgeHead {
                lie_deg: lie,
                ..SAND
            },
            "a lie of",
        );
    }
    for offset in [OFFSET_RANGE_MM.0 - 0.1, OFFSET_RANGE_MM.1 + 0.1] {
        refused(
            WedgeHead {
                offset_mm: Some(offset),
                ..SAND
            },
            "an offset of",
        );
    }
    for bounce in [BOUNCE_RANGE_DEG.0 - 0.1, BOUNCE_RANGE_DEG.1 + 0.1] {
        refused(
            WedgeHead {
                bounce_deg: Some(bounce),
                ..SAND
            },
            "a bounce of",
        );
    }
}
