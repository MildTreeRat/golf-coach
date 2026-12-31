//! The photos a session asks for, in the order it asks. [M50 P1]
//!
//! One row per capture the golfer can turn on: the launch monitor, the impact tape, the foot
//! powder (the M50 plan's D8, D10). Record, Improve and the prompt loop walk this table. A later
//! capture is a row here, plus its reader and its handler, and those three have no handwritten
//! list of names (D8). What a row holds is the label, the prompt sentence and the place (D14).
//! How the photo is taken and stored stays that capture's, and arrives with its handler.
//!
//! The towel is a fourth capture, and it is not a fourth row. Appending it would ask it on the
//! foot-powder method and put it last. [`ask_list`] answers the ball for the selected method:
//! the towel first, then the two stills, or the slice's order when the method is foot powder,
//! and only the switches that are on (the M54 plan's D8). A whole-swing video is not a capture
//! here, so the list never offers one beside the towel (D7). Dart renders the rows [`ask_list`]
//! returns and does not keep a second list of names (C6).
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

use crate::low_point::LowPointMethod;

/// Which capture a row is.
///
/// The stable id is [`CaptureId::as_str`]. The test on [`CAPTURES`] locks that slice's three
/// strings in ask order. [`CaptureId::Towel`] is asked by [`ask_list`] and is not one of those rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CaptureId {
    /// The launch monitor's screen.
    LaunchMonitor,
    /// The impact label on the club.
    ImpactTape,
    /// The foot-powder line on the grass.
    FootPowder,
    /// The towel behind the ball, filmed from the toe side.
    Towel,
}

impl CaptureId {
    /// The stable id, snake case.
    ///
    /// Spelled for the capture rather than for a drill directory. `launch_monitor` has no drill
    /// id. `impact_tape` is this capture, where `DrillTopic::Impact` is `impact` and the tape
    /// method is `strike_tape`. `foot_powder` is the capture's own name, the same spelling the
    /// powder method uses for its directory, and it is not `low_point`. `towel` is the towel
    /// capture, the same spelling its method uses, and it is not a row of [`CAPTURES`].
    pub const fn as_str(self) -> &'static str {
        match self {
            CaptureId::LaunchMonitor => "launch_monitor",
            CaptureId::ImpactTape => "impact_tape",
            CaptureId::FootPowder => "foot_powder",
            CaptureId::Towel => "towel",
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
/// asked, which D10 fixes. The towel is [`TOWEL`], not a row here: its place depends on the
/// method, and [`ask_list`] is what answers it.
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

/// The switch the golfer toggles for either low-point method (the M54 plan's C1).
///
/// It is not a [`CaptureId`]. Foot powder stays `foot_powder` and the towel stays `towel`;
/// [`ask_list`] chooses which of those a ball asks for.
pub const LOW_POINT_SWITCH_ID: &str = "low_point";

/// The label on that switch.
pub const LOW_POINT_SWITCH_LABEL: &str = "Low point";

/// Which of the ball's three switches are on.
///
/// Low point is one switch. [`ask_list`] reads the method and asks foot powder or the towel,
/// never both (the M54 plan's D8). The launch monitor and the impact tape are the stills, and
/// they combine with either method (D7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AskSwitches {
    /// The launch monitor's screen.
    pub launch_monitor: bool,
    /// The impact label on the club.
    pub impact_tape: bool,
    /// Low point, by whichever method is selected.
    pub low_point: bool,
}

/// The towel clip.
///
/// Kept beside [`CAPTURES`] rather than in it, so the foot-powder order stays that slice.
/// [`ask_list`] copies this row and sets [`Capture::rank`] to the place in the list it returns.
/// The sentence is written here so the overlay shows it and does not keep a second copy (D16):
/// the phone on the toe side, and the towel behind the ball. It names no left or right.
pub static TOWEL: Capture = Capture {
    id: CaptureId::Towel,
    label: "Towel",
    prompt: "Set the phone on the toe side, a few inches above the mat, \
             looking across the target line. The towel sits a few inches behind the ball.",
    // No place in `CAPTURES`. `ask_list` writes the place in the list it returns.
    rank: 0,
};

/// The captures this ball asks for, in the order it asks, for the switches that are on.
///
/// Towel selected: the towel, then the launch monitor, then the impact tape. Foot powder
/// selected: the launch monitor, then the impact tape, then foot powder, which is [`CAPTURES`]
/// when all three are on. A switch that is off is absent. The returned [`Capture::rank`] is the
/// place in this list, so a walker reads the vec and does not sort.
pub fn ask_list(method: LowPointMethod, switches: AskSwitches) -> Vec<Capture> {
    let mut rows: Vec<&Capture> = Vec::with_capacity(3);
    match method {
        LowPointMethod::Towel => {
            if switches.low_point {
                rows.push(&TOWEL);
            }
            push_stills(&mut rows, switches);
        }
        LowPointMethod::FootPowder => {
            push_stills(&mut rows, switches);
            if switches.low_point {
                rows.push(registered(CaptureId::FootPowder));
            }
        }
    }
    rows.into_iter()
        .enumerate()
        .map(|(place, row)| {
            let mut copy = *row;
            copy.rank = u8::try_from(place).expect("at most three captures");
            copy
        })
        .collect()
}

/// The two stills, in the order both methods ask them. Low point is the caller's to place.
fn push_stills(rows: &mut Vec<&Capture>, switches: AskSwitches) {
    if switches.launch_monitor {
        rows.push(registered(CaptureId::LaunchMonitor));
    }
    if switches.impact_tape {
        rows.push(registered(CaptureId::ImpactTape));
    }
}

/// A row of [`CAPTURES`]. The towel is [`TOWEL`], and passing it here is a mistake.
fn registered(id: CaptureId) -> &'static Capture {
    CAPTURES
        .iter()
        .find(|row| row.id == id)
        .expect("launch monitor, impact tape and foot powder are rows of CAPTURES")
}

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

    fn ids(rows: &[Capture]) -> Vec<&str> {
        rows.iter().map(|row| row.id.as_str()).collect()
    }

    fn ranks_are_places(rows: &[Capture]) {
        for (place, row) in rows.iter().enumerate() {
            assert_eq!(row.rank as usize, place, "{}", row.id.as_str());
        }
    }

    fn switches(launch_monitor: bool, impact_tape: bool, low_point: bool) -> AskSwitches {
        AskSwitches {
            launch_monitor,
            impact_tape,
            low_point,
        }
    }

    /// Towel selected asks the clip, then the two stills. Powder selected is the registry.
    /// Neither list contains the other method's low point.
    #[test]
    fn ask_list_puts_the_towel_first_and_leaves_powder_in_registry_order() {
        use crate::low_point::LowPointMethod;
        let all = switches(true, true, true);
        let towel = ask_list(LowPointMethod::Towel, all);
        assert_eq!(ids(&towel), ["towel", "launch_monitor", "impact_tape"]);
        assert_eq!(towel[0].label, "Towel");
        assert_eq!(
            towel[0].prompt,
            "Set the phone on the toe side, a few inches above the mat, \
             looking across the target line. The towel sits a few inches behind the ball."
        );
        assert!(towel.iter().all(|row| row.id != CaptureId::FootPowder));
        let powder = ask_list(LowPointMethod::FootPowder, all);
        assert_eq!(powder, CAPTURES.to_vec());
        assert!(powder.iter().all(|row| row.id != CaptureId::Towel));
        ranks_are_places(&towel);
        ranks_are_places(&powder);
    }

    /// A switch that is off is absent, and the method's order holds for every subset.
    #[test]
    fn ask_list_omits_a_switch_that_is_off() {
        use crate::low_point::LowPointMethod;
        let cases: [(LowPointMethod, AskSwitches, &[&str]); 16] = [
            (
                LowPointMethod::Towel,
                switches(true, true, true),
                &["towel", "launch_monitor", "impact_tape"],
            ),
            (
                LowPointMethod::Towel,
                switches(false, true, true),
                &["towel", "impact_tape"],
            ),
            (
                LowPointMethod::Towel,
                switches(true, false, true),
                &["towel", "launch_monitor"],
            ),
            (
                LowPointMethod::Towel,
                switches(true, true, false),
                &["launch_monitor", "impact_tape"],
            ),
            (
                LowPointMethod::Towel,
                switches(true, false, false),
                &["launch_monitor"],
            ),
            (
                LowPointMethod::Towel,
                switches(false, true, false),
                &["impact_tape"],
            ),
            (
                LowPointMethod::Towel,
                switches(false, false, true),
                &["towel"],
            ),
            (LowPointMethod::Towel, switches(false, false, false), &[]),
            (
                LowPointMethod::FootPowder,
                switches(true, true, true),
                &["launch_monitor", "impact_tape", "foot_powder"],
            ),
            (
                LowPointMethod::FootPowder,
                switches(false, true, true),
                &["impact_tape", "foot_powder"],
            ),
            (
                LowPointMethod::FootPowder,
                switches(true, false, true),
                &["launch_monitor", "foot_powder"],
            ),
            (
                LowPointMethod::FootPowder,
                switches(true, true, false),
                &["launch_monitor", "impact_tape"],
            ),
            (
                LowPointMethod::FootPowder,
                switches(true, false, false),
                &["launch_monitor"],
            ),
            (
                LowPointMethod::FootPowder,
                switches(false, true, false),
                &["impact_tape"],
            ),
            (
                LowPointMethod::FootPowder,
                switches(false, false, true),
                &["foot_powder"],
            ),
            (
                LowPointMethod::FootPowder,
                switches(false, false, false),
                &[],
            ),
        ];
        for (method, on, want) in cases {
            let got = ask_list(method, on);
            assert_eq!(ids(&got), want, "{method:?} {on:?}");
            ranks_are_places(&got);
            for row in &got {
                let source = if row.id == CaptureId::Towel {
                    &TOWEL
                } else {
                    registered(row.id)
                };
                assert_eq!(row.label, source.label);
                assert_eq!(row.prompt, source.prompt);
            }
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
