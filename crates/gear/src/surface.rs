//! Surfaces, and the helpers every shape is built from: lathe, sweep along a path, extrude, loft
//! between sections, and the polygon caps they close with. [M45 P12]
//!
//! **Every helper is one grid.** A lathe's rows are its profile's points and its columns the turns
//! about the axis; a loft's rows are its sections and its columns each section's points; a sweep is
//! a loft whose sections ride frames along a path; an extrusion is a loft of two. So the triangles,
//! the UVs and the smoothing are written once, in `grid`, and each helper only says where the rows
//! are. The rejected alternative was one generator per helper, four copies of the winding rule.
//!
//! **Smooth or sharp is said by the outline, never guessed from the angle afterwards.** An
//! [`Outline`] names its creases, and each smooth run between two creases becomes its own grid, so a
//! crease is two vertices with two normals and a smooth run is one normal per point. "Auto-smooth by
//! angle after the fact" would have to split vertices it had already shared; here they are never
//! shared to begin with. [`Outline::creased_over`] is the angle rule, applied before the build.

use std::collections::HashMap;
use std::f64::consts::TAU;

use crate::geom::{Transform, P2, V3};
use crate::mesh::{input, MeshError};

/// A row of points in a plane, open or closed, with the points where it turns sharply.
///
/// Its creases are point indices: for a closed outline any point, for an open one any point but
/// its two ends (an end is not a turn).
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    points: Vec<P2>,
    closed: bool,
    /// Sorted, distinct.
    creases: Vec<usize>,
}

/// One smooth run of an outline: point indices in order, and whether the last joins the first
/// (only a closed outline with no crease at all does).
struct Run {
    indices: Vec<usize>,
    wraps: bool,
}

impl Outline {
    /// A curve with no sharp turn: its normals are smoothed across every point.
    pub fn smooth(points: Vec<P2>, closed: bool) -> Outline {
        Outline {
            points,
            closed,
            creases: Vec::new(),
        }
    }

    /// A polygon or polyline sharp at every point, so each straight side is shaded flat.
    pub fn sharp(points: Vec<P2>, closed: bool) -> Outline {
        let creases = if closed {
            (0..points.len()).collect()
        } else {
            (1..points.len().saturating_sub(1)).collect()
        };
        Outline {
            points,
            closed,
            creases,
        }
    }

    /// Sharp at the points named, by index, and smooth everywhere else. Refused: an index past the
    /// end, and either end of an open outline.
    pub fn with_creases(
        points: Vec<P2>,
        closed: bool,
        mut creases: Vec<usize>,
    ) -> Result<Outline, MeshError> {
        creases.sort_unstable();
        creases.dedup();
        let n = points.len();
        let allowed = |i: usize| if closed { i < n } else { i > 0 && i + 1 < n };
        if let Some(&bad) = creases.iter().find(|&&i| !allowed(i)) {
            let what = if closed { "a closed" } else { "an open" };
            return Err(input(format!(
                "a crease at point {bad} of {what} outline of {n}"
            )));
        }
        Ok(Outline {
            points,
            closed,
            creases,
        })
    }

    /// Sharp wherever the outline turns by more than `degrees`, which is how a shape drawn as a
    /// dense curve with a few corners says which points are corners. A point where the outline
    /// does not move (two equal neighbours) is not a turn.
    pub fn creased_over(points: Vec<P2>, closed: bool, degrees: f64) -> Outline {
        let n = points.len();
        let turns = |i: usize| {
            let (prev, here, next) = (points[(i + n - 1) % n], points[i], points[(i + 1) % n]);
            let (ax, ay) = (here.x - prev.x, here.y - prev.y);
            let (bx, by) = (next.x - here.x, next.y - here.y);
            let (cross, dot) = (ax * by - ay * bx, ax * bx + ay * by);
            !(cross == 0.0 && dot == 0.0) && cross.atan2(dot).abs().to_degrees() > degrees
        };
        let creases = match (n < 3, closed) {
            (true, _) => Vec::new(),
            (false, true) => (0..n).filter(|&i| turns(i)).collect(),
            (false, false) => (1..n - 1).filter(|&i| turns(i)).collect(),
        };
        Outline {
            points,
            closed,
            creases,
        }
    }

    pub fn points(&self) -> &[P2] {
        &self.points
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    pub fn creases(&self) -> &[usize] {
        &self.creases
    }

    /// Every point times `by`, about the plane's origin, creases kept: a sweep's taper.
    pub fn scaled(&self, by: f64) -> Outline {
        Outline {
            points: self
                .points
                .iter()
                .map(|p| P2::new(p.x * by, p.y * by))
                .collect(),
            ..self.clone()
        }
    }

    /// The area enclosed, by the shoelace sum: positive when the outline runs counter-clockwise,
    /// which is the winding every helper here takes as facing out. Read as if closed.
    pub fn signed_area(&self) -> f64 {
        signed_area(&self.points)
    }

    fn runs(&self) -> Vec<Run> {
        let n = self.points.len();
        if self.creases.is_empty() {
            return vec![Run {
                indices: (0..n).collect(),
                wraps: self.closed,
            }];
        }
        if !self.closed {
            let mut bounds = vec![0];
            bounds.extend(&self.creases);
            bounds.push(n - 1);
            return bounds
                .windows(2)
                .map(|w| Run {
                    indices: (w[0]..=w[1]).collect(),
                    wraps: false,
                })
                .collect();
        }
        let c = &self.creases;
        (0..c.len())
            .map(|k| {
                let (from, to) = (c[k], c[(k + 1) % c.len()]);
                // One crease alone runs the whole ring, from the crease back round to it.
                let span = match (to + n - from) % n {
                    0 => n,
                    span => span,
                };
                Run {
                    indices: (0..=span).map(|s| (from + s) % n).collect(),
                    wraps: false,
                }
            })
            .collect()
    }

    fn check(&self, what: &str) -> Result<(), MeshError> {
        let least = if self.closed { 3 } else { 2 };
        if self.points.len() < least {
            return Err(input(format!(
                "{what} has {} points, fewer than {least}",
                self.points.len()
            )));
        }
        if self.points.iter().any(|p| !p.is_finite()) {
            return Err(input(format!("{what} has a point that is not finite")));
        }
        Ok(())
    }
}

/// Triangles with one normal and one UV per vertex, in `f64`, ready to join a
/// [`Mesh`](crate::Mesh) as a group. Every helper returns one, every normal unit length, and no
/// vertex unused.
#[derive(Clone, Debug, PartialEq)]
pub struct Surface {
    positions: Vec<V3>,
    normals: Vec<V3>,
    uvs: Vec<[f64; 2]>,
    triangles: Vec<[u32; 3]>,
}

impl Surface {
    /// A surface from loose triangles, counter-clockwise seen from outside, with normals smoothed
    /// across every vertex that shares a position exactly. A crease is two separate surfaces
    /// [joined](Surface::join), which is the rule every helper here keeps. Triangles with two
    /// equal corners are dropped and vertices no triangle uses are left out.
    pub fn from_triangles(
        positions: Vec<V3>,
        uvs: Vec<[f64; 2]>,
        triangles: Vec<[u32; 3]>,
    ) -> Result<Surface, MeshError> {
        if uvs.len() != positions.len() {
            return Err(input(format!(
                "{} positions and {} UVs",
                positions.len(),
                uvs.len()
            )));
        }
        if let Some(t) = triangles
            .iter()
            .find(|t| t.iter().any(|&i| i as usize >= positions.len()))
        {
            return Err(input(format!(
                "the triangle {t:?} names a vertex past {}",
                positions.len()
            )));
        }
        let mut seen: HashMap<[u64; 3], usize> = HashMap::new();
        let classes = positions
            .iter()
            .map(|p| {
                let key = [p.x, p.y, p.z].map(|c| (c + 0.0).to_bits());
                let next = seen.len();
                *seen.entry(key).or_insert(next)
            })
            .collect();
        assemble(positions, uvs, triangles, classes)
    }

    /// The parts as one surface, each keeping its own normals, so the seams between them stay
    /// sharp.
    pub fn join(parts: impl IntoIterator<Item = Surface>) -> Surface {
        let mut joined = Surface {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            triangles: Vec::new(),
        };
        for part in parts {
            let offset = joined.positions.len() as u32;
            joined
                .triangles
                .extend(part.triangles.iter().map(|t| t.map(|i| i + offset)));
            joined.positions.extend(part.positions);
            joined.normals.extend(part.normals);
            joined.uvs.extend(part.uvs);
        }
        joined
    }

    /// The surface placed by `by`, its normals turned with it.
    pub fn transformed(&self, by: &Transform) -> Surface {
        Surface {
            positions: self.positions.iter().map(|&p| by.point(p)).collect(),
            normals: self.normals.iter().map(|&n| by.direction(n)).collect(),
            ..self.clone()
        }
    }

    /// The surface facing the other way: each triangle wound the other way round and each normal
    /// turned about. The inside of a hollow shape (a bag's tube) is a reversed outside.
    pub fn reversed(&self) -> Surface {
        Surface {
            normals: self.normals.iter().map(|&n| -n).collect(),
            triangles: self.triangles.iter().map(|&[a, b, c]| [a, c, b]).collect(),
            ..self.clone()
        }
    }

    /// The triangles `pick` takes, and the rest, as two surfaces that keep every normal and UV
    /// they had. A group cut out of a smooth surface (the ball's print, P19) then shades across
    /// the cut as if it were not there, where two surfaces built apart would each smooth to its
    /// own edge and show the seam. A vertex both sides use is in both. [M45 P19]
    pub(crate) fn split(&self, mut pick: impl FnMut([V3; 3]) -> bool) -> (Surface, Surface) {
        let (taken, left): (Vec<[u32; 3]>, Vec<[u32; 3]>) = self
            .triangles
            .iter()
            .partition(|t| pick(t.map(|i| self.positions[i as usize])));
        (self.keeping(&taken), self.keeping(&left))
    }

    /// The surface with each vertex's UV replaced by `uv` of its position, every normal kept.
    /// [M45 P19]
    pub(crate) fn with_uvs(&self, uv: impl Fn(V3) -> [f64; 2]) -> Surface {
        Surface {
            uvs: self.positions.iter().map(|&p| uv(p)).collect(),
            ..self.clone()
        }
    }

    /// Only `triangles` of this surface's, with the vertices they use in first-used order.
    fn keeping(&self, triangles: &[[u32; 3]]) -> Surface {
        let mut remap = vec![u32::MAX; self.positions.len()];
        let mut kept = Surface {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            triangles: Vec::with_capacity(triangles.len()),
        };
        for t in triangles {
            let t = t.map(|i| {
                let i = i as usize;
                if remap[i] == u32::MAX {
                    remap[i] = kept.positions.len() as u32;
                    kept.positions.push(self.positions[i]);
                    kept.normals.push(self.normals[i]);
                    kept.uvs.push(self.uvs[i]);
                }
                remap[i]
            });
            kept.triangles.push(t);
        }
        kept
    }

    pub fn positions(&self) -> &[V3] {
        &self.positions
    }

    pub fn normals(&self) -> &[V3] {
        &self.normals
    }

    pub fn uvs(&self) -> &[[f64; 2]] {
        &self.uvs
    }

    pub fn triangles(&self) -> &[[u32; 3]] {
        &self.triangles
    }
}

/// Turns `profile` about the `y` axis in `segments` equal steps: its `x` is the radius (never
/// negative) and its `y` the height. A profile point on the axis is a pole, where the turns meet in
/// one point, so a profile that starts and ends on the axis makes a closed solid. On the axis means
/// `x` exactly 0: a profile computed as `r sin θ` must write its ends as 0, because `sin π` is not.
///
/// **Faces out when the profile runs counter-clockwise round the solid's half-section**, `x` right
/// and `y` up: up the outside, in across the top. A profile running the other way makes the inside
/// of a hollow. A run of the profile lying wholly on the axis turns into nothing and is left out.
/// The seam is at `+z`, where a turn of `θ` places the radius at `(r sin θ, y, r cos θ)`.
pub fn lathe(profile: &Outline, segments: usize) -> Result<Surface, MeshError> {
    profile.check("a lathe's profile")?;
    if segments < 3 {
        return Err(input(format!(
            "a lathe of {segments} segments: it needs 3 or more"
        )));
    }
    if profile.points.iter().any(|p| p.x < 0.0) {
        return Err(input("a lathe's profile has a negative radius"));
    }
    let turns: Vec<(f64, f64)> = (0..segments)
        .map(|j| (TAU * j as f64 / segments as f64).sin_cos())
        .collect();
    let mut parts = Vec::new();
    for run in profile.runs() {
        if run.indices.iter().all(|&k| profile.points[k].x == 0.0) {
            continue;
        }
        let rows: Vec<Vec<V3>> = run
            .indices
            .iter()
            .map(|&k| {
                let p = profile.points[k];
                turns
                    .iter()
                    .map(|&(s, c)| V3::new(p.x * s, p.y, p.x * c))
                    .collect()
            })
            .collect();
        parts.push(grid(&rows, run.wraps, true)?);
    }
    if parts.is_empty() {
        return Err(input("a lathe's profile lies on its axis"));
    }
    Ok(Surface::join(parts))
}

/// Skins a surface through `sections`, each an outline placed in 3D by its transform (its own `x`
/// and `y` in the transform's local `x`-`y` plane). Every outline must have the same number of
/// points, be open or closed alike and crease at the same indices, since point `k` of one section
/// joins point `k` of the next.
///
/// **Faces out when each section runs counter-clockwise in its own plane and the sections advance
/// along their own `+z`.** With `caps`, a closed outline's first and last sections are filled, so
/// the solid is closed; an end whose section has shrunk to one point needs no cap and gets none.
pub fn loft(sections: &[(Outline, Transform)], caps: bool) -> Result<Surface, MeshError> {
    let Some((first, _)) = sections.first() else {
        return Err(input("a loft of no sections"));
    };
    if sections.len() < 2 {
        return Err(input("a loft of one section"));
    }
    for (k, (outline, _)) in sections.iter().enumerate() {
        outline.check(&format!("section {k}"))?;
        if outline.points.len() != first.points.len()
            || outline.closed != first.closed
            || outline.creases != first.creases
        {
            return Err(input(format!(
                "section {k} does not match the first's points, closure and creases"
            )));
        }
    }
    if caps && !first.closed {
        return Err(input(
            "caps on an open outline, which has no inside to fill",
        ));
    }
    let placed: Vec<Vec<V3>> = sections
        .iter()
        .map(|(outline, at)| {
            outline
                .points
                .iter()
                .map(|p| at.point(p.lifted()))
                .collect()
        })
        .collect();
    let mut parts = Vec::new();
    for run in first.runs() {
        let rows: Vec<Vec<V3>> = placed
            .iter()
            .map(|row| run.indices.iter().map(|&k| row[k]).collect())
            .collect();
        parts.push(grid(&rows, false, run.wraps)?);
    }
    if caps {
        let last = sections.len() - 1;
        for (index, far) in [(0, false), (last, true)] {
            let points = &placed[index];
            if points.iter().all(|p| *p == points[0]) {
                continue;
            }
            let (outline, at) = &sections[index];
            parts.push(cap(outline, at, far)?);
        }
    }
    Ok(Surface::join(parts))
}

/// Sweeps `section` along `path`, scaled at each path point by its entry in `scales` (0 shrinks
/// the section to the path's point, which closes that end with no cap).
///
/// The section rides a rotation-minimising frame (double reflection, Wang and others, 2008), so it
/// does not twist along a bent path: its `y` starts along `up` (made square to the path's first
/// step), its `x` is `y × path`, and the path is its `z`, which is [`loft`]'s rule for facing out.
/// Meant for smooth paths: at a sharp corner the section is not mitred and the tube pinches.
pub fn sweep(
    section: &Outline,
    path: &[V3],
    scales: &[f64],
    up: V3,
    caps: bool,
) -> Result<Surface, MeshError> {
    if path.len() < 2 {
        return Err(input("a sweep along fewer than two points"));
    }
    if scales.len() != path.len() {
        return Err(input(format!(
            "{} scales for {} path points",
            scales.len(),
            path.len()
        )));
    }
    if path.iter().any(|p| !p.is_finite()) || !up.is_finite() {
        return Err(input("a sweep's path or up is not finite"));
    }
    if scales.iter().any(|s| !(s.is_finite() && *s >= 0.0)) {
        return Err(input("a sweep's scale is negative or not finite"));
    }
    let sections: Vec<(Outline, Transform)> = frames(path, up)?
        .into_iter()
        .zip(scales)
        .map(|(at, &s)| (section.scaled(s), at))
        .collect();
    loft(&sections, caps)
}

/// Extrudes `outline` from its plane `z = 0` to `z = depth`: a loft of two copies, so it faces out
/// for a counter-clockwise outline.
pub fn extrude(outline: &Outline, depth: f64, caps: bool) -> Result<Surface, MeshError> {
    if !(depth.is_finite() && depth > 0.0) {
        return Err(input(format!(
            "an extrusion {depth} mm deep: it needs a positive depth"
        )));
    }
    let far = Transform::translation(V3::new(0.0, 0.0, depth));
    loft(
        &[
            (outline.clone(), Transform::IDENTITY),
            (outline.clone(), far),
        ],
        caps,
    )
}

/// Fills a simple polygon with triangles, each counter-clockwise, by ear clipping: point indices,
/// `n - 2` triangles for `n` points.
///
/// Refused: fewer than three points, one that is not finite, a polygon winding clockwise or
/// enclosing nothing, and one where no ear can be found, which a polygon crossing itself usually
/// is. Every simple polygon has an ear (the two-ears theorem), so a simple counter-clockwise one is
/// refused only at the edge of `f64`. Quadratic per ear, which a cap's few hundred points can
/// afford.
pub fn triangulate(points: &[P2]) -> Result<Vec<[usize; 3]>, MeshError> {
    if points.len() < 3 || points.iter().any(|p| !p.is_finite()) {
        return Err(input("a polygon needs three or more points, each finite"));
    }
    if signed_area(points) <= 0.0 {
        return Err(input("the polygon winds clockwise or encloses nothing"));
    }
    let turn = |o: P2, a: P2, b: P2| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut ring: Vec<usize> = (0..points.len()).collect();
    let mut out = Vec::with_capacity(points.len() - 2);
    while ring.len() > 3 {
        let m = ring.len();
        let corners = |k: usize| (ring[(k + m - 1) % m], ring[k], ring[(k + 1) % m]);
        let ear = (0..m).find(|&k| {
            let (a, b, c) = corners(k);
            let (pa, pb, pc) = (points[a], points[b], points[c]);
            turn(pa, pb, pc) > 0.0
                && ring.iter().all(|&q| {
                    let p = points[q];
                    let corner = q == a || q == b || q == c || p == pa || p == pb || p == pc;
                    corner
                        || !(turn(pa, pb, p) >= 0.0
                            && turn(pb, pc, p) >= 0.0
                            && turn(pc, pa, p) >= 0.0)
                })
        });
        let Some(ear) = ear else {
            return Err(input("the polygon has no ear: it crosses itself"));
        };
        let (a, b, c) = corners(ear);
        out.push([a, b, c]);
        ring.remove(ear);
    }
    let [a, b, c] = [ring[0], ring[1], ring[2]];
    if turn(points[a], points[b], points[c]) <= 0.0 {
        return Err(input(
            "the polygon's last triangle is not counter-clockwise: it crosses itself",
        ));
    }
    out.push([a, b, c]);
    Ok(out)
}

fn signed_area(points: &[P2]) -> f64 {
    let n = points.len();
    (0..n)
        .map(|i| {
            let (p, q) = (points[i], points[(i + 1) % n]);
            p.x * q.y - q.x * p.y
        })
        .sum::<f64>()
        / 2.0
}

/// A flat cap over a closed outline placed by `at`: facing the outline's `+z` at the far end of a
/// loft, `-z` at the near one. Its UVs are the outline's bounding box.
pub(crate) fn cap(outline: &Outline, at: &Transform, far: bool) -> Result<Surface, MeshError> {
    let triangles = triangulate(&outline.points)?;
    let (mut lo, mut hi) = (outline.points[0], outline.points[0]);
    for p in &outline.points {
        lo = P2::new(lo.x.min(p.x), lo.y.min(p.y));
        hi = P2::new(hi.x.max(p.x), hi.y.max(p.y));
    }
    let span = |a: f64, b: f64| if b > a { b - a } else { 1.0 };
    let (w, h) = (span(lo.x, hi.x), span(lo.y, hi.y));
    let facing = at
        .direction(if far { V3::Z } else { -V3::Z })
        .normalized()
        .ok_or_else(|| input("a cap's placement turns its normal to nothing"))?;
    Ok(Surface {
        positions: outline
            .points
            .iter()
            .map(|p| at.point(p.lifted()))
            .collect(),
        normals: vec![facing; outline.points.len()],
        uvs: outline
            .points
            .iter()
            .map(|p| [(p.x - lo.x) / w, (p.y - lo.y) / h])
            .collect(),
        triangles: triangles
            .iter()
            .map(|&[a, b, c]| {
                let t = [a as u32, b as u32, c as u32];
                if far {
                    t
                } else {
                    [t[0], t[2], t[1]]
                }
            })
            .collect(),
    })
}

/// The frame at each point of a sweep's path: local `x` and `y` across the path, `z` along it.
fn frames(path: &[V3], up: V3) -> Result<Vec<Transform>, MeshError> {
    let steps: Vec<V3> = path
        .windows(2)
        .map(|w| (w[1] - w[0]).normalized())
        .collect::<Option<_>>()
        .ok_or_else(|| input("two neighbouring path points coincide"))?;
    let tangents: Vec<V3> = (0..path.len())
        .map(|i| {
            let before = i.checked_sub(1).map(|k| steps[k]);
            match (before, steps.get(i).copied()) {
                (Some(a), Some(b)) => (a + b).normalized(),
                (Some(a), None) => Some(a),
                (None, b) => b,
            }
            .ok_or_else(|| input(format!("the path turns straight back at point {i}")))
        })
        .collect::<Result<_, _>>()?;
    let t0 = tangents[0];
    let b0 = (up - t0 * up.dot(t0))
        .normalized()
        .ok_or_else(|| input("`up` runs along the path's first step"))?;
    let mut across = b0.cross(t0);
    let mut out = Vec::with_capacity(path.len());
    for i in 0..path.len() {
        if i > 0 {
            let v1 = path[i] - path[i - 1];
            let c1 = v1.dot(v1);
            let reflected = across - v1 * (2.0 / c1 * v1.dot(across));
            let t_reflected = tangents[i - 1] - v1 * (2.0 / c1 * v1.dot(tangents[i - 1]));
            let v2 = tangents[i] - t_reflected;
            let c2 = v2.dot(v2);
            across = if c2 > 0.0 {
                reflected - v2 * (2.0 / c2 * v2.dot(reflected))
            } else {
                reflected
            };
        }
        // Made square again at every point, so a long path's rounding cannot drift the frame off
        // the unit lengths `Transform::frame` holds it to.
        let t = tangents[i];
        let x = (across - t * across.dot(t))
            .normalized()
            .ok_or_else(|| input(format!("the sweep's frame collapsed at point {i}")))?;
        across = x;
        let at = Transform::frame(x, t.cross(x), t, path[i])
            .ok_or_else(|| input(format!("the sweep's frame at point {i} is not square")))?;
        out.push(at);
    }
    Ok(out)
}

/// The one grid every helper builds: `rows[i][j]` joined to its neighbours in both directions,
/// rows to the next row and columns to the next column, each direction wrapping when asked. Facing
/// out along (next column - this) × (next row - this).
///
/// **Smoothing is by the grid, not by position.** A wrapped direction's two seam copies (one per
/// UV) share one normal, and so do a pole row's copies (a row shrunk to one point, a lathe's axis
/// or a sweep's tip), while two different columns that merely coincide (a ring creased once) keep
/// two. Triangles with two equal corners, which a pole makes, are dropped.
fn grid(rows: &[Vec<V3>], wrap_rows: bool, wrap_cols: bool) -> Result<Surface, MeshError> {
    let r = rows.len();
    let c = rows.first().map_or(0, Vec::len);
    if r < 2 + usize::from(wrap_rows)
        || c < 2 + usize::from(wrap_cols)
        || rows.iter().any(|row| row.len() != c)
    {
        return Err(input(format!(
            "a grid of {r} rows of {c} points, or rows of unequal length"
        )));
    }
    if rows.iter().flatten().any(|p| !p.is_finite()) {
        return Err(input("a point that is not finite"));
    }
    let (er, ec) = (r + usize::from(wrap_rows), c + usize::from(wrap_cols));
    let at = |i: usize, j: usize| rows[i % r][j % c];
    let pole: Vec<bool> = rows
        .iter()
        .map(|row| row.iter().all(|p| *p == row[0]))
        .collect();
    let row_arcs: Vec<Vec<f64>> = (0..r)
        .map(|i| cumulative((0..ec).map(|j| at(i, j))))
        .collect();
    let col_arcs: Vec<Vec<f64>> = (0..c)
        .map(|j| cumulative((0..er).map(|i| at(i, j))))
        .collect();
    let mut positions = Vec::with_capacity(er * ec);
    let mut uvs = Vec::with_capacity(er * ec);
    let mut classes = Vec::with_capacity(er * ec);
    for i in 0..er {
        for j in 0..ec {
            positions.push(at(i, j));
            uvs.push([fraction(&row_arcs[i % r], j), fraction(&col_arcs[j % c], i)]);
            classes.push(if pole[i % r] {
                r * c + i % r
            } else {
                (i % r) * c + j % c
            });
        }
    }
    let mut triangles = Vec::with_capacity(2 * (er - 1) * (ec - 1));
    for i in 0..er - 1 {
        for j in 0..ec - 1 {
            let a = (i * ec + j) as u32;
            let (b, d) = (a + 1, a + ec as u32);
            triangles.push([a, b, d + 1]);
            triangles.push([a, d + 1, d]);
        }
    }
    assemble(positions, uvs, triangles, classes)
}

/// The arc length from the first point to each, along the points in order.
fn cumulative(points: impl Iterator<Item = V3>) -> Vec<f64> {
    let mut out = Vec::new();
    let mut last: Option<V3> = None;
    let mut total = 0.0;
    for p in points {
        if let Some(q) = last {
            total += (p - q).length();
        }
        out.push(total);
        last = Some(p);
    }
    out
}

/// Point `k`'s share of the arc, or of the count where the arc has no length (a pole).
fn fraction(arc: &[f64], k: usize) -> f64 {
    let total = arc[arc.len() - 1];
    if total > 0.0 {
        arc[k] / total
    } else {
        k as f64 / (arc.len() - 1) as f64
    }
}

/// Drops the triangles with two equal corners, gives each vertex the angle-weighted sum of its
/// class's face normals made unit, and leaves out the vertices no triangle uses.
fn assemble(
    positions: Vec<V3>,
    uvs: Vec<[f64; 2]>,
    triangles: Vec<[u32; 3]>,
    classes: Vec<usize>,
) -> Result<Surface, MeshError> {
    if positions.iter().any(|p| !p.is_finite()) || uvs.iter().flatten().any(|u| !u.is_finite()) {
        return Err(input("a position or UV that is not finite"));
    }
    let triangles: Vec<[u32; 3]> = triangles
        .into_iter()
        .filter(|t| {
            let [a, b, c] = t.map(|i| positions[i as usize]);
            a != b && b != c && c != a
        })
        .collect();
    if triangles.is_empty() {
        return Err(input("no triangle has any area"));
    }
    let mut sums = vec![V3::ZERO; classes.iter().max().map_or(0, |m| m + 1)];
    let mut used = vec![false; positions.len()];
    for t in &triangles {
        let p = t.map(|i| positions[i as usize]);
        // Weighted by each corner's angle, not by the triangle's area. Area weighting was tried
        // first and failed the seam test in `tests/shapes.rs`: a grid's quad is two triangles, and
        // a vertex is a corner of both triangles of the quad on one side of it and of only one on
        // the other, so on a 16-sided ring its normal leant 3.8° off the radius. A quad's two
        // corner angles at a vertex add up to the quad's own, so by angle each quad weighs the
        // same however its diagonal was drawn.
        let face = (p[1] - p[0]).cross(p[2] - p[0]).normalized();
        for k in 0..3 {
            let (out, back) = (p[(k + 1) % 3] - p[k], p[(k + 2) % 3] - p[k]);
            let angle = out.cross(back).length().atan2(out.dot(back));
            let class = classes[t[k] as usize];
            if let Some(face) = face {
                sums[class] = sums[class] + face * angle;
            }
            used[t[k] as usize] = true;
        }
    }
    let mut remap = vec![u32::MAX; positions.len()];
    let mut kept = Surface {
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        triangles: Vec::new(),
    };
    for i in (0..positions.len()).filter(|&i| used[i]) {
        let normal = sums[classes[i]]
            .normalized()
            .ok_or_else(|| input("a vertex whose triangles cancel out, so it has no normal"))?;
        remap[i] = kept.positions.len() as u32;
        kept.positions.push(positions[i]);
        kept.normals.push(normal);
        kept.uvs.push(uvs[i]);
    }
    kept.triangles = triangles
        .iter()
        .map(|t| t.map(|i| remap[i as usize]))
        .collect();
    Ok(kept)
}
