//! The towel drill's words: a flag, a window and a block's result. [M54 P7]
//!
//! **No Python twin, and none is coming**, for [`crate::powder_rules`]'s reason: the drill was
//! designed after the pivot (ADR-034), and frozen Python never gains it (ADR-035 clause 4). Nothing
//! records an oracle for these strings, so `tests/towel_rules.rs` pins each one for a named input.
//!
//! # Why the words are here, and why not in `powder_rules`
//!
//! The app's Dart holds layout and no golf, so Rust hands every display string. The words sit in
//! this crate rather than the facade, for [`crate::powder_rules`]'s reason: every sentence the
//! method can show is in one file, and the facade only chooses which to show.
//!
//! **They are a module of their own**, not more of `powder_rules`. A towel window is how far behind
//! the ball still counts (D12), and a powder window is where the divot starts after the line. The
//! two read alike today ("7 of 10 inside …"), and if they shared one function, rewording either
//! method would edit the other's pinned strings.
//!
//! # Every verdict arrives decided
//!
//! This crate cannot see `analysis`, so the facade copies `analysis::towel`'s answers across as
//! plain numbers and flags: a strike's `inside`, and a block's `inside`, `counted`, the windows
//! before and after, and the two table-end flags. **Nothing here re-decides any of them**: no
//! function compares a contact with a window, counts a block or steps a level. From
//! `contracts::towel` it reads the flag, the stored inches and nothing else about the judgment.
//!
//! # One formatter: inches to a tenth
//!
//! Every distance is inches to one decimal through `pyfmt::fixed`, the strike's and the windows
//! alike, so a window is "2.0 in" and not `pyfmt::g`'s "2 in". Every window in the towel table is
//! set by hand at a tenth, so the tenth prints it whole, which a test pins. So no sentence carries
//! a raw float, and none carries a minus: the sign is the word "behind" or "ahead".
//!
//! # The side of a short distance
//!
//! The ladder reads a contact's sign exactly (`low_point_in < -W` is farther behind). A distance
//! the tenth rounds to 0.0 still names its side, "under 0.1 in behind the ball", never "0.0 in".
//! Exactly zero is the ball, neither ahead nor behind, and a stored strike never holds it (P3);
//! the words for it are "at the ball", with no side, because a side that number does not have is
//! a side the sentence does not invent (ADR-010 §2).
//!
//! # Lines and sentences
//!
//! As in `powder_rules`: a **line** is a fragment a card shows beside other things ("Inside 2.0 in
//! behind the ball") and has no full stop. A **sentence** is a flag or a block's result and ends
//! with one. The tests hold each function to its kind.
//!
//! A block at the widest that stays says so because `at_widest_out`, the flag the facade copies off
//! the judgment, is why it stayed. This drill has no differential stage, so the sentence does not
//! name one.

use contracts::drill::{BLOCK_SIZE, MOVE_IN_AT};
use contracts::towel::{TowelFlag, TowelStrike};

// --- A flag ----------------------------------------------------------------------------------------

/// What the clip was judged as (D1), and the inches when the strike has them (D2).
///
/// "The club hit the towel, 1.5 in behind the ball." A clear with no inches, and a contact the
/// reader could not measure, name the flag and no distance. Unclear names no inches even if one
/// is present: a number on a clip that could not be judged would be a reading it does not have
/// (ADR-010 §2), and a stored unclear strike holds none (P3). Reader and golfer are the same
/// words, as the ladder judges them the same (D18).
pub fn flag_sentence(strike: &TowelStrike) -> String {
    match strike.flag {
        TowelFlag::Contacted => with_inches("The club hit the towel", finite_inches(strike)),
        TowelFlag::Cleared => with_inches("The club cleared the towel", finite_inches(strike)),
        TowelFlag::Unclear => "The clip could not be judged.".to_string(),
    }
}

/// The inches a sentence may name: a finite `low_point_in`. A non-finite number is not a distance.
fn finite_inches(strike: &TowelStrike) -> Option<f64> {
    strike.low_point_in.filter(|inches| inches.is_finite())
}

fn with_inches(lead: &str, inches: Option<f64>) -> String {
    match inches {
        Some(inches) => format!("{lead}, {}.", from_ball(inches)),
        None => format!("{lead}."),
    }
}

// --- The window ------------------------------------------------------------------------------------

/// A strike judged against its window (D12): "Inside 2.0 in behind the ball" or "Outside 2.0 in
/// behind the ball".
///
/// `inside` is `analysis::towel::inside`'s answer. `window_in` is `contracts::towel::window_in` of
/// the club's level, inches behind the ball: how far behind still counts. A clear arrives inside
/// every window. A contact farther behind, a contact with no inches, and an unclear strike arrive
/// outside. A level past the table has no window, so the caller has no line.
pub fn window_line(inside: bool, window_in: f64) -> String {
    let word = if inside { "Inside" } else { "Outside" };
    format!("{word} {} behind the ball", window_text(window_in))
}

// --- A judged block --------------------------------------------------------------------------------

/// The target a level sets: "Your target: 7 of 10 inside 2.0 in behind the ball."
fn target(window_in: f64) -> String {
    format!(
        "Your target: {MOVE_IN_AT} of {BLOCK_SIZE} inside {} behind the ball.",
        window_text(window_in)
    )
}

/// A judged ladder block (D12): the count against the window it was hit at, the step, and the next
/// target. "7 of 10 inside 2.0 in behind the ball. Moving in a level. Your target: 7 of 10 inside
/// 1.5 in behind the ball."
///
/// The count and the two table-end flags are `analysis::towel::judge_block`'s `BlockResult`. The
/// windows are `contracts::towel::window_in` of the level the block was judged at and of
/// `new_level`, which the facade copies across because this crate cannot see the judgment. The
/// step is read off those two windows: a narrower one, fewer inches behind still counting, is a
/// move in. `at_widest_out` says why a block at the widest stayed. It is not a differential stage,
/// and this sentence does not turn it into one.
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
        "{inside} of {counted} inside {} behind the ball. {step} {}",
        window_text(from_in),
        target(to_in)
    )
}

// --- Helpers ---------------------------------------------------------------------------------------

/// A distance from the ball by its side (the module doc): "at the ball" at exactly 0, "under 0.1
/// in behind the ball" where the tenth rounds to 0.0, and "1.5 in behind the ball" otherwise.
/// Ahead is `+` (D2).
fn from_ball(low_point_in: f64) -> String {
    if low_point_in == 0.0 {
        return "at the ball".to_string();
    }
    let way = if low_point_in > 0.0 {
        "ahead of"
    } else {
        "behind"
    };
    let size = inches(low_point_in.abs());
    if size == "0.0" {
        format!("under 0.1 in {way} the ball")
    } else {
        format!("{size} in {way} the ball")
    }
}

/// A window's width, inches behind the ball: "2.0 in".
fn window_text(window_in: f64) -> String {
    format!("{} in", inches(window_in))
}

/// Inches to a tenth, the module doc's one formatter.
fn inches(distance_in: f64) -> String {
    pyfmt::fixed(distance_in, 1)
}
