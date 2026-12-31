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

use std::path::Path;

use contracts::capture::{
    ask_list, AskSwitches, Capture, CaptureId, CAPTURES, LOW_POINT_SWITCH_ID,
    LOW_POINT_SWITCH_LABEL, TOWEL,
};
use contracts::low_point::LowPointMethod;
use serde_json::Value;
use storage::low_point_pref::{self, LowPointPref};
use storage::StoreError;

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
/// Foot powder stays a row here. The switch the golfer toggles is [`list_switches`].
pub fn list_captures() -> Vec<CaptureView> {
    CAPTURES.iter().copied().map(view_of).collect()
}

/// One switch on Record and Improve, in the order the rows are drawn.
///
/// The stills keep their capture ids. Foot powder's row is the Low point switch: one id,
/// `low_point`, whichever method is selected (the M54 plan's C1). The towel is not a row.
/// [`ask_captures`] is the walk, and it is not this list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchView {
    pub id: String,
    pub label: String,
    /// This row shows the method and can change it.
    pub low_point: bool,
}

/// Launch monitor, impact tape, then Low point.
///
/// Built from [`CAPTURES`] so a later still is a switch here too. Foot powder's place becomes
/// the Low point switch rather than a second low-point row.
pub fn list_switches() -> Vec<SwitchView> {
    CAPTURES
        .iter()
        .map(|row| {
            if row.id == CaptureId::FootPowder {
                SwitchView {
                    id: LOW_POINT_SWITCH_ID.to_string(),
                    label: LOW_POINT_SWITCH_LABEL.to_string(),
                    low_point: true,
                }
            } else {
                SwitchView {
                    id: row.id.as_str().to_string(),
                    label: row.label.to_string(),
                    low_point: false,
                }
            }
        })
        .collect()
}

/// Which switches are on, as [`AskSwitches`] spells them. The bridge binds this struct, not
/// the one in `contracts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AskOn {
    pub launch_monitor: bool,
    pub impact_tape: bool,
    pub low_point: bool,
}

/// The captures this ball asks for, in the order it asks.
///
/// [`ask_list`] builds the vec. This does not sort. An empty `method` is "not read": with Low
/// point on, that is a refusal, because guessing foot powder would practise the wrong drill.
/// With Low point off, the stills do not depend on the method, so the empty string is not stored
/// and not shown.
pub fn ask_captures(method: String, on: AskOn) -> Result<Vec<CaptureView>, String> {
    let switches = AskSwitches {
        launch_monitor: on.launch_monitor,
        impact_tape: on.impact_tape,
        low_point: on.low_point,
    };
    let parsed = if method.is_empty() {
        if on.low_point {
            return Err("the low-point method could not be read".to_string());
        }
        // Both methods ask the stills in the same order. Foot powder here is that shared path,
        // and `low_point` is off, so the call does not ask for a drill.
        LowPointMethod::FootPowder
    } else {
        method_from(&method)?
    };
    Ok(ask_list(parsed, switches)
        .into_iter()
        .map(view_of)
        .collect())
}

/// One method the golfer can pick. `id` is the wire name. `label` is the capture's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodChoice {
    pub id: String,
    pub label: String,
}

/// The phone's low-point preference, plus the words the switch and Settings show.
///
/// `method` is absent when the file could not be read. That is not foot powder: the choices
/// are still here so a new pick can replace the file. `continuous` is false in that case and
/// is not a reading of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowPointPrefView {
    pub method: Option<String>,
    pub method_label: Option<String>,
    pub continuous: bool,
    pub choices: Vec<MethodChoice>,
    /// Why the file was refused. Absent when [`read_low_point_pref`] has a method.
    pub unreadable: Option<String>,
    /// [`LOW_POINT_SWITCH_LABEL`], so Settings does not keep a second copy.
    pub switch_label: String,
}

/// The stored preference, or foot powder and continuous off when the file is absent.
///
/// A file [`low_point_pref::read`] refuses is [`LowPointPrefView::unreadable`], and this does
/// not write. Any other error is the `Err`.
pub fn read_low_point_pref(root: String) -> Result<LowPointPrefView, String> {
    match low_point_pref::read(Path::new(&root)) {
        Ok(pref) => Ok(pref_view(pref, None)),
        Err(StoreError::Unreadable { reason, .. }) => Ok(LowPointPrefView {
            method: None,
            method_label: None,
            continuous: false,
            choices: method_choices(),
            unreadable: Some(reason),
            switch_label: LOW_POINT_SWITCH_LABEL.to_string(),
        }),
        Err(error) => Err(error.to_string()),
    }
}

/// Store the method and continuous setting. Replaces a file the read refused.
///
/// An unknown method is refused and writes nothing.
pub fn write_low_point_pref(root: String, method: String, continuous: bool) -> Result<(), String> {
    let pref = LowPointPref {
        method: method_from(&method)?,
        continuous,
    };
    low_point_pref::write(Path::new(&root), &pref).map_err(|error| error.to_string())
}

fn view_of(row: Capture) -> CaptureView {
    CaptureView {
        id: row.id.as_str().to_string(),
        label: row.label.to_string(),
        prompt: row.prompt.to_string(),
        rank: i64::from(row.rank),
    }
}

fn method_from(name: &str) -> Result<LowPointMethod, String> {
    serde_json::from_value(Value::String(name.to_string()))
        .map_err(|_| format!("unknown low-point method '{name}'"))
}

fn method_wire(method: LowPointMethod) -> String {
    match serde_json::to_value(method).expect("a low-point method serializes") {
        Value::String(name) => name,
        _ => unreachable!("a low-point method serializes to a string"),
    }
}

fn method_label(method: LowPointMethod) -> &'static str {
    match method {
        LowPointMethod::FootPowder => {
            CAPTURES
                .iter()
                .find(|row| row.id == CaptureId::FootPowder)
                .expect("foot powder is a row of CAPTURES")
                .label
        }
        LowPointMethod::Towel => TOWEL.label,
    }
}

fn method_choices() -> Vec<MethodChoice> {
    [LowPointMethod::FootPowder, LowPointMethod::Towel]
        .into_iter()
        .map(|method| MethodChoice {
            id: method_wire(method),
            label: method_label(method).to_string(),
        })
        .collect()
}

fn pref_view(pref: LowPointPref, unreadable: Option<String>) -> LowPointPrefView {
    LowPointPrefView {
        method: Some(method_wire(pref.method)),
        method_label: Some(method_label(pref.method).to_string()),
        continuous: pref.continuous,
        choices: method_choices(),
        unreadable,
        switch_label: LOW_POINT_SWITCH_LABEL.to_string(),
    }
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

    /// The switch the golfer sees is Low point. Foot powder stays in the registry.
    #[test]
    fn list_switches_replaces_foot_powder_with_low_point() {
        let got = list_switches();
        let ids: Vec<&str> = got.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["launch_monitor", "impact_tape", "low_point"]);
        let labels: Vec<&str> = got.iter().map(|row| row.label.as_str()).collect();
        assert_eq!(labels, ["Launch monitor", "Impact tape", "Low point"]);
        assert!(got[2].low_point);
        assert!(!got[0].low_point);
        assert!(!got[1].low_point);
    }

    #[test]
    fn ask_captures_with_foot_powder_and_all_on_is_the_registry() {
        let got = ask_captures("foot_powder".to_string(), all_on()).unwrap();
        let registry = list_captures();
        assert_eq!(got, registry);
    }

    #[test]
    fn ask_captures_with_towel_asks_the_towel_first() {
        let got = ask_captures("towel".to_string(), all_on()).unwrap();
        let ids: Vec<&str> = got.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["towel", "launch_monitor", "impact_tape"]);
        assert_eq!(got[0].label, "Towel");
        assert_eq!(got[0].prompt, contracts::capture::TOWEL.prompt);
        assert_eq!(got[0].rank, 0);
        assert_eq!(got[1].rank, 1);
    }

    #[test]
    fn ask_captures_omits_a_switch_that_is_off() {
        let got = ask_captures(
            "foot_powder".to_string(),
            AskOn {
                launch_monitor: false,
                impact_tape: true,
                low_point: false,
            },
        )
        .unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].id, "impact_tape");
    }

    #[test]
    fn ask_captures_refuses_an_unread_method_when_low_point_is_on() {
        let error = ask_captures(String::new(), all_on()).unwrap_err();
        assert_eq!(error, "the low-point method could not be read");
    }

    #[test]
    fn ask_captures_with_low_point_off_does_not_need_a_method() {
        let got = ask_captures(
            String::new(),
            AskOn {
                launch_monitor: true,
                impact_tape: true,
                low_point: false,
            },
        )
        .unwrap();
        let ids: Vec<&str> = got.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["launch_monitor", "impact_tape"]);
    }

    #[test]
    fn a_missing_preference_reads_as_foot_powder_and_continuous_off() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_str().unwrap().to_string();
        let view = read_low_point_pref(root).unwrap();
        assert_eq!(view.method.as_deref(), Some("foot_powder"));
        assert_eq!(view.method_label.as_deref(), Some("Foot powder"));
        assert!(!view.continuous);
        assert!(view.unreadable.is_none());
        assert_eq!(view.switch_label, "Low point");
        let ids: Vec<&str> = view
            .choices
            .iter()
            .map(|choice| choice.id.as_str())
            .collect();
        assert_eq!(ids, ["foot_powder", "towel"]);
        let labels: Vec<&str> = view
            .choices
            .iter()
            .map(|choice| choice.label.as_str())
            .collect();
        assert_eq!(labels, ["Foot powder", "Towel"]);
        assert!(!storage::low_point_pref::path(dir.path()).exists());
    }

    #[test]
    fn writing_the_method_and_continuous_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_str().unwrap().to_string();
        write_low_point_pref(root.clone(), "towel".to_string(), true).unwrap();
        let view = read_low_point_pref(root).unwrap();
        assert_eq!(view.method.as_deref(), Some("towel"));
        assert_eq!(view.method_label.as_deref(), Some("Towel"));
        assert!(view.continuous);
        assert!(view.unreadable.is_none());
    }

    #[test]
    fn an_unreadable_preference_is_not_foot_powder_and_a_write_replaces_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_str().unwrap().to_string();
        let path = storage::low_point_pref::path(dir.path());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let garbage = b"{\"method\":\"sand\"}";
        std::fs::write(&path, garbage).unwrap();
        let view = read_low_point_pref(root.clone()).unwrap();
        assert!(view.method.is_none());
        assert!(view.method_label.is_none());
        assert!(view.unreadable.is_some());
        assert_eq!(std::fs::read(&path).unwrap(), garbage);
        write_low_point_pref(root.clone(), "foot_powder".to_string(), false).unwrap();
        let replaced = read_low_point_pref(root).unwrap();
        assert_eq!(replaced.method.as_deref(), Some("foot_powder"));
        assert!(replaced.unreadable.is_none());
    }

    #[test]
    fn writing_an_unknown_method_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_str().unwrap().to_string();
        let error = write_low_point_pref(root, "sand".to_string(), false).unwrap_err();
        assert!(error.contains("sand"));
        assert!(!storage::low_point_pref::path(dir.path()).exists());
    }

    fn all_on() -> AskOn {
        AskOn {
            launch_monitor: true,
            impact_tape: true,
            low_point: true,
        }
    }
}
