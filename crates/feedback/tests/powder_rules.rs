//! The low-point drill's words, each pinned whole for a named input. [M44 P9]
//!
//! Nothing records an oracle for these strings, so each test states the line or sentence a facade
//! would get for an input it could send. Three sweeps close the file: no number in any of them is
//! printed past a tenth, lines and sentences keep to their kinds, and no refusal's sentence carries a
//! number (the module doc of `feedback::powder_rules`).
//!
//! The inputs stand in for `analysis::powder`'s answers, which this crate cannot reach (the edge
//! `tests/profile_rules.rs` pins); each test names the answer its numbers come from.

use contracts::club::ClubId;
use contracts::drill::{crop_file, strike_id, BASELINE_HOLDS, BLOCK_SIZE, MOVE_IN_AT};
use contracts::intent::ClubCategory;
use contracts::low_point::{LowPointMethod, Sight, POWDER_READER_VERSION};
use contracts::powder::{
    line_id, PowderNotRead, PowderSource, PowderStage, PowderStrike, WINDOWS_IN,
};
use contracts::{Timestamp, Validate};
use feedback::drill_rules;
use feedback::powder_rules::{
    ball_first_line, baseline_progress, baseline_tip, block_result, compare_side_line,
    compare_withheld, divot_line, ladder_progress, level_line, low_point_line, spread_change_line,
    stage_name, strike_line, window_line, window_text, window_verdict, ESTIMATE_NOTE,
    GUESSTIMATE_NOTE, LINE_LABEL, NEW_LINE, NOT_OFFERED, NO_DIVOT, TAP_END, TAP_START, TARGET_SIDE,
    WHICH_DIRECTION,
};

const INSTALL: &str = "3fa2";

const EVERY_REASON: [PowderNotRead; 7] = [
    PowderNotRead::NoLine,
    PowderNotRead::NoDirection,
    PowderNotRead::NoScale,
    PowderNotRead::NoNewDivot,
    PowderNotRead::DivotClipped,
    PowderNotRead::DecodeFailed,
    PowderNotRead::NotPicked,
];

/// A baseline strike on the 7 iron, first on its line, with no divot and no source yet.
fn shell() -> PowderStrike {
    PowderStrike {
        strike_id: strike_id(INSTALL, 1),
        player_id: "aaron".into(),
        club: ClubId::SevenIron,
        category: ClubCategory::MidIron,
        line_id: line_id(INSTALL, 1),
        n_on_line: 1,
        captured_at: Timestamp::parse("2026-11-14T07:00:01Z").unwrap(),
        stage: PowderStage::Baseline,
        window_in: None,
        divot_start_in: None,
        divot_end_in: None,
        source: None,
        not_read: None,
        reader_version: POWDER_READER_VERSION,
        crop: None,
    }
}

/// Only a strike that validates can be stored, so only one is shown.
fn checked(strike: PowderStrike) -> PowderStrike {
    strike.validate().unwrap_or_else(|e| panic!("{e}"));
    strike
}

fn placed(source: PowderSource, start: f64, end: f64) -> PowderStrike {
    let shell = shell();
    let crop = crop_file(&shell.strike_id);
    checked(PowderStrike {
        divot_start_in: Some(start),
        divot_end_in: Some(end),
        source: Some(source),
        crop: Some(crop),
        ..shell
    })
}

fn declared() -> PowderStrike {
    checked(PowderStrike {
        source: Some(PowderSource::DeclaredNoDivot),
        ..shell()
    })
}

fn not_read(reason: PowderNotRead) -> PowderStrike {
    checked(PowderStrike {
        not_read: Some(reason),
        ..shell()
    })
}

// --- The reading card ---------------------------------------------------------------------------

#[test]
fn the_divot_line_is_c18s_card_without_the_guesstimate_word() {
    assert_eq!(
        divot_line(1.2, 4.0),
        "Divot starts 1.2 in after the line, ends 4.0 in after it"
    );
    // The word is the note's, said once per view (rule 6), not once per divot.
    assert!(!divot_line(1.2, 4.0).contains("guesstimate"));
    assert!(GUESSTIMATE_NOTE.contains("guesstimate"));
}

#[test]
fn a_fat_divot_starts_before_the_line_and_may_end_before_it_too() {
    assert_eq!(
        divot_line(-0.5, 3.0),
        "Divot starts 0.5 in before the line, ends 3.0 in after it"
    );
    // Both ends are exact in binary, so the tenth rounds them half to even, as CPython's `.1f`
    // does: 2.25 to 2.2 and 0.75 to 0.8.
    assert_eq!(
        divot_line(-2.25, -0.75),
        "Divot starts 2.2 in before the line, ends 0.8 in before it"
    );
}

#[test]
fn an_end_exactly_on_the_line_is_on_it_and_minus_zero_is_too() {
    assert_eq!(
        divot_line(0.0, 2.0),
        "Divot starts on the line, ends 2.0 in after it"
    );
    assert_eq!(
        divot_line(-0.0, 0.0),
        "Divot starts on the line, ends on it"
    );
}

#[test]
fn a_start_under_a_tenth_from_the_line_still_names_its_side() {
    // The ladder judges the start's sign exactly (a start before the line is fat and outside), so a
    // start the tenth rounds to 0.0 names its side rather than printing "0.0 in" or "on the line"
    // beside an "Outside" verdict.
    assert_eq!(
        divot_line(-0.04, 2.0),
        "Divot starts under 0.1 in before the line, ends 2.0 in after it"
    );
    assert_eq!(
        divot_line(0.04, 0.049),
        "Divot starts under 0.1 in after the line, ends under 0.1 in after it"
    );
    // At 0.05 the tenth prints 0.1, so the number is shown.
    assert_eq!(
        divot_line(0.05, 1.0),
        "Divot starts 0.1 in after the line, ends 1.0 in after it"
    );
}

#[test]
fn the_strike_line_says_how_the_divot_was_got() {
    assert_eq!(
        strike_line(&placed(PowderSource::Read, 1.2, 4.0)),
        "Divot starts 1.2 in after the line, ends 4.0 in after it"
    );
    assert_eq!(
        strike_line(&placed(PowderSource::Picked, 1.2, 4.0)),
        "Divot starts 1.2 in after the line, ends 4.0 in after it (picked)"
    );
    assert_eq!(strike_line(&declared()), "No divot");
    assert_eq!(NO_DIVOT, "No divot");
    for reason in EVERY_REASON {
        assert_eq!(strike_line(&not_read(reason)), "not read", "{reason:?}");
    }
}

#[test]
fn the_window_verdict_names_the_window_in_inches_to_a_tenth() {
    assert_eq!(window_verdict(true, 2.0), "Inside 2.0 in");
    assert_eq!(window_verdict(false, 2.0), "Outside 2.0 in");
    assert_eq!(window_verdict(true, 2.5), "Inside 2.5 in");
}

#[test]
fn ball_first_and_fat_each_have_a_line() {
    assert_eq!(ball_first_line(true), "Ball first");
    assert_eq!(
        ball_first_line(false),
        "Fat: the club met the ground before the ball"
    );
}

#[test]
fn the_low_point_line_is_c18s_and_says_estimated() {
    // C18's card: a divot from 1.2 to 4.0 in, whose middle is 2.6 (analysis::powder's pin).
    assert_eq!(
        low_point_line(2.6),
        "Low point about 2.6 in after the line (estimated)"
    );
    assert_eq!(
        low_point_line(-0.5),
        "Low point about 0.5 in before the line (estimated)"
    );
}

#[test]
fn a_low_point_the_tenth_rounds_to_zero_names_no_side() {
    // The estimate judges nothing, so a side its tenth cannot show is not printed.
    for estimate in [0.0, -0.0, 0.04, -0.04] {
        assert_eq!(
            low_point_line(estimate),
            "Low point about at the line (estimated)",
            "{estimate}"
        );
    }
    assert_eq!(
        low_point_line(0.05),
        "Low point about 0.1 in after the line (estimated)"
    );
}

#[test]
fn the_low_point_is_always_estimated_because_foot_powder_only_estimates_it() {
    // Rule 6, and the reason the word is hard-coded: if foot powder came to measure the low point,
    // "(estimated)" would be wrong on every line, and this is the test that says so.
    assert_eq!(
        LowPointMethod::FootPowder.sees().low_point,
        Sight::Estimated
    );
    // The two ends a divot line prints are what the method measures, so they carry no such word.
    assert_eq!(
        LowPointMethod::FootPowder.sees().divot_start,
        Sight::Measured
    );
    assert_eq!(LowPointMethod::FootPowder.sees().divot_end, Sight::Measured);
    for estimate in [-3.0, -0.04, 0.0, 0.3, 2.6, 7.95] {
        assert!(
            low_point_line(estimate).ends_with("(estimated)"),
            "{estimate}"
        );
    }
    assert!(ESTIMATE_NOTE.contains("estimated"));
    assert!(ESTIMATE_NOTE.contains("middle of the divot"));
}

#[test]
fn the_guesstimate_note_names_both_accepted_errors() {
    // C10: the scale is the ball's, and perspective is accepted, never corrected by a guess.
    assert_eq!(
        GUESSTIMATE_NOTE,
        "Inches are a guesstimate: each photo is scaled by the ball in it, and the camera's angle \
         is not corrected."
    );
    assert_eq!(
        ESTIMATE_NOTE,
        "The low point is estimated as the middle of the divot."
    );
}

#[test]
fn the_card_and_diagram_have_their_fixed_lines() {
    assert_eq!(NEW_LINE, "New line: this strike is the first on it");
    assert_eq!(
        NOT_OFFERED,
        "Not offered: the drill is for clubs hit off the turf"
    );
    assert_eq!(LINE_LABEL, "Line");
    assert_eq!(TARGET_SIDE, "Target");
}

/// The pick's two prompts [M44 P11]: the start first, then the end, each a line.
#[test]
fn the_pick_asks_for_the_divots_start_then_its_end() {
    assert_eq!(TAP_START, "Tap where the new divot starts");
    assert_eq!(TAP_END, "Now tap where it ends");
}

/// The question on a `no_direction` card [M44 P24]: D21's words, then the one tap that answers it.
#[test]
fn no_direction_asks_which_way_and_for_one_tap_on_the_targets_side() {
    assert_eq!(
        WHICH_DIRECTION,
        "Which direction were you hitting in? Tap the photo on the target's side of the line"
    );
}

// --- Where the club is -----------------------------------------------------------------------------

#[test]
fn each_stage_has_its_name() {
    assert_eq!(stage_name(PowderStage::Baseline), "Baseline");
    assert_eq!(stage_name(PowderStage::Ladder), "Ladder");
}

#[test]
fn every_window_prints_whole_at_a_tenth() {
    let texts: Vec<String> = WINDOWS_IN.iter().map(|w| window_text(*w)).collect();
    assert_eq!(
        texts,
        ["4.0 in", "3.0 in", "2.5 in", "2.0 in", "1.5 in", "1.0 in"]
    );
    // Whatever the table becomes, a window it holds prints as itself, never rounded.
    for window in WINDOWS_IN {
        let printed: f64 = window_text(window).trim_end_matches(" in").parse().unwrap();
        assert_eq!(printed, window);
    }
}

#[test]
fn the_window_line_says_what_inside_means() {
    assert_eq!(
        window_line(2.0),
        "Window: the divot starts between the line and 2.0 in after it"
    );
}

#[test]
fn the_level_line_counts_from_one_at_the_widest() {
    assert_eq!(level_line(0).as_deref(), Some("Level 1 of 6: 4.0 in"));
    assert_eq!(level_line(1).as_deref(), Some("Level 2 of 6: 3.0 in"));
    assert_eq!(level_line(5).as_deref(), Some("Level 6 of 6: 1.0 in"));
    for (level, window) in WINDOWS_IN.iter().enumerate() {
        let line = level_line(level).unwrap();
        assert!(line.starts_with(&format!("Level {} of {}: ", level + 1, WINDOWS_IN.len())));
        assert!(line.ends_with(&window_text(*window)), "{line}");
    }
}

#[test]
fn no_level_line_past_the_table() {
    assert_eq!(level_line(WINDOWS_IN.len()), None);
    assert_eq!(level_line(usize::MAX), None);
}

#[test]
fn the_words_both_drills_share_are_drill_rules_own() {
    // The module doc names these as the tape's words, which the powder views take unchanged.
    assert_eq!(
        drill_rules::NO_LEVEL_YET,
        "No level yet: the baseline sets it"
    );
    assert_eq!(drill_rules::NO_LEVEL, "no level");
    assert_eq!(drill_rules::category_name(ClubCategory::Wedge), "Wedges");
    assert_eq!(drill_rules::skipped_lines(0), None);
}

// --- The block in progress -------------------------------------------------------------------------

#[test]
fn the_progress_lines_count_toward_the_block() {
    assert_eq!(baseline_progress(0), "Baseline: 0 of 10");
    assert_eq!(baseline_progress(6), "Baseline: 6 of 10");
    assert_eq!(ladder_progress(6, 4), "Block: 6 of 10, 4 inside");
    assert_eq!(ladder_progress(1, 1), "Block: 1 of 10, 1 inside");
    assert_eq!(
        BLOCK_SIZE, 10,
        "the lines above are worked at a block of 10"
    );
}

// --- A judged block --------------------------------------------------------------------------------

#[test]
fn the_baseline_tip_says_how_many_the_start_window_held_and_the_target() {
    // analysis::powder's worked baseline: six started inside 1.5 in, the narrowest holding 5.
    assert_eq!(
        baseline_tip(6, 1.5, true),
        "6 of your 10 baseline strikes started between the line and 1.5 in after it, the narrowest \
         window holding 5 or more. Your target: 7 of 10 inside 1.5 in."
    );
    assert_eq!(
        (BASELINE_HOLDS, MOVE_IN_AT, BLOCK_SIZE),
        (5, 7, 10),
        "the sentences above are worked at the rhythm's constants"
    );
}

#[test]
fn a_baseline_no_window_held_starts_at_the_widest_and_says_so() {
    // analysis::powder's baseline holding four at the widest names no level.
    assert_eq!(
        baseline_tip(4, WINDOWS_IN[0], false),
        "No window held 5 of your 10 baseline strikes, so you start at the widest: 4 started \
         between the line and 4.0 in after it. Your target: 7 of 10 inside 4.0 in."
    );
    // Ten declarations are a baseline, and none of them is held.
    assert_eq!(
        baseline_tip(0, WINDOWS_IN[0], false),
        "No window held 5 of your 10 baseline strikes, so you start at the widest: 0 started \
         between the line and 4.0 in after it. Your target: 7 of 10 inside 4.0 in."
    );
}

#[test]
fn a_block_result_names_its_step_and_the_next_target() {
    // analysis::powder's worked block at 2.0 in: in at seven, staying at six, out at three.
    assert_eq!(
        block_result(7, 10, 2.0, 1.5, false, false),
        "7 of 10 inside 2.0 in. Moving in a level. Your target: 7 of 10 inside 1.5 in."
    );
    assert_eq!(
        block_result(6, 10, 2.0, 2.0, false, false),
        "6 of 10 inside 2.0 in. The level stays. Your target: 7 of 10 inside 2.0 in."
    );
    assert_eq!(
        block_result(3, 10, 2.0, 2.5, false, false),
        "3 of 10 inside 2.0 in. Moving out a level. Your target: 7 of 10 inside 2.5 in."
    );
}

/// A comparison's side line, the change, and the withhold that names the short window. [M55 P10]
#[test]
fn a_comparison_says_each_spread_the_change_and_which_side_is_short() {
    assert_eq!(
        compare_side_line("This day", 0.44),
        "This day: half within 0.4 in of the low points' centre (estimated)"
    );
    assert_eq!(spread_change_line(0.8, 0.4), "Spread fell 0.4 in.");
    assert_eq!(spread_change_line(0.4, 0.8), "Spread rose 0.4 in.");
    assert_eq!(spread_change_line(0.4, 0.4), "Spread is unchanged.");
    assert_eq!(compare_withheld(("Last week", 10), ("This day", 10)), None);
    assert_eq!(
        compare_withheld(("Last week", 10), ("This day", 9)).as_deref(),
        Some("This day has 9 divots; the comparison needs 10.")
    );
    assert_eq!(
        compare_withheld(("This day", 1), ("Last week", 10)).as_deref(),
        Some("This day has 1 divot; the comparison needs 10.")
    );
    assert_eq!(
        compare_withheld(("This day", 4), ("Last week", 9)).as_deref(),
        Some("This day has 4 divots and Last week has 9 divots; the comparison needs 10.")
    );
    assert_eq!(
        compare_withheld(("This day", 9), ("This day", 9)).as_deref(),
        Some("This day has 9 divots; the comparison needs 10.")
    );
}

#[test]
fn a_block_result_at_a_table_end_says_why_the_level_stayed() {
    assert_eq!(
        block_result(9, 10, 1.0, 1.0, true, false),
        "9 of 10 inside 1.0 in. That is the narrowest window, so the level stays. Your target: 7 \
         of 10 inside 1.0 in."
    );
    assert_eq!(
        block_result(2, 10, 4.0, 4.0, false, true),
        "2 of 10 inside 4.0 in. That is the widest window, so the level stays. Your target: 7 of \
         10 inside 4.0 in."
    );
}

// --- The sweeps -------------------------------------------------------------------------------------

/// Distances whose expansions run long, either side of the line and either side of a tenth.
const AWKWARD: [f64; 9] = [
    8.444_444_4,
    -2.155_555_5,
    14.0 / 3.0,
    -0.666_666_7,
    0.049_999,
    -0.049_999,
    0.0,
    -0.0,
    11.999_99,
];

/// Every line, with awkward distances, and every window of the table.
fn every_line() -> Vec<String> {
    let mut lines = vec![
        NO_DIVOT.to_string(),
        NOT_OFFERED.to_string(),
        NEW_LINE.to_string(),
        TAP_START.to_string(),
        TAP_END.to_string(),
        WHICH_DIRECTION.to_string(),
        LINE_LABEL.to_string(),
        TARGET_SIDE.to_string(),
        ball_first_line(true).to_string(),
        ball_first_line(false).to_string(),
        stage_name(PowderStage::Baseline).to_string(),
        stage_name(PowderStage::Ladder).to_string(),
        baseline_progress(6),
        ladder_progress(6, 4),
        strike_line(&declared()),
    ];
    for &start in &AWKWARD {
        for &end in &AWKWARD {
            lines.push(divot_line(start, end));
            if end >= start {
                lines.push(strike_line(&placed(PowderSource::Read, start, end)));
                lines.push(strike_line(&placed(PowderSource::Picked, start, end)));
            }
        }
        lines.push(low_point_line(start));
        // A spread of 0.0 is honest ("half within 0.0 in"); the sweep's "0.0 in" ban is the
        // side-of-nothing rule for a distance from the line, so a zero spread stays out of it.
        if start.abs() >= 0.1 {
            lines.push(compare_side_line("This day", start.abs()));
        }
    }
    for (level, &window) in WINDOWS_IN.iter().enumerate() {
        lines.push(level_line(level).unwrap());
        lines.push(window_text(window));
        lines.push(window_line(window));
        lines.push(window_verdict(true, window));
        lines.push(window_verdict(false, window));
    }
    lines.extend(EVERY_REASON.iter().map(|r| strike_line(&not_read(*r))));
    lines
}

/// Every sentence, at every window of the table as a start and as a step.
fn every_sentence() -> Vec<String> {
    let mut sentences = vec![GUESSTIMATE_NOTE.to_string(), ESTIMATE_NOTE.to_string()];
    for (level, &window) in WINDOWS_IN.iter().enumerate() {
        let wider = WINDOWS_IN[level.saturating_sub(1)];
        sentences.push(baseline_tip(6, window, true));
        sentences.push(baseline_tip(3, window, false));
        sentences.push(block_result(3, 10, window, wider, false, false));
        sentences.push(block_result(8, 10, wider, window, false, false));
        sentences.push(block_result(9, 10, window, window, true, false));
        sentences.push(block_result(1, 10, window, window, false, true));
        sentences.push(block_result(5, 10, window, window, false, false));
    }
    sentences.extend(EVERY_REASON.iter().map(|r| r.sentence().to_string()));
    sentences.push(spread_change_line(0.8, 0.4));
    sentences.push(spread_change_line(0.4, 0.8));
    sentences.push(spread_change_line(0.4, 0.4));
    sentences.push(compare_withheld(("This day", 9), ("Last week", 10)).unwrap());
    sentences.push(compare_withheld(("This day", 4), ("Last week", 9)).unwrap());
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
fn no_line_or_sentence_carries_a_number_past_a_tenth() {
    for text in every_line().iter().chain(every_sentence().iter()) {
        for (number, places) in decimals(text) {
            assert!(places <= 1, "{number} in {text:?}");
        }
        assert!(!text.contains("nan") && !text.contains("inf"), "{text:?}");
        // A side is a word and a distance its size, so no number prints with a sign.
        assert!(!text.contains('-'), "{text:?}");
        assert!(!text.contains("0.0 in"), "{text:?}");
    }
}

#[test]
fn lines_have_no_full_stop_and_sentences_end_with_one() {
    for line in every_line() {
        assert!(!line.ends_with('.'), "{line:?}");
    }
    for sentence in every_sentence() {
        assert!(sentence.ends_with('.'), "{sentence:?}");
    }
}

#[test]
fn no_refusal_sentence_carries_a_number() {
    // The plan's P9 done line, and PowderNotRead::sentence's own rule: a refusal says what to do,
    // with nothing to read off it.
    for reason in EVERY_REASON {
        let sentence = reason.sentence();
        assert!(
            !sentence.chars().any(|c| c.is_ascii_digit()),
            "{reason:?}: {sentence:?}"
        );
    }
}
