//! The line finder: the foot-powder line in a photo, at whatever turn the phone held it, as its two
//! ends and its width, and the turn that stands it up the photo (the recentre). [M44 P18]
//!
//! # Why the colour, and why any turn
//!
//! The grass of P16's photos is dormant and tan, and its dry blades are as bright as the powder, so
//! brightness alone does not find the line (P17 finding 9). What the powder has and the grass does
//! not is **blue**: sprayed foot powder is a bluish white, and tan grass, soil, green grass and the
//! yellow range balls all have less blue than red or green. On P16's photos a fresh line's pixels
//! have a `b − max(r, g)` 25 to 35 levels above the photo's median pixel's, IMG_3003's faint line's
//! 11 to 15, and bare grass's 0 to 6 with its palest blades reaching 10 to 12. A white shoe and the
//! powder can's label are bluish white too, and they are taken out by shape (step 3), not colour.
//!
//! The line is found **at any turn** (the M44 plan's D21): 8 of P16's 12 photos hold it across the
//! photo and one upside down, so the reader no longer asks the photo to be held one way. The turn
//! that stands the line up the photo is part of the answer ([`FoundLine::turn_deg`]), and
//! [`recentre`] turns a photo by it. Which end of the target axis is the front is not the line's to
//! say: that is the side's (P19, D21 step 2).
//!
//! # How it finds one
//!
//! 1. **Powder pixels, at the photo's own pixels.** A pixel is powder when its blue stands above
//!    its red and green by at least [`POWDER_COOL_MIN`] more than the photo's median pixel's does,
//!    its luminance is at least [`POWDER_LUM_RATIO`] of the photo's median, and its saturation is
//!    at most [`POWDER_SAT_MAX`]. Both medians are the photo's own, so its white balance and
//!    exposure are taken out.
//! 2. **A working copy** no longer than [`LINE_WORK_SIDE_PX`], each pixel the share of its block's
//!    photo pixels that are powder, so a 24 MP photo costs what a quarter-megapixel one does and a
//!    thin, speckled line keeps its weight rather than being averaged into the grass.
//! 3. **Solid white things taken out.** Powder sprayed on grass lets the grass show through, so a
//!    line's working pixels are a speckle. A shoe's or the can's label's are solid. A run of working
//!    pixels at least [`SOLID_SHARE`] powder that is large ([`SOLID_MIN_AREA_SHARE`]), fills its
//!    own turned bounding box ([`SOLID_MIN_FILL`]) and is compact ([`SOLID_MAX_ASPECT`]) is a thing,
//!    and is cleared with a margin round it. Without this, IMG_3005's line was found running 18°
//!    off through the can's label, which lies near its line.
//! 4. **Every straight band, at every turn.** Bands are tried at [`ANGLE_STEPS`] turns, at every
//!    offset, and at a ladder of widths ([`HALF_WIDTH_SHARES`]), and each band is cut along its
//!    length into short stretches.
//! 5. **A stretch is line where the band is a stripe.** Its two flanks, either side of it and each
//!    as wide as it, may hold at most [`LINE_FLANK_RATIO`] of the band's powder, and the band and its
//!    flanks must lie inside the photo, since a blob cut by the photo's edge has flanks outside it
//!    and so says nothing either way. A stretch whose mean powder share is at least
//!    [`LINE_DENSITY_MIN`] is **strong**, and one of at least [`LINE_WEAK_DENSITY_MIN`] is **weak**:
//!    a weak stretch counts only in a run that holds strong ones, as a weak edge does in Canny's
//!    hysteresis. IMG_3008's line is an old one broken by a trough, a solid piece on one side and a
//!    sparse one on the other, and is found only so.
//! 6. **The longest run of line stretches**, bridging gaps of up to [`LINE_MAX_GAP_SHARE`] of the
//!    short side, because a divot or a trough of them breaks the line (IMG_2999, and IMG_3008
//!    onward). A run must hold at least [`LINE_MIN_LENGTH_SHARE`] of the short side of line, of it
//!    [`LINE_MIN_STRONG_SHARE`] strong, cover at least [`LINE_MIN_COVERAGE`] of its reach, and reach
//!    [`LINE_MIN_ASPECT`] times its band's width end to end. The band with the most strong line is
//!    the line, then the most line, then the most powder; none passing is no line.
//! 7. **Refined** through the middles of its line stretches (`refine`'s doc says why not the
//!    powder's principal axis), twice, so the turn is not held to the search's degree.
//!
//! **Several lines in one photo** (P16's trough, sprayed again and again) are answered with the one
//! holding the most strong line, which on P16's photos is the freshest, since an older line is
//! broken by the divots across it. Telling the current line from an older one is the sequence's
//! (P21), and nothing here refuses a photo for holding two.
//!
//! # On P16's photos, and what it approximates
//!
//! Through `golf-lab read-powder --review`, the line is found on the 11 photos that show one and
//! IMG_3004, a close-up of turf with a few flecks, is `no_line` (the M44 plan's P18 findings hold
//! each). The line is taken to be straight, which a spray along a club laid on the grass is. Its
//! width is the ladder's band that held it best, not a measured edge. Every tunable was set at P18
//! on synthetic scenes (`tests/powder_scene/`) and P16's 12 photos (`data/raw/powder/2026-11-14/`).
//! Each names its bracket: the range P18 moved it through, one at a time, with every photo's answer
//! unchanged, or, where it says so, a range not yet swept. P22 and P23 may move one within it, and a
//! move outside it is a decision. **Two are tight**, [`POWDER_COOL_MIN`] and
//! [`LINE_MIN_STRONG_SHARE`]: IMG_3003's faint line and IMG_3004's pale blades sit either side of
//! each, a level or a stretch apart.

use std::f64::consts::PI;

use super::{FoundLine, StripMap};
use crate::component::components;
use crate::frame::{luminance, Frame, Rect};
use crate::mask::Mask;

// --- The tunables. -------------------------------------------------------------------------------

/// The longest side of the working copy, pixels. A 5712 × 4284 photo is cut into 10 × 10 blocks,
/// to 571 × 428. P16's thinnest line (IMG_2999's, from furthest away) is then about 8 working
/// pixels wide and the closest (IMG_3014's) about 50. Not swept: every other tunable is a share of
/// the copy, so moving this moves them all. Bracket `[400, 1000]`, below which a far line is two
/// pixels and above which the search's cost grows as its square.
pub const LINE_WORK_SIDE_PX: usize = 600;

/// How far above the photo's median a powder pixel's `b − max(r, g)` must stand, in levels of 255.
/// Bracket `[12, 14]`: at 11 a band of IMG_3004's pale blades passes for a line, and at 15
/// IMG_3003's faint line is lost (the module doc's *tight*).
pub const POWDER_COOL_MIN: i32 = 13;

/// The most saturation a powder pixel may have, `(max − min) / max`. Powder is 0.05 to 0.2 on P16's
/// photos, its shade the higher, and the powder can's blue 0.6 and more, which this keeps out. Not
/// swept; bracket `[0.25, 0.5]`.
pub const POWDER_SAT_MAX: f64 = 0.35;

/// The least luminance a powder pixel may have, as a share of the photo's median luminance. The
/// gaps between grass blades and the soil are dark and, under an overcast sky, a little blue, and
/// this keeps them out; powder on P16's photos is at least the median. Not swept; bracket
/// `[0.6, 1.0]`.
pub const POWDER_LUM_RATIO: f64 = 0.8;

/// The share of a working pixel's block at which it is solid (step 3). Not swept; bracket
/// `[0.75, 0.95]`.
pub const SOLID_SHARE: f64 = 0.85;

/// How large a run of solid pixels must be to be a thing, as a share of the working copy's area. The
/// smallest thing on P16's photos, the can's label in IMG_3003, is 0.0011, and a shoe cut by
/// IMG_3003's edge 0.0019. Not swept; bracket `[0.0005, 0.001]`.
pub const SOLID_MIN_AREA_SHARE: f64 = 0.001;

/// The least share of its own turned bounding box a run of solid pixels fills to be a thing. On
/// P16's photos the shoes and the can's labels fill 0.52 to 0.78, and a powder line's runs at most
/// 0.44. Bracket `[0.45, 0.52]`: at 0.55 IMG_3005's label stays and its line is lost to it.
pub const SOLID_MIN_FILL: f64 = 0.5;

/// The most a thing may be longer than it is wide. A shoe is about three times; a painted line,
/// which would be solid, is many more, and is kept. Not swept; bracket `[3, 6]`.
pub const SOLID_MAX_ASPECT: f64 = 4.0;

/// The margin cleared round a thing with it, as a share of its width, so its blurred edge is not
/// left as a ring for the band search to find. Not swept.
const SOLID_MARGIN_SHARE: f64 = 0.25;

/// The least mean powder share a stretch of band holds to be strong line (step 5). A fresh line on
/// P16's photos holds 0.4 to 0.55 of its band, IMG_3003's faint one 0.26, and grass about 0.02.
/// Bracket `[0.15, 0.25]`: at 0.3 IMG_3003's line is lost.
pub const LINE_DENSITY_MIN: f64 = 0.2;

/// The least mean powder share a stretch of band holds to be weak line (step 5). Bracket
/// `[0.03, 0.1]`.
pub const LINE_WEAK_DENSITY_MIN: f64 = 0.05;

/// The most powder a stretch's two flanks may hold together, as a share of the band's. A flank is
/// as wide as the band, so grass as dense as the band would give twice its powder, and a line gives
/// only its own spill. Bracket `[0.25, 0.5]`.
pub const LINE_FLANK_RATIO: f64 = 0.35;

/// The least length of line a run holds, stretches summed, as a share of the working copy's short
/// side. Bracket `[0.05, 0.12]`: at 0.15 IMG_3003's line, the shortest, is lost.
pub const LINE_MIN_LENGTH_SHARE: f64 = 0.1;

/// The least length of strong line a run holds, as a share of the working copy's short side.
/// IMG_3003's line holds 0.096 and the best band of IMG_3004's blades, at a level of
/// [`POWDER_COOL_MIN`] below, 0.06. Bracket `[0.07, 0.09]`: at 0.06 IMG_3004 has a line, and at
/// 0.1 IMG_3003 has none (the module doc's *tight*).
pub const LINE_MIN_STRONG_SHARE: f64 = 0.08;

/// The least share of a run's reach, end to end, that its line stretches cover. P16's lines cover
/// 0.47 (IMG_3021, across a wide trough) to 1. Bracket `[0.2, 0.45]`.
pub const LINE_MIN_COVERAGE: f64 = 0.3;

/// The least a run may measure end to end over its band's width. P16's lines measure 4.4 (IMG_3021)
/// to 18. Bracket `[3, 4.5]`: at 5 IMG_3019's and IMG_3021's lines move to other bands.
pub const LINE_MIN_ASPECT: f64 = 4.0;

/// The widest gap a run bridges, as a share of the working copy's short side. A trough of divots
/// across a line on P16's photos is up to about a third of the photo across (IMG_3021). Bracket
/// `[0.3, 0.5]`; a stray fleck collinear with the line may lengthen it by as much.
pub const LINE_MAX_GAP_SHARE: f64 = 0.4;

/// The turns tried, across half a turn: a degree apart. The refinement (step 7) takes the answer
/// off the step, so this only has to keep a long line inside a narrow band end to end.
pub const ANGLE_STEPS: usize = 180;

/// The band's half-widths tried, as shares of the working copy's short side: from IMG_3003's line
/// (about 0.007) to IMG_3019's (about 0.07), each half as much again as the last, so some band is
/// within a third of any line's width.
pub const HALF_WIDTH_SHARES: [f64; 8] = [0.005, 0.0075, 0.011, 0.016, 0.024, 0.035, 0.05, 0.07];

/// A stretch's length along the band, as a share of the working copy's short side: about 5 working
/// pixels on a photo, short enough that a divot's gap is several stretches.
const BIN_SHARE: f64 = 0.012;

/// Refinement passes (step 7).
const REFINE_PASSES: usize = 2;

/// Find the powder line in a photo, or `None` when there is none to find (`no_line`). The ends are
/// in the photo's pixels, the first the end that is up once the photo is turned by the line's
/// [`FoundLine::turn_deg`]. [M44 P18]
pub fn find_line(photo: &Frame) -> Option<FoundLine> {
    if !photo.is_well_formed() {
        return None;
    }
    let density = Density::of(photo)?;
    let band = best_band(&density)?;
    let (centre, axis) = refine(&density, &band);
    let k = density.k as f64;
    // The run's two ends on the band's middle, carried onto the refined axis.
    let ends = [band.from_t, band.to_t].map(|t| {
        let on_band = band.point(t);
        let along = (on_band[0] - centre[0]) * axis[0] + (on_band[1] - centre[1]) * axis[1];
        [
            (centre[0] + along * axis[0]) * k,
            (centre[1] + along * axis[1]) * k,
        ]
    });
    let found = FoundLine {
        ends,
        width_px: 2.0 * band.half_width as f64 * k,
    };
    let up = found.up();
    // Up-first: the end the up vector points at.
    let [a, b] = found.ends;
    let first_is_up = (a[0] - b[0]) * up[0] + (a[1] - b[1]) * up[1] >= 0.0;
    Some(FoundLine {
        ends: if first_is_up { [a, b] } else { [b, a] },
        ..found
    })
}

/// A photo turned so that its line runs up it: the recentre (D21 step 1). [M44 P18]
#[derive(Debug, Clone, PartialEq)]
pub struct Recentred {
    /// The turned photo, the whole of it, on a canvas that holds it, black where the photo is not.
    pub frame: Frame,
    /// Where each of the turned photo's pixels came from in the photo: its `x` runs across the line,
    /// to the right once turned, and its `y` down along it. Which side of the line the target is on
    /// is not the turn's to say (P19), so `x` is not yet toward the target as a strip's is.
    pub map: StripMap,
}

/// The photo turned by the line's [`FoundLine::turn_deg`], so the line runs up it, scaled to fit
/// `max_side` (never enlarged). Each pixel is the mean of up to 4 × 4 bilinear samples, so a large
/// photo shrinks without aliasing its grass. [M44 P18]
pub fn recentre(photo: &Frame, line: &FoundLine, max_side: usize) -> Recentred {
    let turn = line.turn_deg().to_radians();
    let (sin, cos) = turn.sin_cos();
    let (width, height) = (photo.width as f64, photo.height as f64);
    let turned = [
        width * cos.abs() + height * sin.abs(),
        width * sin.abs() + height * cos.abs(),
    ];
    let scale = (turned[0].max(turned[1]) / max_side.max(1) as f64).max(1.0);
    // Less a hair, so a quarter turn's cosine of 6e-17 does not add a column of black.
    let size = turned.map(|side| ((side / scale) - 1e-9).ceil().max(1.0) as usize);
    // Turning the photo clockwise by `turn` is the turned frame's axes turned back anticlockwise.
    let across = [scale * cos, -scale * sin];
    let along = [scale * sin, scale * cos];
    let middle = [size[0] as f64 / 2.0, size[1] as f64 / 2.0];
    let map = StripMap {
        origin_px: [
            width / 2.0 - across[0] * middle[0] - along[0] * middle[1],
            height / 2.0 - across[1] * middle[0] - along[1] * middle[1],
        ],
        across_px: across,
        along_px: along,
    };
    Recentred {
        frame: resample(photo, &map, size[0], size[1]),
        map,
    }
}

/// A `width × height` frame whose pixel `(x, y)` is the photo at `map`'s image of it, each the mean
/// of `n × n` bilinear samples spread over the pixel, `n` the map's scale rounded up and at most 4.
/// Samples off the photo are left out, and a pixel with none is black. [M44 P18]
pub(crate) fn resample(photo: &Frame, map: &StripMap, width: usize, height: usize) -> Frame {
    let scale = map.across_px[0]
        .hypot(map.across_px[1])
        .max(map.along_px[0].hypot(map.along_px[1]));
    let n = (scale.ceil() as usize).clamp(1, 4);
    let mut rgb = Vec::with_capacity(width * height * 3);
    for y in 0..height {
        for x in 0..width {
            let (mut sum, mut count) = ([0.0; 3], 0u32);
            for j in 0..n {
                for i in 0..n {
                    let at = [
                        x as f64 + (i as f64 + 0.5) / n as f64,
                        y as f64 + (j as f64 + 0.5) / n as f64,
                    ];
                    if let Some(colour) = bilinear(photo, map.to_photo_px(at)) {
                        for (total, value) in sum.iter_mut().zip(colour) {
                            *total += value;
                        }
                        count += 1;
                    }
                }
            }
            for total in sum {
                let mean = if count == 0 {
                    0.0
                } else {
                    total / f64::from(count)
                };
                rgb.push(mean.round().clamp(0.0, 255.0) as u8);
            }
        }
    }
    Frame { width, height, rgb }
}

/// The photo's colour at a point, interpolated between the four pixel centres around it, or `None`
/// off the photo. Within half a pixel of an edge it is the edge pixels'.
fn bilinear(photo: &Frame, [x, y]: [f64; 2]) -> Option<[f64; 3]> {
    if !(x >= 0.0 && y >= 0.0 && x < photo.width as f64 && y < photo.height as f64) {
        return None;
    }
    let (fx, fy) = ((x - 0.5).max(0.0), (y - 0.5).max(0.0));
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x0, y0) = (x0.min(photo.width - 1), y0.min(photo.height - 1));
    let (x1, y1) = (
        (x0 + 1).min(photo.width - 1),
        (y0 + 1).min(photo.height - 1),
    );
    let (ax, ay) = ((fx - x0 as f64).min(1.0), (fy - y0 as f64).min(1.0));
    let corners = [
        (photo.pixel(x0, y0), (1.0 - ax) * (1.0 - ay)),
        (photo.pixel(x1, y0), ax * (1.0 - ay)),
        (photo.pixel(x0, y1), (1.0 - ax) * ay),
        (photo.pixel(x1, y1), ax * ay),
    ];
    let mut colour = [0.0; 3];
    for (pixel, weight) in corners {
        for (channel, value) in colour.iter_mut().zip(pixel) {
            *channel += f64::from(value) * weight;
        }
    }
    Some(colour)
}

// --- Steps 1 to 3: the powder share of each working pixel. ---------------------------------------

/// A pixel's blue less the larger of its red and green.
fn coolness([r, g, b]: [u8; 3]) -> i32 {
    i32::from(b) - i32::from(r.max(g))
}

/// Step 1's class: powder, against the photo's floors, its median coolness plus
/// [`POWDER_COOL_MIN`] and [`POWDER_LUM_RATIO`] of its median luminance.
fn is_powder(rgb: [u8; 3], cool_floor: i32, lum_floor: f64) -> bool {
    let high = rgb[0].max(rgb[1]).max(rgb[2]);
    let low = rgb[0].min(rgb[1]).min(rgb[2]);
    high > 0
        && coolness(rgb) >= cool_floor
        && f64::from(high - low) <= POWDER_SAT_MAX * f64::from(high)
        && luminance(rgb) >= lum_floor
}

/// The working copy (steps 2 and 3): each pixel the share of its `k × k` block that is powder.
struct Density {
    width: usize,
    height: usize,
    /// Photo pixels a working pixel spans, each way.
    k: usize,
    share: Vec<f32>,
}

impl Density {
    /// `None` for a photo too small to hold a line: under 16 pixels on a side.
    fn of(photo: &Frame) -> Option<Density> {
        if photo.width.min(photo.height) < 16 {
            return None;
        }
        let k = photo
            .width
            .max(photo.height)
            .div_ceil(LINE_WORK_SIDE_PX)
            .max(1);
        let (width, height) = (photo.width / k, photo.height / k);
        // The medians over the pixels the copy covers, from histograms, so 24 MP are not sorted.
        let mut cool = vec![0u64; 511];
        let mut lum = vec![0u64; 256];
        for y in 0..height * k {
            for x in 0..width * k {
                let pixel = photo.pixel(x, y);
                cool[(coolness(pixel) + 255) as usize] += 1;
                lum[luminance(pixel).round() as usize] += 1;
            }
        }
        let cool_floor = histogram_median(&cool) as i32 - 255 + POWDER_COOL_MIN;
        let lum_floor = POWDER_LUM_RATIO * histogram_median(&lum) as f64;
        let mut counts = vec![0u32; width * height];
        for y in 0..height * k {
            let row = (y / k) * width;
            for x in 0..width * k {
                if is_powder(photo.pixel(x, y), cool_floor, lum_floor) {
                    counts[row + x / k] += 1;
                }
            }
        }
        let block = (k * k) as f32;
        let mut density = Density {
            width,
            height,
            k,
            share: counts.into_iter().map(|n| n as f32 / block).collect(),
        };
        density.clear_solids();
        Some(density)
    }

    /// Step 3: every solid, compact white thing taken out, with a margin round it. A pixel is solid
    /// at a share of at least [`SOLID_SHARE`], and a 4-connected run of them is a thing when it is
    /// at least [`SOLID_MIN_AREA_SHARE`] of the copy, fills at least [`SOLID_MIN_FILL`] of its own
    /// turned bounding box, and is at most [`SOLID_MAX_ASPECT`] times as long as it is wide.
    fn clear_solids(&mut self) {
        let rect = Rect {
            x0: 0,
            y0: 0,
            x1: self.width,
            y1: self.height,
        };
        let mask = Mask {
            rect,
            bits: self
                .share
                .iter()
                .map(|&s| f64::from(s) >= SOLID_SHARE)
                .collect(),
        };
        let min_area = SOLID_MIN_AREA_SHARE * (self.width * self.height) as f64;
        for blob in components(&mask) {
            let fill = blob.area as f64 / (blob.length * blob.width);
            if (blob.area as f64) < min_area
                || fill < SOLID_MIN_FILL
                || blob.length > SOLID_MAX_ASPECT * blob.width
            {
                continue;
            }
            let margin = (SOLID_MARGIN_SHARE * blob.width).max(2.0);
            let (half_length, half_width) = (blob.length / 2.0 + margin, blob.width / 2.0 + margin);
            let across = [-blob.axis[1], blob.axis[0]];
            for (index, share) in self.share.iter_mut().enumerate() {
                let d = [
                    (index % self.width) as f64 + 0.5 - blob.centroid[0],
                    (index / self.width) as f64 + 0.5 - blob.centroid[1],
                ];
                let along = d[0] * blob.axis[0] + d[1] * blob.axis[1];
                let side = d[0] * across[0] + d[1] * across[1];
                if along.abs() <= half_length && side.abs() <= half_width {
                    *share = 0.0;
                }
            }
        }
    }

    /// The working pixels holding any powder: their centres and shares.
    fn points(&self) -> Vec<([f64; 2], f64)> {
        let mut points = Vec::new();
        for (index, &share) in self.share.iter().enumerate() {
            if share > 0.0 {
                let (x, y) = (index % self.width, index / self.width);
                points.push(([x as f64 + 0.5, y as f64 + 0.5], f64::from(share)));
            }
        }
        points
    }
}

/// The lower median of a histogram's values: the first bin holding the middle count.
fn histogram_median(histogram: &[u64]) -> usize {
    let total: u64 = histogram.iter().sum();
    let middle = total.div_ceil(2).max(1);
    let mut seen = 0;
    for (value, &count) in histogram.iter().enumerate() {
        seen += count;
        if seen >= middle {
            return value;
        }
    }
    histogram.len() - 1
}

// --- Steps 4 to 6: the band with the most line. --------------------------------------------------

/// One band and its longest run, in the working copy's pixels.
#[derive(Debug, Clone)]
struct Band {
    /// The band's normal, a unit vector, and its direction along, a quarter turn from it.
    normal: [f64; 2],
    along: [f64; 2],
    /// The band's middle, along the normal.
    rho: f64,
    half_width: usize,
    /// The run's two ends along the band.
    from_t: f64,
    to_t: f64,
    /// Stretches of line in the run, the strong ones of them, and the powder in them.
    stretches: usize,
    strong: usize,
    mass: f64,
    /// A stretch's length, and which of the run's stretches, from `from_t`, are line.
    bin: f64,
    line: Vec<bool>,
}

impl Band {
    /// The point on the band's middle at `t` along it.
    fn point(&self, t: f64) -> [f64; 2] {
        [
            self.rho * self.normal[0] + t * self.along[0],
            self.rho * self.normal[1] + t * self.along[1],
        ]
    }

    /// Whether it beats `other`: more strong line, then more line, then more powder in it.
    fn beats(&self, other: &Band) -> bool {
        (self.strong, self.stretches, self.mass) > (other.strong, other.stretches, other.mass)
    }
}

/// A run of line stretches, by stretch index.
#[derive(Debug, Clone, Copy)]
struct Run {
    first: usize,
    last: usize,
    stretches: usize,
    /// Of them, the ones at least [`LINE_DENSITY_MIN`].
    strong: usize,
    mass: f64,
}

impl Run {
    /// Whether it beats `other`: more strong stretches, then more stretches.
    fn beats(&self, other: &Run) -> bool {
        (self.strong, self.stretches) > (other.strong, other.stretches)
    }
}

/// A stretch that is line: the powder in its band, and whether it is strong.
#[derive(Debug, Clone, Copy)]
struct Stretch {
    mass: f64,
    strong: bool,
}

/// Steps 4 to 6: of every band that passes, the one with the most strong line ([`Band::beats`]), or
/// `None`.
fn best_band(density: &Density) -> Option<Band> {
    let points = density.points();
    if points.is_empty() {
        return None;
    }
    let (width, height) = (density.width as f64, density.height as f64);
    let short = width.min(height);
    let bin = (BIN_SHARE * short).max(1.0);
    let mut ladder: Vec<usize> = HALF_WIDTH_SHARES
        .iter()
        .map(|share| (share * short).round().max(1.0) as usize)
        .collect();
    ladder.dedup();
    let min_stretches = ((LINE_MIN_LENGTH_SHARE * short) / bin).ceil().max(1.0) as usize;
    let min_strong = ((LINE_MIN_STRONG_SHARE * short) / bin).ceil().max(1.0) as usize;
    let max_gap = ((LINE_MAX_GAP_SHARE * short) / bin).floor() as usize;
    let corners = [[0.0, 0.0], [width, 0.0], [0.0, height], [width, height]];
    let inside = |[x, y]: [f64; 2]| {
        (-1e-9..=width + 1e-9).contains(&x) && (-1e-9..=height + 1e-9).contains(&y)
    };

    let mut best: Option<Band> = None;
    for step in 0..ANGLE_STEPS {
        let theta = PI * step as f64 / ANGLE_STEPS as f64;
        let (sin, cos) = theta.sin_cos();
        let (normal, along) = ([cos, sin], [-sin, cos]);
        let project = |p: [f64; 2], v: [f64; 2]| p[0] * v[0] + p[1] * v[1];
        let span = |v: [f64; 2]| {
            corners
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), &c| {
                    (low.min(project(c, v)), high.max(project(c, v)))
                })
        };
        let (rho_min, rho_max) = span(normal);
        let (t_min, t_max) = span(along);
        let rows = (rho_max - rho_min).ceil() as usize + 1;
        let bins = ((t_max - t_min) / bin).ceil() as usize + 1;
        // The powder in each (stretch, row) cell, then summed along the rows of each stretch.
        let mut cells = vec![0.0f64; bins * rows];
        for &(p, share) in &points {
            let row = (project(p, normal) - rho_min) as usize;
            let stretch = ((project(p, along) - t_min) / bin) as usize;
            cells[stretch * rows + row.min(rows - 1)] += share;
        }
        let mut prefix = vec![0.0f64; bins * (rows + 1)];
        let mut column = vec![0.0f64; rows + 1];
        for stretch in 0..bins {
            let (from, to) = (stretch * rows, stretch * (rows + 1));
            for row in 0..rows {
                prefix[to + row + 1] = prefix[to + row] + cells[from + row];
            }
        }
        for row in 0..rows {
            let total: f64 = (0..bins).map(|s| cells[s * rows + row]).sum();
            column[row + 1] = column[row] + total;
        }
        let sum = |stretch: usize, low: usize, high: usize| {
            let base = stretch * (rows + 1);
            prefix[base + high] - prefix[base + low]
        };

        for &half in &ladder {
            if rows < 6 * half + 1 {
                continue;
            }
            let area = 2.0 * half as f64 * bin;
            let needed = min_strong as f64 * area * LINE_DENSITY_MIN;
            let mut row = 3 * half;
            while row + 3 * half <= rows {
                let rho = rho_min + row as f64;
                if column[row + half] - column[row - half] >= needed {
                    let is_line = |stretch: usize| -> Option<Stretch> {
                        let band = sum(stretch, row - half, row + half);
                        let flanks = sum(stretch, row + half, row + 3 * half)
                            + sum(stretch, row - 3 * half, row - half);
                        if band < LINE_WEAK_DENSITY_MIN * area || flanks > LINE_FLANK_RATIO * band {
                            return None;
                        }
                        let (t0, t1) = (
                            t_min + stretch as f64 * bin,
                            t_min + (stretch + 1) as f64 * bin,
                        );
                        let reach = 3.0 * half as f64;
                        let held = [(-reach, t0), (reach, t0), (-reach, t1), (reach, t1)]
                            .iter()
                            .all(|&(r, t)| {
                                inside([
                                    (rho + r) * normal[0] + t * along[0],
                                    (rho + r) * normal[1] + t * along[1],
                                ])
                            });
                        held.then_some(Stretch {
                            mass: band,
                            strong: band >= LINE_DENSITY_MIN * area,
                        })
                    };
                    if let Some(run) = longest_run(bins, max_gap, is_line) {
                        let span = run.last - run.first + 1;
                        let reach = span as f64 * bin;
                        let coverage = run.stretches as f64 / span as f64;
                        if run.stretches >= min_stretches
                            && run.strong >= min_strong
                            && reach >= LINE_MIN_ASPECT * 2.0 * half as f64
                            && coverage >= LINE_MIN_COVERAGE
                        {
                            let band = Band {
                                normal,
                                along,
                                rho,
                                half_width: half,
                                from_t: t_min + run.first as f64 * bin,
                                to_t: t_min + (run.last + 1) as f64 * bin,
                                stretches: run.stretches,
                                strong: run.strong,
                                mass: run.mass,
                                bin,
                                line: Vec::new(),
                            };
                            if best.as_ref().is_none_or(|held| band.beats(held)) {
                                let line = (run.first..=run.last)
                                    .map(|stretch| is_line(stretch).is_some())
                                    .collect();
                                best = Some(Band { line, ..band });
                            }
                        }
                    }
                }
                row += (half / 2).max(1);
            }
        }
    }
    best
}

/// The run with the most strong stretches, then the most stretches, gaps of up to `max_gap`
/// stretches bridged; the first such on a tie, as [`Band::beats`] ranks bands. `is_line` answers a
/// stretch's powder, and whether it is strong, when it is line.
fn longest_run(
    bins: usize,
    max_gap: usize,
    mut is_line: impl FnMut(usize) -> Option<Stretch>,
) -> Option<Run> {
    let mut best: Option<Run> = None;
    let mut current: Option<Run> = None;
    for stretch in 0..bins {
        let Some(Stretch { mass, strong }) = is_line(stretch) else {
            continue;
        };
        current = Some(match current {
            Some(run) if stretch - run.last - 1 <= max_gap => Run {
                last: stretch,
                stretches: run.stretches + 1,
                strong: run.strong + usize::from(strong),
                mass: run.mass + mass,
                ..run
            },
            ended => {
                if let Some(run) = ended {
                    if best.is_none_or(|held| run.beats(&held)) {
                        best = Some(run);
                    }
                }
                Run {
                    first: stretch,
                    last: stretch,
                    stretches: 1,
                    strong: usize::from(strong),
                    mass,
                }
            }
        });
    }
    if let Some(run) = current {
        if best.is_none_or(|held| run.beats(&held)) {
            best = Some(run);
        }
    }
    best
}

// --- Step 7: the refined line. -------------------------------------------------------------------

/// Step 7: the straight line through the middles of the run's line stretches, a point on it and its
/// direction. Each line stretch's middle is the mean offset of the powder in its band, weighted by
/// share, and the line is the least-squares fit of those middles' offsets along the band, each
/// stretch one vote. Fitted [`REFINE_PASSES`] times, each about the last pass's line.
///
/// **One vote a stretch, not a weight a pixel**: a principal axis of the band's powder was tried
/// first and tilted IMG_3021's line 5° off its two pieces, because one piece is a broad fan of
/// powder whose own long axis outweighed the line's. A band whose stretches hold no powder, which a
/// found band's never do, keeps its own middle and direction.
fn refine(density: &Density, band: &Band) -> ([f64; 2], [f64; 2]) {
    let points = density.points();
    let half = band.half_width as f64;
    let mut origin = band.point(0.0);
    let (mut normal, mut along) = (band.normal, band.along);
    for _ in 0..REFINE_PASSES {
        let mut middles = vec![(0.0, 0.0); band.line.len()];
        for &(p, share) in &points {
            let d = [p[0] - origin[0], p[1] - origin[1]];
            let offset = d[0] * normal[0] + d[1] * normal[1];
            if offset.abs() > half {
                continue;
            }
            let t = d[0] * along[0] + d[1] * along[1];
            let index = ((t - band.from_t) / band.bin).floor();
            if index < 0.0 || index >= band.line.len() as f64 || !band.line[index as usize] {
                continue;
            }
            let (mass, moment) = &mut middles[index as usize];
            *mass += share;
            *moment += share * offset;
        }
        // Least squares of offset on t, one vote a stretch that holds any powder.
        let votes: Vec<(f64, f64)> = middles
            .iter()
            .enumerate()
            .filter(|(_, (mass, _))| *mass > 0.0)
            .map(|(index, (mass, moment))| {
                (band.from_t + (index as f64 + 0.5) * band.bin, moment / mass)
            })
            .collect();
        if votes.len() < 2 {
            break;
        }
        let n = votes.len() as f64;
        let mean_t = votes.iter().map(|v| v.0).sum::<f64>() / n;
        let mean_r = votes.iter().map(|v| v.1).sum::<f64>() / n;
        let (mut tt, mut tr) = (0.0, 0.0);
        for (t, r) in &votes {
            tt += (t - mean_t) * (t - mean_t);
            tr += (t - mean_t) * (r - mean_r);
        }
        let slope = if tt > 0.0 { tr / tt } else { 0.0 };
        let intercept = mean_r - slope * mean_t;
        // The fitted line: offset `intercept + slope · t` from the old one, in the old frame.
        origin = [
            origin[0] + intercept * normal[0],
            origin[1] + intercept * normal[1],
        ];
        let length = (1.0 + slope * slope).sqrt();
        along = [
            (along[0] + slope * normal[0]) / length,
            (along[1] + slope * normal[1]) / length,
        ];
        normal = [-along[1], along[0]];
        // Keep the normal's sense, so the next pass's offsets keep theirs.
        if normal[0] * band.normal[0] + normal[1] * band.normal[1] < 0.0 {
            normal = [-normal[0], -normal[1]];
        }
    }
    (origin, along)
}

/// The weighted centroid and principal axis of the powder in the band, between the run's ends,
/// recomputed `REFINE_PASSES` times about the last pass's axis: step 6 as first built, kept
/// runnable as the rejected method ([`refine`]'s doc says why), and called by nothing.
#[allow(dead_code)]
fn refine_by_principal_axis(density: &Density, band: &Band) -> ([f64; 2], [f64; 2]) {
    let points = density.points();
    let half = band.half_width as f64;
    let mut centre = band.point((band.from_t + band.to_t) / 2.0);
    let mut axis = band.along;
    let half_length = (band.to_t - band.from_t) / 2.0;
    for _ in 0..REFINE_PASSES {
        let across = [-axis[1], axis[0]];
        let (mut weight, mut sum) = (0.0, [0.0, 0.0]);
        let mut held = Vec::new();
        for &(p, share) in &points {
            let d = [p[0] - centre[0], p[1] - centre[1]];
            let t = d[0] * axis[0] + d[1] * axis[1];
            let r = d[0] * across[0] + d[1] * across[1];
            if r.abs() <= half && t.abs() <= half_length {
                weight += share;
                sum[0] += share * p[0];
                sum[1] += share * p[1];
                held.push((p, share));
            }
        }
        if weight <= 0.0 {
            break;
        }
        let mean = [sum[0] / weight, sum[1] / weight];
        let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0);
        for (p, share) in held {
            let (dx, dy) = (p[0] - mean[0], p[1] - mean[1]);
            xx += share * dx * dx;
            xy += share * dx * dy;
            yy += share * dy * dy;
        }
        let theta = 0.5 * (2.0 * xy).atan2(xx - yy);
        let mut principal = [theta.cos(), theta.sin()];
        // Keep the band's sense along, so the run's ends stay in their order.
        if principal[0] * axis[0] + principal[1] * axis[1] < 0.0 {
            principal = [-principal[0], -principal[1]];
        }
        centre = mean;
        axis = principal;
    }
    (centre, axis)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(width: usize, height: usize, colour: [u8; 3]) -> Frame {
        Frame {
            width,
            height,
            rgb: colour.repeat(width * height),
        }
    }

    #[test]
    fn powder_is_bluer_than_the_photos_median_and_neither_dark_nor_saturated() {
        // The median pixel of tan grass: b − max(r, g) is −50.
        let (cool_floor, floor) = (-50 + POWDER_COOL_MIN, 0.8 * 130.0);
        assert!(is_powder([215, 222, 232], cool_floor, floor));
        assert!(
            !is_powder([200, 185, 150], cool_floor, floor),
            "a dry blade"
        );
        assert!(
            !is_powder([40, 60, 120], cool_floor, floor),
            "the can's blue"
        );
        assert!(!is_powder([70, 72, 80], cool_floor, floor), "a blue shadow");
        assert!(
            !is_powder([210, 225, 40], cool_floor, floor),
            "a yellow ball"
        );
        // The threshold is relative: the same pixel is no powder in a photo as blue as it.
        assert!(!is_powder([215, 222, 232], POWDER_COOL_MIN, floor));
    }

    #[test]
    fn the_median_of_a_histogram_is_its_lower_middle() {
        assert_eq!(histogram_median(&[0, 3, 0, 1]), 1);
        assert_eq!(histogram_median(&[1, 1, 1, 1]), 1);
        assert_eq!(histogram_median(&[0, 0, 5]), 2);
    }

    #[test]
    fn a_run_bridges_gaps_up_to_its_limit_and_the_longest_wins() {
        let line = |set: &'static [usize]| {
            move |s: usize| {
                set.contains(&s).then_some(Stretch {
                    mass: 1.0,
                    strong: s % 2 == 1,
                })
            }
        };
        let run = longest_run(20, 2, line(&[1, 2, 5, 6, 7, 12, 13])).unwrap();
        assert_eq!(
            (run.first, run.last, run.stretches, run.strong),
            (1, 7, 5, 3)
        );
        let run = longest_run(20, 1, line(&[1, 2, 5, 6, 7, 12, 13])).unwrap();
        assert_eq!((run.first, run.last, run.stretches), (5, 7, 3));
        assert!(longest_run(20, 3, line(&[])).is_none());
    }

    #[test]
    fn a_photo_too_small_or_with_no_powder_has_no_line() {
        assert_eq!(find_line(&flat(12, 400, [215, 222, 232])), None);
        assert_eq!(find_line(&flat(200, 150, [150, 135, 100])), None);
        let mut broken = flat(200, 150, [150, 135, 100]);
        broken.rgb.pop();
        assert_eq!(find_line(&broken), None);
    }

    #[test]
    fn a_quarter_turn_moves_the_photos_right_to_the_top() {
        // A line across the photo, its up end on the left: a quarter turn clockwise stands it up.
        let line = FoundLine {
            ends: [[10.0, 30.0], [90.0, 30.0]],
            width_px: 4.0,
        };
        assert_eq!(line.turn_deg(), 90.0);
        let mut photo = flat(100, 60, [0, 0, 0]);
        // The photo's top-left pixel is red.
        photo.rgb[..3].copy_from_slice(&[255, 0, 0]);
        let turned = recentre(&photo, &line, 1000);
        assert_eq!((turned.frame.width, turned.frame.height), (60, 100));
        // Turned clockwise, the photo's top-left corner is the turned photo's top-right.
        assert_eq!(turned.frame.pixel(59, 0), [255, 0, 0]);
        let [x, y] = turned.map.to_photo_px([59.5, 0.5]);
        assert!((x - 0.5).abs() < 1e-9 && (y - 0.5).abs() < 1e-9, "{x}, {y}");
    }

    #[test]
    fn a_large_photo_is_shrunk_to_fit_and_never_enlarged() {
        let line = FoundLine {
            ends: [[50.0, 0.0], [50.0, 100.0]],
            width_px: 4.0,
        };
        let photo = flat(100, 200, [90, 90, 90]);
        let small = recentre(&photo, &line, 50);
        assert_eq!((small.frame.width, small.frame.height), (25, 50));
        assert_eq!(small.frame.pixel(12, 25), [90, 90, 90]);
        let same = recentre(&photo, &line, 1000);
        assert_eq!((same.frame.width, same.frame.height), (100, 200));
        assert_eq!(
            same.frame, photo,
            "no turn and no scale is the photo itself"
        );
    }
}
