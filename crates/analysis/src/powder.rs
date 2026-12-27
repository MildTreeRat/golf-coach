//! The low-point drill judged: which strikes started inside a window, which were ball first, the
//! estimated low point, the level a baseline starts the ladder at, and the step a block of ten earns.
//! [M44 P8]
//!
//! **No Python twin, and none is coming**, for [`crate::drill`]'s reason: the drill was designed after
//! the pivot (ADR-034), and frozen Python never gains it (ADR-035 clause 4). Nothing records an oracle
//! for it, so the tests hold each rule to the M44 plan's calls (C5, C6, C7 and C9) and ADR-038 clauses
//! 4, 6, 7 and 8 rather than to recorded answers.
//!
//! # Judged here, stored nowhere
//!
//! `contracts::powder`'s [`PowderStrike`] keeps the divot's start and end and the window it was hit
//! against, and **never whether it was inside, whether it was ball first or where its low point was**
//! (ADR-038 clause 4), because a stored verdict could disagree with its own numbers. All three are
//! derived here each time they are asked, as the tape's [`crate::drill::inside`] is.
//!
//! # `None` is "cannot say", and a declaration is a miss but not a fact about the ground
//!
//! A strike that was not read has no divot and does not count (C6), so every function here answers
//! `None` for it: it is neither inside nor out, neither fat nor ball first. A strike **declared with
//! no divot** (C7, D13) has no divot either, and the two judgments part over it:
//!
//! - [`inside`] answers `Some(false)` at every window, because D13 says such a strike counts as a miss.
//!   That is the plan's rule, not a reading, and it is the tape's for a strike declared off the tape.
//! - [`ball_first`] and [`low_point_estimate`] answer `None`, because they are facts about where the
//!   club met the ground and a declaration says only that it took no turf. A thin strike can follow a
//!   club that bounced off the ground before the ball, so "no divot" is not "ball first", and saying
//!   either would be a guess (ADR-010 §2).
//!
//! Each function is a `match` on the source with no wildcard, so a source added to [`PowderSource`] is
//! a compile error here until someone decides how it is judged.
//!
//! # The ladder judges the start, never the estimate
//!
//! A window is *the divot starts between the line and W inches after it* (C5): inside is `0 ≤
//! divot_start_in ≤ W`, and reads the start alone (ADR-038 clause 6), so no level moves on a number
//! that was estimated rather than read. **Every edge is inclusive**, as the tape's are: a start on the
//! line is inside, and so is one exactly W after it. A start before the line, a fat strike, is
//! negative and outside every window, because every window starts at the line.
//!
//! [`ball_first`] is the same edge with no far end, `divot_start_in ≥ 0`, so **a strike inside any
//! window is ball first**, and the one fact cannot contradict the other on a view. A start on the line
//! is ball first: the ball sits on the line (D4), so the club met the ground no earlier than the ball.
//!
//! # The low point is an estimate, and named as one
//!
//! [`low_point_estimate`] is the divot's middle, `(divot_start_in + divot_end_in) / 2` (C9, D6): the
//! user's choice, provisional, and P29 says whether it reads as sense. Its name says what it is, and
//! foot powder's sight says the same (`LowPointMethod::FootPowder.sees().low_point` is
//! `Sight::Estimated`), so a view can take the word "estimated" from the method rather than from this
//! module. A `GroundContact` built from a strike takes this as its `low_point_in`.
//!
//! # The ladder: the shared rhythm over one table
//!
//! [`start_level`] and [`judge_block`] are [`crate::drill`]'s [`start_level_by`] and [`judge_block_by`]
//! over [`WINDOWS_IN`] and [`inside`] (ADR-038 clause 8, the plan's C2 and C6), and so refuse and step
//! as the tape's do: a block or a baseline is exactly [`BLOCK_SIZE`](contracts::drill::BLOCK_SIZE)
//! counted strikes, 7 or more inside moves in, 3 or fewer moves out, and a move off either end of the
//! table stays and says so. **One table for every category the drill offers** (C5), so the category
//! only gates: a club `contracts::powder::offers` says no to (the driver and the putter, D9) is refused
//! here, by category, before the shared code is asked, as the tape refuses a category with no ladder
//! first. A level past the table is the shared code's refusal, which names the level.
//!
//! A baseline whose widest window holds fewer than
//! [`BASELINE_HOLDS`](contracts::drill::BASELINE_HOLDS) answers `None`, as the tape's does, and the
//! club starts at the widest by [`crate::drill::level_or_widest`] (ADR-038 clause 8). The tape keeps
//! that `None` because it is C13's differential trigger. The powder drill has no such stage (D14), so
//! nothing here reads it, and the `None` stays so that a view can say the baseline held fewer than the
//! widest window needs rather than reporting the widest as a level the divots earned.
//!
//! **A block is judged at its level's window in today's table**, not at the windows its strikes
//! stored, as the tape's is judged at its table's radius. A strike's [`PowderStrike::window_in`] is the
//! record of what the golfer was shown, so a strike's own card reads `inside(strike, window)` with it.
//! The two agree until the table is revised, and a revision says how stored levels move (the table's
//! doc in `contracts::powder`).
//!
//! **Not here** (D14): no pattern, no suggestion, and no recentre or differential stage. So
//! [`BlockResult::at_widest_out`] is set for a powder block as for a tape one, and means nothing here.
//!
//! # The low-point spread is a comparison's number, not a pattern
//!
//! [`low_point_spread`] is the median distance of each estimated low point from their mean, the
//! one-axis analogue of the tape's [`crate::drill::pattern`] spread (M55 D9). It is taken over every
//! divot it is given, not a last-20 window: the powder drill has no pattern, and the progress
//! diagram draws every divot in a named window. `None` below [`RATE_MINIMUM_N`] divots, never an
//! estimate of a spread (ADR-010 §2). A strike with no divot, declared or not read, has no low
//! point and is left out. The ladder still judges the start, never this number.

use contracts::intent::ClubCategory;
use contracts::powder::{offers, window_in, PowderSource, PowderStrike, WINDOWS_IN};
use contracts::strike::RATE_MINIMUM_N;
use contracts::ContractError;

use crate::drill::{judge_block_by, start_level_by, BlockResult};
use crate::stats;

/// Did the strike's divot start inside a window of `window_in` inches after the line (C5)? Inside is
/// `0 ≤ divot_start_in ≤ window_in`, **inclusive** at both edges, and reads the start alone (the module
/// doc), so a fat strike, which starts before the line, is outside.
///
/// `Some(false)` at every window for a strike declared with no divot (C7, D13), and `None` for a
/// strike that was not read, which has no divot and does not count (the module doc).
pub fn inside(strike: &PowderStrike, window_in: f64) -> Option<bool> {
    match strike.source {
        Some(PowderSource::Read | PowderSource::Picked) => strike
            .divot()
            .map(|(start, _)| (0.0..=window_in).contains(&start)),
        Some(PowderSource::DeclaredNoDivot) => Some(false),
        None => None,
    }
}

/// Did the club meet the ball before the ground? `divot_start_in ≥ 0`: the divot starts on the line
/// or after it, toward the target. `Some(false)` is a fat strike, whose divot starts before the line.
///
/// The same edge as [`inside`]'s near one, so a strike inside any window is ball first (the module
/// doc). `None` for a strike with no divot, declared or not read: a declaration says the club took no
/// turf, which is not where it met the ground (the module doc).
pub fn ball_first(strike: &PowderStrike) -> Option<bool> {
    match strike.source {
        Some(PowderSource::Read | PowderSource::Picked) => {
            strike.divot().map(|(start, _)| start >= 0.0)
        }
        Some(PowderSource::DeclaredNoDivot) | None => None,
    }
}

/// The **estimated** low point, inches from the line, + after it: the divot's middle, `(start + end)
/// / 2` (C9, D6). Derived and never stored, and every view that shows it says it is an estimate (the
/// module doc). The ladder never reads it.
///
/// `None` for a strike with no divot, declared or not read, which has no middle to take.
pub fn low_point_estimate(strike: &PowderStrike) -> Option<f64> {
    match strike.source {
        Some(PowderSource::Read | PowderSource::Picked) => {
            strike.divot().map(|(start, end)| (start + end) / 2.0)
        }
        Some(PowderSource::DeclaredNoDivot) | None => None,
    }
}

/// How widely the estimated low points sit, inches: the median of each one's distance from their
/// mean (the module doc). `None` below [`RATE_MINIMUM_N`] divots.
///
/// Takes whatever strikes it is given, so a club's comparison passes the club's and a category's
/// passes the pool. [M55 P10]
pub fn low_point_spread<'a>(strikes: impl IntoIterator<Item = &'a PowderStrike>) -> Option<f64> {
    let points: Vec<f64> = strikes.into_iter().filter_map(low_point_estimate).collect();
    let minimum = usize::try_from(RATE_MINIMUM_N).unwrap_or(usize::MAX);
    if points.len() < minimum {
        return None;
    }
    let (mean, _) = stats::mean_and_sd(&points)?;
    let from_centre: Vec<f64> = points.iter().map(|point| (point - mean).abs()).collect();
    stats::percentile(&from_centre, 0.5)
}

/// The level a club's baseline starts its ladder at (C6, ADR-038 clause 8): the **narrowest** window
/// in [`WINDOWS_IN`] that at least [`BASELINE_HOLDS`](contracts::drill::BASELINE_HOLDS) of the
/// baseline's ten counted strikes started inside, as an index into the table (0 is the widest).
///
/// `Ok(None)` when not even the widest holds that many. The club then starts at the widest, by
/// [`level_or_widest`](crate::drill::level_or_widest) (the module doc). Refuses, as `start_level`, a
/// category the drill does not offer (`start_level.category`), then a baseline of anything but ten
/// counted strikes (`start_level.baseline`).
pub fn start_level(
    baseline: &[PowderStrike],
    category: ClubCategory,
) -> Result<Option<usize>, ContractError> {
    offered("start_level", category)?;
    start_level_by("start_level", baseline, WINDOWS_IN.len(), inside_at)
}

/// Judge one ladder block of ten counted strikes at the window of `level` (C6, D7): 7 or more inside
/// moves in a level, 3 or fewer moves out, anything between stays, and at either end of the table a
/// move off it stays and says so ([`BlockResult`]). A declared "No divot" counts and is outside, and a
/// strike that was not read may sit in the block without making up the tenth.
///
/// Refuses, as `judge_block` and in this order, a category the drill does not offer
/// (`judge_block.category`), a level past the table (`judge_block.level`) and a block of anything but
/// ten counted strikes (`judge_block.block`).
pub fn judge_block(
    block: &[PowderStrike],
    level: usize,
    category: ClubCategory,
) -> Result<BlockResult, ContractError> {
    offered("judge_block", category)?;
    judge_block_by("judge_block", block, level, WINDOWS_IN.len(), inside_at)
}

/// The shared rhythm's predicate: inside the window of `level`. The rhythm asks it only of counted
/// strikes at a level within the table, so a level past it, which cannot arrive, answers `false`
/// rather than panicking.
fn inside_at(strike: &PowderStrike, level: usize) -> bool {
    window_in(level).is_some_and(|window| inside(strike, window) == Some(true))
}

/// A refusal for a category the drill does not offer (D9), named for `owner`, so that it names the
/// category rather than leaving the shared code to refuse a table of no levels.
fn offered(owner: &str, category: ClubCategory) -> Result<(), ContractError> {
    if offers(category) {
        return Ok(());
    }
    Err(ContractError {
        field: format!("{owner}.category"),
        problem: format!(
            "the powder drill does not offer a {} club, so it has no window ladder",
            category.as_str()
        ),
    })
}
