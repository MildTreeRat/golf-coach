//! The photos a session asks for, in the order it asks. [M50 P1]
//!
//! One row per capture the golfer can turn on: the launch monitor, the impact tape, the foot
//! powder (the M50 plan's D8, D10). Record, Improve and the prompt loop walk this table. A later
//! capture is a row here, plus its reader and its handler, and those three have no handwritten
//! list of names (D8). What a row holds is the label, the prompt sentence and the place (D14).
//! How the photo is taken and stored stays that capture's, and arrives with its handler.
//!
//! What the loop does with one answer is [`CaptureOutcome`] (M50 P3). A refusal is the only
//! answer it asks for again (D19). The review, the tap, "Missed the tape?", the two taps and
//! "No divot" stay that capture's own screen (D14).
//!
//! **Its own table, beside [`crate::drill::DrillTopic`].** That enum is the second segment of a
//! drill's directory, and its two ids are `impact` and `low_point`. The monitor has no drill
//! directory. The tape and the powder are captures a session asks for on Record, where a photo is
//! stored and the ladder stays where it was (D17), so a drill topic cannot name them either.
//!
//! The prompt sentences are the words the camera overlay already shows
//! (`app/ios/Runner/PhotoSource.swift`, `Overlay.hint`), copied here so the registry is the one
//! wording. The label is the switch's name.

/// Which capture a row is.
///
/// The stable id is [`CaptureId::as_str`]. Three variants, and the test locks those three strings
/// in ask order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CaptureId {
    /// The launch monitor's screen.
    LaunchMonitor,
    /// The impact label on the club.
    ImpactTape,
    /// The foot-powder line on the grass.
    FootPowder,
}

impl CaptureId {
    /// The stable id, snake case.
    ///
    /// Spelled for the capture rather than for a drill directory. `launch_monitor` has no drill
    /// id. `impact_tape` is this capture, where `DrillTopic::Impact` is `impact` and the tape
    /// method is `strike_tape`. `foot_powder` is the capture's own name, the same spelling the
    /// powder method uses for its directory, and it is not `low_point`.
    pub const fn as_str(self) -> &'static str {
        match self {
            CaptureId::LaunchMonitor => "launch_monitor",
            CaptureId::ImpactTape => "impact_tape",
            CaptureId::FootPowder => "foot_powder",
        }
    }
}

/// One capture's identity: what it is called, the sentence the prompt shows, and its place.
///
/// A `const` struct of borrowed data, as [`crate::checkpoints::CheckpointSpec`] is. It is a
/// compile-time table, never parsed from JSON and never validated at a boundary, so it carries
/// no [`crate::Validate`] impl.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capture {
    /// Which capture. [`CaptureId::as_str`] is the id a later call matches on.
    pub id: CaptureId,
    /// The switch's name.
    pub label: &'static str,
    /// The sentence over the camera. The phone shows this and does not keep a second copy (D14).
    pub prompt: &'static str,
    /// The place in the ask order. Lower is asked first, and [`CAPTURES`] is stored in this
    /// order, so a walker reads the slice and does not sort (D10).
    pub rank: u8,
}

/// Launch monitor, then impact tape, then foot powder.
///
/// Append a later capture at the end with the next rank. Inserting reorders what the golfer is
/// asked, which D10 fixes.
pub static CAPTURES: &[Capture] = &[
    Capture {
        id: CaptureId::LaunchMonitor,
        label: "Launch monitor",
        prompt: "Fill the frame with the tiles",
        rank: 0,
    },
    Capture {
        id: CaptureId::ImpactTape,
        label: "Impact tape",
        prompt: "Fill the frame with the club head. Keep the hosel in view, shaft up.",
        rank: 1,
    },
    Capture {
        id: CaptureId::FootPowder,
        label: "Foot powder",
        prompt: "Stand where you address the ball, phone top away from you. \
                 Keep the line, the new divot and your next ball in frame.",
        rank: 2,
    },
];

/// What the loop does with one photo.
///
/// Three answers. [`CaptureOutcome::retries`] is true only for a refusal, so an accepted photo
/// and a capture's own step are not asked for again (D19). The step is named so the loop can
/// open the screen that capture already has, and not invent one (D14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureOutcome {
    /// The reader took the photo. The loop moves on.
    Accepted,
    /// The call refused the photo. The loop asks again and keeps `sentence`.
    Refused {
        /// What the call already said. Carried as given.
        sentence: String,
    },
    /// The reader took the photo, and this capture still has its own step.
    OwnStep(CaptureStep),
}

/// The step a capture already shows after a photo the reader took (D14).
///
/// [`CaptureStep::Direction`] is the one the plan's list did not name. A powder photo whose line
/// was found and whose side was not (`PowderNotRead::NoDirection`) is `PowderStatus::NotRead`
/// with `direction_prompt` set, and the card already asks for one tap on the photo. A refusal
/// would ask for the photo again and skip that tap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureStep {
    /// The monitor's review, before the next photo.
    Review,
    /// One tap on the tape's new mark, including a mark that runs off the label.
    Tap,
    /// "Missed the tape?". The crop still takes a tap; that tap is this step's screen.
    MissedTheTape,
    /// Two taps on the powder strip, where the divot starts and where it ends.
    TwoTaps,
    /// "No divot".
    NoDivot,
    /// Which way the golfer was hitting: one tap on the powder photo.
    Direction,
}

/// `record_photo`'s `RecordStatus`, plus the fact that splits a duplicate.
///
/// `crates/app/src/api/record.rs`. A `Duplicate` whose held card is flagged still queues the
/// review: a review can be cut off by the app closing, and the held card's flag is what asks
/// again (`app/lib/src/state/record_flow.dart`). An unflagged duplicate stored nothing, and the
/// same photo answers the same way, so the loop asks for another and keeps the sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MonitorAnswer {
    /// Stored, and nothing asks for a review.
    Read,
    /// Stored, and the review is still to come.
    Flagged,
    /// Already held, and that shot does not need a review. `sentence` is the call's `message`.
    Duplicate {
        /// The already-recorded line.
        sentence: String,
    },
    /// Already held, and that shot's card is still flagged.
    DuplicateStillFlagged,
    /// Nothing was read. `sentence` is the call's `message`.
    Failed {
        /// The reader's line.
        sentence: String,
    },
}

/// `record_tape_photo`'s `TapeStatus`, and the two declarations that answer a waiting strike.
///
/// `crates/app/src/api/drill.rs`. `Picked` and `OffTape` are the tap and "missed the tape" after
/// the golfer has answered, so the step is over. `NeedsPick` is both the reader asking for a tap
/// and a clipped mark, which waits for the same tap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TapeAnswer {
    /// One or two strikes stored where the reader placed them.
    Read,
    /// The golfer's tap stored the strike.
    Picked,
    /// The golfer said the ball missed the tape.
    OffTape,
    /// The mark waits for a tap.
    NeedsPick,
    /// Nothing new on the label. "Missed the tape?" waits.
    NoNewMark,
    /// Nothing was placed. `sentence` is the call's `message`.
    NotRead {
        /// The reader's line.
        sentence: String,
    },
}

/// `record_powder_photo`'s `PowderStatus`, and the two declarations that answer a waiting strike.
///
/// `crates/app/src/api/powder.rs`. `Picked` and `NoDivot` are the two taps and "No divot" after
/// the golfer has answered. `NotRead` is every other unread photo; [`PowderAnswer::NoDirection`]
/// is the one of those whose card asks which way the golfer was hitting, so the status alone
/// does not classify it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PowderAnswer {
    /// One or two strikes stored where the reader placed their divots.
    Read,
    /// The golfer's two taps stored the strike.
    Picked,
    /// The golfer said the club took no turf.
    NoDivot,
    /// The divot waits for two taps.
    NeedsPick,
    /// Nothing new by the line. "No divot" waits.
    NoNewDivot,
    /// The line was found and the side was not. The direction tap waits.
    NoDirection,
    /// Nothing was placed, and the card is not asking for a direction. `sentence` is `message`.
    NotRead {
        /// The reader's line.
        sentence: String,
    },
}

impl CaptureOutcome {
    /// The loop asks for this photo again only on a refusal (D19).
    pub fn retries(&self) -> bool {
        matches!(self, Self::Refused { .. })
    }

    /// Classify `record_photo`'s status.
    pub fn from_monitor(photo: MonitorAnswer) -> Self {
        match photo {
            MonitorAnswer::Read => Self::Accepted,
            MonitorAnswer::Flagged | MonitorAnswer::DuplicateStillFlagged => {
                Self::OwnStep(CaptureStep::Review)
            }
            MonitorAnswer::Duplicate { sentence } | MonitorAnswer::Failed { sentence } => {
                Self::Refused { sentence }
            }
        }
    }

    /// Classify `record_tape_photo`'s status, or a declaration's.
    pub fn from_tape(photo: TapeAnswer) -> Self {
        match photo {
            TapeAnswer::Read | TapeAnswer::Picked | TapeAnswer::OffTape => Self::Accepted,
            TapeAnswer::NeedsPick => Self::OwnStep(CaptureStep::Tap),
            TapeAnswer::NoNewMark => Self::OwnStep(CaptureStep::MissedTheTape),
            TapeAnswer::NotRead { sentence } => Self::Refused { sentence },
        }
    }

    /// Classify `record_powder_photo`'s status, or a declaration's.
    pub fn from_powder(photo: PowderAnswer) -> Self {
        match photo {
            PowderAnswer::Read | PowderAnswer::Picked | PowderAnswer::NoDivot => Self::Accepted,
            PowderAnswer::NeedsPick => Self::OwnStep(CaptureStep::TwoTaps),
            PowderAnswer::NoNewDivot => Self::OwnStep(CaptureStep::NoDivot),
            PowderAnswer::NoDirection => Self::OwnStep(CaptureStep::Direction),
            PowderAnswer::NotRead { sentence } => Self::Refused { sentence },
        }
    }

    /// `Err` from any of the three record calls.
    ///
    /// Each function says `Err` is a refusal or a failure, and not a read of nothing. A read of
    /// nothing is `Failed` or `NotRead`, which [`from_monitor`](Self::from_monitor),
    /// [`from_tape`](Self::from_tape) and [`from_powder`](Self::from_powder) already classify.
    /// The loop keeps this sentence and asks again, as it does for those.
    pub fn from_refusal(sentence: impl Into<String>) -> Self {
        Self::Refused {
            sentence: sentence.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The order, the three ids, and the words. A row that moves, or a sentence that drifts from
    /// the overlay's, fails here.
    #[test]
    fn captures_are_launch_monitor_then_impact_tape_then_foot_powder() {
        let got: Vec<_> = CAPTURES
            .iter()
            .map(|row| (row.rank, row.id.as_str(), row.label, row.prompt))
            .collect();
        assert_eq!(
            got,
            vec![
                (
                    0,
                    "launch_monitor",
                    "Launch monitor",
                    "Fill the frame with the tiles"
                ),
                (
                    1,
                    "impact_tape",
                    "Impact tape",
                    "Fill the frame with the club head. Keep the hosel in view, shaft up.",
                ),
                (
                    2,
                    "foot_powder",
                    "Foot powder",
                    "Stand where you address the ball, phone top away from you. \
                     Keep the line, the new divot and your next ball in frame.",
                ),
            ]
        );
    }

    /// Rank is the row's place in the slice, and each id appears once. The ask order and the
    /// declared place are one fact (D10).
    #[test]
    fn each_rank_is_the_rows_place_and_each_id_is_once() {
        let mut ids: Vec<&str> = CAPTURES.iter().map(|row| row.id.as_str()).collect();
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count, "two captures share an id");
        for (place, row) in CAPTURES.iter().enumerate() {
            assert_eq!(row.rank as usize, place);
        }
    }
}

#[cfg(test)]
mod capture_outcome {
    use super::*;

    fn refused(sentence: &str) -> CaptureOutcome {
        CaptureOutcome::Refused {
            sentence: sentence.to_string(),
        }
    }

    /// Every `RecordStatus`. The sentences are `record.rs`'s own lines, carried unchanged.
    #[test]
    fn each_monitor_status_maps() {
        let already = "This photo is already recorded, so this is the shot it holds.";
        let failed = "This photo could not be read. Retake it, filling the frame with the tiles.";
        let review = CaptureOutcome::OwnStep(CaptureStep::Review);
        assert_eq!(
            CaptureOutcome::from_monitor(MonitorAnswer::Read),
            CaptureOutcome::Accepted
        );
        assert_eq!(CaptureOutcome::from_monitor(MonitorAnswer::Flagged), review);
        assert_eq!(
            CaptureOutcome::from_monitor(MonitorAnswer::Duplicate {
                sentence: already.to_string(),
            }),
            refused(already)
        );
        assert_eq!(
            CaptureOutcome::from_monitor(MonitorAnswer::DuplicateStillFlagged),
            review
        );
        assert_eq!(
            CaptureOutcome::from_monitor(MonitorAnswer::Failed {
                sentence: failed.to_string(),
            }),
            refused(failed)
        );
    }

    /// Every `TapeStatus`, including the two declarations that answer a waiting strike.
    #[test]
    fn each_tape_status_maps() {
        let unread =
            "The label was not found in the photo. Take it again with the whole label in frame.";
        assert_eq!(
            CaptureOutcome::from_tape(TapeAnswer::Read),
            CaptureOutcome::Accepted
        );
        assert_eq!(
            CaptureOutcome::from_tape(TapeAnswer::Picked),
            CaptureOutcome::Accepted
        );
        assert_eq!(
            CaptureOutcome::from_tape(TapeAnswer::OffTape),
            CaptureOutcome::Accepted
        );
        assert_eq!(
            CaptureOutcome::from_tape(TapeAnswer::NeedsPick),
            CaptureOutcome::OwnStep(CaptureStep::Tap)
        );
        assert_eq!(
            CaptureOutcome::from_tape(TapeAnswer::NoNewMark),
            CaptureOutcome::OwnStep(CaptureStep::MissedTheTape)
        );
        assert_eq!(
            CaptureOutcome::from_tape(TapeAnswer::NotRead {
                sentence: unread.to_string(),
            }),
            refused(unread)
        );
    }

    /// Every `PowderStatus`. `NoDirection` is `NotRead` with the direction prompt, and it is not
    /// a refusal: the card is asking for a tap.
    #[test]
    fn each_powder_status_maps() {
        let unread =
            "The powder line was not found in the photo. Take it again with the line in frame.";
        assert_eq!(
            CaptureOutcome::from_powder(PowderAnswer::Read),
            CaptureOutcome::Accepted
        );
        assert_eq!(
            CaptureOutcome::from_powder(PowderAnswer::Picked),
            CaptureOutcome::Accepted
        );
        assert_eq!(
            CaptureOutcome::from_powder(PowderAnswer::NoDivot),
            CaptureOutcome::Accepted
        );
        assert_eq!(
            CaptureOutcome::from_powder(PowderAnswer::NeedsPick),
            CaptureOutcome::OwnStep(CaptureStep::TwoTaps)
        );
        assert_eq!(
            CaptureOutcome::from_powder(PowderAnswer::NoNewDivot),
            CaptureOutcome::OwnStep(CaptureStep::NoDivot)
        );
        assert_eq!(
            CaptureOutcome::from_powder(PowderAnswer::NoDirection),
            CaptureOutcome::OwnStep(CaptureStep::Direction)
        );
        assert_eq!(
            CaptureOutcome::from_powder(PowderAnswer::NotRead {
                sentence: unread.to_string(),
            }),
            refused(unread)
        );
    }

    /// A refusal is the only outcome the loop retries (D19). `Err` is one. A step is not.
    #[test]
    fn only_a_refusal_retries() {
        let call = CaptureOutcome::from_refusal("no club is set");
        assert_eq!(call, refused("no club is set"));
        assert!(call.retries());
        assert!(refused("take it again").retries());
        assert!(!CaptureOutcome::Accepted.retries());
        for step in [
            CaptureStep::Review,
            CaptureStep::Tap,
            CaptureStep::MissedTheTape,
            CaptureStep::TwoTaps,
            CaptureStep::NoDivot,
            CaptureStep::Direction,
        ] {
            match step {
                CaptureStep::Review
                | CaptureStep::Tap
                | CaptureStep::MissedTheTape
                | CaptureStep::TwoTaps
                | CaptureStep::NoDivot
                | CaptureStep::Direction => {
                    assert!(!CaptureOutcome::OwnStep(step).retries(), "{step:?}");
                }
            }
        }
    }
}
