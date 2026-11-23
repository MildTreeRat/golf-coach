//! Woods (the M45 plan's P17), measured off the mesh as `tests/iron.rs` measures an iron: the face
//! normal's angle to the shaft gives the loft within 0.1°, the sole line's angle to the shaft the
//! lie within 0.1°, and the solid the face, the crown and the sole close is the head's volume
//! within 5%, for a driver, a fairway wood and a hybrid across their ranges, and for the volumes
//! the committed findings' raw folders print. The hosel stands on the shaft's axis, rises out of
//! the heel and holds the shaft's tip, an adjustable one carries a sleeve, the face frame sits at
//! the face's centre, and the badge and the club's mark are set into the sole. Every head is a
//! closed, sound solid inside C19's budget with its shaft. [M45 P17]

mod common;

use std::path::Path;

use common::{
    assert_sound, group_alone, group_normal, group_points, groups_alone, groups_triangles, inside,
    point, rings, Axis, Stance,
};
use contracts::club_spec::ShaftMaterial;
use contracts::gear::HeadShape;
use gear::{
    read_gmesh, write_gmesh, DrawnHead, Hosel, LetteringRole, Mesh, MeshError, ShaftAssembly,
    WoodHead, WoodShape, CLUB_TRIANGLES, HEAD_TRIANGLES, V3, WOOD_LIE_RANGE_DEG,
};
use serde_json::Value;

const fn wood(
    shape: WoodShape,
    loft_deg: f64,
    lie_deg: f64,
    volume_cc: Option<f64>,
    adjustable_hosel: bool,
) -> WoodHead {
    WoodHead {
        shape,
        loft_deg,
        lie_deg,
        volume_cc,
        adjustable_hosel,
    }
}

/// One shape across its ranges: a head as sold, adjustable, at the typical volume, and the
/// extremes (the least loft with the flattest lie and the smallest head, the most loft with the
/// most upright lie and the largest head, and each extreme adjustable).
fn spread(shape: WoodShape) -> Vec<(&'static str, WoodHead)> {
    let ((loft_lo, loft_hi), (lie_lo, lie_hi), (vol_lo, vol_hi)) = (
        shape.loft_range_deg(),
        WOOD_LIE_RANGE_DEG,
        shape.volume_range_cc(),
    );
    let sold = match shape {
        WoodShape::Driver => 10.5,
        WoodShape::Fairway => 15.0,
        WoodShape::Hybrid => 21.0,
    };
    vec![
        (
            "as sold",
            wood(shape, sold, 58.0, Some(vol_lo + 10.0), false),
        ),
        ("adjustable", wood(shape, sold, 58.0, None, true)),
        (
            "least loft, flattest, smallest",
            wood(shape, loft_lo, lie_lo, Some(vol_lo), false),
        ),
        (
            "most loft, most upright, largest",
            wood(shape, loft_hi, lie_hi, Some(vol_hi), false),
        ),
        (
            "least loft, upright, small, adjustable",
            wood(shape, loft_lo, lie_hi, Some(vol_lo), true),
        ),
        (
            "most loft, flattest, large, adjustable",
            wood(shape, loft_hi, lie_lo, Some(vol_hi), true),
        ),
    ]
}

fn every_wood() -> Vec<(String, WoodHead)> {
    WoodShape::ALL
        .iter()
        .flat_map(|&shape| {
            spread(shape)
                .into_iter()
                .map(move |(name, head)| (format!("{shape:?} {name}"), head))
        })
        .collect()
}

const DRIVER: WoodHead = wood(WoodShape::Driver, 10.5, 58.0, Some(460.0), true);

/// The tolerance the closed checks weld positions under, as the other shapes' tests have it.
const WELD_MM: f32 = 1e-3;

/// The head's solid: its face, its crown and its sole, closed together.
const HEAD: [&str; 3] = [WoodHead::FACE, WoodHead::CROWN, WoodHead::SOLE];

/// The shaft that fits a wood: its lie and its hosel, at a length of its shape.
fn shaft(head: &WoodHead) -> Mesh {
    ShaftAssembly {
        length_in: match head.shape {
            WoodShape::Driver => 45.5,
            WoodShape::Fairway => 43.0,
            WoodShape::Hybrid => 40.5,
        },
        lie_deg: head.lie_deg,
        material: Some(ShaftMaterial::Graphite),
        hosel: head.hosel(),
    }
    .mesh()
    .unwrap()
}

fn stance(head: &WoodHead, mesh: &Mesh) -> Stance {
    Stance::of(
        mesh,
        WoodHead::FACE,
        &[WoodHead::SOLE],
        &shaft(head),
        ShaftAssembly::SHAFT,
    )
}

fn assert_loft_and_lie(name: &str, head: &WoodHead, mesh: &Mesh) {
    let m = stance(head, mesh);
    let (loft, lie) = (m.loft_deg(), m.lie_deg());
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
    // Not wide tolerances in use: the face is one plane and the sole rests on one line.
    assert!((loft - head.loft_deg).abs() < 1e-3, "{name}: {loft}");
    assert!((lie - head.lie_deg).abs() < 1e-3, "{name}: {lie}");
}

/// The head's volume as the mesh encloses it, in cubic centimetres.
fn measured_cc(mesh: &Mesh) -> f64 {
    groups_alone(mesh, &HEAD).volume() / 1000.0
}

#[test]
fn a_woods_loft_and_lie_are_read_off_the_mesh() {
    for (name, head) in every_wood() {
        assert_loft_and_lie(&name, &head, &head.mesh().unwrap());
    }
}

#[test]
fn a_woods_volume_is_the_one_asked_within_five_percent() {
    for (name, head) in every_wood() {
        let (measured, asked) = (measured_cc(&head.mesh().unwrap()), head.drawn_volume_cc());
        let off = (measured - asked).abs() / asked;
        assert!(
            off <= 0.05,
            "{name}: the head encloses {measured} cc, for {asked} cc"
        );
        // Not a wide tolerance in use: the head is scaled to the volume it measures.
        assert!(off < 1e-3, "{name}: {measured} cc for {asked} cc");
    }
}

/// The committed findings whose raw folders print a head's volume. `ClubSpec` has no field for
/// it, so each lookup kept it beside the values it used, as `"(not used) head volume"` or
/// `"(unused) volume"`, slot by slot in the set's order.
const FINDINGS_WITH_VOLUMES: [&str; 2] = [
    "club-set-taylormade-r9-460-2009",
    "club-set-cobra-king-tec-hybrid-2025",
];

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Every number printed before a `cc` in `text`: `"114 cc / 114.6 cc"` is 114 and 114.6.
fn volumes_in(text: &str) -> Vec<f64> {
    let mut out = Vec::new();
    for (at, _) in text.match_indices("cc") {
        let before = text[..at].trim_end();
        let start = before
            .rfind(|c: char| !(c.is_ascii_digit() || c == '.'))
            .map_or(0, |i| i + 1);
        if let Ok(v) = before[start..].parse::<f64>() {
            out.push(v);
        }
    }
    out
}

/// The volumes a raw folder's pages were read for and kept unused, in the order the first page
/// that kept any printed them. Each page's `read` maps what it was read for to the words it gave.
fn raw_volumes(raw: &Value) -> Vec<f64> {
    raw["pages"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|page| page["read"].as_object())
        .flat_map(|used| used.iter())
        .find(|(key, _)| key.starts_with('(') && key.contains("volume"))
        .map(|(_, text)| volumes_in(text.as_str().unwrap()))
        .unwrap_or_default()
}

#[test]
fn the_volumes_a_findings_raw_folder_prints_are_drawn_within_five_percent() {
    let gear = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../gear");
    let mut drawn = 0;
    for id in FINDINGS_WITH_VOLUMES {
        let finding = read_json(&gear.join(format!("findings/club_set/{id}.json")));
        let volumes = raw_volumes(&read_json(&gear.join(format!("raw/{id}/lookup.json"))));
        let shape: HeadShape =
            serde_json::from_value(finding["appearance"]["head_shape"].clone()).unwrap();
        let shape = WoodShape::from_head_shape(shape).unwrap();
        // A set's own slots, or a model sold in several lofts as one variant each.
        let clubs: Vec<&Value> = match finding["clubs"].as_array() {
            Some(clubs) => clubs.iter().collect(),
            None => finding["variants"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|v| v["clubs"].as_array().unwrap())
                .collect(),
        };
        // One volume per slot, or one for every head of a model sold in several lofts.
        assert!(
            volumes.len() == clubs.len() || volumes.len() == 1,
            "{id}: {volumes:?} for {} clubs",
            clubs.len()
        );
        for (k, club) in clubs.iter().enumerate() {
            let volume = volumes[k.min(volumes.len() - 1)];
            let head = WoodHead {
                shape,
                loft_deg: club["loft_deg"].as_f64().unwrap(),
                lie_deg: club["lie_deg"].as_f64().unwrap(),
                volume_cc: Some(volume),
                adjustable_hosel: club["adjustable_hosel"].as_bool() == Some(true),
            };
            let name = format!("{id} {}", club["club"]);
            let mesh = head.mesh().unwrap();
            let measured = measured_cc(&mesh);
            assert!(
                (measured - volume).abs() <= 0.05 * volume,
                "{name}: the head encloses {measured} cc, and its pages print {volume} cc"
            );
            assert_loft_and_lie(&name, &head, &mesh);
            drawn += 1;
        }
    }
    // The R9 460's four lofts and the KING TEC's four hybrids.
    assert_eq!(drawn, 8);
}

#[test]
fn the_raw_volumes_are_read_as_printed() {
    assert_eq!(volumes_in("460cc"), [460.0]);
    assert_eq!(
        volumes_in("114 cc / 114.6 cc / 115.3 cc / 115.9 cc (no ClubSpec field)"),
        [114.0, 114.6, 115.3, 115.9]
    );
}

#[test]
fn the_sole_rests_on_one_line_heel_to_toe_and_nothing_is_below_it() {
    for (name, head) in every_wood() {
        let mesh = head.mesh().unwrap();
        let m = stance(&head, &mesh);
        let lowest = mesh.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        assert!(
            lowest.abs() < 1e-6,
            "{name}: the lowest point is at {lowest}"
        );
        // One line: every resting point at one distance along the target, across the sole.
        let along: Vec<f64> = m.ground.iter().map(|p| p.dot(m.target)).collect();
        let spread = along.iter().fold(f64::MIN, |a, &b| a.max(b))
            - along.iter().fold(f64::MAX, |a, &b| a.min(b));
        assert!(
            spread < 1e-3,
            "{name}: the resting points spread {spread} mm"
        );
        let run = m.ground.iter().map(|p| p.x).fold(f64::MIN, f64::max)
            - m.ground.iter().map(|p| p.x).fold(f64::MAX, f64::min);
        assert!(run > 25.0, "{name}: the sole rests on {run} mm");
        // Behind the leading edge, which stands clear of the ground.
        let leading = group_points(&mesh, WoodHead::FACE)
            .iter()
            .map(|p| p.dot(m.target))
            .fold(f64::MIN, f64::max);
        assert!(leading - along[0] > 5.0, "{name}");
        // The face is square: its normal has nothing along the sole line.
        assert!(m.normal.dot(m.sole).abs() < 1e-6, "{name}");
    }
}

/// The shaft's axis, fitted to the assembled shaft's own points.
fn shaft_axis(head: &WoodHead) -> Axis {
    Axis::principal(&group_points(&shaft(head), ShaftAssembly::SHAFT))
}

#[test]
fn the_hosel_stands_on_the_shafts_axis_holds_its_tip_and_rises_out_of_the_heel() {
    for (name, head) in every_wood() {
        let mesh = head.mesh().unwrap();
        let axis = shaft_axis(&head);
        let fit: Hosel = head.hosel();
        let hosel = group_points(&mesh, WoodHead::HOSEL);
        let ring = rings(&hosel, &axis, 0.05);
        // A tube round the shaft's axis: every ring off the axis is round (a ring at an end's
        // height takes in that end's pole, which is on the axis).
        for r in ring.iter().filter(|r| r.least > 1e-3) {
            assert!(r.most - r.least < 0.01, "{name}: {r:?}");
        }
        // Its top is the ferrule's foot at the shape's top, or the sleeve carries it there.
        let top_part = if head.adjustable_hosel {
            WoodHead::SLEEVE
        } else {
            WoodHead::HOSEL
        };
        let top_ring = rings(&group_points(&mesh, top_part), &axis, 0.05);
        let crown = top_ring
            .iter()
            .rev()
            .find(|r| r.most > 1.0)
            .copied()
            .unwrap();
        assert!((crown.along - fit.top_mm).abs() < 0.01, "{name}: {crown:?}");
        assert!(
            (crown.most - fit.outer_diameter_mm / 2.0).abs() < 0.01,
            "{name}: {crown:?}"
        );
        // The shaft's tip is inside it.
        let shaft_bottom = group_points(&shaft(&head), ShaftAssembly::SHAFT)
            .iter()
            .map(|&p| axis.along(p))
            .fold(f64::MAX, f64::min);
        assert!(
            (shaft_bottom - (fit.top_mm - fit.bore_mm)).abs() < 0.01,
            "{name}: {shaft_bottom}"
        );
        // Its foot is buried in the head, and its top stands above it.
        let solid = groups_triangles(&mesh, &HEAD);
        let foot = hosel
            .iter()
            .copied()
            .min_by(|p, q| axis.along(*p).total_cmp(&axis.along(*q)))
            .unwrap();
        assert!(inside(&solid, foot), "{name}: the hosel's foot at {foot:?}");
        let tube_top = hosel
            .iter()
            .map(|&p| axis.along(p))
            .fold(f64::MIN, f64::max);
        let top: Vec<V3> = hosel
            .iter()
            .copied()
            .filter(|&p| axis.along(p) > tube_top - 1.0)
            .collect();
        assert!(top.len() >= 24, "{name}");
        for p in top {
            assert!(
                !inside(&solid, p),
                "{name}: the hosel's top is buried at {p:?}"
            );
        }
        // The ferrule's foot stands above every point of the head.
        let head_top = HEAD
            .iter()
            .flat_map(|g| group_points(&mesh, g))
            .map(|p| p.y)
            .fold(f64::MIN, f64::max);
        let ferrule_foot = axis.ground_point() + axis.direction * fit.top_mm;
        assert!(
            ferrule_foot.y > head_top,
            "{name}: the ferrule's foot at {ferrule_foot:?} under a crown {head_top} high"
        );
        // The face stays clear of it: no point of the face is inside the hosel's widest radius
        // of the axis, between its foot and its top.
        let widest = ring.iter().map(|r| r.most).fold(f64::MIN, f64::max);
        for p in group_points(&mesh, WoodHead::FACE) {
            let along = axis.along(p);
            if along > axis.along(foot) && along < fit.top_mm {
                assert!(
                    axis.across(p) >= widest,
                    "{name}: the face reaches {} mm from the axis at {p:?}",
                    axis.across(p)
                );
            }
        }
    }
}

#[test]
fn an_adjustable_hosel_carries_a_sleeve_to_the_ferrule_and_a_fixed_one_has_none() {
    for (name, head) in every_wood() {
        let mesh = head.mesh().unwrap();
        let axis = shaft_axis(&head);
        let fit = head.hosel();
        let tube_top = group_points(&mesh, WoodHead::HOSEL)
            .iter()
            .map(|&p| axis.along(p))
            .fold(f64::MIN, f64::max);
        match mesh.group(WoodHead::SLEEVE) {
            None => {
                assert!(!head.adjustable_hosel, "{name}: no sleeve");
                assert!((tube_top - fit.top_mm).abs() < 0.01, "{name}: {tube_top}");
            }
            Some(_) => {
                assert!(head.adjustable_hosel, "{name}: a sleeve on a fixed hosel");
                let sleeve = group_points(&mesh, WoodHead::SLEEVE);
                let (low, high) = (
                    sleeve
                        .iter()
                        .map(|&p| axis.along(p))
                        .fold(f64::MAX, f64::min),
                    sleeve
                        .iter()
                        .map(|&p| axis.along(p))
                        .fold(f64::MIN, f64::max),
                );
                // It runs from below the hosel's top to the ferrule's foot, and stands proud of
                // the hosel where they meet.
                assert!(
                    low < tube_top && tube_top < high,
                    "{name}: {low} {tube_top} {high}"
                );
                assert!((high - fit.top_mm).abs() < 0.01, "{name}");
                assert!(
                    high - tube_top > 15.0,
                    "{name}: a sleeve {} mm long",
                    high - tube_top
                );
                let hosel_top_radius = group_points(&mesh, WoodHead::HOSEL)
                    .iter()
                    .filter(|&&p| (axis.along(p) - tube_top).abs() < 0.05)
                    .map(|&p| axis.across(p))
                    .fold(f64::MIN, f64::max);
                let sleeve_radius = sleeve
                    .iter()
                    .map(|&p| axis.across(p))
                    .fold(f64::MIN, f64::max);
                assert!(sleeve_radius > hosel_top_radius + 0.2, "{name}");
                let solid = groups_alone(&mesh, &[WoodHead::SLEEVE]);
                assert!(solid.is_closed(WELD_MM) && solid.volume() > 0.0, "{name}");
            }
        }
    }
}

#[test]
fn every_wood_is_a_closed_sound_solid_inside_c19s_budget() {
    for (name, head) in every_wood() {
        let mesh = head.mesh().unwrap();
        assert_sound(&mesh);
        let body = groups_alone(&mesh, &HEAD);
        assert!(body.is_closed(WELD_MM), "{name}: the head is open");
        assert!(body.volume() > 0.0, "{name}: {}", body.volume());
        for group in HEAD {
            assert!(!group_alone(&mesh, group).is_closed(WELD_MM), "{group}");
        }
        for parts in [
            &[WoodHead::HOSEL][..],
            &[WoodHead::BADGE, WoodHead::BADGE_LETTERING],
            &[WoodHead::SLOT_PLATE, WoodHead::SLOT_LETTERING],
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

/// The head's extent along `direction`, over its face, crown and sole.
fn extent(mesh: &Mesh, direction: V3) -> f64 {
    let values: Vec<f64> = HEAD
        .iter()
        .flat_map(|g| group_points(mesh, g))
        .map(|p| p.dot(direction))
        .collect();
    values.iter().fold(f64::MIN, |a, &b| a.max(b)) - values.iter().fold(f64::MAX, |a, &b| a.min(b))
}

#[test]
fn a_driver_is_larger_than_a_fairway_which_is_larger_than_a_hybrid() {
    let typical = |shape: WoodShape| wood(shape, shape.loft_range_deg().0 + 3.0, 58.0, None, false);
    let sizes: Vec<[f64; 3]> = WoodShape::ALL
        .iter()
        .map(|&shape| {
            let mesh = typical(shape).mesh().unwrap();
            [V3::X, V3::Y, V3::Z].map(|d| extent(&mesh, d))
        })
        .collect();
    for pair in sizes.windows(2) {
        for (larger, smaller) in pair[0].iter().zip(&pair[1]) {
            assert!(larger > smaller, "{sizes:?}");
        }
    }
    // Every head is wider heel to toe than it is deep, face to back.
    for (shape, size) in WoodShape::ALL.iter().zip(&sizes) {
        assert!(size[0] > size[2], "{shape:?}: {size:?}");
    }
}

#[test]
fn a_driver_at_the_rules_largest_head_keeps_the_rules_dimensions() {
    // The Rules' limits for a wood's head, as recalled and not checked against the Rules' text
    // (no web work ran in P17): heel to toe greater than face to back and at most 5 in, sole to
    // crown at most 2.8 in, and 460 cc with a 10 cc tolerance. The Rules measure heel to toe from
    // a point on the heel 0.875 in up, which this extent overstates, so a head inside these is
    // inside the Rules' measure too.
    let (_, largest) = WoodShape::Driver.volume_range_cc();
    assert_eq!(largest, 470.0);
    let (least, most) = WoodShape::Driver.loft_range_deg();
    for loft in [least, most] {
        let head = wood(WoodShape::Driver, loft, 58.0, Some(largest), true);
        let mesh = head.mesh().unwrap();
        let (heel_to_toe, height, depth) = (
            extent(&mesh, V3::X),
            extent(&mesh, V3::Y),
            extent(&mesh, V3::Z),
        );
        assert!(
            heel_to_toe <= 5.0 * 25.4,
            "{loft}°: {heel_to_toe} mm heel to toe"
        );
        assert!(
            heel_to_toe > depth,
            "{loft}°: {heel_to_toe} against {depth} mm deep"
        );
        assert!(height <= 2.8 * 25.4, "{loft}°: {height} mm high");
    }
}

#[test]
fn the_face_frame_sits_at_the_faces_centre_and_lands_a_strike_as_face_impact_says() {
    for (name, head) in every_wood() {
        let DrawnHead { mesh, face, .. } = head.drawn().unwrap();
        let normal = group_normal(&mesh, WoodHead::FACE);
        assert!((face.out() - normal).length() < 1e-6, "{name}");
        assert!(face.toe_to_heel().x > 0.99, "{name}");
        let points = group_points(&mesh, WoodHead::FACE);
        let centre = face.centre();
        for p in &points {
            assert!((centre - *p).dot(normal).abs() < 1e-4, "{name}");
        }
        // Midway between the face's heel and toe ends, and between its lowest and highest points.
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
        // The centre is on the face itself, not off its edge.
        let solid = groups_triangles(&mesh, &HEAD);
        assert!(inside(&solid, centre - normal * 0.5), "{name}");
        // The face's UVs are its frame's millimetres, scaled, and fill the unit square.
        let group = mesh.group(WoodHead::FACE).unwrap();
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
fn the_badge_and_the_clubs_mark_are_set_into_the_sole_clear_of_the_ground() {
    for (name, head) in every_wood() {
        let DrawnHead {
            mesh, lettering, ..
        } = head.drawn().unwrap();
        let solid = groups_triangles(&mesh, &HEAD);
        let roles: Vec<(LetteringRole, &str)> =
            lettering.iter().map(|l| (l.role, l.group)).collect();
        assert_eq!(
            roles,
            [
                (LetteringRole::Slot, WoodHead::SLOT_LETTERING),
                (LetteringRole::Badge, WoodHead::BADGE_LETTERING),
            ],
            "{name}"
        );
        let mut toe_ends = Vec::new();
        for (region, rim) in lettering
            .iter()
            .zip([WoodHead::SLOT_PLATE, WoodHead::BADGE])
        {
            // Facing down off the sole, and reading toe to heel with its head toward the face.
            let normal = group_normal(&mesh, region.group);
            assert!(normal.y < -0.9, "{name}: {} faces {normal:?}", region.group);
            let group = mesh.group(region.group).unwrap();
            let from = group.first_index as usize;
            let corners: Vec<(V3, [f64; 2])> = mesh.indices
                [from..from + group.index_count as usize]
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
                (at(1.0, 0.5) - at(0.0, 0.5)).x > region.width_mm - 1.0,
                "{name}"
            );
            assert!(
                (at(0.5, 1.0) - at(0.5, 0.0)).z > region.height_mm * 0.9,
                "{name}"
            );
            assert!(
                region.height_mm >= 2.0 && region.width_mm >= region.height_mm,
                "{name}"
            );
            toe_ends.push(at(0.0, 0.5).x);
            // Its face stands proud of the sole and above the ground, and its rim's underside is
            // sunk into the sole.
            for p in group_points(&mesh, region.group) {
                assert!(
                    !inside(&solid, p),
                    "{name}: {} is buried at {p:?}",
                    region.group
                );
                assert!(
                    p.y > 0.5,
                    "{name}: {} reaches the ground at {p:?}",
                    region.group
                );
            }
            let plate = group_points(&mesh, rim);
            let highest = plate.iter().map(|p| p.dot(normal)).fold(f64::MAX, f64::min);
            let underside: Vec<&V3> = plate
                .iter()
                .filter(|p| p.dot(normal) < highest + 1e-4)
                .collect();
            assert!(underside.len() >= 4, "{name}");
            for p in underside {
                assert!(
                    inside(&solid, *p),
                    "{name}: {rim} stands off the sole at {p:?}"
                );
            }
        }
        // The mark is toeward of the badge.
        assert!(toe_ends[0] < toe_ends[1], "{name}: {toe_ends:?}");
    }
}

#[test]
fn an_unknown_volume_is_drawn_at_the_shapes_typical_figure() {
    for shape in WoodShape::ALL {
        let loft = shape.loft_range_deg().0 + 2.0;
        let unknown = wood(shape, loft, 58.0, None, false);
        let typical = wood(shape, loft, 58.0, Some(shape.typical_volume_cc()), false);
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
    let key = |h: &WoodHead| h.content_hash().unwrap();
    let base = key(&DRIVER);
    let changed = [
        WoodHead {
            shape: WoodShape::Fairway,
            ..DRIVER
        },
        WoodHead {
            loft_deg: 9.0,
            ..DRIVER
        },
        WoodHead {
            lie_deg: 58.5,
            ..DRIVER
        },
        WoodHead {
            volume_cc: Some(440.0),
            ..DRIVER
        },
        WoodHead {
            volume_cc: None,
            ..DRIVER
        },
        WoodHead {
            adjustable_hosel: false,
            ..DRIVER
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
fn a_wood_round_trips_through_a_gmesh_file_and_names_its_groups() {
    let mesh = DRIVER.mesh().unwrap();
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
            ("crown", "crown"),
            ("sole", "head"),
            ("hosel", "head"),
            ("sleeve", "sleeve"),
            ("slot-plate", "head"),
            ("slot-lettering", "head"),
            ("badge", "badge"),
            ("badge-lettering", "badge"),
        ]
    );
    let fixed = WoodHead {
        adjustable_hosel: false,
        ..DRIVER
    }
    .mesh()
    .unwrap();
    assert!(fixed.group(WoodHead::SLEEVE).is_none());
    assert_eq!(fixed.groups.len(), mesh.groups.len() - 1);
}

#[test]
fn a_wood_shape_is_the_findings_head_shape_by_its_wire_name() {
    for shape in WoodShape::ALL {
        assert_eq!(WoodShape::from_head_shape(shape.head_shape()), Some(shape));
        assert_eq!(
            serde_json::to_string(&shape).unwrap(),
            serde_json::to_string(&shape.head_shape()).unwrap()
        );
    }
    for other in [
        HeadShape::Blade,
        HeadShape::Cavity,
        HeadShape::PlayersCavity,
        HeadShape::GameImprovement,
        HeadShape::Wedge,
        HeadShape::BladePutter,
        HeadShape::MalletPutter,
    ] {
        assert_eq!(WoodShape::from_head_shape(other), None, "{other:?}");
    }
}

#[test]
fn a_driver_takes_the_wood_hosel_and_the_others_a_lower_top() {
    assert_eq!(WoodShape::Driver.hosel(), Hosel::WOOD);
    for shape in [WoodShape::Fairway, WoodShape::Hybrid] {
        let hosel = shape.hosel();
        assert!(hosel.top_mm < Hosel::WOOD.top_mm, "{shape:?}");
        assert_eq!(
            Hosel {
                top_mm: Hosel::WOOD.top_mm,
                ..hosel
            },
            Hosel::WOOD
        );
    }
}

#[test]
fn a_wood_that_cannot_be_drawn_is_refused() {
    let refused = |head: WoodHead, why: &str| match head.mesh() {
        Err(MeshError::Input(message)) => {
            assert!(message.contains(why), "{message:?} does not say {why:?}")
        }
        other => panic!("{why}: {other:?}"),
    };
    for shape in WoodShape::ALL {
        let base = wood(shape, shape.loft_range_deg().0 + 1.0, 58.0, None, false);
        let ((loft_lo, loft_hi), (lie_lo, lie_hi), (vol_lo, vol_hi)) = (
            shape.loft_range_deg(),
            WOOD_LIE_RANGE_DEG,
            shape.volume_range_cc(),
        );
        for loft in [loft_lo - 0.1, loft_hi + 0.1, f64::NAN] {
            refused(
                WoodHead {
                    loft_deg: loft,
                    ..base
                },
                "a loft of",
            );
        }
        for lie in [lie_lo - 0.1, lie_hi + 0.1, f64::INFINITY] {
            refused(
                WoodHead {
                    lie_deg: lie,
                    ..base
                },
                "a lie of",
            );
        }
        for volume in [vol_lo - 1.0, vol_hi + 1.0, f64::NAN] {
            refused(
                WoodHead {
                    volume_cc: Some(volume),
                    ..base
                },
                "a volume of",
            );
        }
    }
}
