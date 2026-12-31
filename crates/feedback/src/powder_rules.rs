//! The low-point drill's words: every line and sentence the powder drill shows, from a reading
//! card's divot to a block's result. [M44 P9]
//!
//! **No Python twin, and none is coming**, for [`crate::drill_rules`]' reason: the drill was designed
//! after the pivot (ADR-034), and frozen Python never gains it (ADR-035 clause 4). Nothing records
//! an oracle for these strings, so `tests/powder_rules.rs` pins each one for a named input.
//!
//! # Why the words are here, and why not in `drill_rules`
//!
//! The app's Dart holds layout and no golf, so Rust hands every display string (the M44 plan's rule
//! 8, which is M38's), and the words sit in this crate rather than the facade for `drill_rules`'
//! reason: every sentence the drill can show is in one file, and the facade (`crates/app`'s `powder`,
//! P10 to P12) only chooses which to show.
//!
//! **They are a module of their own**, not more of `drill_rules`, because each drill's words are its
//! own to revise. A powder block's line reads like a tape block's today ("Block: 6 of 10, 4 inside"),
//! and if the two shared one function, rewording either drill would edit the other's pinned strings,
//! which for the tape is the plan's rule 11. What both drills say alike and neither will reword stays
//! in `drill_rules` and is taken from there: [`category_name`](crate::drill_rules::category_name),
//! [`skipped_lines`](crate::drill_rules::skipped_lines),
//! [`NO_LEVEL_YET`](crate::drill_rules::NO_LEVEL_YET) and [`NO_LEVEL`](crate::drill_rules::NO_LEVEL).
//!
//! # Every verdict arrives decided
//!
//! This crate cannot see `analysis`, so the facade copies `analysis::powder`'s answers across as plain
//! numbers and flags: a strike's `inside` and `ball_first`, its `low_point_estimate`, a block's
//! `inside` and `counted`, the windows before and after, the table-end flags, and how many baseline
//! strikes the start window held. **Nothing here re-decides any of them**: no function compares a
//! start with a window, counts a block or works a midpoint. From `contracts::powder` it reads the
//! vocabulary, the window table a level is named from, and a stored strike's own fields.
//!
//! **The not-read sentences are not here.** They are `PowderNotRead::sentence()`, beside their reasons
//! and their `retake_helps` flags (P6), so a reason and its words cannot drift apart. A strike that
//! was not read shows as "not read" in [`strike_line`].
//!
//! # One formatter: inches to a tenth
//!
//! Every distance is inches to one decimal through `pyfmt::fixed`, the measured ones, the estimate
//! and the windows alike, so a window is "2.0 in" as the plan's C18 card has it ("Inside 2.0 in"), not
//! `pyfmt::g`'s "2 in" as the tape's circles are. Every window in `WINDOWS_IN` is set by hand at a
//! tenth, so the tenth prints it whole, which a test pins. A tenth is a display precision, and a
//! generous one for a guesstimate (D4): P29 is the first to see what the reader resolves.
//!
//! So no sentence carries a raw float, which the tests sweep for.
//!
//! # A guesstimate and an estimate, each named
//!
//! - **A divot's inches are a guesstimate** (D4, C10: scaled by the ball, the camera's angle not
//!   corrected), and the plan's rule 6 has every view say so **once**, which is
//!   [`GUESSTIMATE_NOTE`]. So [`divot_line`] does not carry the word, unlike C18's sketch of the card
//!   ("... ends 4.0 in after (guesstimate)"): a photo with two new divots is two strikes on one card
//!   (C6), and the word on each line would say it twice.
//! - **The low point is an estimate** (C9), the divot's middle, and rule 6 has every view that shows
//!   it say "estimated". So [`low_point_line`] carries the word on every line, always. Foot powder's
//!   sight says the same (`LowPointMethod::FootPowder.sees().low_point` is `Sight::Estimated`, the
//!   plan's P2 finding 5), and a test holds the word to that sight, since `sees` is not `const` and
//!   cannot be asserted at compile time.
//!
//! # The side of nothing
//!
//! A start **before the line is fat** and outside every window, and the ladder judges that sign
//! exactly, with the line itself inside (`analysis::powder`'s module doc). So [`divot_line`] **always
//! names the side a measured end is on**, however small: exactly on the line is "on the line", and a
//! start that rounds to 0.0 is "under 0.1 in before the line" or "after" it, never "0.0 in" and never
//! "on the line". Printing "on the line" beside an "Outside" verdict would show the golfer a view that
//! contradicts itself.
//!
//! **The estimate judges nothing**, so it keeps the tape's rule instead (`drill_rules`' *The sign of
//! nothing*): a low point that rounds to 0.0 is "about at the line", with no side, because a side its
//! tenth cannot show is a side the estimate does not support (ADR-010 §2 applied to a word).
//!
//! # Lines and sentences
//!
//! As in `drill_rules`: a **line** is a fragment a card or a list shows beside other things ("Divot
//! starts 1.2 in after the line, ends 4.0 in after it", "Inside 2.0 in", "Block: 6 of 10, 4 inside")
//! and has no full stop. A **sentence** is a tip, a block's result or a note, and ends with one. The
//! tests hold each function to its kind.

use contracts::drill::{BASELINE_HOLDS, BLOCK_SIZE, MOVE_IN_AT};
use contracts::powder::{PowderSource, PowderStage, PowderStrike, WINDOWS_IN};
use contracts::strike::RATE_MINIMUM_N;

// --- The fixed words -------------------------------------------------------------------------------

/// The declaration's words (C7, D13): the button the golfer taps on a `no_new_divot` card, and the
/// line a strike declared with no divot shows wherever a divot would be. It is counted, and outside
/// every window, which the window verdict says.
pub const NO_DIVOT: &str = "No divot";

/// The two prompts over a strip waiting for the golfer's pick (C11), the first tap's and then the
/// second's [M44 P11]. Here and not in Dart, as the tape's `tapPrompt` is, for the module doc's
/// reason. The facade puts the start first and the end second whichever way round the golfer taps,
/// because the start is the end away from the target, the left one on the strip, so the prompts'
/// order is a help to the golfer and decides nothing.
pub const TAP_START: &str = "Tap where the new divot starts";
/// See [`TAP_START`].
pub const TAP_END: &str = "Now tap where it ends";

/// What the golfer is asked over the photo on a `no_direction` card (D21 step 3), whose one tap the
/// facade turns into the side the target is on [M44 P24]. The question is D21's own words. The tap
/// may land anywhere off the line on the target's side, since only which side it is on is read
/// from it, so the prompt names the side and no place.
pub const WHICH_DIRECTION: &str =
    "Which direction were you hitting in? Tap the photo on the target's side of the line";

/// Rule 6's guesstimate, said once on every view that shows a divot's inches (the module doc). It
/// names both of C10's accepted errors: the scale is the ball's, and perspective is not corrected.
pub const GUESSTIMATE_NOTE: &str = "Inches are a guesstimate: each photo is scaled by the ball in \
                                    it, and the camera's angle is not corrected.";

/// What the estimated low point is (C9, D6), for a view that explains the word on
/// [`low_point_line`].
pub const ESTIMATE_NOTE: &str = "The low point is estimated as the middle of the divot.";

/// The line for a club the drill does not offer (D9: the driver and the putter, by
/// `contracts::powder::offers`), which is listed and greyed out (ADR-038 clause 3).
pub const NOT_OFFERED: &str = "Not offered: the drill is for clubs hit off the turf";

/// The card's line when the reader found a new line of powder (C12): the photo did not register with
/// the last one and showed one divot, so a new `line_id` was issued. Shown so that a line the reader
/// took for new, wrongly, is seen by the golfer rather than only stored.
pub const NEW_LINE: &str = "New line: this strike is the first on it";

/// The strip diagram's two labels (C18): the powder line, drawn upright, and the target's side, to
/// its right, since the strip is turned so the target is + (C10). The diagram's geometry is the
/// facade's (P12).
pub const LINE_LABEL: &str = "Line";
/// See [`LINE_LABEL`].
pub const TARGET_SIDE: &str = "Target";

// --- The reading card ------------------------------------------------------------------------------

/// Where a divot starts and ends, inches from the line, + after it toward the target (C3, C18):
/// "Divot starts 1.2 in after the line, ends 4.0 in after it", and a fat one "Divot starts 0.5 in
/// before the line, ends 3.0 in after it". Each end names its side however small (the module doc's
/// *The side of nothing*), and carries no "guesstimate", which [`GUESSTIMATE_NOTE`] says once.
pub fn divot_line(start_in: f64, end_in: f64) -> String {
    format!(
        "Divot starts {}, ends {}",
        from_line(start_in, "the line"),
        from_line(end_in, "it")
    )
}

/// A stored strike's line: [`divot_line`] for a read strike, the same marked "(picked)" for one the
/// golfer tapped, since a pick is a declaration and is shown as one (C11, the plan's rule 6),
/// [`NO_DIVOT`] for one declared with none, and "not read" for one that was not read.
pub fn strike_line(strike: &PowderStrike) -> String {
    match (strike.source, strike.divot()) {
        (Some(PowderSource::Read), Some((start, end))) => divot_line(start, end),
        (Some(PowderSource::Picked), Some((start, end))) => {
            format!("{} (picked)", divot_line(start, end))
        }
        (Some(PowderSource::DeclaredNoDivot), _) => NO_DIVOT.to_string(),
        // A read or picked strike always holds its divot (`PowderStrike`'s check), so only a strike
        // that was not read lands here.
        (Some(PowderSource::Read | PowderSource::Picked), None) | (None, _) => {
            "not read".to_string()
        }
    }
}

/// A strike judged against its window (C5, C18): "Inside 2.0 in" or "Outside 2.0 in". `inside` is
/// `analysis::powder::inside`'s answer at the strike's own `window_in`, so a fat strike and a "No
/// divot" both arrive as outside. A baseline strike has no window and no verdict.
pub fn window_verdict(inside: bool, window_in: f64) -> String {
    let word = if inside { "Inside" } else { "Outside" };
    format!("{word} {}", window_text(window_in))
}

/// Whether the club met the ground after the ball, `analysis::powder::ball_first`'s answer: "Ball
/// first", or the fat strike's line, since the ball sits on the line (D4) and a divot starting before
/// it met the ground first. A "No divot" has no answer (P8's call) and so no line.
pub const fn ball_first_line(ball_first: bool) -> &'static str {
    if ball_first {
        "Ball first"
    } else {
        "Fat: the club met the ground before the ball"
    }
}

/// The estimated low point, `analysis::powder::low_point_estimate`'s (C9, C18): "Low point about 2.6
/// in after the line (estimated)", "about 0.5 in before the line" for a fat divot that ends before
/// it, and "about at the line" for one that rounds to 0.0, with no side (the module doc). **Always
/// "(estimated)"** (rule 6).
pub fn low_point_line(estimate_in: f64) -> String {
    let size = inches(estimate_in.abs());
    if size == "0.0" {
        return "Low point about at the line (estimated)".to_string();
    }
    format!(
        "Low point about {size} in {} the line (estimated)",
        side(estimate_in)
    )
}

// --- Where the club is -----------------------------------------------------------------------------

/// A stage as the app names it. Two, since the powder drill has no recentring or differential stage
/// (D14).
pub const fn stage_name(stage: PowderStage) -> &'static str {
    match stage {
        PowderStage::Baseline => "Baseline",
        PowderStage::Ladder => "Ladder",
    }
}

/// A window's width, inches after the line: "2.0 in" (the module doc's one formatter). Also a level
/// history row's level, beside `drill_rules::NO_LEVEL` for a row whose club had none yet.
pub fn window_text(window_in: f64) -> String {
    format!("{} in", inches(window_in))
}

/// What a window means, for a view's header (C5): "Window: the divot starts between the line and
/// 2.0 in after it". The verdicts and sentences say "inside 2.0 in" and lean on this to say what it
/// is.
pub fn window_line(window_in: f64) -> String {
    format!(
        "Window: the divot starts between the line and {} after it",
        window_text(window_in)
    )
}

/// A club's level line: "Level 2 of 6: 3.0 in". Counted from 1 at the widest window, so climbing the
/// ladder raises the number, as the tape's does. One table for every club the drill offers (C5), so
/// the level is the whole key, and `None` is a level past it, which a validated `PowderState` never
/// holds. A club with no level yet shows `drill_rules::NO_LEVEL_YET`.
pub fn level_line(level: usize) -> Option<String> {
    let window = WINDOWS_IN.get(level)?;
    Some(format!(
        "Level {} of {}: {}",
        level + 1,
        WINDOWS_IN.len(),
        window_text(*window)
    ))
}

// --- The block in progress ---------------------------------------------------------------------------

/// The baseline so far: "Baseline: 6 of 10". It is hit with no window (C6), so nothing is inside yet.
pub fn baseline_progress(counted: usize) -> String {
    format!("Baseline: {counted} of {BLOCK_SIZE}")
}

/// A ladder block so far (D7): "Block: 6 of 10, 4 inside". A "No divot" counts and is not inside.
pub fn ladder_progress(counted: usize, inside: usize) -> String {
    format!("Block: {counted} of {BLOCK_SIZE}, {inside} inside")
}

// --- A judged block ------------------------------------------------------------------------------------

/// The target a level sets: "Your target: 7 of 10 inside 2.0 in."
fn target(window_in: f64) -> String {
    format!(
        "Your target: {MOVE_IN_AT} of {BLOCK_SIZE} inside {}.",
        window_text(window_in)
    )
}

/// The tip a judged baseline gives (C6): how many of its strikes started inside the window it set,
/// and that window's target. "6 of your 10 baseline strikes started between the line and 2.0 in after
/// it, the narrowest window holding 5 or more. Your target: 7 of 10 inside 2.0 in."
///
/// - `start_window_in` is the window of the level the baseline leaves the club at,
///   `level_or_widest(start_level(..))`.
/// - `held` is how many of the baseline's counted strikes `analysis::powder::inside` puts inside that
///   window. A "No divot" counts in the ten and is never held.
/// - `start_found` is whether `start_level` named a level. When it did not, the club starts at the
///   widest window (ADR-038 clause 8) and the tip says why, which is why P8 kept that `None`.
pub fn baseline_tip(held: usize, start_window_in: f64, start_found: bool) -> String {
    let window = window_text(start_window_in);
    let held_line = if start_found {
        format!(
            "{held} of your {BLOCK_SIZE} baseline strikes started between the line and {window} \
             after it, the narrowest window holding {BASELINE_HOLDS} or more."
        )
    } else {
        format!(
            "No window held {BASELINE_HOLDS} of your {BLOCK_SIZE} baseline strikes, so you start at \
             the widest: {held} started between the line and {window} after it."
        )
    };
    format!("{held_line} {}", target(start_window_in))
}

/// A judged ladder block (D7): the count against the window it was hit at, the step, and the next
/// target. "8 of 10 inside 3.0 in. Moving in a level. Your target: 7 of 10 inside 2.5 in."
///
/// Every input is `analysis::powder::judge_block`'s `BlockResult`, with the windows of its levels
/// before and after. The step is read off the two windows, which is what the judgment left the club
/// at (a narrower window is a move in), and the two table-end flags say why an earned move stayed.
/// `at_widest_out` is the tape's differential trigger and means nothing to the powder drill's stages
/// (P5's finding), but it is still exactly why a block at the widest window with too few inside
/// stayed, which is all this sentence reads it for.
pub fn block_result(
    inside: usize,
    counted: usize,
    from_in: f64,
    to_in: f64,
    at_tightest_in: bool,
    at_widest_out: bool,
) -> String {
    let step = if to_in < from_in {
        "Moving in a level."
    } else if to_in > from_in {
        "Moving out a level."
    } else if at_tightest_in {
        "That is the narrowest window, so the level stays."
    } else if at_widest_out {
        "That is the widest window, so the level stays."
    } else {
        "The level stays."
    };
    format!(
        "{inside} of {counted} inside {}. {step} {}",
        window_text(from_in),
        target(to_in)
    )
}

// --- A comparison of two windows [M55 P10] -----------------------------------------------------------

/// One side of a powder comparison: "This day: half within 0.4 in of the low points' centre
/// (estimated)". `spread_in` is `analysis::powder::low_point_spread`'s. Always "(estimated)",
/// because the low point is (rule 6). [M55 P10]
pub fn compare_side_line(window: &str, spread_in: f64) -> String {
    format!(
        "{window}: half within {} in of the low points' centre (estimated)",
        inches(spread_in)
    )
}

/// The change from the first window's low-point spread to the second's. "Spread fell 0.4 in.",
/// "Spread rose 0.4 in.", or "Spread is unchanged." when the two spreads are the same bits.
/// [M55 P10]
pub fn spread_change_line(from_in: f64, to_in: f64) -> String {
    if to_in == from_in {
        "Spread is unchanged.".to_string()
    } else if to_in < from_in {
        format!("Spread fell {} in.", inches(from_in - to_in))
    } else {
        format!("Spread rose {} in.", inches(to_in - from_in))
    }
}

/// Why a powder comparison is withheld, or `None` when both windows hold at least
/// [`RATE_MINIMUM_N`] divots. Each pair is a window's title and that count. A window named twice
/// (the same window compared with itself) is named once. "This day has 9 divots; the comparison
/// needs 10." [M55 P10]
pub fn compare_withheld(left: (&str, usize), right: (&str, usize)) -> Option<String> {
    let minimum = usize::try_from(RATE_MINIMUM_N).unwrap_or(usize::MAX);
    let mut short: Vec<(&str, usize)> = Vec::new();
    for side in [left, right] {
        if side.1 < minimum && !short.iter().any(|(name, _)| *name == side.0) {
            short.push(side);
        }
    }
    if short.is_empty() {
        return None;
    }
    let named: Vec<String> = short
        .iter()
        .map(|(name, n)| format!("{name} has {}", plural(*n, "divot", "divots")))
        .collect();
    let names = match named.as_slice() {
        [one] => one.clone(),
        [first, second] => format!("{first} and {second}"),
        _ => named.join(" and "),
    };
    Some(format!("{names}; the comparison needs {minimum}."))
}

// --- Helpers -------------------------------------------------------------------------------------------

/// `n` with its noun, singular at exactly one.
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// A distance from the line by its side, however small (the module doc's *The side of nothing*):
/// "on the line" at exactly 0 (and at -0, which the ladder reads as inside), "under 0.1 in before the
/// line" where the tenth rounds to 0.0, and "1.2 in after the line" otherwise. `line` is "the line"
/// or "it".
fn from_line(distance_in: f64, line: &str) -> String {
    if distance_in == 0.0 {
        return format!("on {line}");
    }
    let side = side(distance_in);
    let size = inches(distance_in.abs());
    if size == "0.0" {
        format!("under 0.1 in {side} {line}")
    } else {
        format!("{size} in {side} {line}")
    }
}

/// The side of the line a non-zero distance is on: + is after it, toward the target (C3).
fn side(distance_in: f64) -> &'static str {
    if distance_in > 0.0 {
        "after"
    } else {
        "before"
    }
}

/// Inches to a tenth, the module doc's one formatter.
fn inches(distance_in: f64) -> String {
    pyfmt::fixed(distance_in, 1)
}
