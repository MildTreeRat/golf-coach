//! Putters (the M45 plan's P16), measured off the mesh as `tests/iron.rs` measures an iron: the face
//! normal's angle to the shaft gives the loft within 0.1°, the sole line's angle to the shaft the
//! lie within 0.1°, and the leading edge sits the offset behind the neck's front within 0.2 mm,
//! for a blade and a mallet across their ranges. The neck's foot is buried in the head and its top
//! stands on the shaft's axis and holds the shaft's tip; the face frame sits at the face's centre;
//! the badge is set into a flat of the back and the sight line into the top. Every head is a
//! closed, sound solid inside C19's budget with its shaft. [M45 P16]

mod common;

use common::{
    assert_sound, group_alone, group_normal, group_points, groups_alone, groups_triangles, inside,
    point, rings, Axis, Stance,
};
use contracts::club_spec::ShaftMaterial;
use contracts::gear::HeadShape;
use gear::{
    read_gmesh, write_gmesh, DrawnHead, Hosel, LetteringRole, Mesh, MeshError, PutterHead,
    PutterShape, ShaftAssembly, CLUB_TRIANGLES, HEAD_TRIANGLES, PUTTER_LIE_RANGE_DEG,
    PUTTER_LOFT_RANGE_DEG, PUTTER_OFFSET_RANGE_MM, V3,
};

const fn putter(
    shape: PutterShape,
    loft_deg: f64,
    lie_deg: f64,
    offset_mm: Option<f64>,
) -> PutterHead {
    PutterHead {
        shape,
        loft_deg,
        lie_deg,
        offset_mm,
    }
}

/// One shape across its ranges: a putter as sold, one at the typical offset, and the extremes
/// (no loft and the most, the flattest and the most upright lie, onset and the most offset).
fn spread(shape: PutterShape) -> Vec<(&'static str, PutterHead)> {
    let ((loft_lo, loft_hi), (lie_lo, lie_hi), (off_lo, off_hi)) = (
        PUTTER_LOFT_RANGE_DEG,
        PUTTER_LIE_RANGE_DEG,
        PUTTER_OFFSET_RANGE_MM,
    );
    vec![
        ("as sold", putter(shape, 3.0, 70.0, Some(9.0))),
        ("typical offset", putter(shape, 3.0, 70.0, None)),
        (
            "no loft, no offset",
            putter(shape, loft_lo, 71.0, Some(0.0)),
        ),
        (
            "most loft, most offset",
            putter(shape, loft_hi, 72.0, Some(off_hi)),
        ),
        ("onset", putter(shape, 4.0, 70.0, Some(off_lo))),
        ("flattest lie", putter(shape, 3.0, lie_lo, Some(off_hi))),
        ("most upright lie", putter(shape, 2.0, lie_hi, Some(off_hi))),
        (
            "upright with onset",
            putter(shape, 2.0, lie_hi, Some(off_lo)),
        ),
    ]
}

fn every_putter() -> Vec<(String, PutterHead)> {
    PutterShape::ALL
        .iter()
        .flat_map(|&shape| {
            spread(shape)
                .into_iter()
                .map(move |(name, head)| (format!("{shape:?} {name}"), head))
        })
        .collect()
}

const BLADE: PutterHead = putter(PutterShape::Blade, 3.0, 70.0, Some(9.0));

/// The tolerance the closed checks weld positions under, as the other shapes' tests have it.
const WELD_MM: f32 = 1e-3;

/// The head's solid: its face and its body, closed together.
const HEAD: [&str; 2] = [PutterHead::FACE, PutterHead::BODY];

/// The shaft that fits a putter: its lie and its neck, 34 inches.
fn shaft(head: &PutterHead) -> Mesh {
    ShaftAssembly {
        length_in: 34.0,
        lie_deg: head.lie_deg,
        material: Some(ShaftMaterial::Steel),
        hosel: head.hosel(),
    }
    .mesh()
    .unwrap()
}

fn stance(head: &PutterHead, mesh: &Mesh) -> Stance {
    Stance::of(
        mesh,
        PutterHead::FACE,
        &[PutterHead::BODY],
        &shaft(head),
        ShaftAssembly::SHAFT,
    )
}

#[test]
fn a_putters_loft_lie_and_offset_are_read_off_the_mesh() {
    for (name, head) in every_putter() {
        let mesh = head.mesh().unwrap();
        let m = stance(&head, &mesh);
        let (loft, lie) = (m.loft_deg(), m.lie_deg());
        let offset = m.offset_mm(&mesh, PutterHead::HOSEL, PutterHead::FACE);
        let spec = head.drawn_offset_mm();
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
            (offset - spec).abs() <= 0.2,
            "{name}: the leading edge is {offset} mm behind the neck, for {spec} mm"
        );
        // Not wide tolerances in use: the face is one plane, the sole rests on one line, and the
        // neck's front is a vertex.
        assert!((loft - head.loft_deg).abs() < 1e-3, "{name}: {loft}");
        assert!((lie - head.lie_deg).abs() < 1e-3, "{name}: {lie}");
        assert!((offset - spec).abs() < 1e-3, "{name}: {offset}");
    }
}

#[test]
fn the_sole_rests_on_one_line_heel_to_toe_and_nothing_is_below_it() {
    for (name, head) in every_putter() {
        let mesh = head.mesh().unwrap();
        let m = stance(&head, &mesh);
        let lowest = mesh.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        assert!(
            lowest.abs() < 1e-6,
            "{name}: the lowest point is at {lowest}"
        );
        // One line: every resting point at one distance along the target, across the head.
        let along: Vec<f64> = m.ground.iter().map(|p| p.dot(m.target)).collect();
        let spread = along.iter().fold(f64::MIN, |a, &b| a.max(b))
            - along.iter().fold(f64::MAX, |a, &b| a.min(b));
        assert!(
            spread < 1e-3,
            "{name}: the resting points spread {spread} mm"
        );
        let run = m.ground.iter().map(|p| p.x).fold(f64::MIN, f64::max)
            - m.ground.iter().map(|p| p.x).fold(f64::MAX, f64::min);
        assert!(run > 90.0, "{name}: the sole rests on {run} mm");
        // The face is square: its normal has nothing along the sole line.
        assert!(m.normal.dot(m.sole).abs() < 1e-6, "{name}");
    }
}

#[test]
fn the_neck_stands_on_the_shafts_axis_holds_its_tip_and_is_buried_in_the_head() {
    for (name, head) in every_putter() {
        let mesh = head.mesh().unwrap();
        let shaft = shaft(&head);
        let axis = Axis::principal(&group_points(&shaft, ShaftAssembly::SHAFT));
        let fit: Hosel = head.hosel();
        let neck = group_points(&mesh, PutterHead::HOSEL);
        // Above the jog, the neck is a plain tube round the shaft's axis, from below the shaft's
        // tip to its flat top, which is the neck's highest ring at its diameter.
        let tip = fit.top_mm - fit.bore_mm;
        let straight: Vec<V3> = neck
            .iter()
            .copied()
            .filter(|&p| axis.along(p) >= tip - 0.5)
            .collect();
        assert!(straight.len() >= 48, "{name}: {} points", straight.len());
        let ring = rings(&straight, &axis, 0.05);
        for r in &ring {
            if r.most > 1.0 {
                assert!(
                    (r.least - fit.outer_diameter_mm / 2.0).abs() < 0.01
                        && (r.most - fit.outer_diameter_mm / 2.0).abs() < 0.01,
                    "{name}: {r:?}"
                );
            }
        }
        let top = neck.iter().map(|&p| axis.along(p)).fold(f64::MIN, f64::max);
        assert!((top - fit.top_mm).abs() < 0.01, "{name}: the top at {top}");
        // The shaft's tip is inside it.
        let shaft_bottom = group_points(&shaft, ShaftAssembly::SHAFT)
            .iter()
            .map(|&p| axis.along(p))
            .fold(f64::MAX, f64::min);
        assert!((shaft_bottom - tip).abs() < 0.01, "{name}: {shaft_bottom}");
        // Its foot is inside the head: every point of the neck below the face's top edge.
        let solid = groups_triangles(&mesh, &HEAD);
        let face_top = group_points(&mesh, PutterHead::FACE)
            .iter()
            .map(|p| p.y)
            .fold(f64::MIN, f64::max);
        let buried: Vec<V3> = neck
            .iter()
            .copied()
            .filter(|p| p.y < face_top - 2.5)
            .collect();
        assert!(buried.len() >= 12, "{name}: {} buried points", buried.len());
        for p in buried {
            assert!(
                inside(&solid, p),
                "{name}: the neck's foot pokes out at {p:?}"
            );
        }
        // And it never crosses in front of the face below the top edge: a putter's neck rises
        // from behind its face.
        let face_front = group_points(&mesh, PutterHead::FACE)
            .iter()
            .map(|p| p.z)
            .fold(f64::MIN, f64::max);
        for p in neck.iter().filter(|p| p.y < face_top) {
            assert!(
                p.z < face_front,
                "{name}: the neck is ahead of the face at {p:?}"
            );
        }
    }
}

#[test]
fn every_putter_is_a_closed_sound_solid_inside_c19s_budget() {
    for (name, head) in every_putter() {
        let mesh = head.mesh().unwrap();
        assert_sound(&mesh);
        let body = groups_alone(&mesh, &HEAD);
        assert!(body.is_closed(WELD_MM), "{name}: the head is open");
        assert!(body.volume() > 0.0, "{name}: {}", body.volume());
        for group in [PutterHead::FACE, PutterHead::BODY] {
            assert!(!group_alone(&mesh, group).is_closed(WELD_MM), "{group}");
        }
        for parts in [
            &[PutterHead::HOSEL][..],
            &[PutterHead::BADGE, PutterHead::BADGE_LETTERING],
            &[PutterHead::SIGHT_LINE],
        ] {
            assert!(mesh.group(parts[0]).is_some(), "{name}: no {}", parts[0]);
            let solid = groups_alone(&mesh, parts);
            assert!(solid.is_closed(WELD_MM), "{name}: {parts:?} is open");
            assert!(solid.volume() > 0.0, "{name}: {parts:?}");
        }
        let count = mesh.triangle_count();
        assert!(count <= HEAD_TRIANGLES, "{name}: {count} triangles");
        let club = count + shaft(&head).triangle_count();
        assert!(club <= CLUB_TRIANGLES, "{name}: {club} with its shaft");
    }
}

#[test]
fn a_mallet_is_deeper_and_longer_than_a_blade_measured_off_the_head() {
    let extent = |head: &PutterHead, along: fn(&V3) -> f64| {
        let mesh = head.mesh().unwrap();
        let values: Vec<f64> = HEAD
            .iter()
            .flat_map(|group| group_points(&mesh, group))
            .map(|p| along(&p))
            .collect();
        values.iter().fold(f64::MIN, |a, &b| a.max(b))
            - values.iter().fold(f64::MAX, |a, &b| a.min(b))
    };
    let mallet = PutterHead {
        shape: PutterShape::Mallet,
        ..BLADE
    };
    let (blade_depth, mallet_depth) = (extent(&BLADE, |p| p.z), extent(&mallet, |p| p.z));
    let (blade_length, mallet_length) = (extent(&BLADE, |p| p.x), extent(&mallet, |p| p.x));
    assert!(
        mallet_depth > 2.0 * blade_depth,
        "{mallet_depth} against {blade_depth}"
    );
    assert!(
        mallet_length > blade_length,
        "{mallet_length} against {blade_length}"
    );
    // A putter is about four inches heel to toe, and a blade about an inch deep.
    assert!((90.0..110.0).contains(&blade_length), "{blade_length}");
    assert!((20.0..35.0).contains(&blade_depth), "{blade_depth}");
}

#[test]
fn the_face_frame_sits_at_the_faces_centre_and_lands_a_strike_as_face_impact_says() {
    for (name, head) in every_putter() {
        let DrawnHead { mesh, face, .. } = head.drawn().unwrap();
        let normal = group_normal(&mesh, PutterHead::FACE);
        assert!((face.out() - normal).length() < 1e-6, "{name}");
        assert!(face.toe_to_heel().x > 0.99, "{name}");
        let points = group_points(&mesh, PutterHead::FACE);
        let centre = face.centre();
        assert!((centre - points[0]).dot(normal).abs() < 1e-4, "{name}");
        // Midway between the face's heel and toe ends, and halfway up it.
        let across: Vec<f64> = points
            .iter()
            .map(|p| (*p - centre).dot(face.toe_to_heel()))
            .collect();
        let up: Vec<f64> = points
            .iter()
            .map(|p| (*p - centre).dot(face.low_to_high()))
            .collect();
        for values in [&across, &up] {
            let (lo, hi) = (
                values.iter().fold(f64::MAX, |a, &b| a.min(b)),
                values.iter().fold(f64::MIN, |a, &b| a.max(b)),
            );
            assert!((lo + hi).abs() < 1e-3, "{name}: {lo} to {hi}");
        }
        // A strike toward the toe moves away from the heel, and high moves up the face.
        let toeward = face.strike(10.0, 0.0) - centre;
        assert!(
            (toeward.dot(face.toe_to_heel()) + 10.0).abs() < 1e-6,
            "{name}"
        );
        assert!(toeward.x < -9.0, "{name}");
        assert!(((face.strike(0.0, 5.0) - centre).dot(face.low_to_high()) - 5.0).abs() < 1e-6);
        // The face's UVs are its frame's millimetres, scaled, and fill the unit square.
        let group = mesh.group(PutterHead::FACE).unwrap();
        let from = group.first_index as usize;
        for &i in &mesh.indices[from..from + group.index_count as usize] {
            let d = point(&mesh, i) - centre;
            let expected = face.strike_uv(-d.dot(face.toe_to_heel()), d.dot(face.low_to_high()));
            let uv = mesh.uvs[i as usize].map(f64::from);
            for k in 0..2 {
                assert!(
                    (uv[k] - expected[k]).abs() < 1e-5,
                    "{name}: {uv:?} for {expected:?}"
                );
            }
        }
    }
}

#[test]
fn the_badge_is_set_into_a_flat_of_the_back_and_the_sight_line_into_the_top() {
    for (name, head) in every_putter() {
        let DrawnHead {
            mesh,
            face,
            lettering,
        } = head.drawn().unwrap();
        let solid = groups_triangles(&mesh, &HEAD);
        let roles: Vec<(LetteringRole, &str)> =
            lettering.iter().map(|l| (l.role, l.group)).collect();
        assert_eq!(
            roles,
            [(LetteringRole::Badge, PutterHead::BADGE_LETTERING)],
            "{name}"
        );
        let region = lettering[0];
        // Upright, facing straight back, and reading heel to toe from behind: its `u` runs
        // toward the toe and its `v` up.
        let normal = group_normal(&mesh, PutterHead::BADGE_LETTERING);
        assert!((normal + V3::Z).length() < 1e-6, "{name}: {normal:?}");
        let group = mesh.group(PutterHead::BADGE_LETTERING).unwrap();
        let from = group.first_index as usize;
        let corners: Vec<(V3, [f64; 2])> = mesh.indices[from..from + group.index_count as usize]
            .iter()
            .map(|&i| (point(&mesh, i), mesh.uvs[i as usize].map(f64::from)))
            .collect();
        let at = |u: f64, v: f64| {
            corners
                .iter()
                .min_by(|a, b| {
                    let d = |c: &(V3, [f64; 2])| (c.1[0] - u).abs() + (c.1[1] - v).abs();
                    d(a).total_cmp(&d(b))
                })
                .unwrap()
                .0
        };
        assert!(
            (at(1.0, 0.5) - at(0.0, 0.5)).x < -region.width_mm + 1.0,
            "{name}"
        );
        assert!(
            (at(0.5, 1.0) - at(0.5, 0.0)).y > region.height_mm - 1.0,
            "{name}"
        );
        assert!(
            region.height_mm >= 2.0 && region.width_mm >= region.height_mm,
            "{name}"
        );
        // Its face stands proud of the back, and its rim's underside is sunk into it.
        for p in group_points(&mesh, PutterHead::BADGE_LETTERING) {
            assert!(!inside(&solid, p), "{name}: the badge is buried at {p:?}");
        }
        let rim = group_points(&mesh, PutterHead::BADGE);
        let deepest = rim.iter().map(|p| p.z).fold(f64::MIN, f64::max);
        let underside: Vec<&V3> = rim.iter().filter(|p| p.z > deepest - 1e-4).collect();
        assert!(underside.len() >= 4, "{name}");
        for p in underside {
            assert!(
                inside(&solid, *p),
                "{name}: the badge stands off the back at {p:?}"
            );
        }
        // The sight line: on top, at the face's centre heel to toe, running front to back, and
        // set into the surface it sits on.
        let line = group_points(&mesh, PutterHead::SIGHT_LINE);
        let x = face.centre().x;
        assert!(line.iter().all(|p| (p.x - x).abs() < 0.7), "{name}");
        let run = line.iter().map(|p| p.z).fold(f64::MIN, f64::max)
            - line.iter().map(|p| p.z).fold(f64::MAX, f64::min);
        assert!(run > 10.0, "{name}: a sight line {run} mm long");
        // Its upward faces, summed by area, face up: it lies on the top, not on a side.
        let top = common::group_triangles(&mesh, PutterHead::SIGHT_LINE)
            .iter()
            .map(|[a, b, c]| (*b - *a).cross(*c - *a))
            .filter(|n| n.y > 0.0)
            .fold(V3::ZERO, |sum, n| sum + n)
            .normalized()
            .unwrap();
        assert!(top.y > 0.9, "{name}: the sight line faces {top:?}");
        let lowest = line.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        for p in line.iter().filter(|p| p.y < lowest + 1e-4) {
            assert!(inside(&solid, *p), "{name}: the sight line floats at {p:?}");
        }
    }
}

#[test]
fn an_unknown_offset_is_drawn_at_the_shapes_typical_figure() {
    for shape in PutterShape::ALL {
        let unknown = putter(shape, 3.0, 70.0, None);
        let typical = putter(shape, 3.0, 70.0, Some(shape.typical_offset_mm()));
        assert_eq!(
            unknown.mesh().unwrap(),
            typical.mesh().unwrap(),
            "{shape:?}"
        );
        assert_ne!(
            unknown.content_hash().unwrap(),
            typical.content_hash().unwrap()
        );
    }
}

#[test]
fn the_cache_key_moves_with_every_input() {
    let key = |h: &PutterHead| h.content_hash().unwrap();
    let base = key(&BLADE);
    let changed = [
        PutterHead {
            shape: PutterShape::Mallet,
            ..BLADE
        },
        PutterHead {
            loft_deg: 3.5,
            ..BLADE
        },
        PutterHead {
            lie_deg: 70.5,
            ..BLADE
        },
        PutterHead {
            offset_mm: Some(9.5),
            ..BLADE
        },
        PutterHead {
            offset_mm: None,
            ..BLADE
        },
    ];
    for (i, other) in changed.iter().enumerate() {
        assert_ne!(key(other), base, "change {i} kept the key");
        for later in &changed[i + 1..] {
            assert_ne!(key(other), key(later));
        }
    }
}

#[test]
fn a_putter_round_trips_through_a_gmesh_file_and_names_its_groups() {
    let mesh = BLADE.mesh().unwrap();
    assert_eq!(read_gmesh(&write_gmesh(&mesh).unwrap()).unwrap(), mesh);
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
            ("badge", "badge"),
            ("badge-lettering", "badge"),
            ("sight-line", "sight_line"),
        ]
    );
}

#[test]
fn a_putter_shape_is_the_findings_head_shape_by_its_wire_name() {
    for shape in PutterShape::ALL {
        assert_eq!(
            PutterShape::from_head_shape(shape.head_shape()),
            Some(shape)
        );
        assert_eq!(
            serde_json::to_string(&shape).unwrap(),
            serde_json::to_string(&shape.head_shape()).unwrap()
        );
    }
    for other in [
        HeadShape::Driver,
        HeadShape::Fairway,
        HeadShape::Hybrid,
        HeadShape::Blade,
        HeadShape::Cavity,
        HeadShape::PlayersCavity,
        HeadShape::GameImprovement,
        HeadShape::Wedge,
    ] {
        assert_eq!(PutterShape::from_head_shape(other), None, "{other:?}");
    }
}

#[test]
fn a_putter_that_cannot_be_drawn_is_refused() {
    let refused = |head: PutterHead, why: &str| match head.mesh() {
        Err(MeshError::Input(message)) => {
            assert!(message.contains(why), "{message:?} does not say {why:?}")
        }
        other => panic!("{why}: {other:?}"),
    };
    let ((loft_lo, loft_hi), (lie_lo, lie_hi), (off_lo, off_hi)) = (
        PUTTER_LOFT_RANGE_DEG,
        PUTTER_LIE_RANGE_DEG,
        PUTTER_OFFSET_RANGE_MM,
    );
    for loft in [loft_lo - 0.1, loft_hi + 0.1, f64::NAN] {
        refused(
            PutterHead {
                loft_deg: loft,
                ..BLADE
            },
            "a loft of",
        );
    }
    for lie in [lie_lo - 0.1, lie_hi + 0.1, f64::INFINITY] {
        refused(
            PutterHead {
                lie_deg: lie,
                ..BLADE
            },
            "a lie of",
        );
    }
    for offset in [off_lo - 0.1, off_hi + 0.1, f64::NAN] {
        refused(
            PutterHead {
                offset_mm: Some(offset),
                ..BLADE
            },
            "an offset of",
        );
    }
}
