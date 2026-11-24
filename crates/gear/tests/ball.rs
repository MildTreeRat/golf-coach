//! The ball (the M45 plan's P19), measured off the mesh. Seen from its centre along a fine grid of
//! directions, its cover shows as many separate hollows as the spec counts dimples, or the typical
//! count where it gives none, for counts across the range drawn and for the committed Pro V1. The
//! land between them is the Rules' 42.67 mm sphere, centred on the origin, with no hole in it. The
//! print's region lies across the front on the cover itself, its UVs millimetres of arc. The ball
//! drops into a bag's pocket and sits on its floor. Every ball is a closed, sound solid inside
//! C19's budget. [M45 P19]

mod common;

use std::collections::VecDeque;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::path::Path;

use common::{assert_sound, group_points, group_triangles, inside, point, ray_hits};
use contracts::gear::{BagType, BallSpec};
use gear::{
    read_gmesh, write_gmesh, GolfBag, GolfBall, LetteringRole, Mesh, MeshError, BALL_DIAMETER_MM,
    BALL_TRIANGLES, DIMPLE_RANGE, TYPICAL_DIMPLES, V3,
};

/// The Rules' least diameter, 1.680 in, which the plan pins the ball to.
const RULES_DIAMETER_MM: f64 = 42.67;
const RADIUS: f64 = RULES_DIAMETER_MM / 2.0;

/// The grid the cover is seen along: a direction every half degree of latitude and of longitude,
/// about 0.19 mm apart at the equator, so a dimple at the range's top is about ten across.
const ROWS: usize = 360;
const COLS: usize = 720;

/// The most the land's flat triangles may sag below the sphere, and the least a hollow must be
/// deep, so the two cannot be taken for each other (0.075 mm and 0.23 mm at their worst, at 200
/// and 600 dimples, measured in P19).
const SAG_MM: f64 = 0.1;

fn ball(dimples: i64) -> GolfBall {
    GolfBall {
        dimples: Some(dimples),
    }
}

/// Counts across the range drawn: its ends, the typical count, the committed finding's, and a
/// spread between.
const COUNTS: [i64; 8] = [200, 250, 302, 336, 388, 450, 518, 600];

fn direction(row: usize, col: usize) -> V3 {
    let latitude = -FRAC_PI_2 + (row as f64 + 0.5) * PI / ROWS as f64;
    let longitude = -PI + (col as f64 + 0.5) * TAU / COLS as f64;
    V3::new(
        latitude.cos() * longitude.sin(),
        latitude.sin(),
        latitude.cos() * longitude.cos(),
    )
}

/// Where a ray from the origin along `d` crosses the triangle, by Möller and Trumbore's test.
fn hit(t: &[V3; 3], d: V3) -> Option<f64> {
    let [a, b, c] = *t;
    let (e1, e2) = (b - a, c - a);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let s = -a;
    let u = s.dot(p) / det;
    let q = s.cross(e1);
    let v = d.dot(q) / det;
    if u < -1e-12 || v < -1e-12 || u + v > 1.0 + 1e-12 {
        return None;
    }
    let t = e2.dot(q) / det;
    (t > 0.0).then_some(t)
}

fn all_triangles(mesh: &Mesh) -> Vec<[V3; 3]> {
    mesh.indices
        .chunks_exact(3)
        .map(|t| [0, 1, 2].map(|k| point(mesh, t[k])))
        .collect()
}

/// The cover seen from the ball's centre: along each direction of the grid, how far out the
/// surface is, and whether it is land (a triangle whose corners are all on the sphere). Each
/// triangle is tried against the directions its corners' latitudes and longitudes span, with a
/// margin for an edge bowing toward a pole.
struct Seen {
    radius: Vec<f64>,
    land: Vec<bool>,
    /// Directions crossed twice at different distances: a fold, which a sphere has none of.
    folds: usize,
}

impl Seen {
    fn of(mesh: &Mesh) -> Seen {
        let mut seen = Seen {
            radius: vec![f64::NAN; ROWS * COLS],
            land: vec![false; ROWS * COLS],
            folds: 0,
        };
        let on_sphere = |p: V3| (p.length() - RADIUS).abs() < 1e-3;
        let row_of = |p: V3| (p.y / p.length()).asin() / (PI / ROWS as f64) + ROWS as f64 / 2.0;
        let col_of = |longitude: f64| (longitude + PI) / (TAU / COLS as f64);
        for t in all_triangles(mesh) {
            let is_land = t.iter().all(|&p| on_sphere(p));
            let rows = t.map(row_of);
            let mut r0 = rows.iter().copied().fold(f64::MAX, f64::min).floor() as i64 - 2;
            let mut r1 = rows.iter().copied().fold(f64::MIN, f64::max).ceil() as i64 + 2;
            let cols: Vec<usize> = if hit(&t, V3::Y).is_some() || hit(&t, -V3::Y).is_some() {
                // A triangle round a pole spans every longitude, up to the pole.
                if hit(&t, V3::Y).is_some() {
                    r1 = ROWS as i64;
                } else {
                    r0 = 0;
                }
                (0..COLS).collect()
            } else {
                let mut longitudes = t.map(|p| p.x.atan2(p.z));
                let (lo, hi) = longitudes
                    .iter()
                    .fold((f64::MAX, f64::MIN), |(lo, hi), &l| (lo.min(l), hi.max(l)));
                if hi - lo > PI {
                    for l in &mut longitudes {
                        if *l < 0.0 {
                            *l += TAU;
                        }
                    }
                }
                let (lo, hi) = longitudes
                    .iter()
                    .fold((f64::MAX, f64::MIN), |(lo, hi), &l| (lo.min(l), hi.max(l)));
                let (c0, c1) = (col_of(lo).floor() as i64 - 1, col_of(hi).ceil() as i64 + 1);
                (c0..=c1)
                    .map(|c| c.rem_euclid(COLS as i64) as usize)
                    .collect()
            };
            for row in r0.max(0) as usize..=(r1.min(ROWS as i64 - 1)) as usize {
                for &col in &cols {
                    let Some(t) = hit(&t, direction(row, col)) else {
                        continue;
                    };
                    let at = row * COLS + col;
                    if seen.radius[at].is_nan() {
                        seen.radius[at] = t;
                        seen.land[at] = is_land;
                    } else if (seen.radius[at] - t).abs() > 1e-6 {
                        seen.folds += 1;
                    }
                }
            }
        }
        seen
    }

    fn holes(&self) -> usize {
        self.radius.iter().filter(|r| r.is_nan()).count()
    }

    /// The separate hollows: runs of directions that meet the cover off the land, joined to their
    /// neighbours round a row (wrapping at the back) and up and down, with a row round a pole all
    /// one. Each with the count of its directions and how deep it is at its deepest. Two dimples
    /// that met would show as one hollow, and two that crossed as folds.
    fn hollows(&self) -> Vec<(usize, f64)> {
        let deep: Vec<bool> = self.land.iter().map(|&l| !l).collect();
        let mut done = vec![false; ROWS * COLS];
        let mut sizes = Vec::new();
        for start in 0..ROWS * COLS {
            if !deep[start] || done[start] {
                continue;
            }
            done[start] = true;
            let mut queue = VecDeque::from([start]);
            let (mut size, mut depth) = (0, 0.0f64);
            while let Some(at) = queue.pop_front() {
                size += 1;
                depth = depth.max(RADIUS - self.radius[at]);
                let (row, col) = (at / COLS, at % COLS);
                let mut next = vec![
                    row * COLS + (col + 1) % COLS,
                    row * COLS + (col + COLS - 1) % COLS,
                ];
                if row + 1 < ROWS {
                    next.push((row + 1) * COLS + col);
                }
                if row > 0 {
                    next.push((row - 1) * COLS + col);
                }
                if row == 0 || row == ROWS - 1 {
                    next.extend((0..COLS).map(|c| row * COLS + c));
                }
                for n in next {
                    if deep[n] && !done[n] {
                        done[n] = true;
                        queue.push_back(n);
                    }
                }
            }
            sizes.push((size, depth));
        }
        sizes
    }

    /// The share of the ball's surface that looks into a hollow: each direction weighted by the
    /// area its cell covers.
    fn hollow_share(&self) -> f64 {
        let (mut deep, mut all) = (0.0, 0.0);
        for (at, &land) in self.land.iter().enumerate() {
            let w = direction(at / COLS, 0).y.acos().sin();
            all += w;
            if !land {
                deep += w;
            }
        }
        deep / all
    }
}

#[test]
fn seen_from_its_centre_the_cover_shows_a_separate_hollow_for_each_dimple_the_spec_counts() {
    for n in COUNTS {
        let seen = Seen::of(&ball(n).mesh().unwrap());
        assert_eq!(seen.holes(), 0, "{n}: directions that meet no surface");
        assert_eq!(seen.folds, 0, "{n}");
        let hollows = seen.hollows();
        assert_eq!(hollows.len(), n as usize, "{n} dimples");
        // Each is plainly visible: wide, at the range's top over a hundred directions half a
        // degree apart, and deeper than the land sags.
        let least = hollows.iter().map(|h| h.0).min().unwrap();
        assert!(
            least >= 100,
            "{n}: a hollow seen along only {least} directions"
        );
        for (size, depth) in hollows {
            assert!(
                (SAG_MM..0.6).contains(&depth),
                "{n}: {size} directions {depth} mm deep"
            );
        }
        // The dimples cover over half the ball (63% to 65% measured in P19), and the land no more
        // than a real ball's quarter or so would leave.
        let share = seen.hollow_share();
        assert!((0.55..0.75).contains(&share), "{n}: {share}");
    }
}

#[test]
fn the_land_is_the_rules_sphere_centred_on_the_origin_with_no_hole() {
    assert_eq!(BALL_DIAMETER_MM, RULES_DIAMETER_MM);
    for n in COUNTS {
        let mesh = ball(n).mesh().unwrap();
        let points: Vec<V3> = (0..mesh.vertex_count() as u32)
            .map(|i| point(&mesh, i))
            .collect();
        let farthest = points.iter().map(|p| p.length()).fold(0.0, f64::max);
        assert!(
            (2.0 * farthest - RULES_DIAMETER_MM).abs() < 1e-3,
            "{n}: {}",
            2.0 * farthest
        );
        // Across each axis it is the diameter, less at most a dimple's dip where one sits on the
        // axis, and its middle is the origin.
        for axis in [V3::X, V3::Y, V3::Z] {
            let along: Vec<f64> = points.iter().map(|p| p.dot(axis)).collect();
            let (lo, hi) = (
                along.iter().copied().fold(f64::MAX, f64::min),
                along.iter().copied().fold(f64::MIN, f64::max),
            );
            assert!(
                hi - lo > RULES_DIAMETER_MM - 0.25 && hi - lo < RULES_DIAMETER_MM + 1e-3,
                "{n} {axis:?}: {}",
                hi - lo
            );
            assert!((hi + lo).abs() / 2.0 < 0.1, "{n} {axis:?}: {lo} to {hi}");
        }
        // Seen from the centre, the land is the sphere, its flat triangles sagging less than any
        // hollow is deep, and nothing is deeper than a dimple.
        let seen = Seen::of(&mesh);
        assert_eq!(seen.holes(), 0, "{n}");
        let land: Vec<f64> = seen
            .radius
            .iter()
            .zip(&seen.land)
            .filter(|(_, &l)| l)
            .map(|(&r, _)| r)
            .collect();
        let sag = RADIUS - land.iter().copied().fold(f64::MAX, f64::min);
        assert!((0.0..SAG_MM).contains(&sag), "{n}: the land sags {sag} mm");
        assert!(land.iter().all(|&r| r <= RADIUS + 1e-4), "{n}");
        let deepest = RADIUS - seen.radius.iter().copied().fold(f64::MAX, f64::min);
        assert!((0.15..0.6).contains(&deepest), "{n}: {deepest}");
        // The dimples and the sag take 0.8% to 1.6% of the sphere's volume (P19).
        let sphere = 4.0 / 3.0 * PI * RADIUS.powi(3);
        let volume = mesh.volume();
        assert!(
            volume < sphere && volume > 0.975 * sphere,
            "{n}: {volume} of {sphere}"
        );
    }
}

#[test]
fn an_unknown_count_draws_the_typical_count_and_says_so() {
    let unknown = GolfBall::from_spec(&BallSpec::default());
    assert_eq!(unknown, GolfBall::typical());
    assert!(unknown.dimples_are_typical());
    assert_eq!(unknown.drawn_dimples(), TYPICAL_DIMPLES);
    let spelled = ball(TYPICAL_DIMPLES);
    assert!(!spelled.dimples_are_typical());
    assert_eq!(unknown.mesh().unwrap(), spelled.mesh().unwrap());
    let seen = Seen::of(&unknown.mesh().unwrap());
    assert_eq!(seen.hollows().len(), TYPICAL_DIMPLES as usize);
}

#[test]
fn the_committed_ball_findings_draw_the_dimples_they_count() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../gear/findings/ball");
    let mut drawn = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let finding: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let spec: BallSpec = serde_json::from_value(finding["ball"].clone()).unwrap();
        let golf_ball = GolfBall::from_spec(&spec);
        assert_eq!(golf_ball.dimples_are_typical(), spec.dimples.is_none());
        let hollows = Seen::of(&golf_ball.mesh().unwrap()).hollows().len();
        assert_eq!(
            hollows as i64,
            spec.dimples.unwrap_or(TYPICAL_DIMPLES),
            "{path:?}"
        );
        drawn += 1;
    }
    // The Pro V1 (2025) is the one so far, at 388.
    assert!(drawn >= 1);
}

#[test]
fn the_print_is_lettered_across_the_front_on_the_cover_itself() {
    for n in COUNTS {
        let drawn = ball(n).drawn().unwrap();
        let [region] = drawn.lettering[..] else {
            panic!("{n}: {:?}", drawn.lettering);
        };
        assert_eq!(region.role, LetteringRole::Print);
        assert_eq!(region.group, GolfBall::PRINT);
        assert!(region.uv_min.iter().all(|&c| c > 0.0) && region.uv_max.iter().all(|&c| c < 1.0));
        assert!(
            region.width_mm >= 20.0 && region.height_mm >= 6.0,
            "{region:?}"
        );
        // Its UVs are millimetres of arc from the front's middle, along the equator and up: the
        // region's rectangle maps back onto the ball unstretched along the equator.
        let group = drawn.mesh.group(GolfBall::PRINT).unwrap();
        let (from, to) = (
            group.first_index as usize,
            (group.first_index + group.index_count) as usize,
        );
        let mm = |c: f64, k: usize, size: f64| {
            (c - region.uv_min[k]) / (region.uv_max[k] - region.uv_min[k]) * size - size / 2.0
        };
        for &i in &drawn.mesh.indices[from..to] {
            let p = point(&drawn.mesh, i);
            let uv = drawn.mesh.uvs[i as usize].map(f64::from);
            let along = RADIUS * p.x.atan2(p.z);
            let up = RADIUS * (p.y / p.length()).asin();
            assert!(
                (mm(uv[0], 0, region.width_mm) - along).abs() < 1e-3,
                "{n}: {p:?}"
            );
            assert!(
                (mm(uv[1], 1, region.height_mm) - up).abs() < 1e-3,
                "{n}: {p:?}"
            );
            assert!(p.z > 0.0, "{n}: a print vertex off the front, {p:?}");
        }
        // Every direction into the rectangle meets the print's group, and none meets the cover's.
        let print = group_triangles(&drawn.mesh, GolfBall::PRINT);
        let cover = group_triangles(&drawn.mesh, GolfBall::COVER);
        let inset = 0.05;
        let (half_w, half_h) = (
            region.width_mm / 2.0 - inset,
            region.height_mm / 2.0 - inset,
        );
        for i in 0..=26 {
            for k in 0..=9 {
                let along = -half_w + 2.0 * half_w * i as f64 / 26.0 + 0.013;
                let up = -half_h + 2.0 * half_h * k as f64 / 9.0 + 0.007;
                let (longitude, latitude) = (along / RADIUS, up / RADIUS);
                let d = V3::new(
                    latitude.cos() * longitude.sin(),
                    latitude.sin(),
                    latitude.cos() * longitude.cos(),
                );
                assert!(
                    print.iter().any(|t| hit(t, d).is_some()),
                    "{n}: {along} {up}"
                );
                assert!(
                    !cover.iter().any(|t| hit(t, d).is_some()),
                    "{n}: {along} {up}"
                );
            }
        }
    }
}

#[test]
fn a_ball_drops_into_a_bags_pocket_and_sits_on_its_floor() {
    let drawn_ball = ball(388).mesh().unwrap();
    for bag_type in [
        BagType::Stand,
        BagType::Cart,
        BagType::Carry,
        BagType::TourStaff,
    ] {
        let bag = GolfBag::typical(bag_type).drawn().unwrap();
        let at = bag.ball.unwrap();
        let placed: Vec<V3> = (0..drawn_ball.vertex_count() as u32)
            .map(|i| at.point(point(&drawn_ball, i)))
            .collect();
        let centre = at.point(V3::ZERO);
        let cup = group_triangles(&bag.mesh, GolfBag::BALL_POCKET);
        let floor = ray_hits(&cup, centre, V3::new(0.0, -1.0, 0.0))[0];
        let lowest = placed
            .iter()
            .map(|p| centre.y - p.y)
            .fold(f64::MIN, f64::max);
        assert!(
            (0.0..0.15).contains(&(floor - lowest)),
            "{bag_type:?}: the ball's foot is {} mm above the cup's floor",
            floor - lowest
        );
        let rim = group_points(&bag.mesh, GolfBag::BALL_POCKET)
            .iter()
            .map(|p| p.y)
            .fold(f64::MIN, f64::max);
        for p in placed.iter().filter(|p| p.y < rim) {
            assert!(!inside(&cup, *p), "{bag_type:?}: {p:?} is inside the cup");
        }
    }
}

#[test]
fn every_ball_is_a_closed_sound_solid_inside_c19s_budget() {
    let mut counts: Vec<i64> = (DIMPLE_RANGE.0..=DIMPLE_RANGE.1).step_by(10).collect();
    counts.extend([DIMPLE_RANGE.1 - 1, DIMPLE_RANGE.1, 388]);
    let mut most = 0;
    for n in counts {
        let mesh = ball(n).mesh().unwrap();
        assert_sound(&mesh);
        assert!(mesh.is_closed(1e-3), "{n}");
        assert!(mesh.volume() > 0.0, "{n}");
        assert!(
            mesh.triangle_count() <= BALL_TRIANGLES,
            "{n}: {} triangles",
            mesh.triangle_count()
        );
        most = most.max(mesh.triangle_count());
    }
    // Room is left at the range's top: the budget is not what decides it alone.
    assert!(most < BALL_TRIANGLES, "{most}");
}

#[test]
fn a_count_outside_the_range_is_refused() {
    for n in [
        i64::MIN,
        -1,
        0,
        DIMPLE_RANGE.0 - 1,
        DIMPLE_RANGE.1 + 1,
        1070,
    ] {
        assert!(matches!(ball(n).drawn(), Err(MeshError::Input(_))), "{n}");
    }
}

#[test]
fn the_cache_key_moves_with_the_count() {
    let key = ball(388).content_hash().unwrap();
    assert_eq!(key, ball(388).content_hash().unwrap());
    for other in [ball(389), ball(TYPICAL_DIMPLES), GolfBall::typical()] {
        assert_ne!(other.content_hash().unwrap(), key, "{other:?}");
    }
}

#[test]
fn a_ball_round_trips_through_a_gmesh_file_and_names_its_groups() {
    let mesh = ball(388).mesh().unwrap();
    let bytes = write_gmesh(&mesh).unwrap();
    assert_eq!(read_gmesh(&bytes).unwrap(), mesh);
    let names: Vec<(&str, &str)> = mesh
        .groups
        .iter()
        .map(|g| (g.name.as_str(), g.material.as_str()))
        .collect();
    assert_eq!(names, [("cover", "cover"), ("print", "cover")]);
}
