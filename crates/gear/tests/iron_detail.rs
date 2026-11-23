//! Iron detail (the M45 plan's P15), measured off the mesh: the grooves stay inside the face, run
//! parallel to the leading edge at an even pitch and keep inside the Rules of Golf; a cavity is cut
//! into the back and closed on four sides, and a blade has none; the face frame sits at the face's
//! centre, square to it, and lands a strike where `FaceImpact` says; and each lettering region is
//! the flat face of a plate set into the back, reading heel to toe and upright. That the detailed
//! head still fits C19's budget is P14's pin in `tests/iron.rs`, which builds the same heads.
//! [M45 P15]

mod common;

use std::collections::{HashMap, HashSet};

use common::{group_points, group_triangles, groups_triangles, inside, point, ray_hits};
use gear::{
    DrawnHead, IronHead, IronShape, LetteringRole, Mesh, GROOVE_DEPTH_MM, GROOVE_PITCH_MM,
    GROOVE_WIDTH_MM, P2, V3,
};

const MM_PER_IN: f64 = 25.4;

const fn head(
    shape: IronShape,
    loft_deg: f64,
    lie_deg: f64,
    offset_mm: Option<f64>,
    bounce_deg: Option<f64>,
) -> IronHead {
    IronHead {
        shape,
        loft_deg,
        lie_deg,
        offset_mm,
        bounce_deg,
    }
}

/// P14's spread (`tests/iron.rs`'s `set`), a set from a 2 iron to a gap wedge and the edges of
/// every range, with the lowest loft the range allows beside it.
fn every_head() -> Vec<(String, IronHead)> {
    let rows = [
        ("2 iron", 17.0, 59.5, Some(4.0), Some(1.0)),
        ("4 iron", 21.0, 61.0, Some(3.5), Some(3.0)),
        ("7 iron, typical", 34.0, 62.5, None, None),
        ("pitching wedge", 46.0, 64.0, Some(2.0), Some(8.0)),
        ("gap wedge, flat sole", 50.0, 64.0, Some(0.0), Some(0.0)),
        ("highest loft, onset", 65.0, 66.0, Some(-10.0), Some(20.0)),
        ("flattest lie", 30.0, 40.0, Some(15.0), Some(5.0)),
        ("most upright lie", 25.0, 80.0, Some(6.0), Some(2.0)),
        ("lowest loft", 5.0, 62.0, None, None),
    ];
    IronShape::ALL
        .iter()
        .flat_map(|&shape| {
            rows.iter().map(move |&(name, loft, lie, offset, bounce)| {
                (
                    format!("{shape:?} {name}"),
                    head(shape, loft, lie, offset, bounce),
                )
            })
        })
        .collect()
}

/// The blade's solid: the face, its grooves and the body, closed together (P14's pin).
const BLADE: [&str; 3] = [IronHead::FACE, IronHead::GROOVES, IronHead::BODY];

/// The face's plane, measured: its normal from its triangles, and two directions in it, toward
/// the heel along the ground and up the face. A point's `flat` coordinates are along those two.
struct Plane {
    origin: V3,
    normal: V3,
    heelward: V3,
    up: V3,
}

impl Plane {
    fn of(mesh: &Mesh) -> Plane {
        let normal = group_triangles(mesh, IronHead::FACE)
            .iter()
            .fold(V3::ZERO, |sum, [a, b, c]| sum + (*b - *a).cross(*c - *a))
            .normalized()
            .unwrap();
        let heelward = (V3::X - normal * V3::X.dot(normal)).normalized().unwrap();
        Plane {
            origin: group_points(mesh, IronHead::FACE)[0],
            normal,
            heelward,
            up: normal.cross(heelward),
        }
    }

    fn flat(&self, p: V3) -> P2 {
        let d = p - self.origin;
        P2::new(d.dot(self.heelward), d.dot(self.up))
    }

    /// How far behind the face's plane `p` is.
    fn depth(&self, p: V3) -> f64 {
        (self.origin - p).dot(self.normal)
    }

    fn at(&self, flat: P2, depth: f64) -> V3 {
        self.origin + self.heelward * flat.x + self.up * flat.y - self.normal * depth
    }
}

type Key = [i64; 3];

fn key(p: V3) -> Key {
    [p.x, p.y, p.z].map(|c| (c * 1e4).round() as i64)
}

/// A group's directed edges, each with its two ends.
fn edges(mesh: &Mesh, group: &str) -> HashMap<(Key, Key), (V3, V3)> {
    let mut out = HashMap::new();
    for [a, b, c] in group_triangles(mesh, group) {
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if key(p) != key(q) {
                out.insert((key(p), key(q)), (p, q));
            }
        }
    }
    out
}

/// The face's outline in its plane: the edges it shares with the body (its outer edge) and with
/// the grooves (its slots). Every edge of the face is one of the two or another face triangle's.
struct Outline {
    outer: Vec<(P2, P2)>,
    slots: usize,
}

impl Outline {
    fn of(mesh: &Mesh, plane: &Plane) -> Outline {
        let face = edges(mesh, IronHead::FACE);
        let body: HashSet<_> = edges(mesh, IronHead::BODY).into_keys().collect();
        let grooves: HashSet<_> = edges(mesh, IronHead::GROOVES).into_keys().collect();
        let mut outer = Vec::new();
        let mut slots = 0;
        for (&(a, b), &(p, q)) in &face {
            if face.contains_key(&(b, a)) {
                continue;
            }
            if body.contains(&(b, a)) {
                outer.push((plane.flat(p), plane.flat(q)));
            } else if grooves.contains(&(b, a)) {
                slots += 1;
            } else {
                panic!("a face edge {p:?} to {q:?} meets nothing");
            }
        }
        Outline { outer, slots }
    }

    /// Whether `p` is inside the outer edge, by an even-odd count along `+x`.
    fn contains(&self, p: P2) -> bool {
        self.outer
            .iter()
            .filter(|(a, b)| {
                (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x)
            })
            .count()
            % 2
            == 1
    }

    /// How far `p` is from the outer edge.
    fn distance(&self, p: P2) -> f64 {
        self.outer
            .iter()
            .map(|&(a, b)| {
                let ab = b - a;
                let t = ((p - a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
                let d = p - (a + ab * t);
                d.dot(d).sqrt()
            })
            .fold(f64::MAX, f64::min)
    }

    /// The face's lowest and highest points on the line up the face at `x`.
    fn span_at(&self, x: f64) -> (f64, f64) {
        let ys: Vec<f64> = self
            .outer
            .iter()
            .filter(|(a, b)| (a.x - x) * (b.x - x) <= 0.0 && a.x != b.x)
            .map(|(a, b)| a.y + (x - a.x) / (b.x - a.x) * (b.y - a.y))
            .collect();
        (
            ys.iter().copied().fold(f64::MAX, f64::min),
            ys.iter().copied().fold(f64::MIN, f64::max),
        )
    }
}

/// The grooves' extent heel to toe, in the face's plane.
fn groove_run(mesh: &Mesh, plane: &Plane) -> (f64, f64) {
    let xs: Vec<f64> = group_points(mesh, IronHead::GROOVES)
        .iter()
        .map(|&p| plane.flat(p).x)
        .collect();
    (
        xs.iter().copied().fold(f64::MAX, f64::min),
        xs.iter().copied().fold(f64::MIN, f64::max),
    )
}

/// The heights up the face of the grooves' floors' edges, lowest first: two per groove.
fn floor_levels(mesh: &Mesh, plane: &Plane) -> Vec<f64> {
    let points = group_points(mesh, IronHead::GROOVES);
    let deepest = points
        .iter()
        .map(|&p| plane.depth(p))
        .fold(f64::MIN, f64::max);
    let mut levels: Vec<f64> = points
        .iter()
        .filter(|&&p| plane.depth(p) > deepest - 1e-4)
        .map(|&p| plane.flat(p).y)
        .collect();
    levels.sort_by(f64::total_cmp);
    levels.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    levels
}

#[test]
fn the_grooves_stay_inside_the_face() {
    for (name, head) in every_head() {
        let mesh = head.mesh().unwrap();
        let plane = Plane::of(&mesh);
        let outline = Outline::of(&mesh, &plane);
        // Four edges round each groove's slot, at least: the slots are cut, not drawn on.
        let grooves = floor_levels(&mesh, &plane).len() / 2;
        assert!(outline.slots >= 4 * grooves, "{name}: {}", outline.slots);
        for p in group_points(&mesh, IronHead::GROOVES) {
            let depth = plane.depth(p);
            assert!(
                (-1e-4..=GROOVE_DEPTH_MM + 1e-4).contains(&depth),
                "{name}: a groove point {depth} mm behind the face"
            );
            let flat = plane.flat(p);
            assert!(
                outline.contains(flat),
                "{name}: a groove point at {flat:?} is off the face"
            );
            let margin = outline.distance(flat);
            assert!(
                margin >= 2.0,
                "{name}: a groove point {margin} mm from the face's edge"
            );
        }
    }
}

#[test]
fn the_grooves_run_parallel_to_the_leading_edge_evenly_pitched_inside_the_rules() {
    let mut counts = Vec::new();
    for (name, head) in every_head() {
        let mesh = head.mesh().unwrap();
        let plane = Plane::of(&mesh);
        let levels = floor_levels(&mesh, &plane);
        // Two edges a groove: had any groove leant off the leading edge's line, its floor's
        // points would not have gathered at two heights.
        assert_eq!(levels.len() % 2, 0, "{name}: {levels:?}");
        let count = levels.len() / 2;
        assert!(count >= 8, "{name}: {count} grooves");
        for k in 0..count {
            let width = levels[2 * k + 1] - levels[2 * k];
            assert!((width - GROOVE_WIDTH_MM).abs() < 1e-3, "{name}: {width}");
            assert!(width <= 0.035 * MM_PER_IN, "{name}: {width}");
            if k + 1 < count {
                let pitch = levels[2 * k + 2] - levels[2 * k];
                assert!((pitch - GROOVE_PITCH_MM).abs() < 1e-3, "{name}: {pitch}");
                let between = levels[2 * k + 2] - levels[2 * k + 1];
                assert!(
                    between >= 3.0 * width && between >= 0.075 * MM_PER_IN,
                    "{name}: {between} mm between grooves {width} mm wide"
                );
            }
        }
        let deepest = group_points(&mesh, IronHead::GROOVES)
            .iter()
            .map(|&p| plane.depth(p))
            .fold(f64::MIN, f64::max);
        assert!(
            (deepest - GROOVE_DEPTH_MM).abs() < 1e-4,
            "{name}: {deepest}"
        );
        assert!(deepest <= 0.020 * MM_PER_IN, "{name}: {deepest}");
        counts.push((head.shape, count));
    }
    // The count is the shape's: every slot of a set has the same, and a larger face has as many
    // or more.
    for shape in IronShape::ALL {
        let of: HashSet<usize> = counts
            .iter()
            .filter(|(s, _)| *s == shape)
            .map(|(_, c)| *c)
            .collect();
        assert_eq!(of.len(), 1, "{shape:?}: {of:?}");
    }
    let by_shape: Vec<usize> = IronShape::ALL
        .iter()
        .map(|&shape| counts.iter().find(|(s, _)| *s == shape).unwrap().1)
        .collect();
    assert!(by_shape.windows(2).all(|w| w[0] <= w[1]), "{by_shape:?}");
}

/// How thick the head is behind the face at each point of a grid over the back's straight run:
/// from the grooves' toe end to the face's heel edge, and from the trailing edge's height to the
/// face's top edge, each 1 mm in. Measured by a ray from just behind the face (past any groove),
/// straight back to where it leaves the blade's solid. Below the trailing edge's height such a
/// ray leaves through the sole, which at a high loft is a millimetre behind the face, so the grid
/// starts above it. The grid's border ring is `true`.
fn thickness_map(mesh: &Mesh, plane: &Plane) -> Vec<(P2, f64, bool)> {
    let outline = Outline::of(mesh, plane);
    // The trailing edge is the body's point furthest behind the face.
    let trailing = group_points(mesh, IronHead::BODY)
        .into_iter()
        .max_by(|a, b| plane.depth(*a).total_cmp(&plane.depth(*b)))
        .map(|p| plane.flat(p).y)
        .unwrap();
    let solid = groups_triangles(mesh, &BLADE);
    let (toe, _) = groove_run(mesh, plane);
    let heel = outline
        .outer
        .iter()
        .map(|(a, _)| a.x)
        .fold(f64::MIN, f64::max);
    let start = GROOVE_DEPTH_MM + 0.2;
    let columns = ((heel - toe - 2.0) / 2.5).ceil() as usize;
    let mut map = Vec::new();
    for i in 0..=columns {
        let x = toe + 1.0 + (heel - toe - 2.0) * i as f64 / columns as f64;
        let (low, high) = outline.span_at(x);
        let low = low.max(trailing);
        let rows = ((high - low - 2.0) / 2.5).ceil() as usize;
        for j in 0..=rows {
            let at = P2::new(x, low + 1.0 + (high - low - 2.0) * j as f64 / rows as f64);
            let from = plane.at(at, start);
            let out = ray_hits(&solid, from, -plane.normal)[0];
            let border = i == 0 || i == columns || j == 0 || j == rows;
            map.push((at, start + out, border));
        }
    }
    map
}

#[test]
fn a_cavity_is_cut_into_the_back_and_closed_on_four_sides_and_a_blade_has_none() {
    for (name, head) in every_head() {
        let mesh = head.mesh().unwrap();
        let plane = Plane::of(&mesh);
        let map = thickness_map(&mesh, &plane);
        // The head just under the top edge is the top line's thickness: the lip, on a cavity.
        let top_row: Vec<f64> = {
            let outline = Outline::of(&mesh, &plane);
            map.iter()
                .filter(|(at, _, _)| (outline.span_at(at.x).1 - 1.0 - at.y).abs() < 1e-6)
                .map(|&(_, t, _)| t)
                .collect()
        };
        let top_line = top_row.iter().copied().fold(f64::MAX, f64::min);
        assert!(
            top_row.iter().all(|t| (t - top_line).abs() < 1e-3),
            "{name}: the top line runs {top_row:?}"
        );
        let thinnest = map.iter().map(|m| m.1).fold(f64::MAX, f64::min);
        if head.shape.has_cavity() {
            assert!(
                thinnest < top_line - 1.0,
                "{name}: the back is never thinner than {thinnest} mm, against a {top_line} mm top line"
            );
            // Closed on four sides: the heel pad, the toe pad, the lip and the ledge, so nowhere
            // on the grid's border is the pocket.
            for &(at, t, border) in &map {
                if border {
                    assert!(
                        t >= top_line - 1e-3,
                        "{name}: the pocket reaches the border at {at:?} ({t} mm)"
                    );
                }
            }
        } else {
            assert!(
                thinnest >= top_line - 1e-3,
                "{name}: a blade {thinnest} mm thin behind its face"
            );
        }
    }
}

#[test]
fn the_face_frame_sits_at_the_faces_centre_square_to_the_face() {
    for (name, head) in every_head() {
        let DrawnHead { mesh, face, .. } = head.drawn().unwrap();
        let plane = Plane::of(&mesh);
        let outline = Outline::of(&mesh, &plane);
        assert!((face.out() - plane.normal).length() < 1e-6, "{name}");
        assert!(
            (face.toe_to_heel() - plane.heelward).length() < 1e-6,
            "{name}"
        );
        assert!((face.low_to_high() - plane.up).length() < 1e-6, "{name}");
        // The toe is at -x for a right-handed club: the frame's x runs from it to the heel.
        assert!(face.toe_to_heel().x > 0.99, "{name}");
        let centre = face.centre();
        // The plane is measured off f32 positions, so it holds to about 1e-5 mm at a head's size.
        assert!(plane.depth(centre).abs() < 1e-4, "{name}: off the face");
        assert_eq!(face.transform().point(V3::ZERO), centre);
        // Heel to toe, midway between the grooves' ends; up the face, midway between the leading
        // edge and the top edge there.
        let flat = plane.flat(centre);
        let (toe, heel) = groove_run(&mesh, &plane);
        assert!((flat.x - (toe + heel) / 2.0).abs() < 1e-3, "{name}");
        let (low, high) = outline.span_at(flat.x);
        assert!((flat.y - (low + high) / 2.0).abs() < 1e-3, "{name}");
    }
}

#[test]
fn a_strike_lands_toeward_and_high_as_face_impact_says_and_on_the_faces_uvs() {
    for (name, head) in every_head() {
        let DrawnHead { mesh, face, .. } = head.drawn().unwrap();
        let plane = Plane::of(&mesh);
        let centre = face.centre();
        // The toe's tip, the face's point furthest from the heel, lies the opposite way to the
        // heel from the centre, so a strike + toward the toe moves away from the heel.
        let tip = group_points(&mesh, IronHead::FACE)
            .into_iter()
            .min_by(|a, b| a.dot(plane.heelward).total_cmp(&b.dot(plane.heelward)))
            .unwrap();
        assert!((tip - centre).dot(plane.heelward) < -20.0, "{name}");
        for (h, v) in [
            (10.0, 0.0),
            (-10.0, 0.0),
            (0.0, 8.0),
            (0.0, -8.0),
            (12.5, -6.0),
        ] {
            let at = face.strike(h, v);
            let d = at - centre;
            assert!(
                plane.depth(at).abs() < 1e-4,
                "{name}: ({h}, {v}) is off the face"
            );
            assert!(
                (d.dot(plane.heelward) + h).abs() < 1e-5,
                "{name}: ({h}, {v})"
            );
            assert!((d.dot(plane.up) - v).abs() < 1e-5, "{name}: ({h}, {v})");
        }
        // The face's UVs are its frame's millimetres, scaled: each vertex's UV is where a strike
        // there would be painted, and they fill the unit square.
        let group = mesh.group(IronHead::FACE).unwrap();
        let from = group.first_index as usize;
        let (mut least, mut most) = ([f64::MAX; 2], [f64::MIN; 2]);
        for &i in &mesh.indices[from..from + group.index_count as usize] {
            let d = point(&mesh, i) - centre;
            let expected = face.strike_uv(-d.dot(face.toe_to_heel()), d.dot(face.low_to_high()));
            let uv = mesh.uvs[i as usize].map(f64::from);
            for k in 0..2 {
                assert!(
                    (uv[k] - expected[k]).abs() < 1e-5,
                    "{name}: {uv:?} for {expected:?}"
                );
                least[k] = least[k].min(uv[k]);
                most[k] = most[k].max(uv[k]);
            }
        }
        for k in 0..2 {
            assert!(
                least[k].abs() < 1e-6 && (most[k] - 1.0).abs() < 1e-6,
                "{name}"
            );
        }
        let middle = face.strike_uv(0.0, 0.0);
        assert!(
            middle.iter().all(|c| (0.2..0.8).contains(c)),
            "{name}: {middle:?}"
        );
    }
}

#[test]
fn each_lettering_region_is_the_flat_face_of_a_plate_set_into_the_back_reading_heel_to_toe() {
    for (name, head) in every_head() {
        let DrawnHead {
            mesh,
            face,
            lettering,
        } = head.drawn().unwrap();
        let plane = Plane::of(&mesh);
        let solid = groups_triangles(&mesh, &BLADE);
        let roles: Vec<(LetteringRole, &str)> =
            lettering.iter().map(|l| (l.role, l.group)).collect();
        assert_eq!(
            roles,
            [
                (LetteringRole::Badge, IronHead::BADGE_LETTERING),
                (LetteringRole::Slot, IronHead::TOE_LETTERING)
            ],
            "{name}"
        );
        for (region, rim) in lettering.iter().zip([IronHead::BADGE, IronHead::TOE_PLATE]) {
            let what = format!("{name}, {:?}", region.role);
            // Flat, parallel to the face and facing away from it.
            let normal = group_triangles(&mesh, region.group)
                .iter()
                .fold(V3::ZERO, |sum, [a, b, c]| sum + (*b - *a).cross(*c - *a))
                .normalized()
                .unwrap();
            assert!((normal + face.out()).length() < 1e-6, "{what}: {normal:?}");
            let lettered = group_points(&mesh, region.group);
            for p in &lettered {
                assert!(((*p - lettered[0]).dot(normal)).abs() < 1e-4, "{what}");
            }
            // Its UVs fill the region's rectangle, `u` the way the words read and `v` up them:
            // the two ends of a line across it at one `v` are its width apart, heel to toe, and
            // the two ends of a line up it at one `u` its height apart, up the back.
            let group = mesh.group(region.group).unwrap();
            let from = group.first_index as usize;
            let corners: Vec<(V3, [f64; 2])> = mesh.indices
                [from..from + group.index_count as usize]
                .iter()
                .map(|&i| (point(&mesh, i), mesh.uvs[i as usize].map(f64::from)))
                .collect();
            for k in 0..2 {
                let values = corners.iter().map(|c| c.1[k]);
                let least = values.clone().fold(f64::MAX, f64::min);
                let most = values.fold(f64::MIN, f64::max);
                assert!((least - region.uv_min[k]).abs() < 1e-6, "{what}: {least}");
                assert!((most - region.uv_max[k]).abs() < 1e-6, "{what}: {most}");
            }
            let find = |k: usize, at: f64, other: Option<f64>| {
                corners
                    .iter()
                    .find(|c| {
                        (c.1[k] - at).abs() < 1e-6
                            && other.is_none_or(|o| (c.1[1 - k] - o).abs() < 1e-6)
                    })
                    .copied()
                    .unwrap_or_else(|| panic!("{what}: no vertex at {k} = {at}, {other:?}"))
            };
            let across = |k: usize| {
                let low = find(k, region.uv_min[k], None);
                let high = find(k, region.uv_max[k], Some(low.1[1 - k]));
                high.0 - low.0
            };
            let (along, up) = (across(0), across(1));
            assert!(
                (along.length() - region.width_mm).abs() < 1e-3,
                "{what}: {along:?}"
            );
            assert!(
                (up.length() - region.height_mm).abs() < 1e-3,
                "{what}: {up:?}"
            );
            assert!(
                along.dot(face.toe_to_heel()) < 0.0,
                "{what}: the words run toward the heel"
            );
            assert!(
                up.dot(face.low_to_high()) > 0.0,
                "{what}: the words stand upside down"
            );
            assert!(
                region.height_mm >= 2.0 && region.width_mm >= region.height_mm,
                "{what}"
            );
            // Set into the back: its lettered face stands outside the blade and its underside is
            // sunk inside it, and nowhere does it come near the face.
            for p in &lettered {
                assert!(
                    !inside(&solid, *p),
                    "{what}: the lettering is buried at {p:?}"
                );
            }
            let underside: Vec<V3> = {
                let points = group_points(&mesh, rim);
                let deepest = points
                    .iter()
                    .map(|&p| (p - lettered[0]).dot(normal))
                    .fold(f64::MAX, f64::min);
                points
                    .into_iter()
                    .filter(|&p| (p - lettered[0]).dot(normal) < deepest + 1e-4)
                    .collect()
            };
            assert!(underside.len() >= 4, "{what}");
            for p in underside {
                assert!(
                    inside(&solid, p),
                    "{what}: the plate stands off the back at {p:?}"
                );
            }
            for p in group_points(&mesh, rim) {
                assert!(
                    plane.depth(p) > 2.0,
                    "{what}: {} mm behind the face",
                    plane.depth(p)
                );
            }
        }
    }
}
