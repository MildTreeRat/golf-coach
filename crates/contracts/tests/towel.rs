//! `contracts::towel`: the towel drill's stored strike, each club's place on the window ladder, the
//! drill's state and the window table. [M54 P3]
//!
//! **No Python twin and no vector**, as with `tests/powder.rs`: nothing stores a towel strike before
//! the store (P4), so this holds the shapes to what they can be held to on their own (D1, D2, D12,
//! D14, D18). Every wire name is pinned, because the store writes them to disk. A strike of each
//! flag, and a state, round trips with an absent inch value as an absent key. Each check `Validate`
//! makes refuses the case it exists for, assembled in code and read from JSON. The window table is
//! the copy of `WINDOWS_IN` this phase wrote, and the clubs offered are powder's `offers`.

use std::collections::BTreeMap;
use std::fmt::Debug;

use contracts::club::{category_of, ClubId};
use contracts::drill::{strike_id, DrillRecord, DrillStateDoc, LevelEntry, BLOCK_SIZE};
use contracts::intent::ClubCategory;
use contracts::low_point::TOWEL_READER_VERSION;
use contracts::towel::{
    offers, window_in, TowelClubState, TowelFlag, TowelSource, TowelStage, TowelState, TowelStrike,
    TOWEL_WINDOWS_IN,
};
use contracts::{Timestamp, Validate};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

const WHEN: &str = "2026-12-17T17:00:00Z";

fn when() -> Timestamp {
    Timestamp::parse(WHEN).unwrap()
}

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

/// A variant added to any of the towel drill's enums fails to compile here until its wire name is
/// in the table below.
#[allow(dead_code)]
fn every_variant_is_listed(stage: TowelStage, flag: TowelFlag, source: TowelSource) {
    match stage {
        TowelStage::Baseline | TowelStage::Ladder => {}
    }
    match flag {
        TowelFlag::Contacted | TowelFlag::Cleared | TowelFlag::Unclear => {}
    }
    match source {
        TowelSource::Reader | TowelSource::Golfer => {}
    }
}

#[test]
fn every_towel_wire_name_is_pinned() {
    pins_wire_names(&[
        (TowelStage::Baseline, "baseline"),
        (TowelStage::Ladder, "ladder"),
    ]);
    pins_wire_names(&[
        (TowelFlag::Contacted, "contacted"),
        (TowelFlag::Cleared, "cleared"),
        (TowelFlag::Unclear, "unclear"),
    ]);
    pins_wire_names(&[
        (TowelSource::Reader, "reader"),
        (TowelSource::Golfer, "golfer"),
    ]);
}

/// A contacted strike the reader measured 1.5 in behind the ball. The other strikes vary it.
fn contacted() -> TowelStrike {
    TowelStrike {
        strike_id: "3fa2-41".into(),
        player_id: "aaron".into(),
        club: ClubId::SevenIron,
        category: ClubCategory::MidIron,
        captured_at: when(),
        flag: TowelFlag::Contacted,
        low_point_in: Some(-1.5),
        source: TowelSource::Reader,
        reader_version: TOWEL_READER_VERSION,
    }
}

fn cleared_ahead() -> TowelStrike {
    TowelStrike {
        flag: TowelFlag::Cleared,
        low_point_in: Some(0.5),
        ..contacted()
    }
}

fn cleared_blank() -> TowelStrike {
    TowelStrike {
        flag: TowelFlag::Cleared,
        low_point_in: None,
        source: TowelSource::Golfer,
        ..contacted()
    }
}

fn contacted_blank() -> TowelStrike {
    TowelStrike {
        low_point_in: None,
        source: TowelSource::Golfer,
        ..contacted()
    }
}

fn unclear() -> TowelStrike {
    TowelStrike {
        flag: TowelFlag::Unclear,
        low_point_in: None,
        source: TowelSource::Reader,
        ..contacted()
    }
}

#[test]
fn a_towel_strike_writes_the_flag_the_inches_the_source_the_version_and_the_club() {
    let wire = json!({
        "strike_id": "3fa2-41", "player_id": "aaron", "club": "7i", "category": "mid_iron",
        "captured_at": WHEN, "flag": "contacted", "low_point_in": -1.5, "source": "reader",
        "reader_version": TOWEL_READER_VERSION,
    });
    assert_eq!(serde_json::to_value(contacted()).unwrap(), wire);
    assert_eq!(
        serde_json::from_value::<TowelStrike>(wire).unwrap(),
        contacted()
    );
}

/// D18: inside the window is not stored, and neither is whether the strike counts.
#[test]
fn no_towel_strike_stores_inside_the_window() {
    for strike in [
        contacted(),
        cleared_ahead(),
        cleared_blank(),
        contacted_blank(),
        unclear(),
    ] {
        let wire = serde_json::to_value(&strike).unwrap();
        for key in ["inside", "window_in", "counts", "stage", "level"] {
            assert!(wire.get(key).is_none(), "{key} is stored: {wire}");
        }
    }
}

/// A flag with no inches writes the inch field as an absent key, never null and never 0.
#[test]
fn a_towel_flag_with_no_inches_omits_the_key() {
    let wire = serde_json::to_value(unclear()).unwrap();
    assert!(wire.get("low_point_in").is_none(), "{wire}");
    assert_eq!(wire["flag"], "unclear");
    let mut with_null = wire;
    with_null["low_point_in"] = Value::Null;
    assert_eq!(
        serde_json::from_value::<TowelStrike>(with_null).unwrap(),
        unclear()
    );
}

#[test]
fn every_towel_flag_round_trips() {
    for strike in [
        contacted(),
        cleared_ahead(),
        cleared_blank(),
        contacted_blank(),
        unclear(),
    ] {
        assert_eq!(strike.validate(), Ok(()), "{strike:?}");
        let wire = serde_json::to_value(&strike).unwrap();
        assert_eq!(serde_json::from_value::<TowelStrike>(wire).unwrap(), strike);
    }
}

/// D12: a stored flag counts, unclear included. Derived, and not a field.
#[test]
fn a_towel_strike_counts_for_every_stored_flag_including_unclear() {
    assert!(contacted().counts());
    assert!(cleared_ahead().counts());
    assert!(cleared_blank().counts());
    assert!(contacted_blank().counts());
    assert!(unclear().counts());
    let wire = serde_json::to_value(unclear()).unwrap();
    assert!(wire.get("counts").is_none());
}

fn refused(strike: TowelStrike, field: &str) {
    let err = strike.validate().expect_err(&format!("refused at {field}"));
    assert_eq!(err.field, field, "{err}");
}

/// A clear may carry inches only when they are ahead of the ball. Behind, and zero, are refused.
#[test]
fn a_clear_towel_strike_behind_the_ball_is_refused() {
    refused(
        TowelStrike {
            flag: TowelFlag::Cleared,
            low_point_in: Some(-0.5),
            ..contacted()
        },
        "TowelStrike.low_point_in",
    );
    refused(
        TowelStrike {
            flag: TowelFlag::Cleared,
            low_point_in: Some(0.0),
            ..contacted()
        },
        "TowelStrike.low_point_in",
    );
    assert_eq!(cleared_ahead().validate(), Ok(()));
    assert_eq!(cleared_blank().validate(), Ok(()));
}

/// A contacted strike's inches, when present, are behind the ball. Ahead, and zero, are refused.
#[test]
fn a_contacted_towel_strike_ahead_of_the_ball_is_refused() {
    refused(
        TowelStrike {
            low_point_in: Some(0.5),
            ..contacted()
        },
        "TowelStrike.low_point_in",
    );
    refused(
        TowelStrike {
            low_point_in: Some(0.0),
            ..contacted()
        },
        "TowelStrike.low_point_in",
    );
    assert_eq!(contacted().validate(), Ok(()));
    assert_eq!(contacted_blank().validate(), Ok(()));
}

/// Unclear was not judged, so a number on it is refused.
#[test]
fn an_unclear_towel_strike_with_inches_is_refused() {
    refused(
        TowelStrike {
            flag: TowelFlag::Unclear,
            low_point_in: Some(-1.5),
            ..contacted()
        },
        "TowelStrike.low_point_in",
    );
    refused(
        TowelStrike {
            flag: TowelFlag::Unclear,
            low_point_in: Some(1.5),
            ..contacted()
        },
        "TowelStrike.low_point_in",
    );
}

#[test]
fn a_non_finite_towel_inch_is_refused() {
    for inches in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        refused(
            TowelStrike {
                low_point_in: Some(inches),
                ..contacted()
            },
            "TowelStrike.low_point_in",
        );
    }
}

/// 0 is a legal stamp. A negative is not. The floor stays 0 when the constant moves (P2).
#[test]
fn a_towel_reader_version_below_zero_is_refused() {
    assert_eq!(contacted().validate(), Ok(()));
    let mut stamped_zero = contacted();
    stamped_zero.reader_version = 0;
    assert_eq!(stamped_zero.validate(), Ok(()));
    refused(
        TowelStrike {
            reader_version: -1,
            ..contacted()
        },
        "TowelStrike.reader_version",
    );
}

#[test]
fn a_towel_player_id_that_is_not_a_slug_is_refused() {
    refused(
        TowelStrike {
            player_id: "Aaron".into(),
            ..contacted()
        },
        "TowelStrike.player_id",
    );
}

/// The category is what was stored. Today's offer list is the state's check, not the strike's, so a
/// driver strike still reads: refusing it here would refuse history the day the offer list moved.
#[test]
fn a_towel_strikes_category_is_not_checked_against_todays_offers() {
    let driver = TowelStrike {
        club: ClubId::Driver,
        category: ClubCategory::Driver,
        ..contacted()
    };
    assert_eq!(driver.validate(), Ok(()));
    assert!(!offers(ClubCategory::Driver));
}

#[test]
fn a_refused_towel_strike_is_refused_when_read_from_json() {
    let mut wire = serde_json::to_value(contacted()).unwrap();
    wire["low_point_in"] = json!(0.5);
    let err = serde_json::from_value::<TowelStrike>(wire).unwrap_err();
    assert!(
        err.to_string().contains("TowelStrike.low_point_in"),
        "{err}"
    );
}

// --- The window table ---------------------------------------------------------------------------

/// The steps `WINDOWS_IN` held on 2026-12-17, written out here rather than aliased.
#[test]
fn the_towel_window_table_is_the_copy_written_this_phase() {
    assert_eq!(TOWEL_WINDOWS_IN, [4.0, 3.0, 2.5, 2.0, 1.5, 1.0]);
    assert!(
        TOWEL_WINDOWS_IN.windows(2).all(|pair| pair[0] > pair[1]),
        "the table does not strictly narrow: {TOWEL_WINDOWS_IN:?}"
    );
    assert!(TOWEL_WINDOWS_IN.iter().all(|w| w.is_finite() && *w > 0.0));
    for (level, window) in TOWEL_WINDOWS_IN.iter().enumerate() {
        assert_eq!(window_in(level), Some(*window), "level {level}");
    }
    assert_eq!(window_in(TOWEL_WINDOWS_IN.len()), None);
}

/// D14: powder's `offers`, so the driver and the putter are refused and the rest of the ground
/// clubs are not.
#[test]
fn the_towel_drill_offers_what_powder_offers() {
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
        assert_eq!(
            offers(category),
            contracts::powder::offers(category),
            "{category:?} diverged from powder"
        );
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

#[test]
fn every_club_but_the_driver_and_the_putter_is_offered_to_the_towel() {
    for club in ClubId::ALL {
        assert_eq!(
            offers(category_of(club)),
            !matches!(club, ClubId::Driver | ClubId::Putter),
            "{club}"
        );
    }
}

// --- The state ----------------------------------------------------------------------------------

fn ids(range: std::ops::RangeInclusive<i64>) -> Vec<String> {
    range.map(|n| strike_id("3fa2", n)).collect()
}

fn state() -> TowelState {
    let iron = TowelClubState {
        stage: TowelStage::Ladder,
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
    let wood = TowelClubState {
        stage: TowelStage::Baseline,
        level: None,
        block: Vec::new(),
        history: Vec::new(),
    };
    TowelState {
        player_id: "aaron".into(),
        strikes_issued: 23,
        clubs: BTreeMap::from([(ClubId::SevenIron, iron), (ClubId::FiveWood, wood)]),
        updated_at: when(),
    }
}

#[test]
fn a_towel_state_writes_its_fields_and_no_line() {
    let wire = json!({
        "player_id": "aaron", "strikes_issued": 23,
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
        serde_json::from_value::<TowelState>(wire.clone()).unwrap(),
        state()
    );
    assert!(wire.get("line").is_none());
    assert!(wire.get("lines_issued").is_none());
}

#[test]
fn a_towel_drill_with_no_club_yet_reads_from_the_fewest_keys() {
    let wire = json!({
        "player_id": "aaron", "strikes_issued": 0, "updated_at": WHEN,
    });
    let state = serde_json::from_value::<TowelState>(wire).unwrap();
    assert!(state.clubs.is_empty());
    let club = serde_json::from_value::<TowelClubState>(json!({"stage": "baseline"})).unwrap();
    assert_eq!(club.level, None);
    assert!(club.block.is_empty() && club.history.is_empty());
}

fn state_refused(state: TowelState, field: &str) {
    let err = state.validate().expect_err(&format!("refused at {field}"));
    assert_eq!(err.field, field, "{err}");
}

fn with_iron(edit: impl FnOnce(&mut TowelClubState)) -> TowelState {
    let mut state = state();
    edit(state.clubs.get_mut(&ClubId::SevenIron).unwrap());
    state
}

#[test]
fn a_towel_club_past_its_first_baseline_with_no_level_is_refused() {
    state_refused(
        with_iron(|club| club.level = None),
        "TowelState.clubs[7i] -> TowelClubState.level",
    );
    let fresh = with_iron(|club| club.stage = TowelStage::Baseline);
    assert_eq!(fresh.validate(), Ok(()));
}

#[test]
fn a_stored_towel_block_of_ten_is_refused() {
    state_refused(
        with_iron(|club| club.block = ids(21..=30)),
        "TowelState.clubs[7i] -> TowelClubState.block",
    );
    assert_eq!(
        with_iron(|club| club.block = ids(21..=29)).validate(),
        Ok(())
    );
    assert_eq!(ids(21..=29).len(), BLOCK_SIZE - 1);
}

#[test]
fn a_towel_level_past_the_table_is_refused() {
    state_refused(
        with_iron(|club| club.level = Some(TOWEL_WINDOWS_IN.len())),
        "TowelState.clubs[7i].level",
    );
    assert_eq!(
        with_iron(|club| club.level = Some(TOWEL_WINDOWS_IN.len() - 1)).validate(),
        Ok(())
    );
}

/// D14: the driver and the putter are refused by powder's `offers`.
#[test]
fn a_driver_or_a_putter_holds_no_towel_drill() {
    for club in [ClubId::Driver, ClubId::Putter] {
        let mut state = state();
        let baseline = state.clubs[&ClubId::FiveWood].clone();
        state.clubs.insert(club, baseline);
        state_refused(state, &format!("TowelState.clubs[{club}]"));
    }
}

#[test]
fn a_towel_state_with_a_bad_owner_or_counter_is_refused() {
    state_refused(
        TowelState {
            player_id: "Aaron".into(),
            ..state()
        },
        "TowelState.player_id",
    );
    state_refused(
        TowelState {
            strikes_issued: -1,
            ..state()
        },
        "TowelState.strikes_issued",
    );
}

// --- The core ------------------------------------------------------------------------------------

fn through_the_record<R: DrillRecord>(record: &R) -> (String, String, ClubId, bool) {
    (
        record.strike_id().to_string(),
        record.player_id().to_string(),
        record.club(),
        record.counts(),
    )
}

#[test]
fn a_towel_strike_answers_the_record_trait_as_its_fields_do() {
    for strike in [contacted(), cleared_blank(), unclear()] {
        assert_eq!(
            through_the_record(&strike),
            (
                strike.strike_id.clone(),
                strike.player_id.clone(),
                strike.club,
                TowelStrike::counts(&strike),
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
fn a_towel_state_answers_the_state_trait_as_its_fields_do() {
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
