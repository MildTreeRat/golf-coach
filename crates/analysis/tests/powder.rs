//! `analysis::powder`: inside a window at and either side of both its edges, ball first, the
//! estimated low point, a worked baseline each way, and a worked ladder block each way, at the middle
//! and both ends of the table. [M44 P8]
//!
//! **No Python twin and no vector**, as `tests/drill.rs` has none: each test holds one rule to the
//! M44 plan's calls, C5 (the window), C6 (what counts, the baseline and a block), C7 ("No divot" is a
//! miss) and C9 (the estimate), with ADR-038 clause 6 (the ladder judges the start, never the
//! estimate) and clause 8 (the widest when no window holds enough). The strikes are a 7 iron's, a
//! `mid_iron`, and every one passes `Validate`, so no rule here is held on a strike the store would
//! refuse. The table is read from `WINDOWS_IN` rather than copied, except where a worked case names
//! its windows, and that case asserts them first: P29's first real ladder revises the table (C5), and
//! these tests should move with it rather than pin today's.

use analysis::drill::{
    counted, judge_block_by, level_or_widest, start_level_by, BlockResult, LadderStep,
};
use analysis::powder::{
    ball_first, inside, judge_block, low_point_estimate, low_point_spread, start_level,
};
use contracts::club::{category_of, ClubId};
use contracts::drill::{crop_file, strike_id, BASELINE_HOLDS, BLOCK_SIZE, MOVE_IN_AT, MOVE_OUT_AT};
use contracts::intent::ClubCategory;
use contracts::low_point::{LowPointMethod, Sight, POWDER_READER_VERSION};
use contracts::powder::{
    offers, window_in, PowderNotRead, PowderSource, PowderStage, PowderStrike, WINDOWS_IN,
};
use contracts::{ContractError, Timestamp, Validate};

const INSTALL: &str = "3fa2";

const MID: ClubCategory = ClubCategory::MidIron;

/// Every category, so that the ones the drill offers and the ones it refuses are both walked.
const EVERY_CATEGORY: [ClubCategory; 9] = [
    ClubCategory::Driver,
    ClubCategory::Wood,
    ClubCategory::Hybrid,
    ClubCategory::LongIron,
    ClubCategory::MidIron,
    ClubCategory::ShortIron,
    ClubCategory::Wedge,
    ClubCategory::Putter,
    ClubCategory::All,
];

/// The reader's six reasons and the facade's, so that a strike not read is tried with each.
const EVERY_REASON: [PowderNotRead; 7] = [
    PowderNotRead::NoLine,
    PowderNotRead::NoDirection,
    PowderNotRead::NoScale,
    PowderNotRead::NoNewDivot,
    PowderNotRead::DivotClipped,
    PowderNotRead::DecodeFailed,
    PowderNotRead::NotPicked,
];

fn tightest() -> usize {
    WINDOWS_IN.len() - 1
}

// --- The strikes ----------------------------------------------------------------------------------

fn when() -> Timestamp {
    Timestamp::parse("2026-11-14T15:00:00Z").unwrap()
}

/// The strike, after checking that the store would accept it.
fn valid(strike: PowderStrike) -> PowderStrike {
    if let Err(e) = strike.validate() {
        panic!("a fixture the contract refuses: {e:?}");
    }
    strike
}

/// A 7 iron's baseline strike, read, its divot from `start` to `end` inches after the line.
fn read(n: i64, start: f64, end: f64) -> PowderStrike {
    valid(PowderStrike {
        strike_id: strike_id(INSTALL, n),
        player_id: "aaron".into(),
        club: ClubId::SevenIron,
        category: MID,
        line_id: "3fa2-P1".into(),
        n_on_line: n,
        captured_at: when(),
        stage: PowderStage::Baseline,
        window_in: None,
        divot_start_in: Some(start),
        divot_end_in: Some(end),
        source: Some(PowderSource::Read),
        not_read: None,
        reader_version: POWDER_READER_VERSION,
        crop: Some(crop_file(&strike_id(INSTALL, n))),
    })
}

/// A divot the golfer tapped (C11): placed like a reading, and a declaration.
fn picked(n: i64, start: f64, end: f64) -> PowderStrike {
    valid(PowderStrike {
        source: Some(PowderSource::Picked),
        ..read(n, start, end)
    })
}

/// A divot starting at `start` and running three inches on, read.
fn divot(n: i64, start: f64) -> PowderStrike {
    read(n, start, start + 3.0)
}

/// "No divot" (C7): counted, with no position.
fn declared(n: i64) -> PowderStrike {
    valid(PowderStrike {
        divot_start_in: None,
        divot_end_in: None,
        source: Some(PowderSource::DeclaredNoDivot),
        crop: None,
        ..read(n, 0.0, 0.0)
    })
}

/// A strike not read for `reason`: stored, never counted.
fn not_read(n: i64, reason: PowderNotRead) -> PowderStrike {
    valid(PowderStrike {
        divot_start_in: None,
        divot_end_in: None,
        source: None,
        not_read: Some(reason),
        crop: None,
        ..read(n, 0.0, 0.0)
    })
}

/// The strike hit in the ladder against `window` (C3: present there, absent in the baseline).
fn in_ladder(strike: PowderStrike, window: f64) -> PowderStrike {
    valid(PowderStrike {
        stage: PowderStage::Ladder,
        window_in: Some(window),
        ..strike
    })
}

/// Strikes numbered from 1: a divot starting at each `Some`, and a declared "No divot" at each
/// `None`.
fn strikes(starts: &[Option<f64>]) -> Vec<PowderStrike> {
    (1..)
        .zip(starts)
        .map(|(n, start)| match start {
            Some(start) => divot(n, *start),
            None => declared(n),
        })
        .collect()
}

/// A ladder block at `level`: `n_inside` divots starting on the line, the window's near edge, then
/// the rest a quarter inch past its far edge, each hit against the level's window.
fn ladder_block(level: usize, n_inside: usize) -> Vec<PowderStrike> {
    let window = window_in(level).unwrap();
    (1..=10)
        .map(|n| {
            let start = if n as usize <= n_inside {
                0.0
            } else {
                window + 0.25
            };
            in_ladder(divot(n, start), window)
        })
        .collect()
}

fn judged(
    inside: usize,
    step: LadderStep,
    new_level: usize,
    at_tightest_in: bool,
    at_widest_out: bool,
) -> BlockResult {
    BlockResult {
        inside,
        counted: 10,
        step,
        new_level,
        at_tightest_in,
        at_widest_out,
    }
}

// --- Inside a window (C5) -------------------------------------------------------------------------

#[test]
fn inside_is_a_start_from_the_line_to_the_window_both_edges_included() {
    for window in WINDOWS_IN {
        for make in [read, picked] {
            let at = |start: f64| inside(&make(1, start, start + 2.0), window);
            assert_eq!(at(0.0), Some(true), "on the line, {window} in");
            assert_eq!(at(window / 2.0), Some(true), "{window} in");
            assert_eq!(at(window), Some(true), "on the far edge, {window} in");
            assert_eq!(at(window + 1e-9), Some(false), "past it, {window} in");
        }
    }
}

#[test]
fn a_fat_strike_starts_before_the_line_and_is_outside_every_window() {
    for window in WINDOWS_IN {
        for start in [-1e-9, -0.25, -3.0] {
            assert_eq!(
                inside(&read(1, start, 2.0), window),
                Some(false),
                "{start} in, {window} in"
            );
        }
    }
}

#[test]
fn no_divot_is_outside_every_window_and_a_strike_not_read_is_neither_in_nor_out() {
    for window in WINDOWS_IN.iter().copied().chain([1000.0]) {
        assert_eq!(inside(&declared(1), window), Some(false), "{window} in");
        for reason in EVERY_REASON {
            assert_eq!(
                inside(&not_read(1, reason), window),
                None,
                "{reason:?}, {window} in"
            );
        }
    }
}

/// ADR-038 clause 6: a window is a range of the start, so a divot running far past it, whose
/// estimated low point is past every window, is inside, and one starting past it is outside however
/// short it is.
#[test]
fn the_window_reads_the_start_and_never_the_end_or_the_estimate() {
    let tightest = window_in(tightest()).unwrap();
    let long = read(1, 0.5 * tightest, 20.0);
    assert!(
        low_point_estimate(&long).unwrap() > WINDOWS_IN[0],
        "the case's premise"
    );
    assert_eq!(inside(&long, tightest), Some(true));
    let short = read(2, WINDOWS_IN[0] + 0.25, WINDOWS_IN[0] + 0.25);
    assert_eq!(inside(&short, WINDOWS_IN[0]), Some(false));
}

// --- Ball first -----------------------------------------------------------------------------------

#[test]
fn ball_first_is_a_start_on_or_after_the_line_and_fat_is_one_before_it() {
    for make in [read, picked] {
        let at = |start: f64| ball_first(&make(1, start, start + 2.0));
        assert_eq!(at(0.0), Some(true), "on the line");
        assert_eq!(at(0.25), Some(true));
        assert_eq!(at(10.0), Some(true));
        assert_eq!(at(-1e-9), Some(false), "a hair before the line");
        assert_eq!(at(-2.0), Some(false));
    }
}

#[test]
fn ball_first_cannot_be_said_of_a_strike_with_no_divot_declared_or_not_read() {
    assert_eq!(ball_first(&declared(1)), None);
    for reason in EVERY_REASON {
        assert_eq!(ball_first(&not_read(1, reason)), None, "{reason:?}");
    }
}

#[test]
fn a_strike_inside_any_window_is_ball_first() {
    for tenths in -40..=60 {
        let strike = read(1, f64::from(tenths) / 10.0, 7.0);
        for window in WINDOWS_IN {
            if inside(&strike, window) == Some(true) {
                assert_eq!(ball_first(&strike), Some(true), "{tenths} tenths");
            }
        }
    }
}

// --- The estimated low point (C9) -----------------------------------------------------------------

#[test]
fn the_low_point_is_estimated_at_the_divots_middle() {
    // C18's own card: a divot from 1.2 in to 4.0 in after the line, low point about 2.6 in.
    assert_eq!(low_point_estimate(&read(1, 1.2, 4.0)), Some(2.6));
    assert_eq!(low_point_estimate(&picked(2, 1.2, 4.0)), Some(2.6));
    // A fat divot's middle can be after the line, and a divot of no length is its own middle.
    assert_eq!(low_point_estimate(&read(3, -1.0, 3.0)), Some(1.0));
    assert_eq!(low_point_estimate(&read(4, -3.0, -1.0)), Some(-2.0));
    assert_eq!(low_point_estimate(&read(5, 2.0, 2.0)), Some(2.0));
}

#[test]
fn a_strike_with_no_divot_has_no_estimate_and_never_a_zero() {
    assert_eq!(low_point_estimate(&declared(1)), None);
    for reason in EVERY_REASON {
        assert_eq!(low_point_estimate(&not_read(1, reason)), None, "{reason:?}");
    }
}

/// What this module derives is what foot powder says it sees (C1): the start, which the ladder
/// judges, is measured, and the low point is an estimate, so the word a view puts on it can come
/// from the method.
#[test]
fn the_ladder_reads_a_measured_quantity_and_the_low_point_is_named_an_estimate_by_the_method() {
    let sight = LowPointMethod::FootPowder.sees();
    assert_eq!(sight.divot_start, Sight::Measured);
    assert_eq!(sight.divot_end, Sight::Measured);
    assert_eq!(sight.low_point, Sight::Estimated);
}

// --- The baseline (C6) ----------------------------------------------------------------------------

/// The worked baseline's premise: C5's table and the rhythm's constants as the plan wrote them.
fn assert_premise() {
    assert_eq!(
        WINDOWS_IN,
        [4.0, 3.0, 2.5, 2.0, 1.5, 1.0],
        "the case's premise"
    );
    assert_eq!(
        (BLOCK_SIZE, BASELINE_HOLDS, MOVE_IN_AT, MOVE_OUT_AT),
        (10, 5, 7, 3),
        "the case's premise"
    );
}

/// A worked baseline of eleven strikes, ten counted: starts on the line, at 0.5 and 0.75 in, a picked
/// divot at 1.0 in, then 1.5, 2.25 and 2.5 in, a fat start, 3.5 in, a "No divot" and a photo not read.
/// So 1.0 in holds 4, 1.5 in and 2.0 in hold 5, 2.5 in and 3.0 in hold 7, and 4.0 in holds 8.
fn worked_baseline() -> Vec<PowderStrike> {
    vec![
        divot(1, 0.0),
        divot(2, 0.5),
        divot(3, 0.75),
        picked(4, 1.0, 3.5),
        not_read(5, PowderNotRead::NoScale),
        divot(6, 1.5),
        divot(7, 2.25),
        divot(8, 2.5),
        read(9, -0.5, 2.0),
        divot(10, 3.5),
        declared(11),
    ]
}

#[test]
fn a_worked_baseline_starts_at_the_narrowest_window_holding_five() {
    assert_premise();
    let baseline = worked_baseline();
    assert_eq!(counted(&baseline).len(), 10, "the case's premise");
    // 1.5 in is level 4, and holds 5; 1.0 in holds 4.
    assert_eq!(start_level(&baseline, MID), Ok(Some(4)));
    // A hair past 1.5 in, the fifth start leaves that window four, and 2.0 in (level 3) holds five.
    let mut baseline = worked_baseline();
    baseline[5] = divot(6, 1.500_001);
    assert_eq!(start_level(&baseline, MID), Ok(Some(3)));
    // Ten on the line start at the tightest window.
    let on_the_line = strikes(&[Some(0.0); 10]);
    assert_eq!(start_level(&on_the_line, MID), Ok(Some(tightest())));
}

/// ADR-038 clause 8: no window holds five, so the baseline names no level and the club starts at
/// the widest. Four inside 4.0 in (its far edge included), two past it, two fat and two "No divot".
#[test]
fn a_worked_baseline_holding_four_even_at_the_widest_names_no_level_and_starts_at_the_widest() {
    assert_premise();
    let baseline = strikes(&[
        Some(0.0),
        Some(1.0),
        Some(2.0),
        Some(4.0),
        Some(4.25),
        Some(5.0),
        Some(-0.25),
        Some(-1.0),
        None,
        None,
    ]);
    assert_eq!(start_level(&baseline, MID), Ok(None));
    assert_eq!(level_or_widest(start_level(&baseline, MID).unwrap()), 0);
    // One more inside the widest names it.
    let mut five = baseline.clone();
    five[4] = divot(5, 3.75);
    assert_eq!(start_level(&five, MID), Ok(Some(0)));
}

#[test]
fn ten_declarations_are_a_baseline_and_a_strike_not_read_cannot_make_up_the_tenth() {
    let declarations: Vec<PowderStrike> = (1..=10).map(declared).collect();
    assert_eq!(start_level(&declarations, MID), Ok(None));
    let mut nine: Vec<PowderStrike> = (1..=9).map(declared).collect();
    nine.extend((10..).zip(EVERY_REASON).map(|(n, r)| not_read(n, r)));
    assert_eq!(
        start_level(&nine, MID).unwrap_err().field,
        "start_level.baseline"
    );
}

// --- A block (C6, D7) -----------------------------------------------------------------------------

/// A worked block at 2.0 in (level 3), each way. Seven inside, a fat start, a "No divot", one a
/// hundredth past the window and a photo not read: in a level.
fn worked_block_in() -> Vec<PowderStrike> {
    let window = window_in(3).unwrap();
    [
        divot(1, 0.0),
        divot(2, 0.4),
        picked(3, 0.8, 3.0),
        not_read(4, PowderNotRead::DivotClipped),
        divot(5, 1.0),
        divot(6, 1.6),
        read(7, -0.3, 2.5),
        divot(8, 2.0),
        declared(9),
        divot(10, 1.9),
        divot(11, 2.01),
    ]
    .into_iter()
    .map(|strike| in_ladder(strike, window))
    .collect()
}

#[test]
fn a_worked_block_moves_the_window_in_at_seven() {
    assert_premise();
    assert_eq!(window_in(3), Some(2.0), "the case's premise");
    let block = worked_block_in();
    assert_eq!(counted(&block).len(), 10, "the case's premise");
    assert_eq!(
        judge_block(&block, 3, MID),
        Ok(judged(7, LadderStep::In, 4, false, false))
    );
}

#[test]
fn a_worked_block_stays_between_and_moves_out_at_three() {
    assert_premise();
    let window = window_in(3).unwrap();
    // Swap one inside for a second "No divot": six inside stays.
    let mut six = worked_block_in();
    six[4] = in_ladder(declared(5), window);
    assert_eq!(
        judge_block(&six, 3, MID),
        Ok(judged(6, LadderStep::Stay, 3, false, false))
    );
    // Three inside, on the line, at 1.0 in and on the far edge; two fat, two "No divot" and three
    // past the window: out a level.
    let three: Vec<PowderStrike> = strikes(&[
        Some(0.0),
        Some(-0.5),
        Some(1.0),
        None,
        Some(2.01),
        Some(-0.1),
        Some(3.0),
        Some(2.0),
        None,
        Some(5.5),
    ])
    .into_iter()
    .map(|strike| in_ladder(strike, window))
    .collect();
    assert_eq!(
        judge_block(&three, 3, MID),
        Ok(judged(3, LadderStep::Out, 2, false, false))
    );
}

#[test]
fn a_move_off_either_end_of_the_table_stays_and_says_so() {
    let judge = |level, n_inside| judge_block(&ladder_block(level, n_inside), level, MID).unwrap();
    let tightest = tightest();
    assert_eq!(
        judge(tightest, 10),
        judged(10, LadderStep::Stay, tightest, true, false)
    );
    assert_eq!(
        judge(tightest, 3),
        judged(3, LadderStep::Out, tightest - 1, false, false)
    );
    assert_eq!(judge(0, 7), judged(7, LadderStep::In, 1, false, false));
    assert_eq!(judge(0, 3), judged(3, LadderStep::Stay, 0, false, true));
}

/// A block is judged at its level's window in today's table, as the tape's is at its table's
/// radius, and not at the windows its strikes stored (the module doc).
#[test]
fn a_block_is_judged_at_its_levels_window_not_at_its_strikes_stored_windows() {
    // Seven on the line and three at 3.5 in, every one hit against the widest window.
    let block: Vec<PowderStrike> = (1..=10)
        .map(|n| in_ladder(divot(n, if n <= 7 { 0.0 } else { 3.5 }), WINDOWS_IN[0]))
        .collect();
    assert_eq!(judge_block(&block, 0, MID).unwrap().inside, 10);
    let tightest = tightest();
    assert_eq!(judge_block(&block, tightest, MID).unwrap().inside, 7);
}

#[test]
fn strikes_not_read_sit_in_a_block_without_changing_its_judgment() {
    for level in 0..WINDOWS_IN.len() {
        for n_inside in 0..=10 {
            let block = ladder_block(level, n_inside);
            let mut with_refusals = block.clone();
            for (n, reason) in (11..).zip(EVERY_REASON) {
                let at = usize::try_from(n - 11).unwrap() % with_refusals.len();
                with_refusals.insert(at, not_read(n, reason));
            }
            assert_eq!(
                judge_block(&with_refusals, level, MID),
                judge_block(&block, level, MID),
                "level {level}, {n_inside} inside"
            );
        }
    }
}

// --- The table and the clubs it is offered for (C5, D9) -----------------------------------------

#[test]
fn every_category_the_drill_offers_climbs_the_one_table_and_the_others_are_refused_first() {
    let block = worked_block_in();
    let nine = &block[..9];
    assert_eq!(counted(nine).len(), 8, "the case's premise");
    for category in EVERY_CATEGORY {
        if offers(category) {
            assert_eq!(
                judge_block(&block, 3, category),
                judge_block(&block, 3, MID),
                "{}",
                category.as_str()
            );
            assert_eq!(
                start_level(&worked_baseline(), category),
                start_level(&worked_baseline(), MID),
                "{}",
                category.as_str()
            );
        } else {
            // Refused by category before the level and the block's count are looked at.
            for level in [3, WINDOWS_IN.len()] {
                assert_eq!(
                    judge_block(nine, level, category).unwrap_err().field,
                    "judge_block.category",
                    "{}",
                    category.as_str()
                );
            }
            assert_eq!(
                start_level(nine, category).unwrap_err().field,
                "start_level.category",
                "{}",
                category.as_str()
            );
        }
    }
}

#[test]
fn the_driver_and_the_putter_are_refused_by_name() {
    for (club, category) in [(ClubId::Driver, "driver"), (ClubId::Putter, "putter")] {
        let error = judge_block(&worked_block_in(), 3, category_of(club)).unwrap_err();
        assert_eq!(error.field, "judge_block.category");
        assert!(error.problem.contains(category), "{}", error.problem);
    }
}

#[test]
fn a_level_past_the_table_and_a_short_block_are_refused_in_judge_blocks_order() {
    let block = worked_block_in();
    let nine = &block[..9];
    let past = WINDOWS_IN.len();
    let field = |result: Result<BlockResult, ContractError>| result.unwrap_err().field;
    assert_eq!(field(judge_block(&block, past, MID)), "judge_block.level");
    assert_eq!(field(judge_block(nine, 3, MID)), "judge_block.block");
    assert_eq!(field(judge_block(nine, past, MID)), "judge_block.level");
}

// --- The shared rhythm (C2) -----------------------------------------------------------------------

#[test]
fn the_powder_block_and_baseline_are_the_shared_rhythm_over_the_table_and_inside() {
    let powder_inside =
        |strike: &PowderStrike, level: usize| inside(strike, WINDOWS_IN[level]) == Some(true);
    for level in 0..WINDOWS_IN.len() {
        for n_inside in 0..=10 {
            let block = ladder_block(level, n_inside);
            assert_eq!(
                judge_block(&block, level, MID),
                judge_block_by(
                    "judge_block",
                    &block,
                    level,
                    WINDOWS_IN.len(),
                    powder_inside
                ),
                "level {level}, {n_inside} inside"
            );
        }
    }
    assert_eq!(
        start_level(&worked_baseline(), MID),
        start_level_by(
            "start_level",
            &worked_baseline(),
            WINDOWS_IN.len(),
            powder_inside
        )
    );
}

/// Nine divots have no spread; ten do. A "No divot" and a strike not read add nothing. A pick
/// counts as a divot. [M55 P10]
#[test]
fn low_point_spread_needs_ten_divots_and_leaves_out_a_strike_with_none() {
    let nine: Vec<PowderStrike> = (1..=9).map(|n| divot(n, 1.0)).collect();
    assert_eq!(low_point_spread(nine.iter()), None);

    let ten: Vec<PowderStrike> = (1..=10).map(|n| divot(n, 1.0)).collect();
    assert_eq!(
        low_point_spread(ten.iter()),
        Some(0.0),
        "ten identical low points sit on their mean"
    );

    let mut mixed = ten.clone();
    mixed.push(declared(11));
    mixed.push(not_read(12, PowderNotRead::NoNewDivot));
    assert_eq!(
        low_point_spread(mixed.iter()),
        Some(0.0),
        "a strike with no divot is left out, and the ten still stand"
    );

    let mut with_pick = nine;
    with_pick.push(picked(10, 1.0, 4.0));
    assert_eq!(low_point_spread(with_pick.iter()), Some(0.0));

    // Wide low points: starts 0.0 through 4.5, each ending 3.0 on, so the middles run 1.5 to 6.0.
    let wide: Vec<PowderStrike> = (0..10).map(|n| divot(n + 1, n as f64 * 0.5)).collect();
    let spread = low_point_spread(wide.iter()).expect("ten divots");
    assert!(
        spread > 0.0,
        "a spread of identical points is the only zero"
    );
}
