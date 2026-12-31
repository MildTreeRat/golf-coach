//! `contracts::low_point`: one answer to *where the club met the ground*, each method declaring what
//! it sees. [M44 P2]
//!
//! **No Python twin and no vector**: nothing makes a `GroundContact` before the powder reader (P18 to
//! P22), so this holds the shape to what it can be held to on its own (the M44 plan's C1, ADR-038
//! clause 1). Foot powder sees a divot's start and end, its low point only as an estimate, and no
//! angle of attack. A value on a quantity the method cannot see is refused both when assembled in code
//! and when read from JSON, an estimated low point is accepted like a measured one, a non-finite value
//! is refused, a version off the ledger is refused, and the wire names are pinned, because the powder
//! store (P7) writes the method's name to disk and the app (P14 on) reads it.
//!
//! M54's towel is the second method. It estimates the low point and sees no divot and no angle of
//! attack. An attack angle is refused, and so is a contact that omits the inches.
//! [`TOWEL_READER_VERSION`] is 2 since the reader was gated on the real clips (P22). Foot powder's sight and
//! its ledger are unchanged.

use contracts::low_point::{
    GroundContact, LowPointMethod, LowPointSight, Sight, POWDER_READER_VERSION,
    TOWEL_READER_VERSION,
};
use contracts::Validate;
use serde_json::{json, Value};

/// A powder reading, with the angle of attack it can never see left out.
fn powder(start: Option<f64>, end: Option<f64>, low_point: Option<f64>) -> GroundContact {
    GroundContact {
        divot_start_in: start,
        divot_end_in: end,
        low_point_in: low_point,
        attack_angle_deg: None,
        method: LowPointMethod::FootPowder,
        method_version: POWDER_READER_VERSION,
    }
}

#[test]
fn foot_powder_measures_the_divot_estimates_the_low_point_and_never_sees_the_angle() {
    assert_eq!(
        LowPointMethod::FootPowder.sees(),
        LowPointSight {
            divot_start: Sight::Measured,
            divot_end: Sight::Measured,
            low_point: Sight::Estimated,
            attack_angle: Sight::Unseen,
        }
    );
}

#[test]
fn an_attack_angle_on_a_powder_reading_is_refused() {
    let mut reading = powder(Some(1.2), Some(4.0), Some(2.6));
    reading.attack_angle_deg = Some(-4.5);
    let err = reading.validate().unwrap_err();
    assert_eq!(err.field, "GroundContact.attack_angle_deg");
    assert_eq!(
        err.to_string(),
        "GroundContact.attack_angle_deg: foot_powder cannot see the angle of attack, so it holds \
         no value there (got -4.5)"
    );
    // Not even level: 0 is a claim, and a divot cannot make it.
    reading.attack_angle_deg = Some(0.0);
    assert!(reading.validate().is_err());
}

#[test]
fn an_attack_angle_on_a_powder_reading_is_refused_when_read_from_json() {
    let wire = json!({
        "divot_start_in": 1.2, "divot_end_in": 4.0, "attack_angle_deg": -4.5,
        "method": "foot_powder", "method_version": 1,
    });
    let err = serde_json::from_value::<GroundContact>(wire).unwrap_err();
    assert!(
        err.to_string().contains("GroundContact.attack_angle_deg"),
        "the refusal names the field: {err}"
    );
}

#[test]
fn an_estimated_low_point_is_accepted_beside_the_measured_divot() {
    let reading = powder(Some(1.2), Some(4.0), Some(2.6));
    assert_eq!(reading.validate(), Ok(()));
    let back: GroundContact =
        serde_json::from_value(serde_json::to_value(reading).unwrap()).unwrap();
    assert_eq!(back, reading);
    // A start before the line is a fat strike, negative and held, never clamped to the line.
    let fat = powder(Some(-0.8), Some(2.0), Some(0.6));
    assert_eq!(fat.validate(), Ok(()));
}

#[test]
fn each_quantity_the_method_sees_may_be_held_alone() {
    for reading in [
        powder(Some(1.2), None, None),
        powder(None, Some(4.0), None),
        powder(None, None, Some(2.6)),
        powder(None, None, None),
    ] {
        assert_eq!(reading.validate(), Ok(()), "{reading:?}");
    }
}

#[test]
fn a_non_finite_value_is_refused_on_every_quantity() {
    let nan = powder(Some(f64::NAN), Some(4.0), None)
        .validate()
        .unwrap_err();
    assert_eq!(nan.field, "GroundContact.divot_start_in");
    assert_eq!(
        nan.to_string(),
        "GroundContact.divot_start_in: NaN is not a finite number of inches"
    );
    let end = powder(Some(1.2), Some(f64::INFINITY), None)
        .validate()
        .unwrap_err();
    assert_eq!(end.field, "GroundContact.divot_end_in");
    let low = powder(None, None, Some(f64::NEG_INFINITY))
        .validate()
        .unwrap_err();
    assert_eq!(low.field, "GroundContact.low_point_in");
}

#[test]
fn a_version_off_the_ledger_is_refused() {
    for version in [0, -1] {
        let mut reading = powder(Some(1.2), Some(4.0), None);
        reading.method_version = version;
        let err = reading.validate().unwrap_err();
        assert_eq!(err.field, "GroundContact.method_version");
        assert_eq!(
            err.to_string(),
            format!("GroundContact.method_version: {version} is not >= 1")
        );
    }
}

#[test]
fn the_wire_names_are_pinned() {
    assert_eq!(
        serde_json::to_value(LowPointMethod::FootPowder).unwrap(),
        json!("foot_powder")
    );
    assert_eq!(
        serde_json::to_value(LowPointMethod::FootPowder.sees()).unwrap(),
        json!({
            "divot_start": "measured", "divot_end": "measured",
            "low_point": "estimated", "attack_angle": "unseen",
        })
    );
    assert_eq!(
        serde_json::to_value(powder(Some(1.2), Some(4.0), Some(2.6))).unwrap(),
        json!({
            "divot_start_in": 1.2, "divot_end_in": 4.0, "low_point_in": 2.6,
            "method": "foot_powder", "method_version": POWDER_READER_VERSION,
        })
    );
    // And the other way, with every key spelled as it is written.
    let read: GroundContact = serde_json::from_value(json!({
        "divot_start_in": -0.5, "divot_end_in": 3.0,
        "method": "foot_powder", "method_version": POWDER_READER_VERSION,
    }))
    .unwrap();
    assert_eq!(read, powder(Some(-0.5), Some(3.0), None));
}

#[test]
fn an_unread_quantity_is_an_absent_key_and_a_null_still_reads_as_absent() {
    let written = serde_json::to_value(powder(Some(1.2), Some(4.0), None)).unwrap();
    let mut keys: Vec<&str> = written
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["divot_end_in", "divot_start_in", "method", "method_version"],
        "no null on the wire: {written}"
    );
    assert!(!written.to_string().contains("null"));

    let absent: GroundContact = serde_json::from_value(json!({
        "method": "foot_powder", "method_version": POWDER_READER_VERSION,
    }))
    .unwrap();
    assert_eq!(absent, powder(None, None, None));
    let null: GroundContact = serde_json::from_value(json!({
        "divot_start_in": null, "divot_end_in": null, "low_point_in": null,
        "attack_angle_deg": null, "method": "foot_powder", "method_version": POWDER_READER_VERSION,
    }))
    .unwrap();
    assert_eq!(null, powder(None, None, None));
}

#[test]
fn an_unknown_method_is_refused() {
    let wire: Value =
        json!({"divot_start_in": 1.0, "method": "launch_monitor", "method_version": 1});
    assert!(serde_json::from_value::<GroundContact>(wire).is_err());
}

/// The ledger starts at 1, and 0 is no entry (the constant's doc). Bumping it is a deliberate act
/// with a ledger line beside it, so this line moves with that line, in the same change: 3 is the
/// reader that registers on the turf with the soil left out (the M44 plan's P28b).
#[test]
fn the_powder_reader_version_is_the_last_entry_on_its_ledger() {
    assert_eq!(POWDER_READER_VERSION, 3);
}

/// A towel reading. The inches are the whole of what it sees; the divot and the angle stay absent.
fn towel(low_point: Option<f64>) -> GroundContact {
    GroundContact {
        divot_start_in: None,
        divot_end_in: None,
        low_point_in: low_point,
        attack_angle_deg: None,
        method: LowPointMethod::Towel,
        method_version: TOWEL_READER_VERSION,
    }
}

#[test]
fn towel_estimates_the_low_point_and_sees_neither_a_divot_nor_an_angle() {
    assert_eq!(
        LowPointMethod::Towel.sees(),
        LowPointSight {
            divot_start: Sight::Unseen,
            divot_end: Sight::Unseen,
            low_point: Sight::Estimated,
            attack_angle: Sight::Unseen,
        }
    );
}

#[test]
fn an_attack_angle_on_a_towel_low_point_is_refused() {
    let mut reading = towel(Some(-2.5));
    reading.attack_angle_deg = Some(-4.5);
    let err = reading.validate().unwrap_err();
    assert_eq!(err.field, "GroundContact.attack_angle_deg");
    assert_eq!(
        err.to_string(),
        "GroundContact.attack_angle_deg: towel cannot see the angle of attack, so it holds no \
         value there (got -4.5)"
    );
    reading.attack_angle_deg = Some(0.0);
    assert!(reading.validate().is_err());
}

#[test]
fn an_attack_angle_on_a_towel_low_point_is_refused_when_read_from_json() {
    let wire = json!({
        "low_point_in": -2.5, "attack_angle_deg": -4.5,
        "method": "towel", "method_version": 0,
    });
    let err = serde_json::from_value::<GroundContact>(wire).unwrap_err();
    assert!(
        err.to_string().contains("GroundContact.attack_angle_deg"),
        "the refusal names the field: {err}"
    );
}

#[test]
fn a_divot_on_a_towel_low_point_is_refused() {
    let mut start = towel(Some(-2.5));
    start.divot_start_in = Some(1.2);
    let err = start.validate().unwrap_err();
    assert_eq!(err.field, "GroundContact.divot_start_in");
    assert_eq!(
        err.to_string(),
        "GroundContact.divot_start_in: towel cannot see the divot's start, so it holds no value \
         there (got 1.2)"
    );
    let mut end = towel(Some(-2.5));
    end.divot_end_in = Some(4.0);
    assert_eq!(
        end.validate().unwrap_err().field,
        "GroundContact.divot_end_in"
    );
}

#[test]
fn inches_missing_on_a_towel_low_point_are_refused() {
    let err = towel(None).validate().unwrap_err();
    assert_eq!(err.field, "GroundContact.low_point_in");
    assert_eq!(
        err.to_string(),
        "GroundContact.low_point_in: towel estimates the low point, so the inches are required"
    );
}

#[test]
fn inches_missing_on_a_towel_low_point_are_refused_when_read_from_json() {
    let absent = json!({"method": "towel", "method_version": 0});
    let err = serde_json::from_value::<GroundContact>(absent).unwrap_err();
    assert!(
        err.to_string().contains("GroundContact.low_point_in"),
        "the refusal names the field: {err}"
    );
    let null = json!({
        "low_point_in": null, "method": "towel", "method_version": 0,
    });
    assert!(serde_json::from_value::<GroundContact>(null).is_err());
}

#[test]
fn a_towel_low_point_estimate_is_accepted() {
    // Behind the ball is the towel hit. Ahead is a contact after the ball. The sign rule
    // belongs to the strike, not to this shape.
    let behind = towel(Some(-2.5));
    assert_eq!(behind.validate(), Ok(()));
    let ahead = towel(Some(1.5));
    assert_eq!(ahead.validate(), Ok(()));
    let back: GroundContact =
        serde_json::from_value(serde_json::to_value(behind).unwrap()).unwrap();
    assert_eq!(back, behind);
}

#[test]
fn a_non_finite_towel_low_point_is_refused() {
    let err = towel(Some(f64::NAN)).validate().unwrap_err();
    assert_eq!(err.field, "GroundContact.low_point_in");
    assert_eq!(
        err.to_string(),
        "GroundContact.low_point_in: NaN is not a finite number of inches"
    );
}

#[test]
fn a_negative_towel_low_point_version_is_refused_and_zero_is_legal() {
    let mut reading = towel(Some(-2.5));
    reading.method_version = -1;
    let err = reading.validate().unwrap_err();
    assert_eq!(err.field, "GroundContact.method_version");
    assert_eq!(
        err.to_string(),
        "GroundContact.method_version: -1 is not >= 0"
    );
    assert_eq!(towel(Some(-2.5)).validate(), Ok(()));
}

#[test]
fn the_towel_low_point_wire_name_is_pinned() {
    assert_eq!(
        serde_json::to_value(LowPointMethod::Towel).unwrap(),
        json!("towel")
    );
    assert_eq!(
        serde_json::to_value(LowPointMethod::Towel.sees()).unwrap(),
        json!({
            "divot_start": "unseen", "divot_end": "unseen",
            "low_point": "estimated", "attack_angle": "unseen",
        })
    );
    assert_eq!(
        serde_json::to_value(towel(Some(-2.5))).unwrap(),
        json!({
            "low_point_in": -2.5, "method": "towel", "method_version": TOWEL_READER_VERSION,
        })
    );
}

/// 2 since the reader was gated on the real clips (the constant's doc). P22 moved this line with that line.
#[test]
fn the_towel_low_point_reader_version_is_the_last_entry_on_its_ledger() {
    assert_eq!(TOWEL_READER_VERSION, 2);
}
