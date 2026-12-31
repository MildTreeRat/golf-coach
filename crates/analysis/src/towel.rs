//! The towel low-point drill judged: which strikes landed inside a window, the level a baseline
//! starts the ladder at, and the step a block of ten earns. [M54 P6]
//!
//! **No Python twin, and none is coming**, for [`crate::drill`]'s reason: the drill was designed
//! after the pivot (ADR-034), and frozen Python never gains it (ADR-035 clause 4). Nothing records
//! an oracle for it, so the tests hold each rule to the M54 plan's D12 and D18, and to what P3
//! recorded for inside a window, rather than to recorded answers.
//!
//! # Judged here, stored nowhere
//!
//! `contracts::towel`'s [`TowelStrike`] keeps the flag and the inches and **never whether it was
//! inside** (D18), because a stored verdict could disagree with its own numbers. Inside is derived
//! here each time it is asked, as the tape's [`crate::drill::inside`] is and as powder's is. The
//! ladder Improve computes next is this module's answer over the strikes as they stand, so a flag
//! or an inch value the golfer changes moves it without a second stored field.
//!
//! # A window is how far behind the ball still counts
//!
//! Powder's window is where the divot starts after the line. This one is not that (D12, P3): `W`
//! is inches behind the ball, from [`window_in`] of the club's level, and the flag decides.
//!
//! - A clear is inside every window, inches or none. A clear is ahead, and a number on it, when
//!   there is one, is ahead of the ball.
//! - A contact is outside when it is farther behind than the window, `low_point_in < -W`, and when
//!   the inches are absent. On the boundary, `low_point_in == -W`, is not farther, so it is inside.
//! - Unclear is outside. It still counts toward the block (D12): a clip that could not be judged
//!   is not dropped from the ten, and it is not counted as inside.
//!
//! Every stored flag has an answer, so [`inside`] is a `bool` rather than powder's `Option`: there
//! is no strike this drill stores that is neither in nor out. The `match` is on the flag with no
//! wildcard, so a flag added to [`TowelFlag`] is a compile error here until someone decides where
//! it lands. Reader and golfer are judged the same. The ladder reads the stored flag and inches,
//! not who wrote them (D18).
//!
//! # The ladder: the shared rhythm over one table
//!
//! [`start_level`] and [`judge_block`] are [`crate::drill`]'s [`start_level_by`] and
//! [`judge_block_by`] over [`TOWEL_WINDOWS_IN`] and [`inside`] (D12), and so refuse and step as the
//! tape's and the powder's do. A block moves by [`crate::drill::ladder_step`]: 7 or more inside
//! moves in, 3 or fewer moves out, and a move off either end of the table stays and says so. **One
//! table for every category the drill offers** (D14), so the category only gates: a club
//! `contracts::towel::offers` says no to (the driver and the putter) is refused here, by category,
//! before the shared code is asked. A level past the table is the shared code's refusal, which names
//! the level.
//!
//! A baseline whose widest window holds fewer than
//! [`BASELINE_HOLDS`](contracts::drill::BASELINE_HOLDS) answers `None`, as the powder's does, and
//! the club starts at the widest by [`crate::drill::level_or_widest`]. The towel drill has no
//! differential stage, so nothing here reads that `None` as a trigger. It stays so a view can say
//! the baseline held fewer than the widest window needs.
//!
//! **A block is judged at its level's window in today's table.** A towel strike stores no window
//! of its own (P3), so there is no stored window to disagree with.
//!
//! **Not here** (D13): this module does not write the club's state. Record stores a strike and
//! leaves the ladder. Continuous stores and does not judge a block. Only Improve's prompted walk
//! applies the step this module returns. [`BlockResult::at_widest_out`] is set as for a powder
//! block, and means nothing here.

use contracts::intent::ClubCategory;
use contracts::towel::{offers, window_in, TowelFlag, TowelStrike, TOWEL_WINDOWS_IN};
use contracts::ContractError;

use crate::drill::{judge_block_by, start_level_by, BlockResult};

/// Did the strike land inside a window of `window_in` inches behind the ball (D12)?
///
/// A clear is inside every window. A contact is inside when its inches are not farther behind than
/// the window (`low_point_in >= -window_in`, so the boundary counts) and outside when the inches
/// are absent. Unclear is outside. The module doc says why each of those is the rule, and why this
/// is a `bool`: every stored flag has an answer.
pub fn inside(strike: &TowelStrike, window_in: f64) -> bool {
    match strike.flag {
        TowelFlag::Cleared => true,
        // `>=` keeps the boundary inside. Absent inches are not a measurement of "within W".
        TowelFlag::Contacted => strike
            .low_point_in
            .is_some_and(|inches| inches >= -window_in),
        TowelFlag::Unclear => false,
    }
}

/// The level a club's baseline starts its ladder at (D12): the **narrowest** window in
/// [`TOWEL_WINDOWS_IN`] that at least [`BASELINE_HOLDS`](contracts::drill::BASELINE_HOLDS) of the
/// baseline's ten counted strikes landed inside, as an index into the table (0 is the widest).
///
/// `Ok(None)` when not even the widest holds that many. The club then starts at the widest, by
/// [`level_or_widest`](crate::drill::level_or_widest) (the module doc). Refuses, as `start_level`, a
/// category the drill does not offer (`start_level.category`), then a baseline of anything but ten
/// counted strikes (`start_level.baseline`).
pub fn start_level(
    baseline: &[TowelStrike],
    category: ClubCategory,
) -> Result<Option<usize>, ContractError> {
    offered("start_level", category)?;
    start_level_by("start_level", baseline, TOWEL_WINDOWS_IN.len(), inside_at)
}

/// Judge one ladder block of ten counted strikes at the window of `level` (D12). At either end of
/// the table a move off it stays and says so ([`BlockResult`]). A clear counts and is inside. A
/// contact farther behind than the window, a contact with no inches, and an unclear strike count
/// and are outside. The step is [`crate::drill::ladder_step`]'s, applied by [`judge_block_by`].
///
/// Refuses, as `judge_block` and in this order, a category the drill does not offer
/// (`judge_block.category`), a level past the table (`judge_block.level`) and a block of anything
/// but ten counted strikes (`judge_block.block`).
pub fn judge_block(
    block: &[TowelStrike],
    level: usize,
    category: ClubCategory,
) -> Result<BlockResult, ContractError> {
    offered("judge_block", category)?;
    judge_block_by(
        "judge_block",
        block,
        level,
        TOWEL_WINDOWS_IN.len(),
        inside_at,
    )
}

/// The shared rhythm's predicate: inside the window of `level`. The rhythm asks it only of counted
/// strikes at a level within the table, so a level past it, which cannot arrive, answers `false`
/// rather than panicking.
fn inside_at(strike: &TowelStrike, level: usize) -> bool {
    window_in(level).is_some_and(|window| inside(strike, window))
}

/// A refusal for a category the drill does not offer (D14), named for `owner`, so that it names the
/// category rather than leaving the shared code to refuse a table of no levels.
fn offered(owner: &str, category: ClubCategory) -> Result<(), ContractError> {
    if offers(category) {
        return Ok(());
    }
    Err(ContractError {
        field: format!("{owner}.category"),
        problem: format!(
            "the towel drill does not offer a {} club, so it has no window ladder",
            category.as_str()
        ),
    })
}
