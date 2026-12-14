//! One tempo cycle, for Record to ask for. [M51 P3]
//!
//! The schedule is [`analysis::tempo`]'s. This module holds the shapes that cross and the one call.
//! Record's toggle asks for it and does not play it (P5). A helper here would be a second function
//! Dart could call.

/// Which cycle to play. The words on the control are Generic and Yours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempoSource {
    /// The tour median backswing and the tour median downswing.
    Generic,
    /// This golfer's measured downswing, times the tour ratio.
    Yours,
}

/// Three beeps, then silence. Times are milliseconds from the start beep.
///
/// Present together or not at all: [`TempoPattern::beeps`] is `None` when there is nothing to play.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TempoBeeps {
    /// The start beep. Always 0 when a cycle is playing.
    pub start_ms: f64,
    /// The top beep, one backswing after the start.
    pub top_ms: f64,
    /// The contact beep, one downswing after the top.
    pub contact_ms: f64,
    /// Silence after contact, before the next start beep. Pace does not scale it.
    pub pause_ms: f64,
}

/// The cycle `source` asks for, and whether Yours can be offered at all.
///
/// `beeps` is `None` to play nothing: the tour row is missing, Yours was asked and this golfer has
/// no usable downswing, or this pace step leaves the downswing window. `yours_exists` is the
/// golfer's, and a refused step does not clear it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TempoPattern {
    pub beeps: Option<TempoBeeps>,
    /// At least one usable measured downswing in this golfer's sessions (D6).
    pub yours_exists: bool,
}

/// The cycle for `player_id` at `steps` of pace.
///
/// `root` is the data root. `steps` is the session's tap count: positive is Slower, negative is
/// Faster, and zero is the unpaced cycle. The count is not stored. Neither is the answer.
pub fn tempo_pattern(
    root: String,
    player_id: String,
    source: TempoSource,
    steps: i64,
) -> TempoPattern {
    crate::tempo::pattern(&root, &player_id, source, steps)
}
