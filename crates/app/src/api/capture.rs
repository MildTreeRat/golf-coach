//! The captures a session can ask for, in the order it asks, and the one call that stores a
//! photo of one of them. [M50 P2, P6]
//!
//! The phone's list. The words and the order are [`contracts::capture::CAPTURES`], so Dart holds
//! no second copy of the three names (the M50 plan's D8 and D14). A later capture is a row in that
//! table; this function does not name the three. [`record_capture`] runs that row's reader.
//!
//! The view is declared here rather than taken from `contracts`, because the codegen binds only
//! what `app::api` holds (C1), and a row there is borrowed `'static` text that does not cross.
//! The same is why the outcome is a struct: [`contracts::capture::CaptureOutcome`] carries fields
//! on its refusal, and a bridge enum cannot (the crate doc).

use contracts::capture::CAPTURES;

use crate::api::drill::{TapeIn, TapeOutcome};
use crate::api::powder::{PowderIn, PowderOutcome};
use crate::api::record::{PhotoIn, RecordOutcome};

/// One capture, as the phone lists it.
///
/// `id` is [`contracts::capture::CaptureId::as_str`], the stable wire spelling. `rank` is `i64`
/// because that is what crosses (the crate doc); the table's place is the same number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureView {
    pub id: String,
    pub label: String,
    pub prompt: String,
    pub rank: i64,
}

/// P1's table, in ask order.
///
/// A walker reads the slice and does not sort (D10). The registry is the order.
pub fn list_captures() -> Vec<CaptureView> {
    CAPTURES
        .iter()
        .map(|row| CaptureView {
            id: row.id.as_str().to_string(),
            label: row.label.to_string(),
            prompt: row.prompt.to_string(),
            rank: i64::from(row.rank),
        })
        .collect()
}

/// Whether a tape or powder strike joins the block, as [`crate::Ladder`] spells it.
///
/// The monitor has no ladder. The flag is still taken, and ignored there, so one call serves
/// all three (D17). [`CaptureLadder::Count`] is the path the drills had.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureLadder {
    /// Joins the block.
    Count,
    /// Stored on the club, off the ladder.
    Leave,
}

/// The photo the id names. The other slots are not read.
///
/// One slot is set: the monitor's, the tape's or the powder's. An enum would carry the photo,
/// and a bridge enum carries no fields (the crate doc), so the unset slots are `None`.
#[derive(Debug, Clone, PartialEq)]
pub struct CapturePhoto {
    /// Set when the id is `launch_monitor`.
    pub monitor: Option<PhotoIn>,
    /// Set when the id is `impact_tape`.
    pub tape: Option<TapeIn>,
    /// Set when the id is `foot_powder`.
    pub powder: Option<PowderIn>,
}

/// [`contracts::capture::CaptureStep`], declared here because the bridge binds only what
/// `app::api` holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureStepView {
    /// The monitor's review.
    Review,
    /// One tap on the tape's mark.
    Tap,
    /// "Missed the tape?".
    MissedTheTape,
    /// Two taps on the powder strip.
    TwoTaps,
    /// "No divot".
    NoDivot,
    /// Which way the golfer was hitting.
    Direction,
}

/// What the loop does with this photo, beside the capture's own outcome.
///
/// `retries` and `sentence` are a refusal. `step` is the capture's own step. Neither is an
/// accept. The outcome that capture already returns is the one of `monitor`, `tape` and `powder`
/// that is set. A record call's `Err`, an unknown id and a missing photo set none of them.
#[derive(Debug, Clone, PartialEq)]
pub struct CaptureRecord {
    /// The loop asks for this photo again (D19). True only for a refusal.
    pub retries: bool,
    /// The refusal's sentence. Set only when [`CaptureRecord::retries`] is set.
    pub sentence: Option<String>,
    /// The step this capture already shows. Set when the reader took the photo and that step remains.
    pub step: Option<CaptureStepView>,
    /// `record_photo`'s answer, when the id was the launch monitor and the call answered.
    pub monitor: Option<RecordOutcome>,
    /// `record_tape_photo`'s answer, when the id was the impact tape and the call answered.
    pub tape: Option<TapeOutcome>,
    /// `record_powder_photo`'s answer, when the id was the foot powder and the call answered.
    pub powder: Option<PowderOutcome>,
}

/// Store one photo of the capture `id` names, through that capture's reader.
///
/// `id` is [`CaptureView::id`]. `ladder` reaches the tape and the powder. The monitor has no
/// ladder, so the flag is ignored there. An unknown id refuses with a sentence and stores
/// nothing. The answer is the loop's: ask again only on a refusal, and keep the capture's own
/// outcome beside it.
pub fn record_capture(id: String, photo: CapturePhoto, ladder: CaptureLadder) -> CaptureRecord {
    crate::capture_record::record_capture_with(
        &id,
        photo,
        ladder,
        &mut crate::drill::read_photo,
        &mut crate::powder::read_photo,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The wire is the registry, in the slice's order, with each id in its stable spelling.
    #[test]
    fn list_captures_returns_the_registry_in_ask_order() {
        let got = list_captures();
        assert_eq!(got.len(), CAPTURES.len());
        for (row, source) in got.iter().zip(CAPTURES.iter()) {
            assert_eq!(row.id, source.id.as_str());
            assert_eq!(row.label, source.label);
            assert_eq!(row.prompt, source.prompt);
            assert_eq!(row.rank, i64::from(source.rank));
        }
        let ids: Vec<&str> = got.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["launch_monitor", "impact_tape", "foot_powder"]);
        let labels: Vec<&str> = got.iter().map(|row| row.label.as_str()).collect();
        assert_eq!(labels, ["Launch monitor", "Impact tape", "Foot powder"]);
    }
}
