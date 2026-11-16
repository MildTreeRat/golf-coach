//! `contracts::powder`: the low-point drill's stored strike, the line, each club's place on the window
//! ladder, the drill's state and the window table. [M44 P6]
//!
//! **No Python twin and no vector**, as with `tests/drill.rs`: nothing stores a powder strike before
//! the store (P7) and the facade (P10), so this holds the shapes to what they can be held to on their
//! own (the M44 plan's C3 to C7, ADR-038 clauses 4, 7 and 8). Every wire name is pinned, because the
//! store writes them to disk and the app and the lab read them back. A whole strike of each kind, and
//! a whole state, round trips with an absent value as an absent key. Each check `Validate` makes
//! refuses the case it exists for, assembled in code and read from JSON. The window table is C5's,
//! the clubs it offers are D9's, and the two traits of the shared core answer as the fields do,
//! through code that sees only the traits.
//!
//! **The reader's reasons** are held to [`PowderNotRead`] by wire name, one for one less the facade's
//! own, as `tests/drill.rs` holds `impact::tape`'s, since `impact::powder` landed (P18). `impact` is
//! this crate's dev-dependency already, for the tape's tables.

use std::collections::BTreeMap;
use std::fmt::Debug;

use contracts::club::{category_of, ClubId};
use contracts::drill::{
    crop_file, strike_id, DrillRecord, DrillStateDoc, LevelEntry, BASELINE_HOLDS, BLOCK_SIZE,
    MOVE_IN_AT, MOVE_OUT_AT,
};
use contracts::intent::ClubCategory;
use contracts::low_point::{LowPointMethod, Sight, POWDER_READER_VERSION};
use contracts::powder::{
    line_id, offers, window_in, PowderClubState, PowderLine, PowderNotRead, PowderSource,
    PowderStage, PowderState, PowderStrike, WINDOWS_IN,
};
use contracts::{Timestamp, Validate};
use impact::powder::PowderRefusal;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

const WHEN: &str = "2026-11-14T15:00:00Z";

fn when() -> Timestamp {
    Timestamp::parse(WHEN).unwrap()
}

// --- Wire names ---------------------------------------------------------------------------------

/// Each value writes as its wire name and reads back from it.
fn pins_wire_names<T>(table: &[(T, &str)])
where
    T: Serialize + DeserializeOwned + PartialEq + Debug + Copy,
{
    for (value, wire) in table {
        assert_eq!(
            serde_json::to_value(value).unwrap(),
            json!(wire),
            "{value:?}"
        );
        assert_eq!(
            serde_json::from_value::<T>(json!(wire)).unwrap(),
            *value,
            "{wire}"
        );
    }
}

/// A variant added to any of the powder drill's enums fails to compile here until its wire name is
/// in the tables below, as `tests/drill.rs` guards the tape's.
#[allow(dead_code)]
fn every_variant_is_listed(stage: PowderStage, source: PowderSource, reason: PowderNotRead) {
    match stage {
        PowderStage::Baseline | PowderStage::Ladder => {}
    }
    match source {
        PowderSource::Read | PowderSource::Picked | PowderSource::DeclaredNoDivot => {}
    }
    match reason {
        PowderNotRead::NoLine
        | PowderNotRead::NoDirection
        | PowderNotRead::NoScale
        | PowderNotRead::NoNewDivot
        | PowderNotRead::DivotClipped
        | PowderNotRead::DecodeFailed
        | PowderNotRead::NotPicked => {}
    }
}

/// C8's six reasons and the facade's own, in C8's order.
const EVERY_REASON: [(PowderNotRead, &str); 7] = [
    (PowderNotRead::NoLine, "no_line"),
    (PowderNotRead::NoDirection, "no_direction"),
    (PowderNotRead::NoScale, "no_scale"),
    (PowderNotRead::NoNewDivot, "no_new_divot"),
    (PowderNotRead::DivotClipped, "divot_clipped"),
    (PowderNotRead::DecodeFailed, "decode_failed"),
    (PowderNotRead::NotPicked, "not_picked"),
];

/// The one reason the reader never gives: the app's facade stores it for a pick the golfer
/// discarded (C8, as M46 P18's is).
const FACADES_OWN: PowderNotRead = PowderNotRead::NotPicked;

/// The reader's reasons are these, by wire name, one for one and in C8's order, less the facade's
/// own. `impact` cannot see this crate, so `golf-lab read-powder` and the facade (P24) each map an
/// `impact::powder::PowderRefusal` across by its `as_str`. A reason added on either side, or
/// spelled apart, fails here before it reaches a stored strike. [M44 P18, as P6's finding 6 asked]
#[test]
fn every_reason_the_reader_gives_is_one_of_these_by_wire_name() {
    let from_reader: Vec<PowderNotRead> = PowderRefusal::ALL
        .iter()
        .map(|reason| {
            serde_json::from_value(json!(reason.as_str()))
                .unwrap_or_else(|_| panic!("{} is no PowderNotRead", reason.as_str()))
        })
        .collect();
    let ours: Vec<PowderNotRead> = EVERY_REASON
        .iter()
        .map(|(reason, _)| *reason)
        .filter(|reason| *reason != FACADES_OWN)
        .collect();
    assert_eq!(from_reader, ours);
    assert!(
        PowderRefusal::ALL
            .iter()
            .all(|reason| reason.as_str() != "not_picked"),
        "the reader gives the facade's own reason"
    );
}

#[test]
fn every_wire_name_is_pinned() {
    pins_wire_names(&[
        (PowderStage::Baseline, "baseline"),
        (PowderStage::Ladder, "ladder"),
    ]);
    pins_wire_names(&[
        (PowderSource::Read, "read"),
        (PowderSource::Picked, "picked"),
        (PowderSource::DeclaredNoDivot, "declared_no_divot"),
    ]);
    pins_wire_names(&EVERY_REASON);
}

/// The powder drill has two stages and not the tape's four (D14), so neither of the tape's others
/// can be stored on a powder strike.
#[test]
fn the_tapes_other_stages_do_not_read_as_a_powder_stage() {
    for stage in ["recentre", "differential"] {
        assert!(
            serde_json::from_value::<PowderStage>(json!(stage)).is_err(),
            "{stage}"
        );
    }
    assert!(serde_json::from_value::<PowderSource>(json!("declared_off_tape")).is_err());
}

// --- The ids ------------------------------------------------------------------------------------

/// A line is `<install>-P<N>` (C3), and a strike and its crop are spelled as the tape's are, from
/// the powder drill's own counter.
#[test]
fn the_ids_are_spelled_as_c3_spells_them() {
    assert_eq!(line_id("3fa2", 2), "3fa2-P2");
    assert_eq!(strike_id("3fa2", 41), "3fa2-41");
    assert_eq!(crop_file("3fa2-41"), "crops/3fa2-41.jpg");
}

// --- The strike ---------------------------------------------------------------------------------

/// A ladder strike, read: the record every other strike below is a variation of.
fn read_strike() -> PowderStrike {
    PowderStrike {
        strike_id: "3fa2-41".into(),
        player_id: "aaron".into(),
        club: ClubId::SevenIron,
        category: ClubCategory::MidIron,
        line_id: "3fa2-P2".into(),
        n_on_line: 6,
        captured_at: when(),
        stage: PowderStage::Ladder,
        window_in: Some(2.0),
        divot_start_in: Some(1.2),
        divot_end_in: Some(4.0),
        source: Some(PowderSource::Read),
        not_read: None,
        reader_version: POWDER_READER_VERSION,
        crop: Some("crops/3fa2-41.jpg".into()),
    }
}

/// A baseline strike the golfer picked: start, then end, on the strip.
fn picked_strike() -> PowderStrike {
    PowderStrike {
        stage: PowderStage::Baseline,
        window_in: None,
        divot_start_in: Some(0.5),
        divot_end_in: Some(3.5),
        source: Some(PowderSource::Picked),
        ..read_strike()
    }
}

/// "No divot": counted, with no position, on the strip the `no_new_divot` read left.
fn declared_strike() -> PowderStrike {
    PowderStrike {
        divot_start_in: None,
        divot_end_in: None,
        source: Some(PowderSource::DeclaredNoDivot),
        ..read_strike()
    }
}

/// A baseline strike whose photo held no ball: no position, no window and no strip to crop.
fn not_read_strike() -> PowderStrike {
    PowderStrike {
        stage: PowderStage::Baseline,
        window_in: None,
        divot_start_in: None,
        divot_end_in: None,
        source: None,
        not_read: Some(PowderNotRead::NoScale),
        crop: None,
        ..read_strike()
    }
}

#[test]
fn a_read_strike_writes_every_field_c3_names_by_its_wire_name() {
    let wire = json!({
        "strike_id": "3fa2-41", "player_id": "aaron", "club": "7i", "category": "mid_iron",
        "line_id": "3fa2-P2", "n_on_line": 6, "captured_at": WHEN, "stage": "ladder",
        "window_in": 2.0, "divot_start_in": 1.2, "divot_end_in": 4.0, "source": "read",
        "reader_version": POWDER_READER_VERSION, "crop": "crops/3fa2-41.jpg",
    });
    assert_eq!(serde_json::to_value(read_strike()).unwrap(), wire);
    assert_eq!(
        serde_json::from_value::<PowderStrike>(wire).unwrap(),
        read_strike()
    );
}

/// C3 stores no verdict: no inside, no ball first and no low point, on any kind of strike.
#[test]
fn no_strike_stores_a_verdict_or_the_estimate() {
    for strike in [
        read_strike(),
        picked_strike(),
        declared_strike(),
        not_read_strike(),
    ] {
        let wire = serde_json::to_value(&strike).unwrap();
        for key in [
            "inside",
            "ball_first",
            "low_point_in",
            "low_point",
            "counts",
        ] {
            assert!(wire.get(key).is_none(), "{key} is stored: {wire}");
        }
    }
}

/// What was not known is an absent key, never a `null` and never 0: a strike not read writes no
/// divot, no source, no window and no crop.
#[test]
fn a_strike_not_read_writes_an_absent_value_as_an_absent_key() {
    let wire = json!({
        "strike_id": "3fa2-41", "player_id": "aaron", "club": "7i", "category": "mid_iron",
        "line_id": "3fa2-P2", "n_on_line": 6, "captured_at": WHEN, "stage": "baseline",
        "not_read": "no_scale", "reader_version": POWDER_READER_VERSION,
    });
    assert_eq!(serde_json::to_value(not_read_strike()).unwrap(), wire);
    assert_eq!(
        serde_json::from_value::<PowderStrike>(wire).unwrap(),
        not_read_strike()
    );
}

#[test]
fn a_null_that_arrives_reads_as_absent() {
    let mut wire = serde_json::to_value(not_read_strike()).unwrap();
    for key in [
        "window_in",
        "divot_start_in",
        "divot_end_in",
        "source",
        "crop",
    ] {
        wire[key] = Value::Null;
    }
    assert_eq!(
        serde_json::from_value::<PowderStrike>(wire).unwrap(),
        not_read_strike()
    );
}

#[test]
fn every_kind_of_strike_round_trips() {
    for strike in [
        read_strike(),
        picked_strike(),
        declared_strike(),
        not_read_strike(),
    ] {
        assert_eq!(strike.validate(), Ok(()), "{strike:?}");
        let wire = serde_json::to_value(&strike).unwrap();
        assert_eq!(
            serde_json::from_value::<PowderStrike>(wire).unwrap(),
            strike
        );
    }
}

/// C6: read, picked and declared with no divot count; a strike not read does not. Derived from
/// `source`, never stored.
#[test]
fn a_strike_counts_unless_it_was_not_read() {
    assert!(read_strike().counts());
    assert!(picked_strike().counts());
    assert!(declared_strike().counts());
    assert!(!not_read_strike().counts());
    assert_eq!(read_strike().divot(), Some((1.2, 4.0)));
    assert_eq!(declared_strike().divot(), None);
    assert_eq!(not_read_strike().divot(), None);
}

/// The strike is refused, naming `field`.
fn refused(strike: PowderStrike, field: &str) {
    let err = strike.validate().expect_err(&format!("refused at {field}"));
    assert_eq!(err.field, field, "{err}");
}

/// C3: a divot is both its ends or neither, and the refusal names the end that is missing.
#[test]
fn a_divot_with_one_end_is_refused() {
    refused(
        PowderStrike {
            divot_end_in: None,
            ..read_strike()
        },
        "PowderStrike.divot_end_in",
    );
    refused(
        PowderStrike {
            divot_start_in: None,
            ..read_strike()
        },
        "PowderStrike.divot_start_in",
    );
    // On a declaration too: the one end is refused before the declaration's own check.
    refused(
        PowderStrike {
            divot_end_in: Some(2.0),
            ..declared_strike()
        },
        "PowderStrike.divot_start_in",
    );
}

/// A start before the line is a fat strike, a reading like any other (C3), and a divot of no length
/// is a reading too. An end before its start is the two ends swapped, and is refused.
#[test]
fn a_divot_may_start_before_the_line_and_never_ends_before_it_starts() {
    let fat = PowderStrike {
        divot_start_in: Some(-1.5),
        divot_end_in: Some(2.0),
        ..read_strike()
    };
    assert_eq!(fat.validate(), Ok(()));
    let behind = PowderStrike {
        divot_start_in: Some(-3.0),
        divot_end_in: Some(-0.5),
        ..read_strike()
    };
    assert_eq!(behind.validate(), Ok(()));
    let point = PowderStrike {
        divot_start_in: Some(1.0),
        divot_end_in: Some(1.0),
        ..read_strike()
    };
    assert_eq!(point.validate(), Ok(()));
    refused(
        PowderStrike {
            divot_start_in: Some(4.0),
            divot_end_in: Some(1.2),
            ..read_strike()
        },
        "PowderStrike.divot_end_in",
    );
}

#[test]
fn a_non_finite_end_is_refused() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        refused(
            PowderStrike {
                divot_start_in: Some(value),
                ..read_strike()
            },
            "PowderStrike.divot_start_in",
        );
        refused(
            PowderStrike {
                divot_end_in: Some(value),
                ..read_strike()
            },
            "PowderStrike.divot_end_in",
        );
    }
}

/// C3: exactly one of `source` and `not_read`.
#[test]
fn a_strike_is_placed_declared_or_not_read_and_only_one() {
    refused(
        PowderStrike {
            not_read: Some(PowderNotRead::NoNewDivot),
            ..declared_strike()
        },
        "PowderStrike.not_read",
    );
    refused(
        PowderStrike {
            not_read: None,
            ..not_read_strike()
        },
        "PowderStrike.source",
    );
}

#[test]
fn a_read_or_picked_strike_with_no_divot_is_refused() {
    for strike in [read_strike(), picked_strike()] {
        refused(
            PowderStrike {
                divot_start_in: None,
                divot_end_in: None,
                ..strike
            },
            "PowderStrike.divot_start_in",
        );
    }
}

/// C7: "No divot" has no position, and neither has a strike that was not read.
#[test]
fn a_declared_or_not_read_strike_holding_a_divot_is_refused() {
    refused(
        PowderStrike {
            divot_start_in: Some(0.0),
            divot_end_in: Some(0.0),
            ..declared_strike()
        },
        "PowderStrike.divot_start_in",
    );
    refused(
        PowderStrike {
            divot_start_in: Some(1.0),
            divot_end_in: Some(2.0),
            ..not_read_strike()
        },
        "PowderStrike.divot_start_in",
    );
}

/// C3: a read or picked divot is on a strip, so it names its crop, and a crop is the strike's own.
#[test]
fn a_crop_is_the_strikes_own_and_a_divot_has_one() {
    for strike in [read_strike(), picked_strike()] {
        refused(
            PowderStrike {
                crop: None,
                ..strike
            },
            "PowderStrike.crop",
        );
    }
    refused(
        PowderStrike {
            crop: Some("crops/3fa2-40.jpg".into()),
            ..read_strike()
        },
        "PowderStrike.crop",
    );
    // A declaration and a strike not read may each have a strip or none: "No divot" follows a
    // `no_new_divot` read, which cut one, and `no_scale` cuts none.
    assert_eq!(
        PowderStrike {
            crop: None,
            ..declared_strike()
        }
        .validate(),
        Ok(())
    );
    assert_eq!(
        PowderStrike {
            not_read: Some(PowderNotRead::NoNewDivot),
            crop: Some("crops/3fa2-41.jpg".into()),
            ..not_read_strike()
        }
        .validate(),
        Ok(())
    );
}

/// C6: the baseline is hit with no window, and a ladder strike names the one it was judged against.
#[test]
fn a_window_is_named_in_the_ladder_and_only_there() {
    refused(
        PowderStrike {
            window_in: Some(4.0),
            ..picked_strike()
        },
        "PowderStrike.window_in",
    );
    refused(
        PowderStrike {
            window_in: None,
            ..read_strike()
        },
        "PowderStrike.window_in",
    );
    for window in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        refused(
            PowderStrike {
                window_in: Some(window),
                ..read_strike()
            },
            "PowderStrike.window_in",
        );
    }
    // Not held to today's table: a strike keeps the window it was judged against (the module doc).
    assert_eq!(
        PowderStrike {
            window_in: Some(3.75),
            ..read_strike()
        }
        .validate(),
        Ok(())
    );
}

#[test]
fn a_strike_off_no_place_on_its_line_or_naming_no_reader_is_refused() {
    refused(
        PowderStrike {
            n_on_line: 0,
            ..read_strike()
        },
        "PowderStrike.n_on_line",
    );
    refused(
        PowderStrike {
            reader_version: 0,
            ..read_strike()
        },
        "PowderStrike.reader_version",
    );
}

#[test]
fn a_player_id_that_is_not_a_slug_is_refused() {
    refused(
        PowderStrike {
            player_id: "Aaron Smith".into(),
            ..read_strike()
        },
        "PowderStrike.player_id",
    );
}

/// The category is stored as it was, not checked against today's map (the module doc).
#[test]
fn a_strikes_category_is_not_checked_against_todays_map() {
    let strike = PowderStrike {
        category: ClubCategory::Wedge,
        ..read_strike()
    };
    assert_ne!(category_of(strike.club), strike.category);
    assert_eq!(strike.validate(), Ok(()));
}

/// Reading a strike from disk applies every check: the store cannot hand the ladder a strike the
/// shape refuses.
#[test]
fn a_refused_strike_is_refused_when_read_from_json() {
    let mut wire = serde_json::to_value(read_strike()).unwrap();
    wire["divot_end_in"] = json!(0.5);
    let err = serde_json::from_value::<PowderStrike>(wire).unwrap_err();
    assert!(
        err.to_string().contains("PowderStrike.divot_end_in"),
        "the refusal names the field: {err}"
    );
}

/// What foot powder sees is what a strike holds: the divot's two ends are measured, so a strike
/// stores both, and the low point is an estimate, so it stores none (ADR-038 clauses 1 and 4).
#[test]
fn a_strike_holds_what_foot_powder_measures_and_not_what_it_estimates() {
    let sight = LowPointMethod::FootPowder.sees();
    assert_eq!(sight.divot_start, Sight::Measured);
    assert_eq!(sight.divot_end, Sight::Measured);
    assert_eq!(sight.low_point, Sight::Estimated);
    assert_eq!(sight.attack_angle, Sight::Unseen);
}

// --- The reasons --------------------------------------------------------------------------------

/// `retake_helps` is the bit the reading card branches on. Every reason the reader gives is the
/// camera's, since the divot stays on the grass, so only the facade's own asks for no retake. Unlike
/// the tape's `mark_clipped`, a divot clipped by the photo's edge shows whole in a wider one.
#[test]
fn a_retake_helps_for_every_reason_but_the_facades_own() {
    let declined: Vec<PowderNotRead> = EVERY_REASON
        .iter()
        .map(|(reason, _)| *reason)
        .filter(|reason| !reason.retake_helps())
        .collect();
    assert_eq!(declined, vec![PowderNotRead::NotPicked]);
    assert!(PowderNotRead::DivotClipped.retake_helps());
}

#[test]
fn every_reason_has_a_sentence_and_only_a_retake_asks_for_one() {
    let mut seen = Vec::new();
    for (reason, _) in EVERY_REASON {
        let sentence = reason.sentence();
        assert!(sentence.ends_with('.'), "{reason:?}: {sentence}");
        assert!(
            !sentence.chars().any(|c| c.is_ascii_digit()),
            "{reason:?}: {sentence}"
        );
        assert!(!seen.contains(&sentence), "{reason:?} repeats a sentence");
        seen.push(sentence);
        assert_eq!(
            sentence.contains("take it again") || sentence.contains("Take it again"),
            reason.retake_helps(),
            "{reason:?}: {sentence}"
        );
    }
    // "No divot" is offered on `no_new_divot` (C7), and its sentence says it may be.
    assert!(PowderNotRead::NoNewDivot.sentence().contains("say so"));
}

// --- The state ----------------------------------------------------------------------------------

fn ids(range: std::ops::RangeInclusive<i64>) -> Vec<String> {
    range.map(|n| strike_id("3fa2", n)).collect()
}

/// A 7 iron two judged entries in on the second line, and a 5 wood in its first baseline.
fn state() -> PowderState {
    let iron = PowderClubState {
        stage: PowderStage::Ladder,
        level: Some(3),
        block: ids(21..=23),
        history: vec![
            LevelEntry {
                at: when(),
                from: None,
                to: Some(2),
                block: ids(1..=10),
            },
            LevelEntry {
                at: when(),
                from: Some(2),
                to: Some(3),
                block: ids(11..=20),
            },
        ],
    };
    let wood = PowderClubState {
        stage: PowderStage::Baseline,
        level: None,
        block: Vec::new(),
        history: Vec::new(),
    };
    PowderState {
        player_id: "aaron".into(),
        strikes_issued: 23,
        lines_issued: 2,
        line: Some(PowderLine {
            line_id: line_id("3fa2", 2),
            n_on_line: 9,
        }),
        clubs: BTreeMap::from([(ClubId::SevenIron, iron), (ClubId::FiveWood, wood)]),
        updated_at: when(),
    }
}

#[test]
fn a_state_writes_every_field_c4_names_by_its_wire_name() {
    let wire = json!({
        "player_id": "aaron", "strikes_issued": 23, "lines_issued": 2,
        "line": {"line_id": "3fa2-P2", "n_on_line": 9},
        "clubs": {
            "5w": {"stage": "baseline", "block": [], "history": []},
            "7i": {
                "stage": "ladder", "level": 3, "block": ["3fa2-21", "3fa2-22", "3fa2-23"],
                "history": [
                    {"at": WHEN, "to": 2, "block": ids(1..=10)},
                    {"at": WHEN, "from": 2, "to": 3, "block": ids(11..=20)},
                ],
            },
        },
        "updated_at": WHEN,
    });
    assert_eq!(serde_json::to_value(state()).unwrap(), wire);
    assert_eq!(
        serde_json::from_value::<PowderState>(wire).unwrap(),
        state()
    );
}

/// The line is the drill's (C4): one on the state, and none on a club.
#[test]
fn the_line_is_the_drills_and_no_clubs_own() {
    let wire = serde_json::to_value(state()).unwrap();
    for (club, entry) in wire["clubs"].as_object().unwrap() {
        assert!(entry.get("line").is_none(), "{club} holds a line");
        assert!(entry.get("label").is_none(), "{club} holds a label");
        assert!(
            entry.get("suggestion").is_none(),
            "{club} holds a suggestion"
        );
    }
}

#[test]
fn the_clubs_write_in_bag_order() {
    let wire = serde_json::to_string(&state()).unwrap();
    assert!(wire.find("\"5w\"").unwrap() < wire.find("\"7i\"").unwrap());
}

/// A drill before its first photo: no line, no club, and the fewest keys a state reads from.
#[test]
fn a_drill_with_no_line_yet_reads_from_the_fewest_keys() {
    let wire = json!({
        "player_id": "aaron", "strikes_issued": 0, "lines_issued": 0, "updated_at": WHEN,
    });
    let state = serde_json::from_value::<PowderState>(wire).unwrap();
    assert_eq!(state.line, None);
    assert!(state.clubs.is_empty());
    let club = serde_json::from_value::<PowderClubState>(json!({"stage": "baseline"})).unwrap();
    assert_eq!(club.level, None);
    assert!(club.block.is_empty() && club.history.is_empty());
}

fn state_refused(state: PowderState, field: &str) {
    let err = state.validate().expect_err(&format!("refused at {field}"));
    assert_eq!(err.field, field, "{err}");
}

fn with_iron(edit: impl FnOnce(&mut PowderClubState)) -> PowderState {
    let mut state = state();
    edit(state.clubs.get_mut(&ClubId::SevenIron).unwrap());
    state
}

/// A fresh baseline keeps the level its club had, and only the first baseline has none.
#[test]
fn a_club_past_its_first_baseline_with_no_level_is_refused() {
    state_refused(
        with_iron(|club| club.level = None),
        "PowderState.clubs[7i] -> PowderClubState.level",
    );
    let fresh = with_iron(|club| club.stage = PowderStage::Baseline);
    assert_eq!(fresh.validate(), Ok(()));
}

#[test]
fn a_stored_block_of_ten_is_refused() {
    state_refused(
        with_iron(|club| club.block = ids(21..=30)),
        "PowderState.clubs[7i] -> PowderClubState.block",
    );
    assert_eq!(
        with_iron(|club| club.block = ids(21..=29)).validate(),
        Ok(())
    );
}

#[test]
fn a_line_with_no_strike_on_it_is_refused() {
    let mut state = state();
    state.line.as_mut().unwrap().n_on_line = 0;
    state_refused(state, "PowderState.line -> PowderLine.n_on_line");
}

#[test]
fn a_level_past_the_table_is_refused() {
    state_refused(
        with_iron(|club| club.level = Some(WINDOWS_IN.len())),
        "PowderState.clubs[7i].level",
    );
    assert_eq!(
        with_iron(|club| club.level = Some(WINDOWS_IN.len() - 1)).validate(),
        Ok(())
    );
}

/// D9: the driver and the putter are not offered, so a state holding either is refused.
#[test]
fn a_club_the_drill_does_not_offer_holds_no_drill() {
    for club in [ClubId::Driver, ClubId::Putter] {
        let mut state = state();
        let baseline = state.clubs[&ClubId::FiveWood].clone();
        state.clubs.insert(club, baseline);
        state_refused(state, &format!("PowderState.clubs[{club}]"));
    }
}

#[test]
fn a_state_with_a_bad_owner_or_counter_is_refused() {
    state_refused(
        PowderState {
            player_id: "Aaron".into(),
            ..state()
        },
        "PowderState.player_id",
    );
    state_refused(
        PowderState {
            strikes_issued: -1,
            ..state()
        },
        "PowderState.strikes_issued",
    );
    state_refused(
        PowderState {
            lines_issued: -1,
            ..state()
        },
        "PowderState.lines_issued",
    );
}

#[test]
fn a_refused_state_is_refused_when_read_from_json() {
    let mut wire = serde_json::to_value(state()).unwrap();
    wire["clubs"]["7i"]["level"] = json!(WINDOWS_IN.len());
    let err = serde_json::from_value::<PowderState>(wire).unwrap_err();
    assert!(
        err.to_string().contains("PowderState.clubs[7i].level"),
        "the refusal names the field: {err}"
    );
    let club = serde_json::from_value::<PowderClubState>(json!({"stage": "ladder"}));
    assert!(club.is_err(), "a ladder club with no level read");
}

// --- The window table ---------------------------------------------------------------------------

/// C5's table, the user's, as approved with the plan: six levels from 4 in to 1 in, widest first.
/// Moving one is a visible change here, and P29's first real ladder is what moves it.
#[test]
fn the_window_table_is_c5s() {
    assert_eq!(WINDOWS_IN, [4.0, 3.0, 2.5, 2.0, 1.5, 1.0]);
    assert!(
        WINDOWS_IN.windows(2).all(|pair| pair[0] > pair[1]),
        "the table does not strictly narrow: {WINDOWS_IN:?}"
    );
    assert!(WINDOWS_IN.iter().all(|w| w.is_finite() && *w > 0.0));
    for (level, window) in WINDOWS_IN.iter().enumerate() {
        assert_eq!(window_in(level), Some(*window), "level {level}");
    }
    assert_eq!(window_in(WINDOWS_IN.len()), None);
}

/// The rhythm is the tape's, and its numbers too (D7, C6): the powder drill takes M46's constants
/// rather than holding its own, so this holds them as the powder drill reads them.
#[test]
fn the_rhythm_is_the_tapes() {
    assert_eq!(
        (BLOCK_SIZE, MOVE_IN_AT, MOVE_OUT_AT, BASELINE_HOLDS),
        (10, 7, 3, 5)
    );
}

/// D9: clubs off the ground. Every category, with the guard `tests/drill.rs` keeps for the tape.
#[test]
fn the_drill_offers_the_clubs_off_the_ground() {
    let table = [
        (ClubCategory::Driver, false),
        (ClubCategory::Wood, true),
        (ClubCategory::Hybrid, true),
        (ClubCategory::LongIron, true),
        (ClubCategory::MidIron, true),
        (ClubCategory::ShortIron, true),
        (ClubCategory::Wedge, true),
        (ClubCategory::Putter, false),
        (ClubCategory::All, false),
    ];
    for (category, offered) in table {
        assert_eq!(offers(category), offered, "{category:?}");
    }
}

#[allow(dead_code)]
fn every_category_is_listed(category: ClubCategory) {
    match category {
        ClubCategory::Driver
        | ClubCategory::Wood
        | ClubCategory::Hybrid
        | ClubCategory::LongIron
        | ClubCategory::MidIron
        | ClubCategory::ShortIron
        | ClubCategory::Wedge
        | ClubCategory::Putter
        | ClubCategory::All => {}
    }
}

/// Every club a golfer can carry is offered, but the driver and the putter.
#[test]
fn every_club_but_the_driver_and_the_putter_is_offered() {
    for club in ClubId::ALL {
        assert_eq!(
            offers(category_of(club)),
            !matches!(club, ClubId::Driver | ClubId::Putter),
            "{club}"
        );
    }
}

// --- The core two drills share ------------------------------------------------------------------

fn through_the_record<R: DrillRecord>(record: &R) -> (String, String, ClubId, bool) {
    (
        record.strike_id().to_string(),
        record.player_id().to_string(),
        record.club(),
        record.counts(),
    )
}

/// ADR-038 clause 2: the powder strike answers the record trait as its fields and its own `counts`
/// do, so the shared store, rhythm and merge see what the strike holds.
#[test]
fn a_powder_strike_answers_the_record_trait_as_its_fields_do() {
    for strike in [
        read_strike(),
        picked_strike(),
        declared_strike(),
        not_read_strike(),
    ] {
        assert_eq!(
            through_the_record(&strike),
            (
                strike.strike_id.clone(),
                strike.player_id.clone(),
                strike.club,
                strike.counts()
            )
        );
    }
}

fn through_the_state<S: DrillStateDoc>(state: &S) -> (String, Timestamp, i64) {
    (
        state.player_id().to_string(),
        state.updated_at(),
        state.strikes_issued(),
    )
}

#[test]
fn a_powder_state_answers_the_state_trait_as_its_fields_do() {
    let state = state();
    assert_eq!(
        through_the_state(&state),
        (
            state.player_id.clone(),
            state.updated_at,
            state.strikes_issued
        )
    );
}

fn record_round_trips<R: DrillRecord + PartialEq + Debug>(record: &R) {
    record.validate().unwrap();
    let line = serde_json::to_string(record).unwrap();
    assert_eq!(serde_json::from_str::<R>(&line).unwrap(), *record);
}

fn state_round_trips<S: DrillStateDoc + PartialEq + Debug>(state: &S) {
    state.validate().unwrap();
    let file = serde_json::to_string(state).unwrap();
    assert_eq!(serde_json::from_str::<S>(&file).unwrap(), *state);
}

fn record_from<R: DrillRecord>(value: Value) -> Result<R, serde_json::Error> {
    serde_json::from_value(value)
}

fn state_from<S: DrillStateDoc>(value: Value) -> Result<S, serde_json::Error> {
    serde_json::from_value(value)
}

/// Code holding only the traits writes a powder strike and state that read back as written, and
/// reads only through the contract's checks, as `tests/drill.rs` proves for the tape's.
#[test]
fn generic_code_reads_and_writes_only_through_the_contracts_checks() {
    for strike in [
        read_strike(),
        picked_strike(),
        declared_strike(),
        not_read_strike(),
    ] {
        record_round_trips(&strike);
    }
    state_round_trips(&state());

    // Declared and not read at once, which `PowderStrike`'s check refuses.
    let mut line = serde_json::to_value(declared_strike()).unwrap();
    line["not_read"] = json!("no_new_divot");
    assert!(record_from::<PowderStrike>(line).is_err());

    // A driver's drill, which `PowderState`'s check refuses.
    let mut file = serde_json::to_value(state()).unwrap();
    file["clubs"]["driver"] = json!({"stage": "baseline"});
    assert!(state_from::<PowderState>(file).is_err());
}
