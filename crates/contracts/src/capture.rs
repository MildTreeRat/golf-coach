//! The photos a session asks for, in the order it asks. [M50 P1]
//!
//! One row per capture the golfer can turn on: the launch monitor, the impact tape, the foot
//! powder (the M50 plan's D8, D10). Record, Improve and the prompt loop walk this table. A later
//! capture is a row here, plus its reader and its handler, and those three have no handwritten
//! list of names (D8). What a row holds is the label, the prompt sentence and the place (D14).
//! How the photo is taken and stored stays that capture's, and arrives with its handler.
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
