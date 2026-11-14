//! The label squared from its print: the map from a photo to the label's printed frame, built from
//! the red circle and cross ([`find_ring`]), turned by the logo's red target, and cut out as the
//! crop every later stage reads. [M47 P3]
//!
//! # The map from a circle and its centre
//!
//! A circle seen in a photo is an ellipse. Squaring that ellipse to a circle of the printed radius
//! ([`LabelType::ring_radius_mm`]), with the cross at the origin, maps the label's plane to its
//! printed frame up to a turn about the cross. That uses print nowhere near the label's edge, so the
//! steel beside an iron label and ink at its edge no longer matter (the M47 plan's C1).
//!
//! **The map is affine, on purpose.** A circle's image and its centre's image fix the perspective
//! too, in principle: the polar of the centre is the plane's vanishing line. But the centre's image
//! lies off the ellipse's middle by only `r² tan θ / d`, a fraction of a pixel at any tilt a photo of
//! a face is taken at, and turf over one arm moves the measured cross by a pixel or two. Built that
//! way, PW photo 9 of the range session came out sheared by several degrees. The affine map is exact
//! at the ring and off by the perspective it leaves out, about `(x / d) tan θ` of a distance `x` from
//! the cross: 0.3 mm at 15 mm out for a label 250 mm away tilted 20°, inside every reading's
//! tolerance and largest at the label's ends, where few strikes land.
//!
//! # The turn
//!
//! The cross's arms lie along the printed axes, so they settle the turn to a quarter. Which quarter
//! is the one that puts the logo's red target where the label prints it ([`LabelType::target_mm`]),
//! near the top edge's middle. Each of the four is tried, and the share of a disc about where it puts
//! the target ([`TARGET_RADIUS_MM`]) that is red is its score. The right one has the target's ring
//! and dot in it, and the other three fall on the label's white, its dashes, a strike's ink or turf,
//! none of which is red. A winner that is not clear ([`TARGET_MIN_SHARE`], [`TARGET_MARGIN`]) is
//! refused, never guessed: a quarter wrong is every reading turned (the M46 plan's rule 6).
//!
//! The label is then logo-up in its printed frame, which is the maker's way of sticking it and the
//! only way its cut fits a face (the M47 plan's D1), so the top line is the printed top, and the
//! golfer's hand alone says which end is the toe (`Orientation::of_hand`).

use super::geometry::rectify;
use super::ring::{find_ring, is_red, Ring, RingMiss};
use super::{FoundLabel, Homography, LabelType, CROP_PX_PER_MM};
use crate::frame::Frame;

/// The radius of the disc about the logo's red target ([`LabelType::target_mm`]) whose share of red
/// says which way up the label lies, millimetres. The target is a ring about 4 mm across with a dot
/// in it, so the disc holds all of it with a little to spare for the map's error at the label's top,
/// and on every label type it stops short of the ring when turned a quarter.
pub const TARGET_RADIUS_MM: f64 = 3.5;

/// The least share of the target's disc that must be red for a quarter to be the right one. A share
/// under it is a few red pixels and no target. The plan's P3 findings hold what the 30 range photos
/// scored.
pub const TARGET_MIN_SHARE: f64 = 0.015;

/// The most the runner-up may score, as a share of the winner's. The three wrong quarters fall on no
/// red, so a runner-up near the winner is a photo the turn cannot be read from.
pub const TARGET_MARGIN: f64 = 0.3;

/// How finely the target's disc is sampled, millimetres.
const TARGET_STEP_MM: f64 = 0.2;

/// How a label was squared from its print: what was judged, for a review and for tuning. [M47 P3]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrintFit {
    pub ring: Ring,
    /// The share of the target's disc that is red, in the quarter chosen.
    pub target_share: f64,
    /// The best of the other three quarters' shares.
    pub runner_up_share: f64,
    /// Photo pixels a millimetre at the cross, the geometric mean over the two axes.
    pub px_per_mm: f64,
}

/// Why a label could not be squared from its print. The tape reader answers each as `no_label`.
/// [M47 P3]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintMiss {
    /// No ring and cross ([`RingMiss`] says why).
    Ring(RingMiss),
    /// The ring's conic makes no map a photo of a flat label could have.
    Degenerate,
    /// No quarter of the turn put the logo's target in its place clearly.
    NoTurn,
}

/// The label of type `label` in `photo`, squared from its print, or why it could not be. [M47 P3]
///
/// The module doc gives the steps. The corners are the label's box corners, mapped into the photo,
/// so they pair with [`LabelType::box_corners_mm`] by index as the M46 finder's did, and the crop is
/// cut logo-up.
pub fn find_by_print(
    photo: &Frame,
    label: &LabelType,
) -> Result<(FoundLabel, PrintFit), PrintMiss> {
    let ring = find_ring(photo).map_err(PrintMiss::Ring)?;
    let squared = Squared::of(&ring, label.ring_radius_mm).ok_or(PrintMiss::Degenerate)?;
    let along = squared.arm_turn(&ring);
    let mut scored: Vec<(f64, [[f64; 3]; 3])> = (0..4)
        .map(|quarter| {
            let turn = -along + f64::from(quarter) * std::f64::consts::FRAC_PI_2;
            let map = squared.turned(turn);
            (target_share(photo, &map, label), map)
        })
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (target_share, map) = scored[0];
    let runner_up_share = scored[1].0;
    if target_share < TARGET_MIN_SHARE || runner_up_share > TARGET_MARGIN * target_share {
        return Err(PrintMiss::NoTurn);
    }
    let back = invert(&map).ok_or(PrintMiss::Degenerate)?;
    let box_mm = label.box_corners_mm();
    let mut corners = [[0.0; 2]; 4];
    for (corner, mm) in corners.iter_mut().zip(box_mm) {
        *corner = project(&back, mm).ok_or(PrintMiss::Degenerate)?;
    }
    let homography =
        Homography::from_corners(corners, box_mm).map_err(|_| PrintMiss::Degenerate)?;
    let crop = rectify(photo, &homography, label, CROP_PX_PER_MM);
    let px_per_mm = scale_at_cross(&back);
    Ok((
        FoundLabel { corners, crop },
        PrintFit {
            ring,
            target_share,
            runner_up_share,
            px_per_mm,
        },
    ))
}

/// The map from the photo to the label's plane, true but for a turn about the cross: the ring's
/// ellipse squared to the printed circle (the module doc), as a 2 × 2 block after moving the cross
/// to the origin.
struct Squared {
    /// Photo pixels with the cross at the origin.
    projective: [[f64; 3]; 3],
    /// The moved photo to millimetres, the ring squared to its printed radius and the photo's `y`
    /// turned over so that the map is a front view, before any turn.
    square: [[f64; 2]; 2],
}

impl Squared {
    fn of(ring: &Ring, radius_mm: f64) -> Option<Squared> {
        let ellipse = ring.conic.ellipse()?;
        // The ellipse is `(x − e)ᵀ A (x − e) = −Q(e)`, so `N = A / −Q(e)` puts it at `xᵀ N x = 1`.
        let k = -ring.conic.value(ellipse.centre);
        if k.is_nan() || k <= 0.0 {
            return None;
        }
        let m = &ring.conic.m;
        let n = [[m[0][0] / k, m[0][1] / k], [m[1][0] / k, m[1][1] / k]];
        // `N = Lᵀ L` with `L` upper triangular (Cholesky), so `L x` is on the unit circle.
        if n[0][0].is_nan() || n[0][0] <= 0.0 {
            return None;
        }
        let l00 = n[0][0].sqrt();
        let l01 = n[0][1] / l00;
        let rest = n[1][1] - l01 * l01;
        if rest.is_nan() || rest <= 0.0 {
            return None;
        }
        let l11 = rest.sqrt();
        // The photo's `y` runs down and the label's up, so `y` is turned over after squaring.
        let square = [[radius_mm * l00, radius_mm * l01], [0.0, -radius_mm * l11]];
        let [cx, cy] = ring.centre;
        Some(Squared {
            projective: [[1.0, 0.0, -cx], [0.0, 1.0, -cy], [0.0, 0.0, 1.0]],
            square,
        })
    }

    /// The full map, photo pixels to printed millimetres, turned by `turn` radians about the cross.
    fn turned(&self, turn: f64) -> [[f64; 3]; 3] {
        let (c, s) = (turn.cos(), turn.sin());
        let q = &self.square;
        let block = [
            [c * q[0][0] - s * q[1][0], c * q[0][1] - s * q[1][1]],
            [s * q[0][0] + c * q[1][0], s * q[0][1] + c * q[1][1]],
        ];
        let lift = [
            [block[0][0], block[0][1], 0.0],
            [block[1][0], block[1][1], 0.0],
            [0.0, 0.0, 1.0],
        ];
        multiply(&lift, &self.projective)
    }

    /// The arms' direction on the label before any turn, radians, as one angle modulo a quarter:
    /// the four-fold mean of both arms.
    fn arm_turn(&self, ring: &Ring) -> f64 {
        let map = self.turned(0.0);
        let reach = ring.conic.ellipse().map_or(10.0, |e| 0.3 * e.semi_axes[1]);
        let (mut re, mut im) = (0.0, 0.0);
        for arm in ring.arms {
            let tip = [
                ring.centre[0] + reach * arm[0],
                ring.centre[1] + reach * arm[1],
            ];
            if let Some([x, y]) = project(&map, tip) {
                let angle = y.atan2(x);
                re += (4.0 * angle).cos();
                im += (4.0 * angle).sin();
            }
        }
        im.atan2(re) / 4.0
    }
}

/// The share of the disc about the logo's target that is red, through `map` (photo to printed mm).
fn target_share(photo: &Frame, map: &[[f64; 3]; 3], label: &LabelType) -> f64 {
    let Some(back) = invert(map) else {
        return 0.0;
    };
    let [tx, ty] = label.target_mm;
    let steps = (TARGET_RADIUS_MM / TARGET_STEP_MM).ceil() as i32;
    let (mut red, mut seen) = (0usize, 0usize);
    for i in -steps..=steps {
        for j in -steps..=steps {
            let (dx, dy) = (f64::from(i) * TARGET_STEP_MM, f64::from(j) * TARGET_STEP_MM);
            if dx.hypot(dy) > TARGET_RADIUS_MM {
                continue;
            }
            let Some([px, py]) = project(&back, [tx + dx, ty + dy]) else {
                continue;
            };
            if px >= 0.0 && py >= 0.0 && (px as usize) < photo.width && (py as usize) < photo.height
            {
                let at = (py as usize * photo.width + px as usize) * 3;
                seen += 1;
                red += usize::from(is_red(&photo.rgb[at..at + 3]));
            }
        }
    }
    if seen == 0 {
        0.0
    } else {
        red as f64 / seen as f64
    }
}

/// Photo pixels a millimetre at the cross, through the map from printed millimetres to the photo:
/// the geometric mean of how far a millimetre along each axis moves in the photo.
fn scale_at_cross(back: &[[f64; 3]; 3]) -> f64 {
    let at = |p| project(back, p);
    match (at([0.0, 0.0]), at([1.0, 0.0]), at([0.0, 1.0])) {
        (Some(o), Some(x), Some(y)) => {
            ((x[0] - o[0]).hypot(x[1] - o[1]) * (y[0] - o[0]).hypot(y[1] - o[1])).sqrt()
        }
        _ => 0.0,
    }
}

fn multiply(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

/// A point through a 3 × 3 map, or `None` on or past its horizon.
fn project(m: &[[f64; 3]; 3], [x, y]: [f64; 2]) -> Option<[f64; 2]> {
    let w = m[2][0] * x + m[2][1] * y + m[2][2];
    (w > 1e-12).then(|| {
        [
            (m[0][0] * x + m[0][1] * y + m[0][2]) / w,
            (m[1][0] * x + m[1][1] * y + m[1][2]) / w,
        ]
    })
}

/// The inverse, the adjugate over the determinant, so that `w` comes back positive wherever the map's
/// own `w` was: a map's inverse carries the label's side of the horizon to the photo's.
fn invert(m: &[[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let cof =
        |r0: usize, r1: usize, c0: usize, c1: usize| m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0];
    let adj = [
        [cof(1, 2, 1, 2), -cof(0, 2, 1, 2), cof(0, 1, 1, 2)],
        [-cof(1, 2, 0, 2), cof(0, 2, 0, 2), -cof(0, 1, 0, 2)],
        [cof(1, 2, 0, 1), -cof(0, 2, 0, 1), cof(0, 1, 0, 1)],
    ];
    let det = m[0][0] * adj[0][0] + m[0][1] * adj[1][0] + m[0][2] * adj[2][0];
    if det.is_nan() || det.abs() <= 1e-300 {
        return None;
    }
    let scale = 1.0 / det;
    Some(adj.map(|row| row.map(|v| v * scale)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_inverse_undoes_its_map() {
        let m = [[2.0, 0.3, -5.0], [0.1, -1.5, 7.0], [0.001, 0.002, 1.0]];
        let back = invert(&m).unwrap();
        let p = [12.0, -4.0];
        let q = project(&m, p).unwrap();
        let r = project(&back, q).unwrap();
        assert!((r[0] - p[0]).abs() < 1e-9 && (r[1] - p[1]).abs() < 1e-9);
    }
}
