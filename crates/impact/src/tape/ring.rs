//! The ring finder: a STRIKEPRO label's red circle and the cross inside it, found in a photo at any
//! turn, with the club held any way. [M47 P2]
//!
//! # Why the print, and not the label's white
//!
//! M46's finder ([`super::find_label`]) took the label to be one bright, neutral region of its
//! outline's shape. The user's first range session (M46 P29, 2026-11-14) read none of 30 photos
//! through it: on an iron the label lies against bright steel and the two merge into one region of
//! the wrong proportions, even on a fresh label, and once blue ink or turf reaches the label's edge
//! the region's edge is not the outline. What showed in all 30, through dirt, at a small size and
//! under a centre strike's ink, is the red circle and cross printed about the label's centre. Red is
//! saturated and nothing else in a photo of a club on grass is that colour, so the print is the
//! anchor (the M47 plan's C1).
//!
//! # How it finds one
//!
//! 1. **A working copy** no wider than [`WORK_SIDE_PX`], each pixel the mean of a block, so a 12 MP
//!    photo costs what a 1.5 MP one does and the ring's stroke is still several pixels wide.
//! 2. **Red pixels**: red the largest channel by [`RED_MIN_SHARE`] of itself, bright enough
//!    ([`RED_MIN_VALUE`]), and with green and blue near each other ([`RED_HUE_SPREAD`]), which is what
//!    keeps an orange alignment stick and brown turf out.
//! 3. **Rays from each red component's middle.** Each red component is a candidate for the cross.
//!    From its centroid, [`RAYS`] rays leave in every direction. A ray that starts on red (along a
//!    cross arm) skips that run, and the first red run after a gap, if it is thin enough to be a
//!    stroke ([`STROKE_SHARE`]), is one point on the ring.
//! 4. **The ring, an ellipse through those points**, by a consensus over five-point fits and then a
//!    least-squares refit on the points that agree, so a ring broken by ink or turf fits on what is
//!    left. A circle seen from any side is an ellipse, and a tilt past [`MIN_AXIS_RATIO`] is refused.
//!    At least [`RING_MIN_SUPPORT`] of the rays must land on it.
//! 5. **The cross inside it.** The red inside the ellipse, squared to a circle, must have four arms:
//!    its four-fold orientation ([`CROSS_MIN_STRENGTH`]) is what tells the cross from the logo's red
//!    target, whose middle is a dot. Each arm is a line fitted through its pixels, and **the centre is
//!    where the two lines cross**, which a strike covering part of one arm does not move. The rays are
//!    cast once more from that centre and the ring refitted, since a candidate's centroid is only near
//!    the middle.
//! 6. **Exactly one.** Candidates landing on the same ring are one. Two different rings are refused
//!    as [`RingMiss::Ambiguous`], never chosen between (the M46 plan's rule 6).
//!
//! # What it answers
//!
//! A [`Ring`] in the photo's own pixels: the ellipse as a conic, the cross's middle, which is the
//! image of the label's printed centre, and the two arms' directions there. The conic and the
//! centre fix the label's plane up to a turn and a scale (`print.rs`), the label type's printed ring
//! radius gives the scale, and the arms and the logo give the turn.
//!
//! Every tunable was set at M47 P2 on M46's synthetic photos and the 30 range photos of
//! 2026-11-14 (`data/raw/strike_tape/2026-11-14/`), and each says what it was set from.

use crate::component::components_with_pixels;
use crate::frame::{Frame, Rect};
use crate::mask::Mask;

// --- The tunables. -------------------------------------------------------------------------------

/// The longest side of the working copy, pixels. A 4032-wide photo is averaged in 3 × 3 blocks to
/// 1344, and a 5712-wide one in 4 × 4 to 1428. On the 30 range photos the label spans 6 to 19 photo
/// pixels a millimetre, so the ring's stroke, about a millimetre, keeps at least 2 working pixels.
pub const WORK_SIDE_PX: usize = 1600;

/// The least red channel a red pixel has, 0 to 255. Shade on a range at 3 pm put the ring's red at
/// about 140; below 60 the channels are mostly noise.
pub const RED_MIN_VALUE: f64 = 60.0;

/// How far red must stand above green and blue, as a share of red: `(r − max(g, b)) / r`. The
/// printed red is about 0.65 at its stroke's middle, and dark reddish-brown soil about 0.36 to 0.40:
/// the phone's decode, which renders a photo in sRGB, turns the soil of an iron's turf redder than the
/// camera's Display P3 values do, and at 0.35 it filled PW photo 8's cross until no cross was left to
/// see (the M47 plan's P8 findings). At 0.45 the soil is out and the stroke's middle in, and the 30
/// range photos read the same in either colour space.
pub const RED_MIN_SHARE: f64 = 0.45;

/// How near green and blue must be, as a share of red's lead over the smaller: `|g − b| ≤ spread ×
/// (r − min(g, b))`. A pure red has them equal. An orange alignment stick, `(255, 140, 0)`, has
/// green far above blue, as turf has, and the ring's red seen through a centre strike's blue ink has
/// blue far above green: each is out at 0.5.
pub const RED_HUE_SPREAD: f64 = 0.5;

/// How many rays leave each candidate's middle, evenly over a turn. At 2° apart a cross arm about a
/// millimetre wide takes one or two, and the ring keeps the rest.
pub const RAYS: usize = 180;

/// The thickest a red run along a ray may be and still be the ring's stroke, as a share of its
/// distance from the middle. The ring's stroke is about a tenth of its radius on every label type,
/// and a ray meeting the stroke at a slant (a tilted ring's ends) lengthens it.
pub const STROKE_SHARE: f64 = 0.3;

/// The least share of the rays whose ring point lies on the fitted ellipse. A centre strike's ink
/// over half the ring leaves about half (driver photo 9 of the range session).
pub const RING_MIN_SUPPORT: f64 = 0.35;

/// The least share of the fitted ellipse, walked in [`RAYS`] steps, that must lie on red. The rays
/// say which points agree; this says the curve through them is the print's. On PW photo 5 of the
/// range session a small ellipse through part of the ring and one arm of the cross had more rays
/// than the ring itself, which a strike's ink half hid, and crossed the label's white for half its
/// length. The ring is red wherever nothing covers it.
pub const RING_MIN_COVERAGE: f64 = 0.45;

/// The least ratio of the ellipse's short axis to its long one: `cos θ` for a ring tilted `θ` from
/// face-on, and 0.45 is about 63°, past any photo of a face the reader can square.
pub const MIN_AXIS_RATIO: f64 = 0.45;

/// The smallest ring, as its mean semi-axis in working pixels. Below about 6 the stroke and the
/// cross's arms are a pixel or two and blur into each other.
pub const MIN_RING_RADIUS_PX: f64 = 6.0;

/// How strongly the red inside the ring must point four ways, `|Σ ρ e^{4iθ}| / Σ ρ` over its pixels
/// in the ring's squared frame, 0 for a disc and 1 for four thin arms at right angles (or one arm
/// alone). On the 30 range photos a clean cross scored 0.91 to 0.99, and one mostly under turf 0.51
/// (PW photo 8). The logo's target, a dot in a broken circle with four ticks across it, scored 0.32
/// to 0.6, and is told apart by its dot ([`DOT_SHARE`]) and its size ([`TARGET_SHARE`]) rather than
/// by this.
pub const CROSS_MIN_STRENGTH: f64 = 0.45;

/// The share of the disc within [`DOT_RADIUS`] of the ring's middle that, red, makes the red a dot
/// and not a cross: the logo's target, whose solid dot fills its middle. A cross's two strokes,
/// about a tenth of the radius wide, fill about half of that disc even widened by a block.
pub const DOT_SHARE: f64 = 0.85;

/// The disc [`DOT_SHARE`] is judged over, as a share of the ring's radius in its squared frame.
const DOT_RADIUS: f64 = 0.2;

/// The most of the band between a dot and its ring ([`DOT_BAND`]) that may be red for the red to be
/// the logo's target. The target's dot sits in white, crossed only by its four ticks, so the band is
/// mostly clear. Turf over the label's cross fills the middle and the band alike, and the phone's
/// decode turns reddish-brown soil red: PW photo 8 of the range session, in sRGB, filled the middle
/// and was taken for the target until this was asked too (the M47 plan's P8 findings). [M47 P8]
pub const DOT_BAND_MAX_SHARE: f64 = 0.35;

/// The band [`DOT_BAND_MAX_SHARE`] is judged over, as shares of the ring's radius: clear of the
/// target's dot, at about 0.35, and short of its ring.
const DOT_BAND: (f64, f64) = (0.45, 0.8);

/// The farthest the arms' meeting may lie from the ellipse's middle, as a share of its radius in the
/// squared frame, before the ellipse's middle is taken instead. A tilt moves them apart by a few
/// hundredths.
const CENTRE_SHARE: f64 = 0.15;

/// The smallest a second ring may be beside the largest, as a share of its mean radius, and still
/// be another label's rather than the logo's target. The target is about 4 mm across and the label's
/// ring 18.3 to 23.1 mm (`tape_labels.rs`), a fifth of it, so a ring under half the largest is the
/// target and is dropped before two rings are called ambiguous.
pub const TARGET_SHARE: f64 = 0.5;

/// How far the cross's arms must reach, as the 90th percentile of the red's distance from the
/// ring's middle over the ring's radius. The synthetic cross reaches 0.55 and the printed one about
/// 0.6. A speck of red in the middle reaches far less.
pub const CROSS_MIN_REACH: f64 = 0.25;

// --- The fit's own settings. These are numerical, not judgments of a photo. -----------------------

/// The step along a ray, working pixels.
const STEP_PX: f64 = 0.5;

/// The least red component a candidate middle is taken from, working pixels.
const MIN_COMPONENT_PX: usize = 6;

/// How many of the largest red components are tried as candidate middles.
const CANDIDATES: usize = 24;

/// How far a ray runs, as a share of the working copy's shorter side.
const REACH_SHARE: f64 = 0.4;

/// Five-point fits tried in the consensus.
const CONSENSUS_ROUNDS: usize = 400;

/// A ring point is on an ellipse within this many working pixels, or [`INLIER_SHARE`] of its mean
/// radius, whichever is larger.
const INLIER_PX: f64 = 1.5;
const INLIER_SHARE: f64 = 0.04;

/// Refits on the agreeing points after the consensus.
const REFITS: usize = 3;

/// The red inside the ring counted as the cross: within this share of the ring's radius.
const CROSS_WITHIN: f64 = 0.85;

/// Two rings whose middles lie within this share of the smaller's radius are one ring.
const SAME_RING_SHARE: f64 = 0.5;

// --- What it answers. ----------------------------------------------------------------------------

/// A conic `Q(x, y) = [x y 1] M [x y 1]ᵀ` in photo pixels, scaled so that `Q` is negative inside it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conic {
    /// Symmetric.
    pub m: [[f64; 3]; 3],
}

/// An ellipse's middle, semi-axes and the long axis's direction, in the conic's coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipse {
    pub centre: [f64; 2],
    /// Long, then short.
    pub semi_axes: [f64; 2],
    /// The long axis, a unit vector.
    pub axis: [f64; 2],
}

/// The label's red circle and cross in a photo. [M47 P2]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    /// The circle's image, in photo pixels.
    pub conic: Conic,
    /// Where the cross's two arms meet, in photo pixels: the image of the label's printed centre. It
    /// is not the ellipse's middle, which a tilt moves off the circle's centre.
    pub centre: [f64; 2],
    /// The two arms' directions through [`Ring::centre`], unit vectors in the photo.
    pub arms: [[f64; 2]; 2],
    /// The share of the rays whose ring point lies on the ellipse ([`RING_MIN_SUPPORT`]).
    pub support: f64,
    /// The share of the ellipse itself that lies on red ([`RING_MIN_COVERAGE`]): what one ring is
    /// chosen over another by.
    pub coverage: f64,
    /// The cross's four-fold strength ([`CROSS_MIN_STRENGTH`]).
    pub cross_strength: f64,
    /// Whether the arms' meeting gave [`Ring::centre`]. `false` when turf or ink hid an arm, and the
    /// ellipse's middle stood in (`cross`'s doc).
    pub arms_met: bool,
}

/// Why no ring was found, by the furthest step any candidate reached. [M47 P2]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RingMiss {
    /// No red in the photo large enough to be any of the print.
    NoRed,
    /// Red, and no ellipse through enough of it.
    NoRing,
    /// A ring, and no cross inside it.
    NoCross,
    /// Two different rings with a cross each, and the finder does not choose.
    Ambiguous,
}

impl Conic {
    /// `Q` at a point.
    pub fn value(&self, [x, y]: [f64; 2]) -> f64 {
        let m = &self.m;
        m[0][0] * x * x
            + 2.0 * m[0][1] * x * y
            + m[1][1] * y * y
            + 2.0 * m[0][2] * x
            + 2.0 * m[1][2] * y
            + m[2][2]
    }

    /// The first-order distance of a point from the curve, `|Q| / |∇Q|` (Sampson's).
    pub fn distance(&self, p: [f64; 2]) -> f64 {
        let m = &self.m;
        let gx = 2.0 * (m[0][0] * p[0] + m[0][1] * p[1] + m[0][2]);
        let gy = 2.0 * (m[0][1] * p[0] + m[1][1] * p[1] + m[1][2]);
        let g = gx.hypot(gy);
        if g > 0.0 {
            self.value(p).abs() / g
        } else {
            f64::INFINITY
        }
    }

    /// The ellipse this conic is, or `None` when it is not a real ellipse.
    pub fn ellipse(&self) -> Option<Ellipse> {
        let m = &self.m;
        let (a, b, c) = (m[0][0], m[0][1], m[1][1]);
        let det = a * c - b * b;
        if !(det.is_finite() && det.abs() > 0.0) {
            return None;
        }
        let centre = [
            (-c * m[0][2] + b * m[1][2]) / det,
            (b * m[0][2] - a * m[1][2]) / det,
        ];
        // On the curve, `(x − x₀)ᵀ A (x − x₀) = −Q(x₀)`.
        let k = -self.value(centre);
        let (a, b, c) = (a / k, b / k, c / k);
        let half_trace = (a + c) / 2.0;
        let root = (((a - c) / 2.0).powi(2) + b * b).sqrt();
        let (large, small) = (half_trace + root, half_trace - root);
        if !(small > 0.0 && large.is_finite()) {
            return None;
        }
        // The long axis is the eigenvector of the smaller eigenvalue.
        let axis = if b.abs() > 1e-15 {
            unit([b, small - a])
        } else if a <= c {
            [1.0, 0.0]
        } else {
            [0.0, 1.0]
        };
        Some(Ellipse {
            centre,
            semi_axes: [1.0 / small.sqrt(), 1.0 / large.sqrt()],
            axis,
        })
    }

    /// The same curve with every coordinate multiplied by `k`: a working copy's conic in the photo's
    /// pixels.
    pub fn scaled(&self, k: f64) -> Conic {
        let mut m = self.m;
        for (row, values) in m.iter_mut().enumerate() {
            for (column, value) in values.iter_mut().enumerate() {
                let by = match (row < 2, column < 2) {
                    (true, true) => 1.0 / (k * k),
                    (true, false) | (false, true) => 1.0 / k,
                    (false, false) => 1.0,
                };
                *value *= by;
            }
        }
        Conic { m }
    }
}

impl Ellipse {
    /// The map from the conic's coordinates to the ellipse squared to the unit circle about its
    /// middle, and its inverse: what the cross is judged in.
    fn squaring(&self) -> ([[f64; 2]; 2], [[f64; 2]; 2]) {
        let [u, v] = [self.axis, [-self.axis[1], self.axis[0]]];
        let [a, b] = self.semi_axes;
        let to = [[u[0] / a, u[1] / a], [v[0] / b, v[1] / b]];
        let from = [[u[0] * a, v[0] * b], [u[1] * a, v[1] * b]];
        (to, from)
    }

    fn mean_radius(&self) -> f64 {
        (self.semi_axes[0] + self.semi_axes[1]) / 2.0
    }
}

/// The label's red circle and cross in `photo`, or why there is none. [M47 P2]
///
/// The module doc gives the steps. A photo that is not well formed has no ring in it.
pub fn find_ring(photo: &Frame) -> Result<Ring, RingMiss> {
    if !photo.is_well_formed() || photo.width < 8 || photo.height < 8 {
        return Err(RingMiss::NoRed);
    }
    let (mask, k) = red_mask(photo);
    let mut regions = components_with_pixels(&mask, MIN_COMPONENT_PX);
    if regions.is_empty() {
        return Err(RingMiss::NoRed);
    }
    regions.sort_by_key(|region| std::cmp::Reverse(region.0.area));
    let reach = REACH_SHARE * mask.rect.width().min(mask.rect.height()) as f64;
    let mut furthest = RingMiss::NoRing;
    let mut found: Vec<Ring> = Vec::new();
    for (component, _) in regions.iter().take(CANDIDATES) {
        match ring_about(&mask, component.centroid, reach) {
            Ok(ring) => found.push(ring),
            Err(miss) => furthest = furthest.max(miss),
        }
    }
    let ring = one_ring(found).map_err(|none| none.unwrap_or(furthest))?;
    Ok(Ring {
        conic: ring.conic.scaled(k),
        centre: ring.centre.map(|c| c * k),
        ..ring
    })
}

/// The one ring the candidates agree on, or `Err(Some(Ambiguous))` for two, or `Err(None)` for none.
fn one_ring(found: Vec<Ring>) -> Result<Ring, Option<RingMiss>> {
    let mut rings: Vec<Ring> = Vec::new();
    for ring in found {
        let radius = |r: &Ring| r.conic.ellipse().map_or(0.0, |e| e.mean_radius());
        match rings.iter_mut().find(|kept| {
            let apart = (kept.centre[0] - ring.centre[0]).hypot(kept.centre[1] - ring.centre[1]);
            apart <= SAME_RING_SHARE * radius(kept).min(radius(&ring))
        }) {
            Some(kept) => {
                if ring.coverage > kept.coverage {
                    *kept = ring;
                }
            }
            None => rings.push(ring),
        }
    }
    let radius = |r: &Ring| r.conic.ellipse().map_or(0.0, |e| e.mean_radius());
    let largest = rings.iter().map(radius).fold(0.0, f64::max);
    rings.retain(|ring| radius(ring) >= TARGET_SHARE * largest);
    match rings.len() {
        0 => Err(None),
        1 => Ok(rings[0]),
        _ => Err(Some(RingMiss::Ambiguous)),
    }
}

/// The ring about one candidate middle, in working pixels: rays, the ellipse, the cross, then the
/// rays again from the cross's middle.
fn ring_about(mask: &Mask, start: [f64; 2], reach: f64) -> Result<Ring, RingMiss> {
    let mut middle = start;
    let mut last = Err(RingMiss::NoRing);
    for _ in 0..2 {
        let points = cast(mask, middle, reach);
        let (conic, support) = fit_ring(&points).ok_or(RingMiss::NoRing)?;
        let ellipse = conic.ellipse().ok_or(RingMiss::NoRing)?;
        let coverage = coverage(mask, &ellipse);
        if coverage < RING_MIN_COVERAGE {
            return Err(RingMiss::NoRing);
        }
        let cross = cross(mask, &ellipse).ok_or(RingMiss::NoCross)?;
        last = Ok(Ring {
            conic,
            centre: cross.centre,
            arms: cross.arms,
            support,
            coverage,
            cross_strength: cross.strength,
            arms_met: cross.arms_met,
        });
        middle = cross.centre;
    }
    last
}

/// The stroke points each ray from `middle` crosses: the middle of every red run along it thin
/// enough to be a stroke ([`STROKE_SHARE`]), but the run the ray starts on.
///
/// **Every stroke, not the first.** A candidate middle is a red component's centroid, and when ink
/// or turf hides part of the cross its centroid is off the cross's middle. From there most rays
/// cross an arm before they reach the ring: on PW photo 5 of the range session, 50 of 180 reached it.
/// So each ray gives every stroke it crosses, the ellipse is fitted through those that agree, and
/// [`coverage`] says whether the curve is the print's.
fn cast(mask: &Mask, middle: [f64; 2], reach: f64) -> Vec<[f64; 2]> {
    let (width, height) = (mask.rect.width(), mask.rect.height());
    let red = |[x, y]: [f64; 2]| -> Option<bool> {
        if x < 0.0 || y < 0.0 || x >= width as f64 || y >= height as f64 {
            return None;
        }
        Some(mask.bits[y as usize * width + x as usize])
    };
    let mut points = Vec::new();
    for ray in 0..RAYS {
        let angle = ray as f64 * std::f64::consts::TAU / RAYS as f64;
        let direction = [angle.cos(), angle.sin()];
        let at = |r: f64| [middle[0] + r * direction[0], middle[1] + r * direction[1]];
        let mut r = 0.0;
        // The run the ray starts on: a cross arm, or nothing.
        while r <= reach && red(at(r)) == Some(true) {
            r += STEP_PX;
        }
        loop {
            while r <= reach && red(at(r)) == Some(false) {
                r += STEP_PX;
            }
            if r > reach || red(at(r)).is_none() {
                break;
            }
            let inner = r;
            while r <= reach && red(at(r)) == Some(true) {
                r += STEP_PX;
            }
            if r > reach || red(at(r)).is_none() {
                break;
            }
            let mid = (inner + r - STEP_PX) / 2.0;
            if r - inner <= (STROKE_SHARE * mid).max(2.0) && mid >= MIN_RING_RADIUS_PX {
                points.push(at(mid));
            }
        }
    }
    points
}

/// The ellipse most ring points agree on, and the share of all rays on it.
fn fit_ring(points: &[[f64; 2]]) -> Option<(Conic, f64)> {
    if points.len() < 5 || (points.len() as f64) < RING_MIN_SUPPORT * RAYS as f64 {
        return None;
    }
    let mut random = XorShift(0x9E37_79B9_7F4A_7C15);
    let mut best: Option<(Conic, usize)> = None;
    for _ in 0..CONSENSUS_ROUNDS {
        let sample = random.five(points.len());
        let chosen: Vec<[f64; 2]> = sample.iter().map(|&i| points[i]).collect();
        let Some(conic) = fit_conic(&chosen) else {
            continue;
        };
        let Some(ellipse) = plausible(&conic) else {
            continue;
        };
        let count = inliers(&conic, &ellipse, points).len();
        if best.as_ref().is_none_or(|(_, n)| count > *n) {
            best = Some((conic, count));
        }
    }
    let (mut conic, _) = best?;
    for _ in 0..REFITS {
        let ellipse = plausible(&conic)?;
        let agreeing: Vec<[f64; 2]> = inliers(&conic, &ellipse, points)
            .into_iter()
            .map(|i| points[i])
            .collect();
        conic = fit_conic(&agreeing)?;
    }
    let ellipse = plausible(&conic)?;
    let support = inliers(&conic, &ellipse, points).len() as f64 / RAYS as f64;
    (support >= RING_MIN_SUPPORT).then_some((conic, support))
}

/// The ellipse a conic is, when it is one a photo of the ring could show.
fn plausible(conic: &Conic) -> Option<Ellipse> {
    let ellipse = conic.ellipse()?;
    let [long, short] = ellipse.semi_axes;
    (short / long >= MIN_AXIS_RATIO && ellipse.mean_radius() >= MIN_RING_RADIUS_PX)
        .then_some(ellipse)
}

/// The share of the ellipse, walked in [`RAYS`] even steps of angle about its middle, with red at
/// or beside it: the pixel under the point or one of its four neighbours, since the fit runs
/// through the stroke's middle and a pixel's rounding can step off a thin stroke.
fn coverage(mask: &Mask, ellipse: &Ellipse) -> f64 {
    let (width, height) = (mask.rect.width() as i64, mask.rect.height() as i64);
    let red = |x: i64, y: i64| {
        x >= 0 && y >= 0 && x < width && y < height && mask.bits[(y * width + x) as usize]
    };
    let [u, v] = [ellipse.axis, [-ellipse.axis[1], ellipse.axis[0]]];
    let [a, b] = ellipse.semi_axes;
    let on = (0..RAYS)
        .filter(|&i| {
            let t = i as f64 * std::f64::consts::TAU / RAYS as f64;
            let (p, q) = (a * t.cos(), b * t.sin());
            let x = (ellipse.centre[0] + p * u[0] + q * v[0]).floor() as i64;
            let y = (ellipse.centre[1] + p * u[1] + q * v[1]).floor() as i64;
            [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| red(x + dx, y + dy))
        })
        .count();
    on as f64 / RAYS as f64
}

/// The indices of the points on the ellipse.
fn inliers(conic: &Conic, ellipse: &Ellipse, points: &[[f64; 2]]) -> Vec<usize> {
    let within = INLIER_PX.max(INLIER_SHARE * ellipse.mean_radius());
    (0..points.len())
        .filter(|&i| conic.distance(points[i]) <= within)
        .collect()
}

/// The cross inside the ring: its middle, its arms' directions, its four-fold strength, and whether
/// the arms' meeting gave the middle, in working pixels, or `None` when the red inside is not a
/// cross.
///
/// **The middle is where the two arms' lines meet**, which a strike over part of one arm does not
/// move. When turf hides one arm (PW photo 6 of the range session) or the lines meet off the middle,
/// it is the ellipse's own middle instead. A tilt moves the circle's centre off its image's middle by
/// about `r² tan θ / d`, under 0.2 mm for the ring at 250 mm and 30°, which no reading notices. The
/// arms' directions then come from the cross's four-fold phase, which one arm gives as well as two.
fn cross(mask: &Mask, ellipse: &Ellipse) -> Option<Cross> {
    let (to, from) = ellipse.squaring();
    let width = mask.rect.width();
    let reach = ellipse.semi_axes[0] * CROSS_WITHIN;
    let [cx, cy] = ellipse.centre;
    let x0 = (cx - reach).floor().max(0.0) as usize;
    let y0 = (cy - reach).floor().max(0.0) as usize;
    let x1 = ((cx + reach).ceil() as usize).min(width);
    let y1 = ((cy + reach).ceil() as usize).min(mask.rect.height());
    // Each red pixel inside, in the squared frame: the ring is the unit circle about the origin.
    let mut squared: Vec<[f64; 2]> = Vec::new();
    let (mut dot, mut dot_red) = (0usize, 0usize);
    let (mut band, mut band_red) = (0usize, 0usize);
    for y in y0..y1 {
        for x in x0..x1 {
            let d = [x as f64 + 0.5 - cx, y as f64 + 0.5 - cy];
            let s = [
                to[0][0] * d[0] + to[0][1] * d[1],
                to[1][0] * d[0] + to[1][1] * d[1],
            ];
            let rho = s[0].hypot(s[1]);
            let red = mask.bits[y * width + x];
            if rho <= DOT_RADIUS {
                dot += 1;
                dot_red += usize::from(red);
            }
            if (DOT_BAND.0..=DOT_BAND.1).contains(&rho) {
                band += 1;
                band_red += usize::from(red);
            }
            if red && rho <= CROSS_WITHIN {
                squared.push(s);
            }
        }
    }
    // The logo's target has a solid dot in clear white where the label's cross has two thin strokes,
    // and turf over the cross fills the white round it too.
    let solid_dot = dot > 0 && dot_red as f64 >= DOT_SHARE * dot as f64;
    let clear_band = band > 0 && band_red as f64 <= DOT_BAND_MAX_SHARE * band as f64;
    if squared.len() < 8 || (solid_dot && clear_band) {
        return None;
    }
    let (mut re, mut im, mut weight) = (0.0, 0.0, 0.0);
    let mut reaches: Vec<f64> = Vec::with_capacity(squared.len());
    for &[x, y] in &squared {
        let rho = x.hypot(y);
        let theta = y.atan2(x);
        re += rho * (4.0 * theta).cos();
        im += rho * (4.0 * theta).sin();
        weight += rho;
        reaches.push(rho);
    }
    if weight <= 0.0 {
        return None;
    }
    let strength = re.hypot(im) / weight;
    reaches.sort_by(f64::total_cmp);
    let reach90 = reaches[(reaches.len() * 9) / 10];
    if strength < CROSS_MIN_STRENGTH || reach90 < CROSS_MIN_REACH {
        return None;
    }
    // Each arm, a line through its pixels. The pixels nearest the middle belong to both, so they
    // are left out of the split.
    let phi = im.atan2(re) / 4.0;
    let mut arms: [Vec<[f64; 2]>; 2] = [Vec::new(), Vec::new()];
    for &p in &squared {
        if p[0].hypot(p[1]) < 0.08 {
            continue;
        }
        let off = p[1].atan2(p[0]) - phi;
        arms[usize::from(off.sin().abs() > off.cos().abs())].push(p);
    }
    let back = |v: [f64; 2]| {
        [
            from[0][0] * v[0] + from[0][1] * v[1],
            from[1][0] * v[0] + from[1][1] * v[1],
        ]
    };
    let met = match (line_through(&arms[0]), line_through(&arms[1])) {
        (Some(a), Some(b)) => meet(a, b)
            .filter(|c| c[0].hypot(c[1]) <= CENTRE_SHARE)
            .map(|c| (c, [a.1, b.1])),
        _ => None,
    };
    let (middle, directions, arms_met) = match met {
        Some((c, directions)) => (c, directions, true),
        None => (
            [0.0, 0.0],
            [[phi.cos(), phi.sin()], [-phi.sin(), phi.cos()]],
            false,
        ),
    };
    let c = back(middle);
    Some(Cross {
        centre: [cx + c[0], cy + c[1]],
        arms: directions.map(|d| unit(back(d))),
        strength,
        arms_met,
    })
}

/// What [`cross`] answers.
struct Cross {
    centre: [f64; 2],
    arms: [[f64; 2]; 2],
    strength: f64,
    arms_met: bool,
}

/// The total-least-squares line through points: a point on it and its direction.
fn line_through(points: &[[f64; 2]]) -> Option<([f64; 2], [f64; 2])> {
    if points.len() < 3 {
        return None;
    }
    let n = points.len() as f64;
    let mean = [
        points.iter().map(|p| p[0]).sum::<f64>() / n,
        points.iter().map(|p| p[1]).sum::<f64>() / n,
    ];
    let (mut sxx, mut sxy, mut syy) = (0.0, 0.0, 0.0);
    for p in points {
        let (dx, dy) = (p[0] - mean[0], p[1] - mean[1]);
        sxx += dx * dx;
        sxy += dx * dy;
        syy += dy * dy;
    }
    let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    Some((mean, [angle.cos(), angle.sin()]))
}

/// Where two lines meet, or `None` for lines nearly parallel.
fn meet((p, d): ([f64; 2], [f64; 2]), (q, e): ([f64; 2], [f64; 2])) -> Option<[f64; 2]> {
    let cross = d[0] * e[1] - d[1] * e[0];
    if cross.abs() < 0.3 {
        return None;
    }
    let t = ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / cross;
    Some([p[0] + t * d[0], p[1] + t * d[1]])
}

/// The conic through the points by least squares, its trace fixed at 1 (`a + c = 1`), which no
/// ellipse has at 0 and which a turn of the coordinates leaves alone. The points are first moved
/// and scaled to mean distance `√2` about their mean, as `Homography::from_corners` normalises.
fn fit_conic(points: &[[f64; 2]]) -> Option<Conic> {
    if points.len() < 5 {
        return None;
    }
    let n = points.len() as f64;
    let mean = [
        points.iter().map(|p| p[0]).sum::<f64>() / n,
        points.iter().map(|p| p[1]).sum::<f64>() / n,
    ];
    let spread = points
        .iter()
        .map(|p| (p[0] - mean[0]).hypot(p[1] - mean[1]))
        .sum::<f64>()
        / n;
    if spread.is_nan() || spread <= 0.0 {
        return None;
    }
    let s = std::f64::consts::SQRT_2 / spread;
    // Unknowns `[c, b, d, e, f]` of `a x² + b xy + c y² + d x + e y + f = 0` with `a = 1 − c`.
    let mut normal = [[0.0; 6]; 5];
    for p in points {
        let (x, y) = ((p[0] - mean[0]) * s, (p[1] - mean[1]) * s);
        let row = [y * y - x * x, x * y, x, y, 1.0];
        let rhs = -x * x;
        for i in 0..5 {
            for j in 0..5 {
                normal[i][j] += row[i] * row[j];
            }
            normal[i][5] += row[i] * rhs;
        }
    }
    let [c, b, d, e, f] = solve5(normal)?;
    let a = 1.0 - c;
    let normalised = [
        [a, b / 2.0, d / 2.0],
        [b / 2.0, c, e / 2.0],
        [d / 2.0, e / 2.0, f],
    ];
    // Back to the points' own coordinates: `Q(x) = Q'(T x)` with `T` the normalisation.
    let t = [
        [s, 0.0, -s * mean[0]],
        [0.0, s, -s * mean[1]],
        [0.0, 0.0, 1.0],
    ];
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let mut sum = 0.0;
            for k in 0..3 {
                for l in 0..3 {
                    sum += t[k][i] * normalised[k][l] * t[l][j];
                }
            }
            m[i][j] = sum;
        }
    }
    // Negative inside: at the points' mean, which is inside any ellipse they lie round.
    let conic = Conic { m };
    let sign = if conic.value(mean) > 0.0 { -1.0 } else { 1.0 };
    Some(Conic {
        m: m.map(|row| row.map(|v| v * sign)),
    })
}

/// A 5 × 5 system, augmented, solved by Gaussian elimination with partial pivoting.
fn solve5(mut a: [[f64; 6]; 5]) -> Option<[f64; 5]> {
    for col in 0..5 {
        let pivot = (col..5).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let pivot_row = a[col];
        for (row, values) in a.iter_mut().enumerate() {
            if row != col {
                let factor = values[col] / pivot_row[col];
                for (value, &by) in values.iter_mut().zip(&pivot_row).skip(col) {
                    *value -= factor * by;
                }
            }
        }
    }
    let x: [f64; 5] = std::array::from_fn(|i| a[i][5] / a[i][i]);
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// Whether a pixel is the print's red (the module doc's step 2).
pub(super) fn is_red(rgb: &[u8]) -> bool {
    let [r, g, b] = [rgb[0], rgb[1], rgb[2]].map(f64::from);
    if r < RED_MIN_VALUE || r < g || r < b {
        return false;
    }
    let low = g.min(b);
    (r - g.max(b)) >= RED_MIN_SHARE * r && (g - b).abs() <= RED_HUE_SPREAD * (r - low)
}

/// The photo's red pixels ([`is_red`]) in `k × k` blocks, `k` the least that brings its longer side
/// to [`WORK_SIDE_PX`] or under, a block red when any pixel in it is, and `k`. A partial block at the
/// right or bottom edge is dropped.
///
/// **Red is judged at the photo's own pixels and only then shrunk.** Averaging the colours first
/// blends a thin stroke into the white beside it: on PW photo 5 of the range session, at 13 photo
/// pixels a millimetre, the ring's averaged stroke broke in so many places that 49 of 180 rays found
/// it, below [`RING_MIN_SUPPORT`]. Taking any red in a block keeps the stroke whole, and widens it by
/// at most a block, which the ellipse's fit through the stroke's middle does not see.
fn red_mask(photo: &Frame) -> (Mask, f64) {
    let k = photo.width.max(photo.height).div_ceil(WORK_SIDE_PX).max(1);
    let (width, height) = (photo.width / k, photo.height / k);
    let mut bits = vec![false; width * height];
    for y in 0..height * k {
        let row = y * photo.width;
        let out = (y / k) * width;
        for x in 0..width * k {
            let at = (row + x) * 3;
            if is_red(&photo.rgb[at..at + 3]) {
                bits[out + x / k] = true;
            }
        }
    }
    let rect = Rect {
        x0: 0,
        y0: 0,
        x1: width,
        y1: height,
    };
    (Mask { rect, bits }, k as f64)
}

fn unit([x, y]: [f64; 2]) -> [f64; 2] {
    let n = x.hypot(y);
    [x / n, y / n]
}

/// A small fixed-seed generator, so the consensus picks the same samples every run and a test's
/// answer does not move.
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Five distinct indices below `n`, which is at least 5.
    fn five(&mut self, n: usize) -> [usize; 5] {
        let mut chosen = [usize::MAX; 5];
        let mut k = 0;
        while k < 5 {
            let i = (self.next() % n as u64) as usize;
            if !chosen[..k].contains(&i) {
                chosen[k] = i;
                k += 1;
            }
        }
        chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn circle(centre: [f64; 2], radius: f64, n: usize) -> Vec<[f64; 2]> {
        (0..n)
            .map(|i| {
                let a = i as f64 * std::f64::consts::TAU / n as f64;
                [centre[0] + radius * a.cos(), centre[1] + radius * a.sin()]
            })
            .collect()
    }

    #[test]
    fn a_circle_fits_as_itself_and_scales_with_its_coordinates() {
        let conic = fit_conic(&circle([40.0, 30.0], 12.0, 50)).unwrap();
        let ellipse = conic.ellipse().unwrap();
        assert!((ellipse.centre[0] - 40.0).abs() < 1e-9 && (ellipse.centre[1] - 30.0).abs() < 1e-9);
        assert!((ellipse.semi_axes[0] - 12.0).abs() < 1e-9);
        assert!((ellipse.semi_axes[1] - 12.0).abs() < 1e-9);
        assert!(conic.value([40.0, 30.0]) < 0.0, "negative inside");
        let big = conic.scaled(3.0).ellipse().unwrap();
        assert!((big.centre[0] - 120.0).abs() < 1e-9 && (big.semi_axes[0] - 36.0).abs() < 1e-9);
    }

    #[test]
    fn an_ellipse_reports_its_long_axis_and_a_broken_one_still_fits() {
        // Long axis 20 along 30°, short 10, about (5, −3); only three-fifths of it, plus outliers.
        let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
        let mut points: Vec<[f64; 2]> = (0..108)
            .map(|i| {
                let a = i as f64 * std::f64::consts::TAU / 180.0;
                let (u, v) = (20.0 * a.cos(), 10.0 * a.sin());
                [5.0 + u * c - v * s, -3.0 + u * s + v * c]
            })
            .collect();
        points.extend(circle([5.0, -3.0], 4.0, 20));
        let (conic, support) = fit_ring(&points).unwrap();
        let ellipse = conic.ellipse().unwrap();
        assert!((ellipse.semi_axes[0] - 20.0).abs() < 1e-6, "{ellipse:?}");
        assert!((ellipse.semi_axes[1] - 10.0).abs() < 1e-6);
        assert!((ellipse.axis[0].abs() - c).abs() < 1e-6);
        assert!((support - 0.6).abs() < 1e-9);
    }

    #[test]
    fn red_is_the_print_and_not_turf_an_orange_stick_or_ink_over_red() {
        assert!(is_red(&[200, 40, 45]));
        assert!(is_red(&[150, 45, 50]));
        assert!(!is_red(&[120, 90, 70]), "turf");
        assert!(!is_red(&[255, 140, 0]), "an orange alignment stick");
        assert!(!is_red(&[120, 40, 110]), "red through blue ink");
        assert!(!is_red(&[236, 236, 230]), "the label's white");
        assert!(!is_red(&[50, 10, 12]), "too dark to say");
    }
}
