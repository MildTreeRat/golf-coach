//! The golf ball, drawn from its spec: a sphere of the Rules' diameter, its cover cut by the spec's
//! count of dimples, and the region its print is drawn into. [M45 P19]
//!
//! # What is drawn
//!
//! A ball is drawn **centred on its origin**, in the crate's millimetres, so that it drops onto the
//! place a bag gives it ([`DrawnBag::ball`](crate::DrawnBag), the centre of the ball in its pocket)
//! with nothing between them. Its diameter is [`BALL_DIAMETER_MM`], which the bag's pocket is sized
//! from too, so the figure is written once. Its two groups close one solid between them:
//!
//! - [`GolfBall::COVER`]: the land (the sphere between the dimples) and every dimple's hollow;
//! - [`GolfBall::PRINT`]: the same cover across the ball's front (`+z`) about its equator, cut out
//!   as a group of its own so that the print ([`LetteringRole::Print`], the finding's
//!   `Appearance.print_text`) is drawn into it (C4). It is the cover's own triangles, dimples and
//!   all, because a real ball's print is ink on the cover. A plate standing proud would read as a
//!   sticker and hide the dimples under it.
//!
//! # The dimples
//!
//! **There are exactly as many as the spec counts**, laid out on the golden-angle spiral (the
//! Fibonacci sphere): dimple `i` of `n` sits at `1 - (2i + 1)/n` up the `y` axis, turned `i`
//! golden angles about it. The spiral spreads any count evenly. A maker's own pattern does not
//! have to: an icosahedral layout fits only some counts, and each maker's pattern is its own. So
//! the count is the spec's and the layout is this crate's.
//!
//! **Each dimple is round, and as wide as its neighbours let it be.** The points' Delaunay
//! triangulation on the sphere, which is their convex hull (`hull`), names each one's
//! neighbours. A dimple's angular radius is [`DIMPLE_SHARE`] of the least of half the way to each
//! neighbour and the way across each triangle round it to the far side, so two dimples never meet
//! and a strip of land at least `1 - DIMPLE_SHARE` of their spacing runs between any two. The
//! dimples differ a little in size where the spiral's spacing does, as a real ball's several sizes
//! do.
//!
//! **A dimple is a shallow cone**: its rim on the sphere, in steps of at most [`RIM_STEP_DEG`]
//! round it, and its floor [`DEPTH_SHARE`] of its radius below the rim's plane (its chord depth,
//! which is how a dimple's depth is quoted). Its normals are smoothed across it, and that shades
//! a cone as a round hollow: a sphere's normal tilts in proportion to the distance from its
//! centre, as a cone's interpolated normals do. A hollow with a ring of its own was the
//! alternative, at about twice the triangles, and C19's 20,000 would then have held about 330
//! dimples, not [`DIMPLE_RANGE`]'s top.
//!
//! **The land is each Delaunay triangle with its three corners cut away by the dimples' rims**,
//! filled by ear clipping and then flipped to its fairest triangles (`fair_triangles` says why),
//! each flat between points on the sphere, so the land sags below the sphere by at most 0.075 mm
//! (at 200 dimples, 0.04 mm at 388). Each point a rim and the land share is worked out once and
//! used by both, so the cover is watertight. The rim is a crease and the land is smooth. The
//! spiral is least even round its two poles (`±y`), where a little more land shows.
//!
//! # Where the count is unknown
//!
//! A spec that gives no count draws [`TYPICAL_DIMPLES`], and **this typical figure is said**, as
//! C21 says a club's typical loft (the plan's P19). A bag's typical pocket count is not said
//! (`bag.rs`), but a dimple count is something a golfer reads off the box.
//! [`GolfBall::dimples_are_typical`] is what the ball view reads to say it, and the drawer's row
//! stays absent (rule 6).
//!
//! # What is not drawn
//!
//! The mould's parting line (a great circle that no dimple crosses on most balls), dimples of more
//! than one shape (a hexagon, a dimple within a dimple), the side stamp, the play number and the
//! alignment line, and the cover's gloss and paint, which are P29's. The dimples' depth and the
//! land's width are this phase's estimates, unmeasured.

use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_PI_2, PI};

use contracts::gear::BallSpec;
use serde::Serialize;

use crate::cache::{content_hash, ContentHash};
use crate::geom::{P2, V3};
use crate::head::{Lettering, LetteringRole};
use crate::mesh::{input, Mesh, MeshError};
use crate::surface::{triangulate, Surface};

/// The ball's diameter: the Rules of Golf's least, 1.680 in (42.67 mm), which a ball is made to.
/// The plan's figure (P19), and the one the bag's pocket is sized from (`bag.rs`).
pub const BALL_DIAMETER_MM: f64 = 42.67;

/// The dimple counts drawn, from 200 to 600. A count outside is refused as a misread value, as a
/// bag's dividers are. Recalled, not looked up (no web work ran in P19): a ball on sale has
/// about 250 to 450 dimples, and the most recalled on a 2022 to 2026 model is in the high 500s.
/// C19's 20,000 triangles hold to about 650 (18,380 at 600, 21,340 at 700, measured in P19), so
/// a finding past 600 would raise the top only as far as that, with the budget pin in
/// `tests/ball.rs`.
pub const DIMPLE_RANGE: (i64, i64) = (200, 600);

/// The count a ball whose spec gives none is drawn with: 336, the figure most often quoted as a
/// ball's usual count. Recalled, not looked up, and not this tree's own: the one ball finding in
/// `gear/` has 388. The median of the balls the sweep finds (P39 to P45) would revise it.
pub const TYPICAL_DIMPLES: i64 = 336;

/// A dimple's angular radius as a share of the room its neighbours leave it (the module doc's
/// *The dimples*): the rest is land, at least 6% of two dimples' spacing, about 0.2 mm at 388.
/// P19's estimate. The dimples then cover about 63% of the ball, where a real ball's 75% or more
/// is recalled: on the spiral a dimple's nearest neighbours are nearer than the mean spacing, and
/// the nearest decides its size. 0.9 was tried first, at 58%.
pub const DIMPLE_SHARE: f64 = 0.94;

/// A dimple's chord depth, from its rim's plane to its floor, as a share of its rim's radius.
/// P19's estimate from recalled sizes (a dimple about 0.15 in across and 0.010 in deep): about
/// 0.2 mm at 388 dimples.
pub const DEPTH_SHARE: f64 = 0.13;

/// The most a dimple's rim turns between two of its points, about its centre. Each run between two
/// neighbours' directions is cut evenly, so a rim has 13 to 16 points (a mean of 14.3 to 15.0 at
/// the eight counts P19 measured), and the dimple reads as round.
pub const RIM_STEP_DEG: f64 = 30.0;

/// The print's region: this long along the equator, centred on `+z`, and this tall across it.
/// P19's estimate, room for a model's name ("Pro V1" prints about 15 mm long) with a margin.
const PRINT_WIDTH_MM: f64 = 26.0;
const PRINT_HEIGHT_MM: f64 = 9.0;

/// A ball, from its spec: the one figure its mesh is built from. One part ([`GolfBall::PART`]) and
/// one mesh with the two groups the module doc lists.
///
/// The cover's colour and the print's words and colours are materials and lettering, applied when
/// it is drawn, so a ball's colours rebuild nothing. `BallSpec`'s pieces, cover material and
/// compression draw nothing: they are inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct GolfBall {
    /// `BallSpec.dimples`. `None` draws [`TYPICAL_DIMPLES`], and says so.
    pub dimples: Option<i64>,
}

/// A ball drawn: its mesh, centred on its origin, and where its words go.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnBall {
    pub mesh: Mesh,
    /// The print's region ([`LetteringRole::Print`]).
    pub lettering: Vec<Lettering>,
}

impl GolfBall {
    /// The part's name in the cache key (`cache.rs`).
    pub const PART: &'static str = "ball";
    /// The cover: the land and the dimples, everywhere but the print's region.
    pub const COVER: &'static str = "cover";
    /// The cover across the front, where the print is drawn ([`LetteringRole::Print`]).
    pub const PRINT: &'static str = "print";
    /// Both groups' material: the finding's `Appearance.cover_colour`, or P29's white. The print's
    /// words are drawn over it in `Appearance.print_colours`.
    pub const COVER_MATERIAL: &'static str = "cover";

    /// A ball whose spec gives no dimple count.
    pub const fn typical() -> GolfBall {
        GolfBall { dimples: None }
    }

    /// The ball a finding's spec describes.
    pub fn from_spec(spec: &BallSpec) -> GolfBall {
        GolfBall {
            dimples: spec.dimples,
        }
    }

    /// The dimples drawn: the spec's, or [`TYPICAL_DIMPLES`].
    pub fn drawn_dimples(&self) -> i64 {
        self.dimples.unwrap_or(TYPICAL_DIMPLES)
    }

    /// Whether the count drawn is [`TYPICAL_DIMPLES`] standing in for one the spec does not give:
    /// what the ball view says (C21's rule, the module doc's *Where the count is unknown*).
    pub fn dimples_are_typical(&self) -> bool {
        self.dimples.is_none()
    }

    /// The cache key for this ball's mesh.
    pub fn content_hash(&self) -> Result<ContentHash, serde_json::Error> {
        content_hash(Self::PART, self)
    }

    /// The mesh: [`GolfBall::drawn`]'s, with the lettering left out.
    pub fn mesh(&self) -> Result<Mesh, MeshError> {
        Ok(self.drawn()?.mesh)
    }

    /// The mesh and the print's region, from one build. Refused: a count outside
    /// [`DIMPLE_RANGE`].
    pub fn drawn(&self) -> Result<DrawnBall, MeshError> {
        let count = self.drawn_dimples();
        if !(DIMPLE_RANGE.0..=DIMPLE_RANGE.1).contains(&count) {
            return Err(input(format!(
                "{count} dimples: a ball is drawn with {} to {}",
                DIMPLE_RANGE.0, DIMPLE_RANGE.1
            )));
        }
        let cover = Cover::build(&spiral(count as usize))?.surface()?;
        let (print, cover) = cover.split(in_print_region);
        let (print, region) = print_uvs(&print)?;
        let mut mesh = Mesh::new();
        mesh.push(Self::COVER, Self::COVER_MATERIAL, &cover)?;
        mesh.push(Self::PRINT, Self::COVER_MATERIAL, &print)?;
        Ok(DrawnBall {
            mesh,
            lettering: vec![region],
        })
    }
}

const RADIUS_MM: f64 = BALL_DIAMETER_MM / 2.0;

/// `n` directions on the golden-angle spiral, from the top (`+y`) down.
fn spiral(n: usize) -> Vec<V3> {
    let golden = PI * (3.0 - 5f64.sqrt());
    (0..n)
        .map(|i| {
            let y = 1.0 - (2 * i + 1) as f64 / n as f64;
            let across = (1.0 - y * y).sqrt();
            let (s, c) = (golden * i as f64).sin_cos();
            V3::new(across * c, y, across * s)
        })
        .collect()
}

/// The angle between two unit directions.
fn angle(a: V3, b: V3) -> f64 {
    a.cross(b).length().atan2(a.dot(b))
}

/// The unit direction along the sphere at `from` toward `to`: the great circle's tangent.
fn toward(from: V3, to: V3) -> Result<V3, MeshError> {
    (to - from * from.dot(to))
        .normalized()
        .ok_or_else(|| input("two dimples at one place"))
}

/// The convex hull of `points` (unit directions), as triangles counter-clockwise seen from
/// outside. On a sphere every point is on the hull, and its triangles are the points' Delaunay
/// triangulation (no point inside any triangle's circle), which is what names each dimple's
/// neighbours.
///
/// Built a point at a time: each replaces the triangles it sees, found by walking from the one it
/// sees best, with a fan out to the edge of what it saw. Quadratic, which a ball's few hundred
/// points afford. Refused: a point that sees no triangle (a repeat), and an edge of what it saw
/// that is not one loop, which only four points on one circle to the last bit could make. Every
/// count in [`DIMPLE_RANGE`] was built in P19, and the tests build one in ten of them.
fn hull(points: &[V3]) -> Result<Vec<[usize; 3]>, MeshError> {
    let n = points.len();
    if n < 4 {
        return Err(input(format!("a hull of {n} points")));
    }
    let height = |f: [usize; 3], p: V3| {
        let [a, b, c] = f.map(|i| points[i]);
        (b - a).cross(c - a).dot(p - a)
    };
    let farthest = |score: &dyn Fn(usize) -> f64| {
        (0..n)
            .max_by(|&a, &b| score(a).total_cmp(&score(b)))
            .unwrap_or(0)
    };
    // The first tetrahedron: the first point, the point farthest from it, the one farthest from
    // the line through both, and the one farthest from their plane.
    let i0 = 0;
    let i1 = farthest(&|i| (points[i] - points[i0]).length());
    let i2 = farthest(&|i| {
        (points[i] - points[i0])
            .cross(points[i1] - points[i0])
            .length()
    });
    let i3 = farthest(&|i| height([i0, i1, i2], points[i]).abs());
    if height([i0, i1, i2], points[i3]).abs() < 1e-9 {
        return Err(input("the dimples' points lie in one plane"));
    }
    let mut faces: Vec<Option<[usize; 3]>> = Vec::new();
    let mut edges: HashMap<(usize, usize), usize> = HashMap::new();
    let add = |faces: &mut Vec<Option<[usize; 3]>>,
               edges: &mut HashMap<(usize, usize), usize>,
               f: [usize; 3]| {
        for k in 0..3 {
            edges.insert((f[k], f[(k + 1) % 3]), faces.len());
        }
        faces.push(Some(f));
    };
    for (f, opposite) in [
        ([i0, i1, i2], i3),
        ([i0, i1, i3], i2),
        ([i0, i2, i3], i1),
        ([i1, i2, i3], i0),
    ] {
        let f = if height(f, points[opposite]) > 0.0 {
            [f[0], f[2], f[1]]
        } else {
            f
        };
        add(&mut faces, &mut edges, f);
    }
    let first = [i0, i1, i2, i3];
    for p in (0..n).filter(|i| !first.contains(i)) {
        let q = points[p];
        let seed = faces
            .iter()
            .enumerate()
            .filter_map(|(id, f)| f.map(|f| (id, height(f, q))))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|&(_, h)| h > 0.0)
            .ok_or_else(|| input("two dimples at one place"))?
            .0;
        // Every triangle `q` sees, reached from the seed across the edges of seen ones.
        let mut seen = vec![seed];
        let mut visible = HashSet::from([seed]);
        let mut k = 0;
        while k < seen.len() {
            let f = faces[seen[k]].ok_or_else(|| input("the hull lost a triangle"))?;
            for e in 0..3 {
                let across = edges[&(f[(e + 1) % 3], f[e])];
                let sees = faces[across].is_some_and(|g| height(g, q) > 0.0);
                if sees && visible.insert(across) {
                    seen.push(across);
                }
            }
            k += 1;
        }
        // The horizon: each seen triangle's edges whose far side is not seen, as one loop.
        let mut horizon: HashMap<usize, usize> = HashMap::new();
        for &id in &seen {
            let f = faces[id].ok_or_else(|| input("the hull lost a triangle"))?;
            for e in 0..3 {
                let (a, b) = (f[e], f[(e + 1) % 3]);
                if !visible.contains(&edges[&(b, a)]) && horizon.insert(a, b).is_some() {
                    return Err(input("a dimple's horizon on the hull is not one loop"));
                }
            }
        }
        let start = horizon
            .keys()
            .copied()
            .min()
            .ok_or_else(|| input("a dimple saw the whole hull"))?;
        let mut around = vec![start];
        while let Some(&next) = horizon.get(around.last().unwrap_or(&start)) {
            if next == start {
                break;
            }
            if around.len() > horizon.len() {
                return Err(input("a dimple's horizon on the hull is not one loop"));
            }
            around.push(next);
        }
        if around.len() != horizon.len() {
            return Err(input("a dimple's horizon on the hull is not one loop"));
        }
        for &id in &seen {
            if let Some(f) = faces[id].take() {
                for e in 0..3 {
                    edges.remove(&(f[e], f[(e + 1) % 3]));
                }
            }
        }
        for (k, &a) in around.iter().enumerate() {
            add(
                &mut faces,
                &mut edges,
                [a, around[(k + 1) % around.len()], p],
            );
        }
    }
    let faces: Vec<[usize; 3]> = faces.into_iter().flatten().collect();
    let outward = faces.iter().all(|&f| height(f, V3::ZERO) < 0.0);
    if faces.len() != 2 * n - 4 || !outward {
        return Err(input(format!(
            "the hull of {n} points has {} triangles, not {}, or one faces in",
            faces.len(),
            2 * n - 4
        )));
    }
    Ok(faces)
}

/// The cover worked out as points before it is triangles: each dimple's centre, its neighbours
/// round it counter-clockwise, its angular radius and the indices of its rim's points, and the
/// Delaunay triangles the land fills.
struct Cover {
    centres: Vec<V3>,
    faces: Vec<[usize; 3]>,
    radii: Vec<f64>,
    /// Every rim point, as a unit direction, each dimple's in a run.
    rim: Vec<V3>,
    /// Each dimple's rim, counter-clockwise seen from outside, as indices into `rim`.
    rings: Vec<Vec<u32>>,
    /// `(i, j)`: where the great circle from dimple `i` to its neighbour `j` crosses `i`'s rim.
    crossing: HashMap<(usize, usize), u32>,
    /// `(i, j)`: the rim points of `i` strictly between its crossings toward `j` and toward the
    /// next neighbour counter-clockwise, in that order.
    arc: HashMap<(usize, usize), Vec<u32>>,
}

impl Cover {
    fn build(centres: &[V3]) -> Result<Cover, MeshError> {
        let faces = hull(centres)?;
        let n = centres.len();
        // `next[(i, j)]`: the neighbour after `j` counter-clockwise round `i`.
        let mut next: HashMap<(usize, usize), usize> = HashMap::new();
        let mut any = vec![usize::MAX; n];
        for &[a, b, c] in &faces {
            for (i, j, k) in [(a, b, c), (b, c, a), (c, a, b)] {
                next.insert((i, j), k);
                any[i] = j;
            }
        }
        let mut fans = Vec::with_capacity(n);
        for (i, &start) in any.iter().enumerate() {
            let mut fan = vec![start];
            loop {
                let j = *next
                    .get(&(i, *fan.last().unwrap_or(&start)))
                    .ok_or_else(|| input("a dimple's neighbours do not close round it"))?;
                if j == start {
                    break;
                }
                if fan.len() > n {
                    return Err(input("a dimple's neighbours do not close round it"));
                }
                fan.push(j);
            }
            fans.push(fan);
        }
        // Each dimple at the share of the least of half the way to each neighbour and the way to
        // the far side of each triangle round it. Growing each in turn into what its neighbours
        // then left it was tried and covered half a point more of the ball, because on the spiral
        // every dimple's nearest neighbours are as hemmed in as it is.
        let mut radii = Vec::with_capacity(n);
        for (i, fan) in fans.iter().enumerate() {
            let mut room = f64::INFINITY;
            for (m, &j) in fan.iter().enumerate() {
                let across = centres[j]
                    .cross(centres[fan[(m + 1) % fan.len()]])
                    .normalized()
                    .ok_or_else(|| input("two neighbouring dimples at one place"))?;
                let far_side = centres[i].dot(across).abs().clamp(0.0, 1.0).asin();
                room = room.min(angle(centres[i], centres[j]) / 2.0).min(far_side);
            }
            radii.push(DIMPLE_SHARE * room);
        }
        let step = RIM_STEP_DEG.to_radians();
        let mut cover = Cover {
            centres: centres.to_vec(),
            faces,
            radii,
            rim: Vec::new(),
            rings: Vec::with_capacity(n),
            crossing: HashMap::new(),
            arc: HashMap::new(),
        };
        for (i, fan) in fans.iter().enumerate() {
            let (c, alpha) = (centres[i], cover.radii[i]);
            let (cos_a, sin_a) = (alpha.cos(), alpha.sin());
            let mut ring = Vec::new();
            for (m, &j) in fan.iter().enumerate() {
                let (from, to) = (
                    toward(c, centres[j])?,
                    toward(c, centres[fan[(m + 1) % fan.len()]])?,
                );
                let quarter = c.cross(from);
                let sector = from.cross(to).dot(c).atan2(from.dot(to));
                if !(sector > 0.0 && sector < PI) {
                    return Err(input("a dimple's neighbours are not in turn round it"));
                }
                let point = |theta: f64| {
                    let (s, k) = theta.sin_cos();
                    c * cos_a + (from * k + quarter * s) * sin_a
                };
                let index = cover.rim.len() as u32;
                cover.rim.push(point(0.0));
                cover.crossing.insert((i, j), index);
                ring.push(index);
                let between = (sector / step).ceil() as usize - 1;
                let mut arc = Vec::with_capacity(between);
                for q in 1..=between {
                    let index = cover.rim.len() as u32;
                    cover
                        .rim
                        .push(point(sector * q as f64 / (between + 1) as f64));
                    arc.push(index);
                    ring.push(index);
                }
                cover.arc.insert((i, j), arc);
            }
            cover.rings.push(ring);
        }
        Ok(cover)
    }

    /// The land and the dimples as one surface, a crease along every rim.
    fn surface(&self) -> Result<Surface, MeshError> {
        let on_ball = |d: V3| d * RADIUS_MM;
        let positions: Vec<V3> = self.rim.iter().map(|&d| on_ball(d)).collect();
        let uvs: Vec<[f64; 2]> = self.rim.iter().map(|&d| cover_uv(d)).collect();
        let mut land = Vec::new();
        for &[i, j, k] in &self.faces {
            let x = |a: usize, b: usize| self.crossing[&(a, b)];
            let back = |a: usize, b: usize| self.arc[&(a, b)].iter().rev().copied();
            let mut polygon = vec![x(i, j), x(j, i)];
            polygon.extend(back(j, k));
            polygon.extend([x(j, k), x(k, j)]);
            polygon.extend(back(k, i));
            polygon.extend([x(k, i), x(i, k)]);
            polygon.extend(back(i, j));
            // Seen from outside along the triangle's middle, where a great circle is a straight
            // line (the gnomonic projection), so the cut corners' chords stay straight.
            let middle = (self.centres[i] + self.centres[j] + self.centres[k])
                .normalized()
                .ok_or_else(|| input("a land triangle has no middle"))?;
            let across = toward(middle, if middle.y.abs() < 0.9 { V3::Y } else { V3::X })?;
            let up = middle.cross(across);
            let flat: Vec<P2> = polygon
                .iter()
                .map(|&r| {
                    let d = self.rim[r as usize];
                    let g = d * (1.0 / d.dot(middle));
                    P2::new(g.dot(across), g.dot(up))
                })
                .collect();
            for [a, b, c] in fair_triangles(&flat)? {
                land.push([polygon[a], polygon[b], polygon[c]]);
            }
        }
        let land = Surface::from_triangles(positions.clone(), uvs.clone(), land)?;
        // Each dimple's floor, below its rim's plane by its chord depth, and the fan to its rim.
        let mut bowl_positions = positions;
        let mut bowl_uvs = uvs;
        let mut bowls = Vec::new();
        for (i, ring) in self.rings.iter().enumerate() {
            let (c, alpha) = (self.centres[i], self.radii[i]);
            let depth = DEPTH_SHARE * RADIUS_MM * alpha.sin();
            let floor = bowl_positions.len() as u32;
            bowl_positions.push(c * (RADIUS_MM * alpha.cos() - depth));
            bowl_uvs.push(cover_uv(c));
            for (m, &r) in ring.iter().enumerate() {
                bowls.push([floor, r, ring[(m + 1) % ring.len()]]);
            }
        }
        let bowls = Surface::from_triangles(bowl_positions, bowl_uvs, bowls)?;
        Ok(Surface::join([land, bowls]))
    }
}

/// A simple counter-clockwise polygon's triangles, as fair as its shape allows: ear clipping's,
/// then each diagonal inside it flipped while the triangle on one side has the far corner of the
/// other inside its circle (Lawson's flips), which ends at the polygon's constrained Delaunay
/// triangulation, the one whose smallest angle is largest.
///
/// **Ear clipping alone left slivers across the land.** Three points nearly in line on the sphere
/// make a flat triangle whose plane runs nearly through the ball's centre, so its normal lies
/// almost along the land rather than out of it. Smoothed in by its wide corner's angle, it tilted
/// that vertex's normal off every triangle round it, and the pin that each normal agrees with its
/// triangles failed at 10 of the 41 counts tried (one in ten from 200 to 600). A fan from a point
/// in each land triangle's middle was the other remedy: it costs two more triangles a face, about
/// 2,400 at 600 dimples, which would have pushed the range's top past C19's budget.
fn fair_triangles(points: &[P2]) -> Result<Vec<[usize; 3]>, MeshError> {
    let mut triangles = triangulate(points)?;
    let (lo, hi) = (
        span(points.iter().map(|p| p.x.min(p.y))).0,
        span(points.iter().map(|p| p.x.max(p.y))).1,
    );
    // A flip must gain more than rounding can, or four points on one circle (a rim's run of
    // points is nearly one) would be flipped back and forth.
    let least = 1e-9 * (hi - lo).powi(4);
    let turn = |o: P2, a: P2, b: P2| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let in_circle = |a: P2, b: P2, c: P2, d: P2| {
        let rows = [a, b, c].map(|p| {
            let (x, y) = (p.x - d.x, p.y - d.y);
            [x, y, x * x + y * y]
        });
        rows[0][0] * (rows[1][1] * rows[2][2] - rows[1][2] * rows[2][1])
            - rows[0][1] * (rows[1][0] * rows[2][2] - rows[1][2] * rows[2][0])
            + rows[0][2] * (rows[1][0] * rows[2][1] - rows[1][1] * rows[2][0])
    };
    // Each flip raises the smallest angle, so this ends well inside the bound, which is only a
    // guard against a polygon nobody meant.
    for _ in 0..points.len() * points.len() {
        let mut owner: HashMap<(usize, usize), usize> = HashMap::new();
        for (t, &[a, b, c]) in triangles.iter().enumerate() {
            for edge in [(a, b), (b, c), (c, a)] {
                owner.insert(edge, t);
            }
        }
        let flip = triangles.iter().enumerate().find_map(|(t, &tri)| {
            (0..3).find_map(|k| {
                let (a, b, c) = (tri[k], tri[(k + 1) % 3], tri[(k + 2) % 3]);
                let u = *owner.get(&(b, a))?;
                let d = *triangles[u].iter().find(|&&q| q != a && q != b)?;
                let [pa, pb, pc, pd] = [a, b, c, d].map(|q| points[q]);
                (in_circle(pa, pb, pc, pd) > least
                    && turn(pa, pd, pc) > 0.0
                    && turn(pd, pb, pc) > 0.0)
                    .then_some((t, u, [a, d, c], [d, b, c]))
            })
        });
        let Some((t, u, first, second)) = flip else {
            return Ok(triangles);
        };
        triangles[t] = first;
        triangles[u] = second;
    }
    Err(input("a land polygon's triangles would not settle"))
}

/// The cover's UV at direction `d`: its longitude round `y` from `+z` and its latitude, each over
/// `[0, 1]`. The cover is one colour, so nothing reads them yet; a texture laid on them would
/// show the seam at the back (`-z`), where a triangle's `u` wraps.
fn cover_uv(d: V3) -> [f64; 2] {
    let (longitude, latitude) = place(d);
    [
        (0.5 + longitude / (2.0 * PI)).clamp(0.0, 1.0),
        (0.5 + latitude / PI).clamp(0.0, 1.0),
    ]
}

/// A point's longitude round `y`, `0` at `+z` and rising toward `+x`, and its latitude, `+y` up.
fn place(p: V3) -> (f64, f64) {
    let d = p.normalized().unwrap_or(V3::Z);
    (
        d.x.atan2(d.z),
        d.y.clamp(-1.0, 1.0).asin().clamp(-FRAC_PI_2, FRAC_PI_2),
    )
}

/// Where on the ball's surface a point is, in millimetres of arc from the front's middle: along
/// the equator toward `+x`, and up toward `+y`. The print's UVs are these, scaled.
fn arc_mm(p: V3) -> (f64, f64) {
    let (longitude, latitude) = place(p);
    (RADIUS_MM * longitude, RADIUS_MM * latitude)
}

/// Whether a cover triangle belongs to the print's group: on the front, and reaching into the
/// print's rectangle, so that every point of the rectangle is on one of the group's triangles.
fn in_print_region(t: [V3; 3]) -> bool {
    if t.iter().any(|p| p.z <= 0.0) {
        return false;
    }
    let arcs = t.map(arc_mm);
    let (lo_u, hi_u) = span(arcs.iter().map(|a| a.0));
    let (lo_v, hi_v) = span(arcs.iter().map(|a| a.1));
    lo_u < PRINT_WIDTH_MM / 2.0
        && hi_u > -PRINT_WIDTH_MM / 2.0
        && lo_v < PRINT_HEIGHT_MM / 2.0
        && hi_v > -PRINT_HEIGHT_MM / 2.0
}

fn span(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
        (lo.min(v), hi.max(v))
    })
}

/// The print's group with its UVs: millimetres of arc ([`arc_mm`]) scaled to the group's own box,
/// so they run over `[0, 1]` and the words lie on the ball unstretched along the equator. The
/// region's rectangle is the print's, inside that box. At the rectangle's top and foot, 4.5 mm off
/// the equator, a millimetre of `u` is 2% shorter on the ball than at its middle, which the words
/// keep.
fn print_uvs(print: &Surface) -> Result<(Surface, Lettering), MeshError> {
    let arcs: Vec<(f64, f64)> = print.positions().iter().map(|&p| arc_mm(p)).collect();
    let (lo_u, hi_u) = span(arcs.iter().map(|a| a.0));
    let (lo_v, hi_v) = span(arcs.iter().map(|a| a.1));
    let covers = lo_u < -PRINT_WIDTH_MM / 2.0
        && hi_u > PRINT_WIDTH_MM / 2.0
        && lo_v < -PRINT_HEIGHT_MM / 2.0
        && hi_v > PRINT_HEIGHT_MM / 2.0;
    if !covers {
        return Err(input(
            "the print's group does not reach round its rectangle",
        ));
    }
    let (w, h) = (hi_u - lo_u, hi_v - lo_v);
    let uv = |u: f64, v: f64| [(u - lo_u) / w, (v - lo_v) / h];
    let region = Lettering {
        role: LetteringRole::Print,
        group: GolfBall::PRINT,
        uv_min: uv(-PRINT_WIDTH_MM / 2.0, -PRINT_HEIGHT_MM / 2.0),
        uv_max: uv(PRINT_WIDTH_MM / 2.0, PRINT_HEIGHT_MM / 2.0),
        width_mm: PRINT_WIDTH_MM,
        height_mm: PRINT_HEIGHT_MM,
    };
    let print = print.with_uvs(|p| {
        let (u, v) = arc_mm(p);
        uv(u, v).map(|c| c.clamp(0.0, 1.0))
    });
    Ok((print, region))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every rim point is on the ball's sphere, and every dimple's rim is the same angle from its
    /// centre all round: what the integration pins read as land and as round hollows.
    #[test]
    fn every_rim_point_is_on_the_sphere_at_its_dimples_radius() {
        let cover = Cover::build(&spiral(388)).unwrap();
        for (i, ring) in cover.rings.iter().enumerate() {
            for &r in ring {
                let d = cover.rim[r as usize];
                assert!((d.length() - 1.0).abs() < 1e-12);
                assert!((angle(d, cover.centres[i]) - cover.radii[i]).abs() < 1e-9);
            }
        }
    }
}
