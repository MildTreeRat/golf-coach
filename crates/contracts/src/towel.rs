//! The towel low-point drill's shapes: a stored strike, a club's place on the window ladder, the
//! drill's state, and the window table. [M54 P3]
//!
//! **Another method on the low-point question** (ADR-038's M54 addendum), beside foot powder. The
//! drill store writes these, the ladder (`analysis::towel`, P6) reads them, and the app builds them,
//! so each lives here once, as the powder's live in [`crate::powder`]. [`TowelStrike`] is a
//! [`DrillRecord`] and [`TowelState`] a [`DrillStateDoc`]. **No Python twin**, for [`crate::drill`]'s
//! reason.
//!
//! # Inputs are stored, verdicts are derived
//!
//! A [`TowelStrike`] keeps what was known when it was made: the club and its category, the flag, the
//! inches when there are any, whether they came from the reader or the golfer, and the reader's
//! version (D1, D2, D18). **Inside the window is never stored**, for [`crate::drill`]'s reason, that
//! a stored verdict could disagree with its own numbers. Whether a strike counts is
//! [`TowelStrike::counts`], derived from the flag: a stored flag counts, unclear included (D12).
//!
//! **The inches are `ShotData.low_point`'s** (D2): from the ball, `+` ahead. A clear may carry them
//! only when they are ahead of the ball. A contacted strike's inches, when present, are behind the
//! ball. Zero is the ball, neither ahead nor behind, so it is refused on both. An unclear strike was
//! not judged, so it holds no inches: a number on it would be a reading of a clip that could not be
//! judged (ADR-010 §2). Absent inches are an absent key, and a `null` that arrives reads as absent.
//! A strike with no inches is the flag, not a [`crate::low_point::GroundContact`], which refuses a
//! towel reading that omits the inches (P2).
//!
//! **The category is stored as it was**, and is not checked against today's club map, for
//! [`crate::powder`]'s reason: refusing a stored strike by today's rule would refuse its history.
//! Which clubs the drill offers is checked on the state, through powder's [`offers`] (D14).
//!
//! # The window table
//!
//! A window is *how far behind the ball still counts* (D12). [`TOWEL_WINDOWS_IN`] is that table, in
//! inches behind the ball, widest first. It was copied from the steps [`WINDOWS_IN`](crate::powder::WINDOWS_IN)
//! held on 2026-12-17, and it is not an alias of that constant (C3): a later edit there does not
//! move this table.
//!
//! | Level | 0 | 1 | 2 | 3 | 4 | 5 |
//! |---|---|---|---|---|---|---|
//! | Inches behind | 4.0 | 3.0 | 2.5 | 2.0 | 1.5 | 1.0 |
//!
//! **One table for every category powder's [`offers`] answers yes for** (D14): fairway woods,
//! hybrids, irons and wedges. The driver and the putter are not offered. The ladder's rhythm is the
//! shared one, [`BLOCK_SIZE`](crate::drill::BLOCK_SIZE) and the three beside it, not a copy.
//!
//! Inside a window is `analysis::towel`'s (P6), read off the flag and the inches, never off a field
//! here. A clear is inside every window. A contact farther behind than the window is outside, which
//! is `low_point_in < -W`: on the boundary, `low_point_in == -W`, is not farther, so it is inside. A
//! contact with no inches is outside. Unclear is outside and counts toward the block.
//!
//! # No line, and no clip path
//!
//! A towel is not a powder line, so the state has no line and no second counter. The clip sits
//! beside the strike and is addressed by the strike's id (P4); the strike does not store a path.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::club::{category_of, ClubId};
use crate::drill::{DrillRecord, DrillStateDoc, LevelEntry, BLOCK_SIZE};
use crate::golfer::check_player_id;
use crate::intent::ClubCategory;
use crate::{each, ge, ContractError, Timestamp, Validate};

// --- The window table ---------------------------------------------------------------------------

/// The windows a club's ladder narrows through, inches behind the ball, widest first: index 0 is
/// the widest level, and a level is an index into this. **Copied from
/// [`WINDOWS_IN`](crate::powder::WINDOWS_IN) on 2026-12-17, not an alias of it** (C3, D12).
pub const TOWEL_WINDOWS_IN: [f64; 6] = [4.0, 3.0, 2.5, 2.0, 1.5, 1.0];

/// The window at a level, inches behind the ball, or `None` past the table. One table for every
/// category [`offers`] answers yes for, so the level is the whole key.
pub fn window_in(level: usize) -> Option<f64> {
    TOWEL_WINDOWS_IN.get(level).copied()
}

/// Whether the drill offers a club of this category (D14): powder's [`offers`](crate::powder::offers),
/// the same function. Fairway woods, hybrids, irons and wedges. The driver and the putter are not
/// offered, and `all` is no club's.
pub use crate::powder::offers;

// --- The vocabulary -----------------------------------------------------------------------------

/// Where a club is in the towel drill (D12). **Two stages, not the tape's four**, as the powder
/// drill's are: no recentring and no differential practice, so neither can be stored here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TowelStage {
    /// Ten counted strikes with no window, which set the start level. A club's first stage, and the
    /// one a fresh baseline returns to.
    Baseline,
    /// Blocks of ten against the club's current window, moving in, out or staying.
    Ladder,
}

/// What the clip was judged as (D1). Unclear means it could not be judged. The golfer can change it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TowelFlag {
    /// The club hit the towel. Inches, when present, are behind the ball.
    Contacted,
    /// The club cleared the towel. Inches, when present, are ahead of the ball.
    Cleared,
    /// The clip could not be judged. No inches, and outside every window, and it still counts (D12).
    Unclear,
}

/// Who set the flag and the inches (D1, D18). A stored strike has one: nothing is stored as a
/// reading until the reader or the golfer flags it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TowelSource {
    /// The reader judged the clip.
    Reader,
    /// The golfer set the flag, or changed what the reader had stored.
    Golfer,
}

// --- The strike ------------------------------------------------------------------------------------

/// One strike of the towel drill, one line of `strikes.jsonl` (D1, D2, D18).
///
/// **The flag, the optional inches, the source, the version and the club.** Inside the window is
/// not a field. The inches are [`low_point_in`](Self::low_point_in), `ShotData.low_point`, and they
/// are absent when the flag stands without a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct TowelStrike {
    /// `<install>-<N>` ([`strike_id`](crate::drill::strike_id)), from [`TowelState::strikes_issued`].
    pub strike_id: String,
    /// The golfer, held to the slug rule because the drill's directory is named by it (D17).
    pub player_id: String,
    pub club: ClubId,
    /// The club's category when the strike was made (the module doc says why it is not checked
    /// against today's map).
    pub category: ClubCategory,
    pub captured_at: Timestamp,
    pub flag: TowelFlag,
    /// Inches from the ball, `+` ahead (D2). Absent when the flag stands without a number: a clear
    /// the reader could not scale, a contact it could not measure, or any unclear strike.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low_point_in: Option<f64>,
    /// Who set the flag and the inches.
    pub source: TowelSource,
    /// [`TOWEL_READER_VERSION`](crate::low_point::TOWEL_READER_VERSION) when the strike was stored.
    /// `0` is a legal stamp and means no reader has answered (P2). A negative names nothing.
    pub reader_version: i64,
}

crate::validated!(TowelStrike);

impl TowelStrike {
    /// Whether this strike counts toward its block (D12): every stored flag, unclear included.
    /// **Derived, never stored**, and a `match` so that a flag added is a compile error here until
    /// someone decides, as the powder's [`PowderStrike::counts`](crate::powder::PowderStrike::counts)
    /// is.
    pub fn counts(&self) -> bool {
        match self.flag {
            TowelFlag::Contacted | TowelFlag::Cleared | TowelFlag::Unclear => true,
        }
    }
}

/// The strike's fields and its own [`TowelStrike::counts`], answered as they are.
impl DrillRecord for TowelStrike {
    fn strike_id(&self) -> &str {
        &self.strike_id
    }

    fn player_id(&self) -> &str {
        &self.player_id
    }

    fn club(&self) -> ClubId {
        self.club
    }

    /// The inherent [`TowelStrike::counts`], which the path names before this trait's, so this
    /// delegates rather than recursing, as the powder's does.
    fn counts(&self) -> bool {
        TowelStrike::counts(self)
    }
}

impl Validate for TowelStrike {
    fn validate(&self) -> Result<(), ContractError> {
        check_player_id("TowelStrike", &self.player_id)?;
        // The floor is 0, not the constant: a strike stamped before the reader stays valid after
        // the key moves (P2).
        ge("TowelStrike.reader_version", self.reader_version, 0)?;
        if let Some(inches) = self.low_point_in.filter(|inches| !inches.is_finite()) {
            return Err(refuse(
                "TowelStrike.low_point_in",
                format!("{inches} is not a finite number of inches"),
            ));
        }
        match self.flag {
            TowelFlag::Cleared => {
                // Ahead is `> 0`. Zero is the ball, and behind is a towel hit, which a clear is not.
                if let Some(inches) = self.low_point_in.filter(|inches| *inches <= 0.0) {
                    return Err(refuse(
                        "TowelStrike.low_point_in",
                        format!(
                            "a clear carries inches only when they are ahead of the ball (got \
                             {inches})"
                        ),
                    ));
                }
            }
            TowelFlag::Contacted => {
                // Behind is `< 0`. Ahead would be contact after the ball, which is a clear.
                if let Some(inches) = self.low_point_in.filter(|inches| *inches >= 0.0) {
                    return Err(refuse(
                        "TowelStrike.low_point_in",
                        format!("a contacted strike's inches are behind the ball (got {inches})"),
                    ));
                }
            }
            TowelFlag::Unclear => {
                if self.low_point_in.is_some() {
                    return Err(refuse(
                        "TowelStrike.low_point_in",
                        "an unclear strike was not judged, so it holds no inches",
                    ));
                }
            }
        }
        Ok(())
    }
}

// --- The state -------------------------------------------------------------------------------------

/// One club's place in the towel drill, an entry of `state.json`. The powder's
/// [`PowderClubState`](crate::powder::PowderClubState), on this drill's stages: the ladder is the
/// club's, and a towel has no line of its own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct TowelClubState {
    pub stage: TowelStage,
    /// The club's level, an index into [`TOWEL_WINDOWS_IN`] (0 is the widest). Absent until the
    /// first baseline sets it, and present in every stage after, a fresh baseline included.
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

crate::validated!(TowelClubState);

impl Validate for TowelClubState {
    fn validate(&self) -> Result<(), ContractError> {
        if self.level.is_none() && self.stage != TowelStage::Baseline {
            return Err(refuse(
                "TowelClubState.level",
                "only a club in its first baseline has no level yet",
            ));
        }
        if self.block.len() >= BLOCK_SIZE {
            return Err(refuse(
                "TowelClubState.block",
                format!(
                    "a block is judged at its {BLOCK_SIZE}th counted strike, so a stored one holds \
                     fewer (got {})",
                    self.block.len()
                ),
            ));
        }
        each("TowelClubState.history", &self.history)
    }
}

/// One golfer's low-point drill by towel, `state.json` (D17): each club's place, and the counter
/// the strike ids are drawn from. No line, because a towel is not one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct TowelState {
    pub player_id: String,
    /// Strike ids issued so far, so the next is [`strike_id`](crate::drill::strike_id) of one more.
    pub strikes_issued: i64,
    /// Each club with a drill, in bag order.
    #[serde(default)]
    pub clubs: BTreeMap<ClubId, TowelClubState>,
    /// When this was last written. The lab's import keeps the newer of two.
    pub updated_at: Timestamp,
}

crate::validated!(TowelState);

impl Validate for TowelState {
    fn validate(&self) -> Result<(), ContractError> {
        check_player_id("TowelState", &self.player_id)?;
        ge("TowelState.strikes_issued", self.strikes_issued, 0)?;
        for (club, state) in &self.clubs {
            let owner = format!("TowelState.clubs[{club}]");
            state.validate().map_err(|e| ContractError {
                field: format!("{owner} -> {}", e.field),
                problem: e.problem,
            })?;
            let category = category_of(*club);
            if !offers(category) {
                return Err(refuse(
                    &owner,
                    format!(
                        "the towel drill does not offer a {} club, so it holds no drill",
                        category.as_str()
                    ),
                ));
            }
            if let Some(level) = state.level.filter(|level| *level >= TOWEL_WINDOWS_IN.len()) {
                return Err(refuse(
                    &format!("{owner}.level"),
                    format!(
                        "level {level} is past the window table's {} levels",
                        TOWEL_WINDOWS_IN.len()
                    ),
                ));
            }
        }
        Ok(())
    }
}

/// The state's fields, answered as they are. A towel has no second counter: the powder's
/// `lines_issued` counts lines, and a towel is not a line.
impl DrillStateDoc for TowelState {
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
