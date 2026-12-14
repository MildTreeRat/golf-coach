//! The three-beep cycle Record plays. [M51 P1, P2]
//!
//! **Not a port of `tempo_trainer.py`.** That module builds two patterns, a grid and a cue, and fits
//! a pace to one swing. The phone plays one cycle (D3) and the grid stays where it is (the plan's
//! non-goals). What is carried across is the refusal: a metronome with no tour row to read would
//! tick at a tempo somebody invented, and a golfer would practice to it (ADR-010 §2). There is no
//! fallback duration and no fallback ratio.
//!
//! # The cycle
//!
//! Three beeps, then silence, then the same three again. The start beep is at 0. The top beep is one
//! backswing later. The contact beep is one downswing after that. The silence after contact is
//! [`PAUSE_MS`], and pace does not touch it: Slower and Faster change the swing, not the wait
//! between swings (D3, D7).
//!
//! Generic takes both halves from the `all/all/all` row of `backswing_ms` and `downswing_ms`, the
//! `p50` only (D4). A sex or a view stratum is a different median — the file's male downswing is not
//! the all-row's — so the three axes are written out rather than left to a default. The milliseconds
//! are the distribution's. Nothing in this module writes one down.
//!
//! # Pace is one multiply, and the downswing has to stay a downswing
//!
//! [`paced_schedule`] is the only place a gap is scaled, so a later pattern cannot scale twice.
//! The factor is [`PACE_PER_STEP`] raised to `steps`. A positive count is Slower: `1.05` is five
//! percent more time, so the gaps get longer. A negative count is Faster. The shape stays, because
//! both gaps take the same factor (D7).
//!
//! After that multiply, the downswing in seconds has to sit inside [`POSSIBLE_DOWNSWING_S`], the
//! same inclusive edges [`crate::phases::select_swing`] uses. A step that would leave the window is
//! [`None`] — the tap did nothing, and the caller keeps the count it had. The schedule is not
//! clamped to the edge. Clamping would hand back a pattern for a count the golfer did not ask for.
//!
//! # Yours is one downswing, times the tour ratio
//!
//! [`yours`] takes the samples the caller already lifted off the golfer's swings. There is no path
//! and no corpus here: reading the disk is the facade's job, and a second filter beside this one
//! would be the copy the rule refuses. A sample counts when it is not stale, not outdated, and its
//! milliseconds fall inside [`POSSIBLE_DOWNSWING_S`] — divide by 1000, edges included, the same
//! comparison [`paced_schedule`] makes. Anything else is skipped. It is not a zero.
//!
//! How many of those are left decides which downswing. The floor is
//! [`minimum_n`]`("tempo_ratio", Center)`, read on each call. It is the tempo instrument's floor:
//! `downswing_ms` has no override and would answer the default center, which is a different claim.
//! Below the floor, one measurement is the honest answer, the latest [`Timestamp`].
//! [`Iterator::max_by_key`] keeps the last sample when two instants tie, so the order the caller
//! passes decides the tie. At the floor and above it, the downswing is the mean. A floor opens the
//! claim and a larger count is still that claim — `n >= floor`, the comparison
//! [`crate::baseline::refuse`] already uses — and the mean is [`crate::stats::mean_and_sd`]'s, the
//! compensated one a baseline's center already uses, over the usable samples in the order given.
//!
//! The backswing is that downswing times the tour ratio. The ratio is [`tour_medians`]'s backswing
//! divided by its downswing, read here and not stored. [`paced_schedule`] then scales both gaps;
//! this function does not scale again. No usable sample means Yours does not exist. No tour row
//! means no pattern at all, and whether the choice exists stays a question about the samples.

use contracts::baseline::{minimum_n, BaselineClaim};
use contracts::Timestamp;

use crate::benchmarks::distributions::{load_distribution, Distribution};
use crate::phases::POSSIBLE_DOWNSWING_S;
use crate::stats::mean_and_sd;

/// Silence after contact, before the next start beep. Pace does not scale it (D3).
pub const PAUSE_MS: f64 = 3000.0;

/// One tap of Slower multiplies both gaps by this. Faster is a negative exponent (D7).
pub const PACE_PER_STEP: f64 = 1.05;

const BACKSWING_MS: &str = "backswing_ms";
const DOWNSWING_MS: &str = "downswing_ms";
const ANY: &str = "all";

/// The distribution's unit. [`POSSIBLE_DOWNSWING_S`] is seconds, and the rows are milliseconds.
const MS_PER_S: f64 = 1000.0;

/// One cycle: three beeps, then silence. Times are milliseconds from the start beep.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeepSchedule {
    /// The start beep. Always 0: the cycle is measured from it.
    pub start_ms: f64,
    /// The top beep, one backswing after the start.
    pub top_ms: f64,
    /// The contact beep, one downswing after the top.
    pub contact_ms: f64,
    /// Silence after contact. Not scaled by pace.
    pub pause_ms: f64,
}

/// The generic tour cycle at `steps` of pace.
///
/// `None` when either `all/all/all` row is missing, either median is not a positive finite
/// duration, or the scaled downswing leaves [`POSSIBLE_DOWNSWING_S`]. No disk and no golfer: the
/// rows are the embedded file.
pub fn generic_schedule(steps: i32) -> Option<BeepSchedule> {
    let (backswing_ms, downswing_ms) = tour_medians()?;
    paced_schedule(backswing_ms, downswing_ms, steps)
}

/// `(backswing p50, downswing p50)` of the `all/all/all` rows, in milliseconds.
///
/// `None` when either row is missing or either median is not a positive finite duration. The ratio
/// a personal pattern multiplies by is `backswing / downswing` from this pair, read here rather
/// than stored.
pub fn tour_medians() -> Option<(f64, f64)> {
    medians_of(
        load_distribution(BACKSWING_MS, ANY, ANY, ANY),
        load_distribution(DOWNSWING_MS, ANY, ANY, ANY),
    )
}

/// [`tour_medians`] over rows the caller holds, so a missing row is the same `None` as a row the
/// file does not have. A `p50` that is not a positive finite duration is missing too: the mean is
/// not a substitute.
pub fn medians_of(
    backswing: Option<&Distribution>,
    downswing: Option<&Distribution>,
) -> Option<(f64, f64)> {
    let backswing_ms = backswing?.p50;
    let downswing_ms = downswing?.p50;
    if is_duration(backswing_ms) && is_duration(downswing_ms) {
        Some((backswing_ms, downswing_ms))
    } else {
        None
    }
}

/// Both gaps times `1.05` raised to `steps`. The only place a gap is scaled.
///
/// `None` when either duration is not positive and finite, when the scaled gaps are not finite, or
/// when the scaled downswing in seconds sits outside [`POSSIBLE_DOWNSWING_S`]. The edges are
/// inclusive, as [`crate::phases::select_swing`]'s reading of that window is. A refused step is
/// `None`, not the schedule of the last step that fitted.
pub fn paced_schedule(backswing_ms: f64, downswing_ms: f64, steps: i32) -> Option<BeepSchedule> {
    if !is_duration(backswing_ms) || !is_duration(downswing_ms) {
        return None;
    }
    let pace = PACE_PER_STEP.powi(steps);
    let backswing = backswing_ms * pace;
    let downswing = downswing_ms * pace;
    if !backswing.is_finite() || !downswing.is_finite() {
        return None;
    }
    let seconds = downswing / MS_PER_S;
    let (low, high) = POSSIBLE_DOWNSWING_S;
    if !(low <= seconds && seconds <= high) {
        return None;
    }
    Some(BeepSchedule {
        start_ms: 0.0,
        top_ms: backswing,
        contact_ms: backswing + downswing,
        pause_ms: PAUSE_MS,
    })
}

/// One measured `downswing_ms` the caller lifted off a swing. Milliseconds, the unit that
/// measurement stores. `stale` and `outdated` are the swing's, so the skip lives here rather than
/// in a second pass over the corpus.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DownswingSample {
    pub downswing_ms: f64,
    pub captured_at: Timestamp,
    pub stale: bool,
    pub outdated: bool,
}

/// Whether Yours can be offered, and the cycle when this pace can play it.
///
/// `exists` is the golfer's: at least one usable sample (D6). A pace step that leaves the window
/// does not clear it, and neither does a missing tour row. `schedule` is what to play. `None`
/// means play nothing — Yours does not exist, the tour row is missing, or this step was refused.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Yours {
    pub exists: bool,
    pub schedule: Option<BeepSchedule>,
}

/// The personal cycle at `steps` of pace.
///
/// The tour ratio comes from [`tour_medians`]. `None` there is no pattern at all: `exists` still
/// answers the samples, and `schedule` is [`None`].
pub fn yours(samples: &[DownswingSample], steps: i32) -> Yours {
    yours_from(samples, tour_medians(), steps)
}

/// [`yours`] over a median pair the caller holds, so a missing row is the same `None` as a row the
/// file does not have. `(backswing p50, downswing p50)`, in milliseconds. The ratio is the first
/// divided by the second. A pair that is not two positive finite durations is a missing row too.
pub fn yours_from(samples: &[DownswingSample], medians: Option<(f64, f64)>, steps: i32) -> Yours {
    let usable: Vec<&DownswingSample> = samples.iter().filter(|sample| counts(sample)).collect();
    if usable.is_empty() {
        return Yours {
            exists: false,
            schedule: None,
        };
    }
    let Some((tour_back_ms, tour_down_ms)) =
        medians.filter(|&(back, down)| is_duration(back) && is_duration(down))
    else {
        return Yours {
            exists: true,
            schedule: None,
        };
    };
    let downswing_ms = chosen_downswing(&usable);
    let backswing_ms = downswing_ms * (tour_back_ms / tour_down_ms);
    Yours {
        exists: true,
        schedule: paced_schedule(backswing_ms, downswing_ms, steps),
    }
}

/// Inside the window, and not a swing the corpus has already set aside.
fn counts(sample: &DownswingSample) -> bool {
    if sample.stale || sample.outdated {
        return false;
    }
    let seconds = sample.downswing_ms / MS_PER_S;
    let (low, high) = POSSIBLE_DOWNSWING_S;
    low <= seconds && seconds <= high
}

/// The latest measurement below the tempo center floor, and the mean once the floor is met.
fn chosen_downswing(usable: &[&DownswingSample]) -> f64 {
    let floor = minimum_n("tempo_ratio", BaselineClaim::Center);
    let n = i64::try_from(usable.len()).unwrap_or(i64::MAX);
    if n >= floor {
        let values: Vec<f64> = usable.iter().map(|sample| sample.downswing_ms).collect();
        // Usable is non-empty. `mean_and_sd` refuses only an empty slice.
        mean_and_sd(&values).expect("a counted sample has a mean").0
    } else {
        // Last of a tied instant: `max_by_key` keeps the later element, which is the later swing
        // when the caller passed corpus order.
        usable
            .iter()
            .max_by_key(|sample| sample.captured_at)
            .expect("a counted sample has a latest instant")
            .downswing_ms
    }
}

/// A duration a metronome can play: positive and finite. Zero collapses two beeps onto one instant,
/// and a negative gap plays a beep before the cycle starts.
fn is_duration(ms: f64) -> bool {
    ms.is_finite() && ms > 0.0
}
