//! The towel drill's words, each pinned whole for a named input. [M54 P7]
//!
//! Nothing records an oracle for these strings, so each test states the line or sentence a facade
//! would get for an input it could send. Two sweeps close the file: no number in any of them is
//! printed past a tenth, and lines and sentences keep to their kinds.
//!
//! The inputs stand in for `analysis::towel`'s answers, which this crate cannot reach (the edge
//! `tests/profile_rules.rs` pins); each test names the answer its numbers come from.

use contracts::club::ClubId;
use contracts::drill::{strike_id, BLOCK_SIZE, MOVE_IN_AT};
use contracts::intent::ClubCategory;
use contracts::low_point::TOWEL_READER_VERSION;
use contracts::towel::{TowelFlag, TowelSource, TowelStrike, TOWEL_WINDOWS_IN};
use contracts::{Timestamp, Validate};
use feedback::towel_rules::{block_result, flag_sentence, window_line};

/// A contacted strike the reader measured 1.5 in behind the ball. The other strikes vary it.
fn contacted(inches: Option<f64>) -> TowelStrike {
    TowelStrike {
        strike_id: strike_id("3fa2", 1),
        player_id: "aaron".into(),
        club: ClubId::SevenIron,
        category: ClubCategory::MidIron,
        captured_at: Timestamp::parse("2026-12-17T17:00:00Z").unwrap(),
        flag: TowelFlag::Contacted,
        low_point_in: inches,
        source: TowelSource::Reader,
        reader_version: TOWEL_READER_VERSION,
    }
}

/// Only a strike that validates can be stored, so only one is shown.
fn checked(strike: TowelStrike) -> TowelStrike {
    strike.validate().unwrap_or_else(|e| panic!("{e}"));
    strike
}

fn flagged(flag: TowelFlag, inches: Option<f64>, source: TowelSource) -> TowelStrike {
    checked(TowelStrike {
        flag,
        low_point_in: inches,
        source,
        ..contacted(None)
    })
}

// --- A flag -------------------------------------------------------------------------------------

#[test]
fn each_towel_flag_has_a_sentence_and_names_the_inches_when_the_strike_has_them() {
    assert_eq!(
        flag_sentence(&flagged(
            TowelFlag::Contacted,
            Some(-1.5),
            TowelSource::Reader
        )),
        "The club hit the towel, 1.5 in behind the ball."
    );
    assert_eq!(
        flag_sentence(&flagged(TowelFlag::Contacted, None, TowelSource::Golfer)),
        "The club hit the towel."
    );
    assert_eq!(
        flag_sentence(&flagged(TowelFlag::Cleared, Some(0.5), TowelSource::Reader)),
        "The club cleared the towel, 0.5 in ahead of the ball."
    );
    assert_eq!(
        flag_sentence(&flagged(TowelFlag::Cleared, None, TowelSource::Golfer)),
        "The club cleared the towel."
    );
    assert_eq!(
        flag_sentence(&flagged(TowelFlag::Unclear, None, TowelSource::Reader)),
        "The clip could not be judged."
    );
}

#[test]
fn the_towel_reader_and_the_golfer_are_the_same_words_for_the_same_flag_and_inches() {
    let reader = flagged(TowelFlag::Contacted, Some(-2.25), TowelSource::Reader);
    let golfer = flagged(TowelFlag::Contacted, Some(-2.25), TowelSource::Golfer);
    // 2.25 to a tenth is 2.2, half to even, as the powder drill's distances are.
    assert_eq!(
        flag_sentence(&reader),
        "The club hit the towel, 2.2 in behind the ball."
    );
    assert_eq!(flag_sentence(&reader), flag_sentence(&golfer));
}

#[test]
fn a_towel_distance_the_tenth_rounds_away_still_names_its_side() {
    // The ladder reads the sign exactly, so a contact of 0.04 in behind is not "0.0 in" and not
    // "at the ball".
    assert_eq!(
        flag_sentence(&flagged(
            TowelFlag::Contacted,
            Some(-0.04),
            TowelSource::Reader
        )),
        "The club hit the towel, under 0.1 in behind the ball."
    );
    assert_eq!(
        flag_sentence(&flagged(
            TowelFlag::Cleared,
            Some(0.04),
            TowelSource::Reader
        )),
        "The club cleared the towel, under 0.1 in ahead of the ball."
    );
    // At 0.05 the tenth prints 0.1, so the number is shown.
    assert_eq!(
        flag_sentence(&flagged(
            TowelFlag::Cleared,
            Some(0.05),
            TowelSource::Reader
        )),
        "The club cleared the towel, 0.1 in ahead of the ball."
    );
}

#[test]
fn a_towel_distance_of_exactly_zero_is_the_ball_and_names_no_side() {
    // Validate refuses zero on every flag (P3), so a stored strike never shows this. The words
    // are pinned because a side on zero would be a side the number does not have.
    for flag in [TowelFlag::Contacted, TowelFlag::Cleared] {
        for zero in [0.0, -0.0] {
            let strike = TowelStrike {
                flag,
                low_point_in: Some(zero),
                ..contacted(None)
            };
            assert!(strike.validate().is_err());
            assert!(
                flag_sentence(&strike).ends_with("at the ball."),
                "{flag:?} {zero}"
            );
        }
    }
}

#[test]
fn an_unclear_towel_strike_names_no_inches_even_when_one_is_present() {
    // A stored unclear strike holds none. A number that arrived anyway is not read into the
    // sentence: it would be a reading of a clip that could not be judged.
    let strike = TowelStrike {
        flag: TowelFlag::Unclear,
        low_point_in: Some(-1.5),
        ..contacted(None)
    };
    assert!(strike.validate().is_err());
    assert_eq!(flag_sentence(&strike), "The clip could not be judged.");
}

#[test]
fn a_non_finite_towel_distance_is_not_named() {
    let strike = TowelStrike {
        low_point_in: Some(f64::NAN),
        ..contacted(None)
    };
    assert_eq!(flag_sentence(&strike), "The club hit the towel.");
    assert!(!flag_sentence(&strike).contains("nan"));
}

// --- The window ---------------------------------------------------------------------------------

#[test]
fn the_towel_window_line_names_inside_or_outside_and_how_far_behind_still_counts() {
    // analysis::towel::inside's answer, at the window of the club's level.
    assert_eq!(window_line(true, 2.0), "Inside 2.0 in behind the ball");
    assert_eq!(window_line(false, 2.0), "Outside 2.0 in behind the ball");
    assert_eq!(window_line(true, 2.5), "Inside 2.5 in behind the ball");
}

#[test]
fn every_towel_window_prints_whole_at_a_tenth() {
    for window in TOWEL_WINDOWS_IN {
        let line = window_line(true, window);
        let printed: f64 = line
            .trim_start_matches("Inside ")
            .trim_end_matches(" in behind the ball")
            .parse()
            .unwrap();
        assert_eq!(printed, window, "{line}");
    }
}

// --- A judged block -----------------------------------------------------------------------------

#[test]
fn a_towel_block_that_moved_in_moved_out_or_held_has_its_sentence() {
    // The windows are window_in of the level before and of new_level. A narrower window is a
    // move in: 2.0 in behind still counts, then 1.5.
    assert_eq!(
        block_result(7, 10, 2.0, 1.5, false, false),
        "7 of 10 inside 2.0 in behind the ball. Moving in a level. Your target: 7 of 10 inside \
         1.5 in behind the ball."
    );
    assert_eq!(
        block_result(6, 10, 2.0, 2.0, false, false),
        "6 of 10 inside 2.0 in behind the ball. The level stays. Your target: 7 of 10 inside \
         2.0 in behind the ball."
    );
    assert_eq!(
        block_result(3, 10, 2.0, 2.5, false, false),
        "3 of 10 inside 2.0 in behind the ball. Moving out a level. Your target: 7 of 10 inside \
         2.5 in behind the ball."
    );
    assert_eq!(
        (MOVE_IN_AT, BLOCK_SIZE),
        (7, 10),
        "the sentences above are worked at the rhythm's constants"
    );
}

#[test]
fn a_towel_block_at_either_end_of_the_table_says_why_the_level_stayed() {
    assert_eq!(
        block_result(9, 10, 1.0, 1.0, true, false),
        "9 of 10 inside 1.0 in behind the ball. That is the narrowest window, so the level stays. \
         Your target: 7 of 10 inside 1.0 in behind the ball."
    );
    // at_widest_out is why a block at the widest stayed. This drill has no differential stage,
    // so the sentence does not name one.
    let stayed = block_result(2, 10, 4.0, 4.0, false, true);
    assert_eq!(
        stayed,
        "2 of 10 inside 4.0 in behind the ball. That is the widest window, so the level stays. \
         Your target: 7 of 10 inside 4.0 in behind the ball."
    );
    assert!(!stayed.contains("differential"));
}

// --- The sweeps ---------------------------------------------------------------------------------

/// Distances whose expansions run long, on either side of the ball and of a tenth.
const AWKWARD: [f64; 8] = [
    8.444_444_4,
    -2.155_555_5,
    14.0 / 3.0,
    -0.666_666_7,
    0.049_999,
    -0.049_999,
    0.0,
    -0.0,
];

fn every_line() -> Vec<String> {
    let mut lines = Vec::new();
    for &window in &TOWEL_WINDOWS_IN {
        lines.push(window_line(true, window));
        lines.push(window_line(false, window));
    }
    lines
}

fn every_sentence() -> Vec<String> {
    let mut sentences = Vec::new();
    for &inches in &AWKWARD {
        let flag = if inches > 0.0 {
            TowelFlag::Cleared
        } else {
            TowelFlag::Contacted
        };
        sentences.push(flag_sentence(&TowelStrike {
            flag,
            low_point_in: Some(inches),
            ..contacted(None)
        }));
        sentences.push(flag_sentence(&TowelStrike {
            flag,
            low_point_in: None,
            ..contacted(None)
        }));
    }
    sentences.push(flag_sentence(&TowelStrike {
        flag: TowelFlag::Unclear,
        low_point_in: Some(-1.5),
        ..contacted(None)
    }));
    for (level, &window) in TOWEL_WINDOWS_IN.iter().enumerate() {
        let wider = TOWEL_WINDOWS_IN[level.saturating_sub(1)];
        sentences.push(block_result(3, 10, window, wider, false, false));
        sentences.push(block_result(8, 10, wider, window, false, false));
        sentences.push(block_result(9, 10, window, window, true, false));
        sentences.push(block_result(1, 10, window, window, false, true));
        sentences.push(block_result(5, 10, window, window, false, false));
    }
    sentences
}

/// The decimal places of every number in `text`: a run of digits and points, read from its last
/// point. A full stop after a whole number ("of 10.") is a point with no digits after it.
fn decimals(text: &str) -> Vec<(String, usize)> {
    let mut found = Vec::new();
    let mut run = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() || (c == '.' && !run.is_empty()) {
            run.push(c);
        } else if !run.is_empty() {
            let places = run.rfind('.').map_or(0, |point| run.len() - point - 1);
            found.push((std::mem::take(&mut run), places));
        }
    }
    found
}

#[test]
fn no_towel_line_or_sentence_carries_a_number_past_a_tenth_or_a_sign() {
    for text in every_line().iter().chain(every_sentence().iter()) {
        for (number, places) in decimals(text) {
            assert!(places <= 1, "{number} in {text:?}");
        }
        assert!(!text.contains("nan") && !text.contains("inf"), "{text:?}");
        assert!(!text.contains('-'), "{text:?}");
        assert!(!text.contains("0.0 in"), "{text:?}");
    }
}

#[test]
fn towel_lines_have_no_full_stop_and_sentences_end_with_one() {
    for line in every_line() {
        assert!(!line.ends_with('.'), "{line:?}");
    }
    for sentence in every_sentence() {
        assert!(sentence.ends_with('.'), "{sentence:?}");
    }
}
