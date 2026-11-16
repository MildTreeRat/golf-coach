//! The divot on a fresh line: the soil by the line on the strip, where it starts and ends along the
//! target axis, and whether it is one divot whole. [M44 P20]
//!
//! # How a divot is found
//!
//! On the search strip (`strip.rs`), so the target axis is the strip's `x`, growing toward the
//! target, and the line runs down column [`super::STRIP_LINE_X_PX`]:
//!
//! 1. **Soil, as the side measured it.** Each strip pixel's luminance is smoothed over a box
//!    [`SOIL_SMOOTH_IN`] each way, about the 0.4 in block the side averaged (`side.rs`'s
//!    [`super::SOIL_BLOCK_IN`]), and a pixel is soil when that is at most the photo's own floor,
//!    [`super::SOIL_LUM_RATIO`] of its bright grass. One floor for the side and the divot, so a
//!    photo has one idea of soil.
//! 2. **Runs of soil by the line.** The 4-connected runs of at least
//!    [`super::SOIL_MIN_AREA_SQ_IN`], kept when they come within [`DIVOT_NEAR_IN`] of the line's
//!    axis beside the line's found length: a divot across the line, one starting a little after
//!    it, and a trough running up to it.
//! 3. **Its start and its end** are the first and last columns holding at least
//!    [`DIVOT_END_MIN_IN`] of it, so a single finger of dark grass reaching out of a divot's end
//!    does not stretch it. Each is placed on the divot's middle there, the mean row of its pixels in
//!    the first or last [`DIVOT_END_MIN_IN`] of columns, so a review draws it on the divot.
//! 4. **Clipped** when any of it touches a pixel off the photo, or the search strip's own edge: its
//!    true extent is not known, so neither end is measured short (rule 6).
//! 5. **Its end against grass.** A divot's back is shallow and ragged, often with bruised grass
//!    before it, but its front is where the club left the turf, and grass resumes there. So the
//!    band [`DIVOT_END_CLEAR_IN`] past a run's end, over its rows, may hold at most
//!    [`DIVOT_RUNS_ON_SHARE`] of **loose soil**, pixels at most [`LOOSE_SOIL_RATIO`] of the grass:
//!    lighter than the floor, darker than grass. A run whose end is not clear is a piece of a larger
//!    patch of turned soil, cut by the floor. Flooded through loose soil, it is clipped when that
//!    reaches the photo's edge or the strip's, and otherwise its end is the golfer's to place. P16's
//!    troughs are why: before this step, a piece of the trough by IMG_3014's fresh line read as a
//!    divot 1.6 to 6.55 in after it, and IMG_3019's as one 1.7 to 4.3 in after it.
//!
//! # On a fresh line ([`on_a_fresh_line`])
//!
//! A line's first photo (no last strip, `previous: None`) holds the one divot its first swing made,
//! the tape's rule for a fresh label (`tape::mark`'s `on_a_fresh_label`): one run whole is the
//! divot, one clipped is `divot_clipped`, none is `no_new_divot`, and two or more are the golfer's
//! pick, since which of them is new is not the photo's to say. So is one whose end is not clear and
//! whose loose soil stays in the photo (step 5). A run is never split into two divots, and two runs
//! are never joined into one.
//!
//! # What it approximates, and what it cannot tell
//!
//! A divot is the soil a club turned. Soil the photo shows that no club turned since the line was
//! sprayed reads the same: an old trough the line was sprayed at the end of is soil by the line,
//! and on a line's first photo it is the divot. P16's fresh lines sprayed at a trough's end are
//! `divot_clipped` here (IMG_3011, IMG_3014), the trough running out of the photo, or a pick
//! (IMG_3019), where the photo's truth is "no divot yet". A refusal is not a wrong reading (C20),
//! and only the sequence (P21) can say that the trough is old. Dark grass in a hollow, darker than
//! the floor over a square inch beside the line, would be a divot too. Every tunable was set at P20
//! on P16's 12 photos and the synthetic scenes (`tests/powder_divot.rs`), and names its bracket as
//! `line.rs`'s do.

use super::strip::SearchStrip;
use super::{
    SOIL_LUM_RATIO, SOIL_MIN_AREA_SQ_IN, STRIP_LINE_X_PX, STRIP_PX_PER_IN, STRIP_WIDTH_PX,
};
use crate::component::components_with_pixels;
use crate::frame::{luminance, Rect};
use crate::mask::Mask;

/// The half-width of the box a strip pixel's luminance is smoothed over before it is called soil,
/// inches: a box 0.45 in square at the strip's 20 px an inch, about `side.rs`'s 0.4 in block, so
/// the floor that block set means the same here. Bracket `(0.15, 0.25]`: at 0.15 IMG_3023's divot
/// breaks into two runs and is a pick, and at 0.25 IMG_2999's end comes in 0.25 in. Each step is a
/// strip pixel, so the bracket is narrow by construction.
pub const SOIL_SMOOTH_IN: f64 = 0.2;

/// How near the line's axis a run of soil must come to be by the line, inches: `side.rs`'s own
/// [`super::SIDE_NEAR_IN`], for the same reasons (IMG_3023's divot starts after its line, and a
/// trough stops short of a fresh one). Bracket `[2, 4)`: at 4 a patch of IMG_2999's dark grass is
/// by the line too, and the photo is a pick. Provisional, P20's.
pub const DIVOT_NEAR_IN: f64 = 3.0;

/// How much of a run a column must hold to be its start or its end, inches down the column. A
/// divot's ends are ragged, and a lone finger of dark grass reaching out of one is narrower than
/// this. Swept at 0.15 and 0.5, every answer held: the ends move by 0.1 to 0.2 in (IMG_3023 reads
/// 1.8 to 5.3 at 0.5). Bracket `[0.15, 0.5]`. Provisional, P20's.
pub const DIVOT_END_MIN_IN: f64 = 0.3;

/// The most a strip pixel's smoothed luminance may be and still be **loose soil**, as a share of the
/// photo's bright grass (the reference [`super::SOIL_LUM_RATIO`] is a share of): turned soil with
/// dead grass through it, lighter than a divot's core and darker than grass, whose median block is
/// 0.80 to 0.86 of it on P16's photos. It is never a divot by itself; it only says whether a divot's
/// soil runs on past its end (step 5). Bracket `[0.65, 0.75]`, both readings held: at 0.65
/// IMG_3017's loose soil no longer floods to the photo's edge (a pick, not `divot_clipped`), and at
/// 0.75 IMG_3019's does (`divot_clipped`, not a pick). Provisional, P20's.
pub const LOOSE_SOIL_RATIO: f64 = 0.7;

/// How far past a divot's end its end must be clear of loose soil, inches (step 5). Swept at 0.5
/// and 1.5, every answer held. Provisional, P20's.
pub const DIVOT_END_CLEAR_IN: f64 = 1.0;

/// The most of the band [`DIVOT_END_CLEAR_IN`] past a run's end, over its rows, that may be loose
/// soil for the end to be clear (step 5). On P16's photos at [`LOOSE_SOIL_RATIO`] 0.7, the two
/// divots in grass are 0.04 and 0.13 and the trough's runs 0.58 to 0.85. Swept at 0.15 and 0.55,
/// every answer held: bracket `[0.15, 0.55]`. Provisional, P20's.
pub const DIVOT_RUNS_ON_SHARE: f64 = 0.35;

/// One run of soil by the line, on the search strip. [M44 P20]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoilRun {
    /// Its start on its middle, in the search strip's pixels: its end away from the target.
    pub start_px: [f64; 2],
    /// Its end on its middle, toward the target.
    pub end_px: [f64; 2],
    /// The first and one past the last row it covers.
    pub rows: [f64; 2],
    /// Its area, square inches at the ball.
    pub area_sq_in: f64,
    /// It touches the photo's edge or the search strip's (step 4), or its soil runs on past its end
    /// and out to one through loose soil (step 5).
    pub clipped: bool,
    /// Its end is against grass: no more than [`DIVOT_RUNS_ON_SHARE`] of the band
    /// [`DIVOT_END_CLEAR_IN`] past it is loose soil (step 5).
    pub end_clear: bool,
}

impl SoilRun {
    /// Its start, inches from the line, `+` after it.
    pub fn start_in(&self) -> f64 {
        (self.start_px[0] - STRIP_LINE_X_PX) / STRIP_PX_PER_IN
    }

    /// Its end, inches from the line, `+` after it.
    pub fn end_in(&self) -> f64 {
        (self.end_px[0] - STRIP_LINE_X_PX) / STRIP_PX_PER_IN
    }

    /// The row through its middle, which the strip is centred on.
    pub fn middle_row(&self) -> f64 {
        (self.rows[0] + self.rows[1]) / 2.0
    }
}

/// Every run of soil by the line on `search`, at the photo's soil `floor`, in the order a row-major
/// scan meets them (the module doc's steps). [M44 P20]
pub fn soil_runs(search: &SearchStrip, floor: f64) -> Vec<SoilRun> {
    SoilMap::of(search, floor).map_or_else(Vec::new, |map| {
        runs_with_pixels(search, &map)
            .into_iter()
            .map(|(run, _)| run)
            .collect()
    })
}

/// A search strip's soil, step 1: each pixel's smoothed luminance, and the two levels it is held
/// to. What the diff (`diff.rs`) reads a run's pixels against, so a run is found once. [M44 P21]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct SoilMap {
    /// Each pixel's luminance, smoothed over [`SOIL_SMOOTH_IN`] each way on the photo's pixels;
    /// infinite where none of the box is on the photo.
    pub(super) smoothed: Vec<f64>,
    /// The photo's soil floor: a pixel at most this is soil.
    pub(super) floor: f64,
    /// The loose-soil level, [`LOOSE_SOIL_RATIO`] of the grass: step 5's.
    pub(super) loose: f64,
}

impl SoilMap {
    /// The map of `search` at the photo's soil `floor`, or `None` when the search strip is not the
    /// strip's width or holds no rows.
    pub(super) fn of(search: &SearchStrip, floor: f64) -> Option<SoilMap> {
        let (width, height) = (search.frame.width, search.frame.height);
        if width != STRIP_WIDTH_PX || search.on_photo.len() != width * height || height == 0 {
            return None;
        }
        let radius = (SOIL_SMOOTH_IN * STRIP_PX_PER_IN).round() as usize;
        let lum: Vec<f64> = (0..width * height)
            .map(|index| luminance(search.frame.pixel(index % width, index / width)))
            .collect();
        Some(SoilMap {
            smoothed: box_mean(&lum, &search.on_photo, width, height, radius),
            floor,
            loose: floor / SOIL_LUM_RATIO * LOOSE_SOIL_RATIO,
        })
    }
}

/// [`soil_runs`] with each run's pixels, indices into the search strip. [M44 P21]
pub(super) fn runs_with_pixels(search: &SearchStrip, map: &SoilMap) -> Vec<(SoilRun, Vec<usize>)> {
    let (width, height) = (search.frame.width, search.frame.height);
    let mask = Mask {
        rect: Rect {
            x0: 0,
            y0: 0,
            x1: width,
            y1: height,
        },
        bits: map
            .smoothed
            .iter()
            .zip(&search.on_photo)
            .map(|(&value, &on)| on && value <= map.floor)
            .collect(),
    };
    let px_sq_in = 1.0 / (STRIP_PX_PER_IN * STRIP_PX_PER_IN);
    let min_area = (SOIL_MIN_AREA_SQ_IN / px_sq_in).ceil().max(1.0) as usize;
    let near = DIVOT_NEAR_IN * STRIP_PX_PER_IN;
    let [first_row, last_row] = search.line_rows;
    let mut runs = Vec::new();
    for (_, pixels) in components_with_pixels(&mask, min_area) {
        let by_line = pixels.iter().any(|&index| {
            let (x, y) = ((index % width) as f64 + 0.5, (index / width) as f64 + 0.5);
            (x - STRIP_LINE_X_PX).abs() <= near && y >= first_row && y <= last_row
        });
        if by_line {
            runs.push((run_of(&pixels, search, map, None), pixels));
        }
    }
    runs
}

/// Steps 3 to 5 for one run's pixels. Step 5's flood may not pass a pixel `blocked` holds: the
/// diff blocks the soil the line's last strip already showed, so that a new divot running on into
/// an old trough is not cut by the photo's edge where only the trough is (`diff.rs`). [M44 P20;
/// `blocked` P21]
pub(super) fn run_of(
    pixels: &[usize],
    search: &SearchStrip,
    map: &SoilMap,
    blocked: Option<&[bool]>,
) -> SoilRun {
    let width = search.frame.width;
    let (smoothed, loose) = (&map.smoothed, map.loose);
    let end_min = ((DIVOT_END_MIN_IN * STRIP_PX_PER_IN).round() as usize).max(1);
    let mut columns = vec![0usize; width];
    let (mut top, mut bottom) = (usize::MAX, 0);
    let mut clipped = false;
    for &index in pixels {
        let (x, y) = (index % width, index / width);
        columns[x] += 1;
        top = top.min(y);
        bottom = bottom.max(y + 1);
        clipped |= at_an_edge(search, index);
    }
    let held = |count: &usize| *count >= end_min;
    let first = columns.iter().position(held).unwrap_or_else(|| {
        // A run thinner than an end everywhere: its extremes.
        columns.iter().position(|&count| count > 0).unwrap_or(0)
    });
    let last = columns
        .iter()
        .rposition(held)
        .unwrap_or_else(|| columns.iter().rposition(|&count| count > 0).unwrap_or(0));
    // The mean row of its pixels within `end_min` columns of `edge`, inward.
    let middle_at = |from: usize, to: usize| {
        let (mut sum, mut n) = (0.0, 0usize);
        for &index in pixels {
            let x = index % width;
            if x >= from && x <= to {
                sum += (index / width) as f64 + 0.5;
                n += 1;
            }
        }
        if n == 0 {
            (top + bottom) as f64 / 2.0
        } else {
            sum / n as f64
        }
    };
    let span = end_min - 1;
    // Step 5: the band past its end, over its rows.
    let clear = (DIVOT_END_CLEAR_IN * STRIP_PX_PER_IN).round() as usize;
    let (mut held, mut soil) = (0usize, 0usize);
    for y in top..bottom {
        for x in (last + 1)..(last + 1 + clear).min(width) {
            let index = y * width + x;
            if search.on_photo[index] {
                held += 1;
                soil += usize::from(smoothed[index] <= loose);
            }
        }
    }
    let end_clear = held > 0 && soil as f64 <= DIVOT_RUNS_ON_SHARE * held as f64;
    if !end_clear && !clipped {
        clipped = runs_out(pixels, search, smoothed, loose, blocked);
    }
    SoilRun {
        start_px: [first as f64, middle_at(first, first + span)],
        end_px: [
            (last + 1) as f64,
            middle_at(last.saturating_sub(span), last),
        ],
        rows: [top as f64, bottom as f64],
        area_sq_in: pixels.len() as f64 / (STRIP_PX_PER_IN * STRIP_PX_PER_IN),
        clipped,
        end_clear,
    }
}

/// Whether a pixel is on the search strip's border or beside a pixel off the photo (step 4).
fn at_an_edge(search: &SearchStrip, index: usize) -> bool {
    let (width, height) = (search.frame.width, search.frame.height);
    let (x, y) = (index % width, index / width);
    let off = |at: usize| !search.on_photo[at];
    x == 0
        || y == 0
        || x + 1 == width
        || y + 1 == height
        || off(index - 1)
        || off(index + 1)
        || off(index - width)
        || off(index + width)
}

/// Whether the loose soil a run lies in reaches the photo's edge or the strip's: a flood from the
/// run through every pixel at most `loose` that `blocked` does not hold (step 5).
fn runs_out(
    pixels: &[usize],
    search: &SearchStrip,
    smoothed: &[f64],
    loose: f64,
    blocked: Option<&[bool]>,
) -> bool {
    let (width, height) = (search.frame.width, search.frame.height);
    let mut seen = vec![false; width * height];
    let mut stack: Vec<usize> = pixels.to_vec();
    for &index in pixels {
        seen[index] = true;
    }
    while let Some(index) = stack.pop() {
        if at_an_edge(search, index) {
            return true;
        }
        let (x, y) = (index % width, index / width);
        let neighbours = [
            (x > 0).then(|| index - 1),
            (x + 1 < width).then(|| index + 1),
            (y > 0).then(|| index - width),
            (y + 1 < height).then(|| index + width),
        ];
        for next in neighbours.into_iter().flatten() {
            let open = blocked.is_none_or(|blocked| !blocked[next]);
            if !seen[next] && open && search.on_photo[next] && smoothed[next] <= loose {
                seen[next] = true;
                stack.push(next);
            }
        }
    }
    false
}

/// What a line's first photo holds (the module doc's rule). [M44 P20]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fresh {
    /// One run of soil by the line, whole: the divot.
    Divot(SoilRun),
    /// One run, cut by the photo's edge or the strip's, or running on into loose soil that is.
    Clipped(SoilRun),
    /// No soil by the line.
    NoDivot,
    /// Two or more runs, or one whose soil runs on past its end within the photo: where the new
    /// divot is, or where it ends, is the golfer's to say.
    Pick,
}

/// The fresh-line rule over a photo's runs of soil by the line. [M44 P20]
pub fn on_a_fresh_line(runs: &[SoilRun]) -> Fresh {
    match runs {
        [] => Fresh::NoDivot,
        [one] if one.clipped => Fresh::Clipped(*one),
        [one] if !one.end_clear => Fresh::Pick,
        [one] => Fresh::Divot(*one),
        _ => Fresh::Pick,
    }
}

/// Each pixel's mean over the on-photo pixels of the `(2r + 1)²` box round it, by running sums
/// along rows then columns. A pixel with none on the photo is left at infinity, which no floor
/// passes.
pub(super) fn box_mean(
    values: &[f64],
    on: &[bool],
    width: usize,
    height: usize,
    radius: usize,
) -> Vec<f64> {
    let weighted: Vec<f64> = values
        .iter()
        .zip(on)
        .map(|(&value, &on)| if on { value } else { 0.0 })
        .collect();
    let counts: Vec<f64> = on.iter().map(|&on| f64::from(u8::from(on))).collect();
    let sum = box_sum(&weighted, width, height, radius);
    let n = box_sum(&counts, width, height, radius);
    sum.iter()
        .zip(&n)
        .map(|(&sum, &n)| if n > 0.0 { sum / n } else { f64::INFINITY })
        .collect()
}

/// Each pixel's sum over the `(2r + 1)²` box round it, clipped at the edges.
pub(super) fn box_sum(values: &[f64], width: usize, height: usize, radius: usize) -> Vec<f64> {
    let mut rows = vec![0.0; values.len()];
    for y in 0..height {
        let row = &values[y * width..(y + 1) * width];
        let mut prefix = vec![0.0; width + 1];
        for x in 0..width {
            prefix[x + 1] = prefix[x] + row[x];
        }
        for x in 0..width {
            let (from, to) = (x.saturating_sub(radius), (x + radius + 1).min(width));
            rows[y * width + x] = prefix[to] - prefix[from];
        }
    }
    let mut out = vec![0.0; values.len()];
    let mut prefix = vec![0.0; height + 1];
    for x in 0..width {
        for y in 0..height {
            prefix[y + 1] = prefix[y] + rows[y * width + x];
        }
        for y in 0..height {
            let (from, to) = (y.saturating_sub(radius), (y + radius + 1).min(height));
            out[y * width + x] = prefix[to] - prefix[from];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(clipped: bool) -> SoilRun {
        SoilRun {
            start_px: [140.0, 50.0],
            end_px: [240.0, 52.0],
            rows: [30.0, 70.0],
            area_sq_in: 6.0,
            clipped,
            end_clear: true,
        }
    }

    #[test]
    fn a_runs_inches_are_from_the_line_and_plus_after_it() {
        let one = run(false);
        assert_eq!(one.start_in(), -1.0);
        assert_eq!(one.end_in(), 4.0);
        assert_eq!(one.middle_row(), 50.0);
    }

    #[test]
    fn the_fresh_line_rule_reads_one_whole_run_and_nothing_else() {
        assert_eq!(on_a_fresh_line(&[]), Fresh::NoDivot);
        assert_eq!(on_a_fresh_line(&[run(false)]), Fresh::Divot(run(false)));
        assert_eq!(on_a_fresh_line(&[run(true)]), Fresh::Clipped(run(true)));
        assert_eq!(on_a_fresh_line(&[run(false), run(false)]), Fresh::Pick);
        assert_eq!(on_a_fresh_line(&[run(true), run(false)]), Fresh::Pick);
        let runs_on = SoilRun {
            end_clear: false,
            ..run(false)
        };
        assert_eq!(on_a_fresh_line(&[runs_on]), Fresh::Pick);
        let runs_out = SoilRun {
            end_clear: false,
            ..run(true)
        };
        assert_eq!(on_a_fresh_line(&[runs_out]), Fresh::Clipped(runs_out));
    }

    #[test]
    fn a_box_mean_counts_only_the_photos_pixels() {
        // A 3 × 1 row: 10, 20 and a pixel off the photo.
        let mean = box_mean(&[10.0, 20.0, 99.0], &[true, true, false], 3, 1, 1);
        assert_eq!(mean, vec![15.0, 15.0, 20.0]);
        let none = box_mean(&[5.0], &[false], 1, 1, 1);
        assert!(none[0].is_infinite());
    }
}
