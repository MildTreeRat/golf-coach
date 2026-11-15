//! The low-point drill's shapes: a stored strike, the line it was hit off, a club's place on the
//! window ladder, the drill's state, and the window table. [M44 P6]
//!
//! **The second drill on the core** ([`crate::drill`]'s *The core two drills share*, ADR-038 clause
//! 2). The drill store (`storage::drill_store`, P7) writes these, the drill's judgments
//! (`analysis::powder`, P8) read them, and the app's facade (`crates/app`'s `powder`, P10 to P12)
//! builds them, so each lives here once, as the tape's live in [`crate::drill`] (ADR-038 clauses 4,
//! 7 and 8, the M44 plan's C3 to C7). [`PowderStrike`] is a [`DrillRecord`] and [`PowderState`] a
//! [`DrillStateDoc`], so the shared store, the shared rhythm and the lab's merge take them as they
//! take the tape's. **No Python twin**, for [`crate::drill`]'s reason.
//!
//! **The tape's vocabulary is reused only where it would not have to grow.** Its sources, its
//! reasons and its stages are each listed by a `match` with no wildcard in M46's tests, so a
//! `declared_no_divot` source, a `no_line` reason or a refusal of the tape's two other stages added
//! there would edit the tape drill (the M44 plan's rule 11, its P3 finding 2). So the powder drill
//! has [`PowderSource`], [`PowderNotRead`] and [`PowderStage`] of its own. What it takes from
//! [`crate::drill`] unchanged: the ids' spelling ([`strike_id`](crate::drill::strike_id) and
//! [`crop_file`]), the history's entry ([`LevelEntry`]) and the rhythm's constants
//! ([`BLOCK_SIZE`] and the three beside it, the plan's D7 and C6).
//!
//! # Inputs are stored, verdicts are derived
//!
//! A [`PowderStrike`] keeps what was known when it was made: the club and its category, the line and
//! its place on it, the stage, the window at the time, **the divot's start and end in inches from
//! the line, + after it** toward the target, how they were got and the reader's version (C3,
//! ADR-038 clause 4). **Inside the window, ball first and the estimated low point are never
//! stored**, for [`crate::drill`]'s reason, that a stored verdict could disagree with its own
//! numbers. All three are `analysis::powder`'s (P8): inside reads the start alone (ADR-038 clause
//! 6), and the low point is the divot's middle, an estimate that every view names as one (C9,
//! [`crate::low_point::Sight::Estimated`]). Whether a strike counts is [`PowderStrike::counts`],
//! derived from `source` as the tape's is.
//!
//! **A start before the line is negative.** That is a fat strike, a reading like any other, and it is
//! outside every window because every window starts at the line. **A divot ends where it starts or
//! after it**, since the club travels toward the target through the turf, so an end before its start
//! is refused: it is a reading with its two ends swapped, and judging the window on the wrong one is
//! a wrong score (ADR-010 §2). That is this module's rule and not [`crate::low_point`]'s, which holds
//! a method only to what it sees (that module's doc).
//!
//! **The category is stored as it was**, and the window too: neither is checked against today's club
//! map or today's table, for [`crate::drill`]'s reason, that refusing a stored strike by today's rule
//! would refuse its history.
//!
//! # The line is the drill's, not the club's
//!
//! One line of powder is hit off by every club the golfer brings to it, where a tape label is stuck
//! to one club's face (C4, ADR-038 clause 4). So the line in progress, [`PowderLine`], is on
//! [`PowderState`] once, and not on each [`PowderClubState`] as the tape's
//! [`AppliedLabel`](crate::drill::AppliedLabel) is, and the store's diff reference is one
//! `last/line.rgb` per drill (C12, C13).
//!
//! # The window table
//!
//! A window is *the divot starts between the line and W inches after it*: inside is `0 ≤
//! divot_start_in ≤ W` (C5, ADR-038 clause 8). [`WINDOWS_IN`] is what ships, **the user's,
//! provisional**, confirmed when the plan was approved, widest first:
//!
//! | Level | 0 | 1 | 2 | 3 | 4 | 5 |
//! |---|---|---|---|---|---|---|
//! | W (in) | 4.0 | 3.0 | 2.5 | 2.0 | 1.5 | 1.0 |
//!
//! **One table for every category the drill offers** ([`offers`]: fairway woods, hybrids, irons and
//! wedges, the plan's D9), and none for the driver or the putter. **No floor cuts it in M44**, where
//! the tape's tables are to be floored at twice their measured reading error: the powder reader's
//! gate is by eye and measures no inch error (ADR-038 clause 11, the plan's C20), so there is no
//! error to floor at. What revises it is P29's first real ladder, and a table per category is a later
//! milestone's.
//!
//! **A table is indexed by the level a club stores** ([`PowderClubState::level`]), so revising it
//! re-means every stored level, as revising the tape's does. A revision says how stored levels move.
//! Every strike keeps the window it was judged against ([`PowderStrike::window_in`]), so the record
//! does not move with the table.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::club::{category_of, ClubId};
use crate::drill::{crop_file, DrillRecord, DrillStateDoc, LevelEntry, BLOCK_SIZE};
use crate::golfer::check_player_id;
use crate::intent::ClubCategory;
use crate::{each, ge, nested, ContractError, Timestamp, Validate};

// --- The window table ---------------------------------------------------------------------------

/// The windows a club's ladder narrows through, inches after the line, widest first: index 0 is the
/// widest level, and a level is an index into this. **The user's, provisional** (C5, the module doc's
/// table), revised by P29's first real ladder, and cut by no floor in M44 (ADR-038 clause 11).
pub const WINDOWS_IN: [f64; 6] = [4.0, 3.0, 2.5, 2.0, 1.5, 1.0];

/// The window at a level, inches after the line, or `None` past the table. Inside is `0 ≤
/// divot_start_in ≤ W` (C5). One table for every category [`offers`] answers yes for, so the level
/// is the whole key.
pub fn window_in(level: usize) -> Option<f64> {
    WINDOWS_IN.get(level).copied()
}

/// Whether the drill offers a club of this category (D9): the clubs hit off the ground, fairway
/// woods, hybrids, irons and wedges. **The driver and the putter are not offered**, and are listed
/// and greyed out (ADR-038 clause 3), and `all` is no club's.
///
/// A `match` with no wildcard, so a category added to [`ClubCategory`] fails to compile here until
/// someone says whether the drill offers it, rather than defaulting either way.
pub const fn offers(category: ClubCategory) -> bool {
    match category {
        ClubCategory::Wood
        | ClubCategory::Hybrid
        | ClubCategory::LongIron
        | ClubCategory::MidIron
        | ClubCategory::ShortIron
        | ClubCategory::Wedge => true,
        ClubCategory::Driver | ClubCategory::Putter | ClubCategory::All => false,
    }
}

// --- The ids --------------------------------------------------------------------------------------

/// A line's id, `<install>-P<N>` (C3): the phone's install id and `n` from
/// [`PowderState::lines_issued`], one per line sprayed. A strike's id is
/// [`strike_id`](crate::drill::strike_id), from [`PowderState::strikes_issued`], the tape's spelling
/// over the powder drill's own counter.
pub fn line_id(install: &str, n: i64) -> String {
    format!("{install}-P{n}")
}

// --- The vocabulary -----------------------------------------------------------------------------

/// Where a club is in the powder drill (ADR-038 clause 8). **Two stages, not the tape's four** (the
/// plan's D14): no recentring and no differential practice in M44, so neither can be stored here,
/// rather than being refused at run time from the tape's [`DrillStage`](crate::drill::DrillStage).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PowderStage {
    /// Ten counted strikes with no window, which set the start level (C6). A club's first stage, and
    /// the one a fresh baseline returns to.
    Baseline,
    /// Blocks of ten against the club's current window, moving in, out or staying (D7).
    Ladder,
}

/// How a counted strike's divot was got (C3, ADR-038 clause 7). A strike with none of these was not
/// read, and says why in [`PowderStrike::not_read`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PowderSource {
    /// The reader found the new divot and placed its start and end.
    Read,
    /// **A declaration**: the reader found the line and the ball but could not tell the new divot
    /// apart, and the golfer tapped its start, then its end, on the strip (C11). Stored as what it
    /// is, never as a reading.
    Picked,
    /// **A declaration**: the reader saw no new divot, and the golfer said the club took none, a thin
    /// or topped strike or a clean pick off the turf (C7, D13). No position, counted, and outside
    /// every window: a miss.
    DeclaredNoDivot,
}

/// Why the reader placed no divot (C8, ADR-038 clause 5). Each has its sentence and its
/// [`retake_helps`](PowderNotRead::retake_helps) flag, which belongs to the reason as it does on the
/// tape's [`TapeNotRead`](crate::drill::TapeNotRead), so nothing downstream infers it.
///
/// **The reader's own reasons are `impact::powder`'s** (from P18), which takes no dependency and so
/// cannot name this enum. The facade (P10) maps them across by wire name, as the tape's facade maps
/// `impact::tape`'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PowderNotRead {
    /// No powder line was found in the photo.
    NoLine,
    /// The line and the ball were found, but which side of the line the target is on cannot be said.
    /// A guessed side is a guessed sign on every distance, so the reader refuses (the plan's rule 6).
    /// C8 gave this for a line not near the photo's vertical, read with the golfer's hand; **since
    /// D21** the side is the photo's, from the side of the line its divot runs further onto
    /// (`impact::powder`'s `find_side`), and this is a photo where that does not show: no divot by
    /// the line, one centred on it, or its short side running out of the photo. The app then asks
    /// "Which direction were you hitting in?" (D21 step 3), and the answer is kept for the line.
    /// [M44 P6; since D21, P19]
    NoDirection,
    /// No ball was found, so the photo has no scale to turn pixels into inches (C10).
    NoScale,
    /// The line and the ball were found, and nothing beside the line is new since its last photo.
    /// Where "No divot" is offered (C7).
    NoNewDivot,
    /// The new divot runs out of the photo, so one of its ends cannot be placed.
    DivotClipped,
    /// The photo could not be decoded into pixels.
    DecodeFailed,
    /// **Never the reader's: the facade's**, as the tape's `not_picked` is (C8). The reader could not
    /// tell the new divot apart and asked for a pick, and the golfer moved on without one. The line's
    /// last strip already holds the divot, so a retake would show nothing new, which is why this is
    /// stored rather than dropped.
    NotPicked,
}

impl PowderNotRead {
    /// What the golfer is told. Plain words, with no number in them, since Rust hands every string
    /// the app shows (the plan's rule 8, C18).
    pub const fn sentence(self) -> &'static str {
        match self {
            PowderNotRead::NoLine => {
                "The powder line was not found in the photo. Take it again with the line in frame."
            }
            PowderNotRead::NoDirection => {
                "The line was found, but the divot does not show which way you were hitting. Say \
                 which direction you were hitting in, or take it again with the whole divot in \
                 frame."
            }
            PowderNotRead::NoScale => {
                "No ball was found by the line, so the photo has no scale. Take it again with your \
                 next ball on the line and in frame."
            }
            PowderNotRead::NoNewDivot => {
                "No new divot was found by the line. If the club took turf, take it again with the \
                 divot in frame. If it took none, say so."
            }
            PowderNotRead::DivotClipped => {
                "The new divot runs out of the photo, so where it starts or ends cannot be placed. \
                 Take it again with the whole divot in frame."
            }
            PowderNotRead::DecodeFailed => "The photo could not be opened. Take it again.",
            PowderNotRead::NotPicked => {
                "The new divot could not be told from the old ones, and none was tapped, so this \
                 strike was not placed."
            }
        }
    }

    /// Whether another photo of the same strike could plausibly be read: **every reason but the
    /// facade's own**. Each of the reader's is what the camera caused, and the divot stays on the
    /// grass for a second photo. [`PowderNotRead::NoNewDivot`] is true for the tape's
    /// `no_new_mark`'s reason, that a faint divot may show in a closer photo, and it is also where
    /// "No divot" is offered (C7). [`PowderNotRead::NotPicked`] is false, because the line's last
    /// strip already holds the divot.
    ///
    /// **[`PowderNotRead::DivotClipped`] differs from the tape's `mark_clipped`**, which is false
    /// because the mark landed on the label's edge and every photo of that strike shows the same
    /// edge. A divot runs out of the *photo*, not off anything on the ground, so a photo framed wider
    /// shows all of it.
    pub const fn retake_helps(self) -> bool {
        match self {
            PowderNotRead::NoLine
            | PowderNotRead::NoDirection
            | PowderNotRead::NoScale
            | PowderNotRead::NoNewDivot
            | PowderNotRead::DivotClipped
            | PowderNotRead::DecodeFailed => true,
            PowderNotRead::NotPicked => false,
        }
    }
}

// --- The strike ------------------------------------------------------------------------------------

/// One strike of the low-point drill, one line of `strikes.jsonl` (C3, C13).
///
/// **A divot is its start and its end, or neither.** Each is a measured quantity of foot powder's
/// ([`crate::low_point::LowPointMethod::sees`]), a pick converts two taps into both (C11), and the
/// estimated low point is their middle (C9), so a strike with one has no use and is refused. An
/// absent value is an absent key, as in [`crate::drill`], and a `null` that arrives reads as absent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct PowderStrike {
    /// `<install>-<N>` ([`strike_id`](crate::drill::strike_id)), from
    /// [`PowderState::strikes_issued`].
    pub strike_id: String,
    /// The golfer, held to the slug rule because the drill's directory is named by it (C13).
    pub player_id: String,
    pub club: ClubId,
    /// The club's category when the strike was made (the module doc says why it is not checked
    /// against today's map).
    pub category: ClubCategory,
    /// The line this strike was hit off, `<install>-P<N>` ([`line_id`]).
    pub line_id: String,
    /// This strike's place on its line, from 1. Two new divots in one photo are two strikes, and take
    /// two places (C6).
    pub n_on_line: i64,
    pub captured_at: Timestamp,
    pub stage: PowderStage,
    /// The window this strike was judged against, W inches after the line ([`window_in`] at the
    /// club's level then). **Absent in the baseline**, which is hit with no window (C6), and present
    /// in the ladder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_in: Option<f64>,
    /// Where the divot starts, inches from the line, + after it toward the target. Negative is a fat
    /// strike, which started before the line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divot_start_in: Option<f64>,
    /// Where the divot ends, inches from the line, + after it. Never before the start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divot_end_in: Option<f64>,
    /// How the divot was got, or absent when the strike was not read. Exactly one of this and
    /// [`not_read`](Self::not_read) is present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<PowderSource>,
    /// Why the reader placed no divot, when nothing was placed and nothing declared. Such a strike is
    /// kept and never counted (C6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_read: Option<PowderNotRead>,
    /// [`POWDER_READER_VERSION`](crate::low_point::POWDER_READER_VERSION) when the photo was read.
    pub reader_version: i64,
    /// The strip crop, [`crop_file`] of this strike's id, or absent when the reader had no strip to
    /// cut (a photo not decoded, or one with no line, no direction or no ball, since the strip is
    /// cut along the line at the ball's scale, C10). A read or picked divot is always on one, so it
    /// is always there for those.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<String>,
}

crate::validated!(PowderStrike);

impl PowderStrike {
    /// Whether this strike counts toward its block (C6): read, picked or declared with no divot.
    /// **Derived, never stored**, and a `match` so that a source added is a compile error here until
    /// someone decides, as the tape's [`TapeStrike::counts`](crate::drill::TapeStrike::counts) is.
    pub fn counts(&self) -> bool {
        match self.source {
            Some(PowderSource::Read | PowderSource::Picked | PowderSource::DeclaredNoDivot) => true,
            None => false,
        }
    }

    /// The divot, `(start, end)` in inches from the line, when the strike has one: read or picked.
    pub fn divot(&self) -> Option<(f64, f64)> {
        self.divot_start_in.zip(self.divot_end_in)
    }
}

/// The strike's fields and its own [`PowderStrike::counts`], answered as they are, as the tape's
/// strike answers (ADR-038 clause 2).
impl DrillRecord for PowderStrike {
    fn strike_id(&self) -> &str {
        &self.strike_id
    }

    fn player_id(&self) -> &str {
        &self.player_id
    }

    fn club(&self) -> ClubId {
        self.club
    }

    /// The inherent [`PowderStrike::counts`], which the path names before this trait's, so this
    /// delegates rather than recursing, as the tape's does.
    fn counts(&self) -> bool {
        PowderStrike::counts(self)
    }
}

impl Validate for PowderStrike {
    fn validate(&self) -> Result<(), ContractError> {
        check_player_id("PowderStrike", &self.player_id)?;
        ge("PowderStrike.n_on_line", self.n_on_line, 1)?;
        // 0 is not an entry on the reader's ledger (`POWDER_READER_VERSION`'s doc).
        ge("PowderStrike.reader_version", self.reader_version, 1)?;
        for (field, value) in [
            ("PowderStrike.divot_start_in", self.divot_start_in),
            ("PowderStrike.divot_end_in", self.divot_end_in),
        ] {
            if let Some(value) = value.filter(|v| !v.is_finite()) {
                return Err(refuse(
                    field,
                    format!("{value} is not a finite number of inches"),
                ));
            }
        }
        // Both or neither, naming the end that is missing.
        match (self.divot_start_in, self.divot_end_in) {
            (Some(_), None) => {
                return Err(refuse(
                    "PowderStrike.divot_end_in",
                    "a divot is its start and its end, and this strike holds a start alone",
                ))
            }
            (None, Some(_)) => {
                return Err(refuse(
                    "PowderStrike.divot_start_in",
                    "a divot is its start and its end, and this strike holds an end alone",
                ))
            }
            (Some(start), Some(end)) if end < start => {
                return Err(refuse(
                    "PowderStrike.divot_end_in",
                    format!(
                        "a divot ends where it starts or after it, toward the target (got start \
                         {start}, end {end})"
                    ),
                ))
            }
            _ => {}
        }
        let has_divot = self.divot().is_some();
        match (self.source, self.not_read) {
            (Some(_), Some(reason)) => {
                return Err(refuse(
                    "PowderStrike.not_read",
                    format!(
                        "a strike that was placed or declared names no reason it was not read \
                         (got {})",
                        reason_name(reason)
                    ),
                ))
            }
            (None, None) => {
                return Err(refuse(
                    "PowderStrike.source",
                    "a strike is read, picked, declared with no divot or not read with a reason, \
                     and this one is none of them",
                ))
            }
            (Some(PowderSource::Read | PowderSource::Picked), None) => {
                if !has_divot {
                    return Err(refuse(
                        "PowderStrike.divot_start_in",
                        "a read or picked strike holds the divot's start and end, and this one \
                         does not",
                    ));
                }
                if self.crop.is_none() {
                    return Err(refuse(
                        "PowderStrike.crop",
                        "a read or picked divot is on a strip, and this strike names no crop",
                    ));
                }
            }
            (Some(PowderSource::DeclaredNoDivot), None) => {
                if has_divot {
                    return Err(refuse(
                        "PowderStrike.divot_start_in",
                        "a strike declared with no divot has no position, so it holds no start \
                         or end",
                    ));
                }
            }
            (None, Some(_)) => {
                if has_divot {
                    return Err(refuse(
                        "PowderStrike.divot_start_in",
                        "a strike that was not read has no position, so it holds no start or end",
                    ));
                }
            }
        }
        match (self.stage, self.window_in) {
            (PowderStage::Baseline, Some(window)) => {
                return Err(refuse(
                    "PowderStrike.window_in",
                    format!("the baseline is hit with no window (got {window})"),
                ))
            }
            (PowderStage::Ladder, None) => {
                return Err(refuse(
                    "PowderStrike.window_in",
                    "a ladder strike is judged against a window, and this strike names none",
                ))
            }
            (_, Some(window)) if !(window.is_finite() && window > 0.0) => {
                return Err(refuse(
                    "PowderStrike.window_in",
                    format!("{window} is not a positive, finite number of inches"),
                ))
            }
            _ => {}
        }
        if let Some(crop) = &self.crop {
            let expected = crop_file(&self.strike_id);
            if *crop != expected {
                return Err(refuse(
                    "PowderStrike.crop",
                    format!("a strike's crop is {expected}, not {crop}"),
                ));
            }
        }
        Ok(())
    }
}

/// A reason's wire name, for a refusal's message.
fn reason_name(reason: PowderNotRead) -> &'static str {
    match reason {
        PowderNotRead::NoLine => "no_line",
        PowderNotRead::NoDirection => "no_direction",
        PowderNotRead::NoScale => "no_scale",
        PowderNotRead::NoNewDivot => "no_new_divot",
        PowderNotRead::DivotClipped => "divot_clipped",
        PowderNotRead::DecodeFailed => "decode_failed",
        PowderNotRead::NotPicked => "not_picked",
    }
}

// --- The state -------------------------------------------------------------------------------------

/// The line being hit off now, and how many strikes it has taken (C4). The drill's, not a club's
/// (the module doc).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PowderLine {
    /// `<install>-P<N>` ([`line_id`]).
    pub line_id: String,
    /// The last strike's [`PowderStrike::n_on_line`] on it, so the next strike's is one more.
    pub n_on_line: i64,
}

impl Validate for PowderLine {
    fn validate(&self) -> Result<(), ContractError> {
        ge("PowderLine.n_on_line", self.n_on_line, 1)
    }
}

/// One club's place in the powder drill, an entry of `state.json` (C4). The tape's
/// [`ClubDrillState`](crate::drill::ClubDrillState) less its suggestion and its label: the powder
/// drill suggests nothing (D14), and its line is the drill's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct PowderClubState {
    pub stage: PowderStage,
    /// The club's level, an index into [`WINDOWS_IN`] (0 is the widest). Absent until the first
    /// baseline sets it, and present in every stage after, a fresh baseline included.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<usize>,
    /// The counted strikes of the block or baseline in progress, by id. A block is judged the moment
    /// its tenth lands, so a stored one holds fewer than [`BLOCK_SIZE`].
    #[serde(default)]
    pub block: Vec<String>,
    /// Every judged block and baseline, oldest first ([`LevelEntry`], the tape's, which holds no
    /// stage).
    #[serde(default)]
    pub history: Vec<LevelEntry>,
}

crate::validated!(PowderClubState);

impl Validate for PowderClubState {
    fn validate(&self) -> Result<(), ContractError> {
        if self.level.is_none() && self.stage != PowderStage::Baseline {
            return Err(refuse(
                "PowderClubState.level",
                "only a club in its first baseline has no level yet",
            ));
        }
        if self.block.len() >= BLOCK_SIZE {
            return Err(refuse(
                "PowderClubState.block",
                format!(
                    "a block is judged at its {BLOCK_SIZE}th counted strike, so a stored one holds \
                     fewer (got {})",
                    self.block.len()
                ),
            ));
        }
        each("PowderClubState.history", &self.history)
    }
}

/// One golfer's low-point drill by foot powder, `state.json` (C4, C13): the line being hit off, each
/// club's place, and the counters the ids are drawn from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct PowderState {
    pub player_id: String,
    /// Strike ids issued so far, so the next is [`strike_id`](crate::drill::strike_id) of one more.
    pub strikes_issued: i64,
    /// Line ids issued so far, so the next is [`line_id`] of one more.
    pub lines_issued: i64,
    /// The line being hit off now, absent before the drill's first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<PowderLine>,
    /// Each club with a drill, in bag order.
    #[serde(default)]
    pub clubs: BTreeMap<ClubId, PowderClubState>,
    /// When this was last written. The lab's import keeps the newer of two (C16).
    pub updated_at: Timestamp,
}

crate::validated!(PowderState);

impl Validate for PowderState {
    fn validate(&self) -> Result<(), ContractError> {
        check_player_id("PowderState", &self.player_id)?;
        ge("PowderState.strikes_issued", self.strikes_issued, 0)?;
        ge("PowderState.lines_issued", self.lines_issued, 0)?;
        nested("PowderState.line", self.line.as_ref())?;
        for (club, state) in &self.clubs {
            let owner = format!("PowderState.clubs[{club}]");
            state.validate().map_err(|e| ContractError {
                field: format!("{owner} -> {}", e.field),
                problem: e.problem,
            })?;
            let category = category_of(*club);
            if !offers(category) {
                return Err(refuse(
                    &owner,
                    format!(
                        "the powder drill does not offer a {} club, so it holds no drill",
                        category.as_str()
                    ),
                ));
            }
            if let Some(level) = state.level.filter(|level| *level >= WINDOWS_IN.len()) {
                return Err(refuse(
                    &format!("{owner}.level"),
                    format!(
                        "level {level} is past the window table's {} levels",
                        WINDOWS_IN.len()
                    ),
                ));
            }
        }
        Ok(())
    }
}

/// The state's fields, answered as they are. `lines_issued` is the powder drill's own, as the tape's
/// `labels_issued` is its own ([`crate::drill`]'s doc says why neither is on the trait).
impl DrillStateDoc for PowderState {
    fn player_id(&self) -> &str {
        &self.player_id
    }

    fn updated_at(&self) -> Timestamp {
        self.updated_at
    }

    fn strikes_issued(&self) -> i64 {
        self.strikes_issued
    }
}

fn refuse(field: &str, problem: impl Into<String>) -> ContractError {
    ContractError {
        field: field.to_string(),
        problem: problem.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A refusal names a reason by its wire name, so the two spellings must be one.
    #[test]
    fn a_refusal_spells_the_reason_as_the_wire_does() {
        for reason in [
            PowderNotRead::NoLine,
            PowderNotRead::NoDirection,
            PowderNotRead::NoScale,
            PowderNotRead::NoNewDivot,
            PowderNotRead::DivotClipped,
            PowderNotRead::DecodeFailed,
            PowderNotRead::NotPicked,
        ] {
            assert_eq!(
                serde_json::to_value(reason).unwrap(),
                serde_json::Value::from(reason_name(reason))
            );
        }
    }
}
