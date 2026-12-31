//! One photo of one capture, stored by that capture's reader. [M50 P6]
//!
//! The phone calls [`crate::api::capture::record_capture`], which passes the real readers.
//! [`record_capture_with`] is the same call with the readers given, so a test can stand in for
//! the tape and the powder the way [`crate::drill::record_tape_photo_with_ladder`] does. The
//! monitor's reader is the screen reader inside [`record_photo`](crate::api::record::record_photo),
//! which has no seam: a test gives it boxes.
//!
//! The three record functions are called, not copied. The ladder reaches the tape and the powder
//! through their `with_ladder` calls. It is not an argument of [`record_photo`], which has no
//! ladder, so the flag is ignored there (D17). `TapeIn` and `PowderIn` do not carry it either
//! (P4, P5).

use contracts::capture::{
    CaptureId, CaptureOutcome, CaptureStep, MonitorAnswer, PowderAnswer, TapeAnswer, CAPTURES,
};

use crate::api::capture::{CaptureLadder, CapturePhoto, CaptureRecord, CaptureStepView};
use crate::api::drill::{TapeOutcome, TapeStatus};
use crate::api::powder::{PowderOutcome, PowderStatus};
use crate::api::record::{record_photo, RecordOutcome, RecordStatus};
use crate::drill::record_tape_photo_with_ladder;
use crate::powder::record_powder_photo_with_ladder;
use crate::{drill, powder, Ladder};

/// The ids [`dispatch`] runs, in ask order.
///
/// The same list as [`CAPTURES`], and the test holds them equal, so a row with no handler or a
/// handler with no row fails it (D8). A string reaches a handler only when it is both a row and
/// in this list. A new [`CaptureId`] does not compile in [`dispatch`] until it is named there.
fn handlers() -> &'static [CaptureId] {
    &[
        CaptureId::LaunchMonitor,
        CaptureId::ImpactTape,
        CaptureId::FootPowder,
    ]
}

/// [`record_capture`](crate::api::capture::record_capture) with the readers given.
///
/// An unknown id, a missing photo and a record call's `Err` are refusals and store nothing. A
/// status the reader answered is classified by [`CaptureOutcome`] and returned beside that
/// capture's own outcome, including a refusal, which still carries it.
pub fn record_capture_with(
    id: &str,
    photo: CapturePhoto,
    ladder: CaptureLadder,
    tape_read: &mut drill::Reader<'_>,
    powder_read: &mut powder::Reader<'_>,
) -> CaptureRecord {
    let Some(row) = CAPTURES.iter().find(|row| row.id.as_str() == id) else {
        return refused(format!("'{id}' is not a capture"));
    };
    if !handlers().contains(&row.id) {
        return refused(format!("{} has no handler", row.id.as_str()));
    }
    dispatch(row.id, photo, ladder, tape_read, powder_read)
}

/// The flag the stores take. The wire enum and [`Ladder`] name the same two values.
fn ladder_of(flag: CaptureLadder) -> Ladder {
    match flag {
        CaptureLadder::Count => Ladder::Count,
        CaptureLadder::Leave => Ladder::Leave,
    }
}

fn dispatch(
    id: CaptureId,
    photo: CapturePhoto,
    ladder: CaptureLadder,
    tape_read: &mut drill::Reader<'_>,
    powder_read: &mut powder::Reader<'_>,
) -> CaptureRecord {
    // `stored` is the tape's and the powder's. The monitor arm does not take it: that reader
    // has no ladder, and passing the flag would be a second path (D17).
    let stored = ladder_of(ladder);
    match id {
        CaptureId::LaunchMonitor => match photo.monitor {
            Some(photo) => pack_monitor(record_photo(photo)),
            None => missing(id),
        },
        CaptureId::ImpactTape => match photo.tape {
            Some(photo) => pack_tape(record_tape_photo_with_ladder(photo, tape_read, stored)),
            None => missing(id),
        },
        CaptureId::FootPowder => match photo.powder {
            Some(photo) => pack_powder(record_powder_photo_with_ladder(photo, powder_read, stored)),
            None => missing(id),
        },
        // The towel is a clip, not one of these three photos. `ask_list` names it. The id is
        // not a row of `CAPTURES`, so `record_capture_with` refuses it before this arm; the
        // arm is here so the match names the variant. The store replaces it.
        CaptureId::Towel => refused(format!("{} has no handler", id.as_str())),
    }
}

fn missing(id: CaptureId) -> CaptureRecord {
    refused(format!("no {} photo was given", id.as_str()))
}

fn refused(sentence: impl Into<String>) -> CaptureRecord {
    answered(CaptureOutcome::from_refusal(sentence), None, None, None)
}

/// P3's answer beside the one outcome the call returned. `Err` has no outcome.
fn answered(
    outcome: CaptureOutcome,
    monitor: Option<RecordOutcome>,
    tape: Option<TapeOutcome>,
    powder: Option<PowderOutcome>,
) -> CaptureRecord {
    let (retries, sentence, step) = match outcome {
        CaptureOutcome::Accepted => (false, None, None),
        CaptureOutcome::Refused { sentence } => (true, Some(sentence), None),
        CaptureOutcome::OwnStep(step) => (false, None, Some(step_of(step))),
    };
    CaptureRecord {
        retries,
        sentence,
        step,
        monitor,
        tape,
        powder,
    }
}

fn step_of(step: CaptureStep) -> CaptureStepView {
    match step {
        CaptureStep::Review => CaptureStepView::Review,
        CaptureStep::Tap => CaptureStepView::Tap,
        CaptureStep::MissedTheTape => CaptureStepView::MissedTheTape,
        CaptureStep::TwoTaps => CaptureStepView::TwoTaps,
        CaptureStep::NoDivot => CaptureStepView::NoDivot,
        CaptureStep::Direction => CaptureStepView::Direction,
    }
}

fn said(message: &Option<String>) -> String {
    message.clone().unwrap_or_default()
}

/// Each [`RecordStatus`], and the held card's flag that splits a duplicate (P3).
fn monitor_answer(photo: &RecordOutcome) -> MonitorAnswer {
    match photo.status {
        RecordStatus::Read => MonitorAnswer::Read,
        RecordStatus::Flagged => MonitorAnswer::Flagged,
        RecordStatus::Duplicate if photo.card.as_ref().is_some_and(|card| card.flagged) => {
            MonitorAnswer::DuplicateStillFlagged
        }
        RecordStatus::Duplicate => MonitorAnswer::Duplicate {
            sentence: said(&photo.message),
        },
        RecordStatus::Failed => MonitorAnswer::Failed {
            sentence: said(&photo.message),
        },
    }
}

fn pack_monitor(result: Result<RecordOutcome, String>) -> CaptureRecord {
    match result {
        Ok(outcome) => {
            let answer = CaptureOutcome::from_monitor(monitor_answer(&outcome));
            answered(answer, Some(outcome), None, None)
        }
        Err(sentence) => refused(sentence),
    }
}

/// Each [`TapeStatus`]. `Picked` and `OffTape` are the declarations, classified the same way
/// when a photo's call is not what returned them.
fn tape_answer(photo: &TapeOutcome) -> TapeAnswer {
    match photo.status {
        TapeStatus::Read => TapeAnswer::Read,
        TapeStatus::Picked => TapeAnswer::Picked,
        TapeStatus::OffTape => TapeAnswer::OffTape,
        TapeStatus::NeedsPick => TapeAnswer::NeedsPick,
        TapeStatus::NoNewMark => TapeAnswer::NoNewMark,
        TapeStatus::NotRead => TapeAnswer::NotRead {
            sentence: said(&photo.message),
        },
    }
}

fn pack_tape(result: Result<TapeOutcome, String>) -> CaptureRecord {
    match result {
        Ok(outcome) => {
            let answer = CaptureOutcome::from_tape(tape_answer(&outcome));
            answered(answer, None, Some(outcome), None)
        }
        Err(sentence) => refused(sentence),
    }
}

/// Each [`PowderStatus`]. `NotRead` is [`PowderAnswer::NoDirection`] when the card asks which
/// way the golfer was hitting, and a refusal otherwise (P3).
fn powder_answer(photo: &PowderOutcome) -> PowderAnswer {
    match photo.status {
        PowderStatus::Read => PowderAnswer::Read,
        PowderStatus::Picked => PowderAnswer::Picked,
        PowderStatus::NoDivot => PowderAnswer::NoDivot,
        PowderStatus::NeedsPick => PowderAnswer::NeedsPick,
        PowderStatus::NoNewDivot => PowderAnswer::NoNewDivot,
        PowderStatus::NotRead if photo.direction_prompt.is_some() => PowderAnswer::NoDirection,
        PowderStatus::NotRead => PowderAnswer::NotRead {
            sentence: said(&photo.message),
        },
    }
}

fn pack_powder(result: Result<PowderOutcome, String>) -> CaptureRecord {
    match result {
        Ok(outcome) => {
            let answer = CaptureOutcome::from_powder(powder_answer(&outcome));
            answered(answer, None, None, Some(outcome))
        }
        Err(sentence) => refused(sentence),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::drill::{LabelPoint, LabelShape, TapeOutcome};
    use crate::api::powder::PowderOutcome;
    use crate::api::record::{RecordOutcome, ShotCard};

    #[test]
    fn record_capture_every_row_has_a_handler_and_every_handler_a_row() {
        let rows: Vec<CaptureId> = CAPTURES.iter().map(|row| row.id).collect();
        assert_eq!(handlers(), rows.as_slice());
        for id in handlers() {
            assert!(
                CAPTURES.iter().any(|row| row.id == *id),
                "{} has a handler and no row",
                id.as_str()
            );
        }
    }

    /// The wire flag and the stores' flag are the same two values, each way.
    #[test]
    fn record_capture_ladder_flag_is_the_stores_flag() {
        assert_eq!(ladder_of(CaptureLadder::Count), Ladder::Count);
        assert_eq!(ladder_of(CaptureLadder::Leave), Ladder::Leave);
        assert_eq!(wire(Ladder::Count), CaptureLadder::Count);
        assert_eq!(wire(Ladder::Leave), CaptureLadder::Leave);
    }

    fn wire(flag: Ladder) -> CaptureLadder {
        match flag {
            Ladder::Count => CaptureLadder::Count,
            Ladder::Leave => CaptureLadder::Leave,
        }
    }

    fn card(flagged: bool) -> ShotCard {
        ShotCard {
            session_id: "s".into(),
            swing_id: "w".into(),
            flagged,
            confidence: 1.0,
            warnings: vec![],
            rows: vec![],
        }
    }

    fn monitor(
        status: RecordStatus,
        card: Option<ShotCard>,
        message: Option<&str>,
    ) -> RecordOutcome {
        RecordOutcome {
            status,
            card,
            message: message.map(str::to_string),
            photo_sha256: "abc".into(),
            boxes: 1,
            ms_rust: 0,
        }
    }

    fn assert_accepted(got: &CaptureRecord) {
        assert!(!got.retries);
        assert!(got.sentence.is_none());
        assert!(got.step.is_none());
    }

    fn assert_refused(got: &CaptureRecord, sentence: &str) {
        assert!(got.retries);
        assert_eq!(got.sentence.as_deref(), Some(sentence));
        assert!(got.step.is_none());
    }

    fn assert_step(got: &CaptureRecord, step: CaptureStepView) {
        assert!(!got.retries);
        assert!(got.sentence.is_none());
        assert_eq!(got.step, Some(step));
    }

    #[test]
    fn record_capture_classifies_every_monitor_status() {
        let read = pack_monitor(Ok(monitor(RecordStatus::Read, Some(card(false)), None)));
        assert_accepted(&read);
        assert!(read.monitor.is_some());
        assert!(read.tape.is_none() && read.powder.is_none());

        let flagged = pack_monitor(Ok(monitor(RecordStatus::Flagged, Some(card(true)), None)));
        assert_step(&flagged, CaptureStepView::Review);

        let duplicate = pack_monitor(Ok(monitor(
            RecordStatus::Duplicate,
            Some(card(false)),
            Some("already"),
        )));
        assert_refused(&duplicate, "already");
        assert!(duplicate.monitor.is_some());

        let held = pack_monitor(Ok(monitor(
            RecordStatus::Duplicate,
            Some(card(true)),
            Some("already"),
        )));
        assert_step(&held, CaptureStepView::Review);

        let no_card = pack_monitor(Ok(monitor(RecordStatus::Duplicate, None, Some("already"))));
        assert_refused(&no_card, "already");

        let failed = pack_monitor(Ok(monitor(RecordStatus::Failed, None, Some("retake"))));
        assert_refused(&failed, "retake");
        assert!(failed.monitor.is_some());

        let refused = pack_monitor(Err("no club is set".into()));
        assert_refused(&refused, "no club is set");
        assert!(refused.monitor.is_none());
    }

    fn tape(status: TapeStatus, message: Option<&str>) -> TapeOutcome {
        TapeOutcome {
            status,
            strikes: vec![],
            pending_id: None,
            crop_path: None,
            message: message.map(str::to_string),
            retake_helps: false,
            block_line: String::new(),
            block_result: None,
            suggestion: None,
            label: LabelShape {
                label_type: String::new(),
                aspect: 1.0,
                outline: vec![],
                cross: LabelPoint { x: 0.0, y: 0.0 },
            },
            circle: None,
        }
    }

    #[test]
    fn record_capture_classifies_every_tape_status() {
        for status in [TapeStatus::Read, TapeStatus::Picked, TapeStatus::OffTape] {
            let got = pack_tape(Ok(tape(status, None)));
            assert_accepted(&got);
            assert!(got.tape.is_some());
            assert!(got.monitor.is_none() && got.powder.is_none());
        }
        assert_step(
            &pack_tape(Ok(tape(TapeStatus::NeedsPick, None))),
            CaptureStepView::Tap,
        );
        assert_step(
            &pack_tape(Ok(tape(TapeStatus::NoNewMark, None))),
            CaptureStepView::MissedTheTape,
        );
        let unread = pack_tape(Ok(tape(TapeStatus::NotRead, Some("no label"))));
        assert_refused(&unread, "no label");
        assert!(unread.tape.is_some());
        let refused = pack_tape(Err("not a time".into()));
        assert_refused(&refused, "not a time");
        assert!(refused.tape.is_none());
    }

    fn powder(
        status: PowderStatus,
        message: Option<&str>,
        direction: Option<&str>,
    ) -> PowderOutcome {
        PowderOutcome {
            status,
            strikes: vec![],
            pending_id: None,
            strip_path: None,
            strip: None,
            message: message.map(str::to_string),
            retake_helps: false,
            tap_prompts: vec![],
            no_divot_label: None,
            direction_prompt: direction.map(str::to_string),
            line_note: None,
            guesstimate_note: None,
            block_line: String::new(),
            block_result: None,
        }
    }

    #[test]
    fn record_capture_classifies_every_powder_status() {
        for status in [
            PowderStatus::Read,
            PowderStatus::Picked,
            PowderStatus::NoDivot,
        ] {
            let got = pack_powder(Ok(powder(status, None, None)));
            assert_accepted(&got);
            assert!(got.powder.is_some());
            assert!(got.monitor.is_none() && got.tape.is_none());
        }
        assert_step(
            &pack_powder(Ok(powder(PowderStatus::NeedsPick, None, None))),
            CaptureStepView::TwoTaps,
        );
        assert_step(
            &pack_powder(Ok(powder(PowderStatus::NoNewDivot, None, None))),
            CaptureStepView::NoDivot,
        );
        let direction = pack_powder(Ok(powder(
            PowderStatus::NotRead,
            Some("which way"),
            Some("which way"),
        )));
        assert_step(&direction, CaptureStepView::Direction);
        assert!(direction.powder.is_some());
        let unread = pack_powder(Ok(powder(PowderStatus::NotRead, Some("no line"), None)));
        assert_refused(&unread, "no line");
        assert!(unread.powder.is_some());
        let refused = pack_powder(Err("not a club".into()));
        assert_refused(&refused, "not a club");
        assert!(refused.powder.is_none());
    }
}
