//! C21's typical-value table: a loft, a lie and a length for every slot, each with its source,
//! used only to draw a club whose own value is unknown. [M45 P20]
//!
//! **A head and a shaft cannot be drawn from a blank.** `IronHead`, `WedgeHead`, `PutterHead`,
//! `WoodHead` and `ShaftAssembly` take a loft, a lie and a length as numbers (P13 to P17), because
//! a mesh has no "unknown" angle, and a finding often leaves them out: the Titleist T150's seed has
//! six slots with none of the three (P6's finding 7). So the drawing takes the slot's row here and
//! **says so**: the club view's one line ("Drawn with a typical 5-iron loft: this club's loft is not
//! known", the facade's words, P25), and the left drawer's row for that field stays absent (the
//! plan's rule 6). A value read here is never shown as the club's.
//!
//! That is what makes loft, lie and length different from a head's offset or bounce, a wood's
//! volume or a bag's counts, which are drawn at their shape's typical figure and said nowhere
//! (P14's finding 7, P17, P18): those change how a head looks, while these three are what a golfer
//! reads a club by, and a drawing at a typical loft is a claim about one.
//!
//! # The data is a file
//!
//! `crates/gear/typical.json` sits beside this crate's `Cargo.toml` and is read by
//! `include_str!`, as `contracts`' `devices.json` is: one copy on disk, and data rather than code
//! because each value carries where it came from. Its `_comment` says what each source means.
//! A value is either **the median of the committed findings** that published it for the slot, in
//! their base sets, named in the row (where three or more did), or **recalled**, this phase's
//! figure for a current model, not looked up. `tests/typical.rs` recomputes every median from the
//! files it names, so the figure is measured and not copied, and holds every row drawable at its
//! slot's typical head.

use std::sync::OnceLock;

use contracts::club::ClubId;
use serde::Deserialize;

/// ADR-032 §5's rule, kept for a crate's data: one copy on disk, read at compile time.
const TYPICAL_JSON: &str = include_str!("../typical.json");

/// Which of a club's three drawn numbers came from the table rather than its spec: what the club
/// view's line names. In the order the line would name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TypicalField {
    Loft,
    Lie,
    Length,
}

/// Where one typical value came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypicalSource {
    /// The median of the value as published in the base sets of the findings the row names.
    Findings,
    /// This phase's figure for a current model in the slot, recalled and not looked up, where
    /// fewer than three committed findings gave the value. A sweep's findings would replace it.
    Recalled,
}

/// One typical value and its source.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypicalValue {
    pub value: f64,
    pub source: TypicalSource,
    /// The findings the median was taken over, by id: every one, so the test can recompute it.
    /// Empty for a recalled value.
    #[serde(default)]
    pub findings: Vec<String>,
}

/// One slot's row.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypicalClub {
    pub club: ClubId,
    pub loft_deg: TypicalValue,
    pub lie_deg: TypicalValue,
    pub length_in: TypicalValue,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TypicalFile {
    #[serde(rename = "_comment")]
    _comment: Vec<String>,
    #[serde(rename = "added")]
    _added: String,
    rows: Vec<TypicalClub>,
}

/// Every row, in `ClubId`'s order (bag order), parsed once.
pub fn typical_table() -> &'static [TypicalClub] {
    static ROWS: OnceLock<Vec<TypicalClub>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let parsed: TypicalFile = serde_json::from_str(TYPICAL_JSON)
            .expect("typical.json ships in this crate and parses");
        parsed.rows
    })
}

/// The slot's row. The table has one for every slot, in order (`tests/typical.rs` holds both),
/// so this indexes rather than searches, and a slot added to `ClubId` without a row fails that
/// test rather than drawing some other slot's club.
pub fn typical_for(club: ClubId) -> &'static TypicalClub {
    &typical_table()[club as usize]
}
