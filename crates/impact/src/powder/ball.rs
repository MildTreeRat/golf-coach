//! The scale ball: the next ball, set on the line before the photo (D4), found as the yellow disc
//! nearest the line, its centre and radius in the photo's pixels. [M44 P19]
//!
//! # Why yellow, and why not M42's ball finder
//!
//! `crate::ball` finds a white ball that stays put across a clip's frames, by `WHITE_MIN` and
//! `WHITE_SPREAD`. P16's balls are **yellow range balls** (P17 finding 9), which that class turns
//! down, and a photo is one frame, so there is no chain to follow. What is kept from it is the shape
//! test (a disc's bounding box is square and it fills about `π/4` of it), on a colour class of its
//! own: a range ball's yellow is the most saturated thing on dormant grass, at a hue no grass, soil
//! or powder has. The orange alignment stick is redder, the powder can's cap a little redder and the
//! green grass greener, so the hue is a band ([`BALL_HUE_DEG`]); tan grass and soil lie at the
//! stick's hues and are far less saturated ([`BALL_SAT_MIN`]).
//!
//! # How it finds one
//!
//! 1. **A working copy** no longer than [`BALL_WORK_SIDE_PX`], each pixel the share of its block's
//!    photo pixels that are ball-coloured, so a 24 MP photo costs a megapixel's work and a ball's
//!    printed stripes and dimples' shade are averaged into it rather than holing it.
//! 2. **Discs**: the 4-connected runs of working pixels at least [`BALL_BLOCK_SHARE`] ball, sized
//!    within [`BALL_SIZE_SHARES`] of the copy's short side, with a bounding box no longer than
//!    [`BALL_MAX_ASPECT`] times its width and filled within [`BALL_FILL`]. A basket of balls is one
//!    long, ragged run and is turned down by shape; a ball loose beside it is a disc.
//! 3. **The disc nearest the line** is the next ball: its gap to the line's segment, edge to line,
//!    at most [`BALL_MAX_GAP`] of its own diameters. A basket's loose balls lie further off (P16's
//!    IMG_2999 and IMG_3003, P17 finding 9), so they are passed over by distance, not by look. None
//!    within reach is no ball (`no_scale`).
//! 4. **Measured at the photo's own pixels**: the disc's ball-coloured pixels, each row filled from
//!    its first to its last so the stripes and a blade lying across the ball count as ball, give the
//!    radius as the disc of their area, and the centre as their mean.
//!
//! # What it approximates
//!
//! The ball is a sphere seen from above, so its outline is a circle and its diameter, 1.68 in
//! ([`BALL_DIAMETER_IN`]), is the photo's scale at the ball (C10): pixels an inch is
//! [`ScaleBall::px_per_in`]. The scale is taken to hold across the line and the divot, which a photo
//! from standing height looking down nearly makes true (C10's guesstimate, perspective named rather
//! than corrected). Every tunable was set at P19 on P16's 12 photos (`data/raw/powder/2026-11-14/`)
//! and the synthetic scenes (`tests/powder_ball.rs`), and names its bracket as `line.rs`'s do.

use super::{FoundLine, ScaleBall};
use crate::component::{components, segment_distance};
use crate::frame::{Frame, Rect};
use crate::mask::Mask;

/// A range ball's diameter, inches: the rules' least, 1.680 in (42.67 mm), which every ball P16's
/// photos hold is. The photo's only scale (D4, C10).
pub const BALL_DIAMETER_IN: f64 = 1.68;

/// The longest side of the working copy, pixels. A 5712 × 4284 photo is cut into 6 × 6 blocks, to
/// 952 × 714, where P16's smallest ball (IMG_2999's, 141 photo pixels across, from furthest away) is
/// about 23 working pixels across and its largest (IMG_3014's, 696) about 116. Not swept; bracket
/// `[600, 1500]`, below which a far ball is a few blocks and the disc test loses its shape.
pub const BALL_WORK_SIDE_PX: usize = 1000;

/// The hue band of a ball pixel, degrees (HSV hue: 0 red, 60 yellow, 120 green). Measured on P16's
/// photos, 2nd to 98th percentile: the balls 60 to 74 (medians 61 to 71); the powder can's yellow
/// cap 42 to 57.6 (IMG_3003, IMG_3005), which is a disc from above and would otherwise pass; the
/// orange stick 26 to 44 (IMG_2999); and the saturated pixels of grass and soil 21 to 86, a median
/// of 28 to 44. A pixel half ball and half tan grass lies at about 59, so the low end is also where
/// the ball's edge is counted. Bracket `[57.6, 60]` for the low end, between the cap and the balls,
/// where at 50 every ball's radius grows by up to 2 % and the cap is ball; not swept for the high,
/// bracket `[74, 85]`.
pub const BALL_HUE_DEG: [f64; 2] = [58.0, 78.0];

/// The least saturation of a ball pixel, `(max − min) / max`. On P16's photos a ball's pixels have a
/// median of 0.59 to 0.67, and everything else in the band of hues a median of 0.11 to 0.22. Not
/// swept; bracket `[0.4, 0.55]`.
pub const BALL_SAT_MIN: f64 = 0.5;

/// The least brightness of a ball pixel, its largest channel: the ball's shaded underside is kept
/// and the dark gaps between blades, whose hue is anything, are not. Not swept; bracket `[40, 90]`.
pub const BALL_VALUE_MIN: u8 = 60;

/// The share of a working pixel's block at which it is ball (step 2). Not swept; bracket
/// `[0.35, 0.65]`.
pub const BALL_BLOCK_SHARE: f64 = 0.5;

/// A disc's diameter, its bounding box's mean side, as a share of the working copy's short side.
/// P16's balls are 0.033 (IMG_2999) to 0.163 (IMG_3014). Not swept; bracket `[0.01, 0.02]` for the
/// low end, below which a fleck of yellow is a candidate, and `[0.17, 0.3]` for the high.
pub const BALL_SIZE_SHARES: [f64; 2] = [0.015, 0.2];

/// The most a disc's bounding box may be longer than it is wide. A ball's is about 1, a blade lying
/// across its edge pushes it to about 1.15, and two balls touching make 2. Not swept; bracket
/// `[1.25, 1.6]`.
pub const BALL_MAX_ASPECT: f64 = 1.35;

/// A disc's share of its bounding box: a disc fills `π/4 ≈ 0.785`, less its stripes and a blade
/// lying over it. Not swept; bracket `[0.5, 0.6]` for the low end and `[0.9, 0.98]` for the high,
/// above which a square tile is a disc.
pub const BALL_FILL: [f64; 2] = [0.55, 0.95];

/// The widest gap between the ball's edge and the line's segment, in the ball's diameters. P16's
/// next balls sit 0.1 to 1.1 diameters off the line (IMG_3017 the furthest), and a basket's loose
/// balls 8 and more (IMG_3003; IMG_2999, 10). Not swept; bracket `[1.5, 4]`.
pub const BALL_MAX_GAP: f64 = 3.0;

/// How far round a disc its photo pixels are measured (step 4), in its diameters: the square of this
/// side centred on it. Not a tunable: room for a disc found a block or two small.
const MEASURE_SIDE: f64 = 1.5;

impl ScaleBall {
    /// The photo's scale at the ball: its pixels an inch, its diameter over [`BALL_DIAMETER_IN`].
    pub fn px_per_in(&self) -> f64 {
        2.0 * self.radius_px / BALL_DIAMETER_IN
    }
}

/// HSV hue in degrees, `[0, 360)`, and saturation, of a pixel; `None` for a grey one.
fn hue_saturation([r, g, b]: [u8; 3]) -> Option<(f64, f64)> {
    let (r, g, b) = (f64::from(r), f64::from(g), f64::from(b));
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    let delta = high - low;
    if delta <= 0.0 {
        return None;
    }
    let hue = if high == r {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if high == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    Some((hue, delta / high))
}

/// Step 1's class: a range ball's yellow.
pub(crate) fn is_ball(rgb: [u8; 3]) -> bool {
    rgb[0].max(rgb[1]).max(rgb[2]) >= BALL_VALUE_MIN
        && hue_saturation(rgb).is_some_and(|(hue, saturation)| {
            saturation >= BALL_SAT_MIN && (BALL_HUE_DEG[0]..=BALL_HUE_DEG[1]).contains(&hue)
        })
}

/// The next ball by the line, or `None` when no yellow disc lies within [`BALL_MAX_GAP`] of it
/// (`no_scale`). [M44 P19]
pub fn find_scale_ball(photo: &Frame, line: &FoundLine) -> Option<ScaleBall> {
    if !photo.is_well_formed() || photo.width.min(photo.height) < 16 {
        return None;
    }
    let k = photo
        .width
        .max(photo.height)
        .div_ceil(BALL_WORK_SIDE_PX)
        .max(1);
    let (width, height) = (photo.width / k, photo.height / k);
    let mut counts = vec![0u32; width * height];
    for y in 0..height * k {
        let row = (y / k) * width;
        for x in 0..width * k {
            if is_ball(photo.pixel(x, y)) {
                counts[row + x / k] += 1;
            }
        }
    }
    let threshold = (BALL_BLOCK_SHARE * (k * k) as f64).ceil() as u32;
    let mask = Mask {
        rect: Rect {
            x0: 0,
            y0: 0,
            x1: width,
            y1: height,
        },
        bits: counts.iter().map(|&n| n >= threshold.max(1)).collect(),
    };
    let short = width.min(height) as f64;
    let ends = line.ends;
    let mut nearest: Option<(f64, [f64; 2], f64)> = None; // (gap in diameters, centre, diameter)
    for disc in components(&mask) {
        let (w, h) = (disc.bbox.width() as f64, disc.bbox.height() as f64);
        let diameter = (w + h) / 2.0;
        let aspect = w.max(h) / w.min(h);
        if !(BALL_SIZE_SHARES[0] * short..=BALL_SIZE_SHARES[1] * short).contains(&diameter)
            || aspect > BALL_MAX_ASPECT
            || !(BALL_FILL[0]..=BALL_FILL[1]).contains(&disc.fill())
        {
            continue;
        }
        let centre = [
            (disc.bbox.x0 + disc.bbox.x1) as f64 / 2.0 * k as f64,
            (disc.bbox.y0 + disc.bbox.y1) as f64 / 2.0 * k as f64,
        ];
        let diameter_px = diameter * k as f64;
        let gap = (segment_distance(ends, centre) - diameter_px / 2.0).max(0.0) / diameter_px;
        if gap <= BALL_MAX_GAP && nearest.is_none_or(|(held, _, _)| gap < held) {
            nearest = Some((gap, centre, diameter_px));
        }
    }
    let (_, centre, diameter) = nearest?;
    Some(measure(photo, centre, diameter))
}

/// Step 4: the disc at `centre`, about `diameter` across, measured at the photo's own pixels. Its
/// ball-coloured pixels, each row filled from its first to its last, give the radius as the disc of
/// their area and the centre as their mean. A row's span is taken only inside the circle the working
/// copy found, a third larger, so a ball touching another is not measured as the pair.
fn measure(photo: &Frame, centre: [f64; 2], diameter: f64) -> ScaleBall {
    let rect = Rect::square(centre, MEASURE_SIDE * diameter, photo.width, photo.height);
    let reach = diameter * MEASURE_SIDE / 2.0;
    let (mut area, mut sum_x, mut sum_y) = (0.0, 0.0, 0.0);
    for y in rect.y0..rect.y1 {
        let cy = y as f64 + 0.5;
        let mut first: Option<usize> = None;
        let mut last = 0;
        for x in rect.x0..rect.x1 {
            let cx = x as f64 + 0.5;
            if (cx - centre[0]).hypot(cy - centre[1]) > reach {
                continue;
            }
            if is_ball(photo.pixel(x, y)) {
                first.get_or_insert(x);
                last = x;
            }
        }
        if let Some(first) = first {
            let span = (last - first + 1) as f64;
            area += span;
            sum_x += span * ((first + last + 1) as f64 / 2.0);
            sum_y += span * cy;
        }
    }
    if area <= 0.0 {
        return ScaleBall {
            centre_px: centre,
            radius_px: diameter / 2.0,
        };
    }
    ScaleBall {
        centre_px: [sum_x / area, sum_y / area],
        radius_px: (area / std::f64::consts::PI).sqrt(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_balls_yellow_is_ball_and_grass_soil_stick_and_powder_are_not() {
        assert!(is_ball([216, 228, 52]), "a lit ball");
        assert!(is_ball([140, 150, 40]), "its shaded side");
        assert!(!is_ball([150, 135, 100]), "tan grass");
        assert!(!is_ball([78, 62, 46]), "soil");
        assert!(!is_ball([236, 132, 32]), "the orange stick");
        assert!(!is_ball([214, 222, 233]), "powder");
        assert!(!is_ball([108, 124, 78]), "green grass");
        assert!(!is_ball([40, 44, 10]), "too dark to tell");
    }

    #[test]
    fn hue_is_measured_round_the_wheel() {
        let (hue, saturation) = hue_saturation([255, 255, 0]).unwrap();
        assert!((hue - 60.0).abs() < 1e-9 && (saturation - 1.0).abs() < 1e-9);
        assert!((hue_saturation([0, 255, 0]).unwrap().0 - 120.0).abs() < 1e-9);
        assert!((hue_saturation([255, 0, 128]).unwrap().0 - 329.88).abs() < 0.01);
        assert_eq!(hue_saturation([90, 90, 90]), None);
    }

    #[test]
    fn the_scale_is_the_balls_diameter_over_its_inches() {
        let ball = ScaleBall {
            centre_px: [0.0, 0.0],
            radius_px: 84.0,
        };
        assert!((ball.px_per_in() - 100.0).abs() < 1e-9);
    }
}
