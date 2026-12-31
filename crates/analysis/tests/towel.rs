//! `analysis::towel`: inside a window, a worked baseline each way, and a worked ladder block each
//! way, at the middle and both ends of the table. [M54 P6]
//!
//! **No Python twin and no vector**, as `tests/powder.rs` has none: each test holds one rule to the
//! M54 plan's D12 (a clear is inside every window, a contact farther behind is outside, a contact
//! with no inches is outside, unclear is outside and counts) and D18 (the step is derived). The
//! strikes are a 7 iron's, a `mid_iron`, and every one passes `Validate`, so no rule here is held
//! on a strike the store would refuse. The table is read from `TOWEL_WINDOWS_IN` rather than
//! copied, except where a worked case names its windows, and that case asserts them first.

use analysis::drill::{
    counted, judge_block_by, ladder_step, level_or_widest, start_level_by, BlockResult, LadderStep,
};
use analysis::towel::{inside, judge_block, start_level};
use contracts::club::{category_of, ClubId};
use contracts::drill::{strike_id, BASELINE_HOLDS, BLOCK_SIZE, MOVE_IN_AT, MOVE_OUT_AT};
use contracts::intent::ClubCategory;
use contracts::low_point::TOWEL_READER_VERSION;
use contracts::towel::{offers, window_in, TowelFlag, TowelSource, TowelStrike, TOWEL_WINDOWS_IN};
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

fn tightest() -> usize {
    TOWEL_WINDOWS_IN.len() - 1
}

// --- The strikes ----------------------------------------------------------------------------------

fn when() -> Timestamp {
    Timestamp::parse("2026-12-17T17:00:00Z").unwrap()
}

/// The strike, after checking that the store would accept it.
fn valid(strike: TowelStrike) -> TowelStrike {
    if let Err(e) = strike.validate() {
        panic!("a fixture the contract refuses: {e:?}");
    }
    strike
}

fn strike(n: i64, flag: TowelFlag, inches: Option<f64>, source: TowelSource) -> TowelStrike {
    valid(TowelStrike {
        strike_id: strike_id(INSTALL, n),
        player_id: "aaron".into(),
        club: ClubId::SevenIron,
        category: MID,
        captured_at: when(),
        flag,
        low_point_in: inches,
        source,
        reader_version: TOWEL_READER_VERSION,
    })
}

/// A clear the reader scaled `inches` ahead of the ball. `None` is a clear with no number.
fn cleared(n: i64, inches: Option<f64>) -> TowelStrike {
    strike(n, TowelFlag::Cleared, inches, TowelSource::Reader)
}

/// A contact the reader measured `inches` behind the ball.
fn contacted(n: i64, inches: f64) -> TowelStrike {
    strike(n, TowelFlag::Contacted, Some(inches), TowelSource::Reader)
}

/// A contact the golfer flagged and could not measure: counted, and outside every window.
fn contacted_blank(n: i64) -> TowelStrike {
    strike(n, TowelFlag::Contacted, None, TowelSource::Golfer)
}

/// A clip that could not be judged: counted, and outside every window.
fn unclear(n: i64) -> TowelStrike {
    strike(n, TowelFlag::Unclear, None, TowelSource::Reader)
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
        counted: BLOCK_SIZE,
        step,
        new_level,
        at_tightest_in,
        at_widest_out,
    }
}

// --- Inside a window (D12) ------------------------------------------------------------------------

#[test]
fn a_clear_is_inside_every_window_with_or_without_inches() {
    let windows = TOWEL_WINDOWS_IN.into_iter().chain([0.0, 1000.0]);
    for window in windows {
        assert!(inside(&cleared(1, Some(0.5)), window), "{window} in");
        assert!(inside(&cleared(2, None), window), "no inches, {window} in");
        let golfer = strike(3, TowelFlag::Cleared, Some(1.25), TowelSource::Golfer);
        assert!(inside(&golfer, window), "golfer, {window} in");
    }
}

#[test]
fn a_contact_on_the_boundary_is_inside_and_one_farther_behind_is_outside() {
    for window in TOWEL_WINDOWS_IN {
        assert!(inside(&contacted(1, -window), window), "on -{window} in");
        assert!(
            !inside(&contacted(2, -window - 1e-9), window),
            "past -{window} in"
        );
        // Less far behind than the window is inside, and so is a contact the golfer placed there.
        assert!(inside(&contacted(3, -window / 2.0), window));
        let placed = strike(4, TowelFlag::Contacted, Some(-window), TowelSource::Golfer);
        assert!(
            inside(&placed, window),
            "golfer on the boundary, {window} in"
        );
    }
}

#[test]
fn a_contact_with_no_inches_and_an_unclear_strike_are_outside_every_window() {
    for window in TOWEL_WINDOWS_IN.into_iter().chain([0.0, 1000.0]) {
        assert!(!inside(&contacted_blank(1), window), "{window} in");
        assert!(!inside(&unclear(2), window), "{window} in");
    }
}

#[test]
fn a_wider_window_keeps_a_contact_the_tighter_one_puts_outside() {
    // -1.5 is on the 1.5 in window and outside the 1.0 in window.
    let contact = contacted(1, -1.5);
    assert!(inside(&contact, 1.5));
    assert!(!inside(&contact, 1.0));
}

// --- The baseline (D12) ---------------------------------------------------------------------------

/// The worked baseline's premise: the table P3 copied, and the rhythm's constants.
fn assert_premise() {
    assert_eq!(
        TOWEL_WINDOWS_IN,
        [4.0, 3.0, 2.5, 2.0, 1.5, 1.0],
        "the case's premise"
    );
    assert_eq!(
        (BLOCK_SIZE, BASELINE_HOLDS, MOVE_IN_AT, MOVE_OUT_AT),
        (10, 5, 7, 3),
        "the case's premise"
    );
}

/// A worked baseline of ten counted strikes. Two clears, then contacts at -1.0, -1.0, -1.5, -2.0,
/// -2.5, -3.0 and -4.0, and an unclear. So 1.0 in holds 4, 1.5 in holds 5, and each wider window
/// holds one more, up to 9 at 4.0 in. The unclear is the tenth and is outside every window.
fn worked_baseline() -> Vec<TowelStrike> {
    vec![
        cleared(1, Some(0.5)),
        cleared(2, None),
        contacted(3, -1.0),
        strike(4, TowelFlag::Contacted, Some(-1.0), TowelSource::Golfer),
        contacted(5, -1.5),
        contacted(6, -2.0),
        contacted(7, -2.5),
        contacted(8, -3.0),
        contacted(9, -4.0),
        unclear(10),
    ]
}

#[test]
fn a_worked_baseline_starts_at_the_narrowest_window_holding_five() {
    assert_premise();
    let baseline = worked_baseline();
    assert_eq!(counted(&baseline).len(), 10, "the case's premise");
    // 1.5 in is level 4, and holds 5; 1.0 in holds 4.
    assert_eq!(start_level(&baseline, MID), Ok(Some(4)));
    // A hair past 1.5 in behind, the fifth strike leaves that window four. 2.0 in (level 3) still
    // holds it, along with the contact on -2.0, which is enough.
    let mut baseline = worked_baseline();
    baseline[4] = contacted(5, -1.5 - 1e-9);
    assert_eq!(start_level(&baseline, MID), Ok(Some(3)));
    // Ten clears start at the tightest window, inches or none.
    let clears: Vec<TowelStrike> = (1..=10)
        .map(|n| {
            if n % 2 == 0 {
                cleared(n, None)
            } else {
                cleared(n, Some(0.25))
            }
        })
        .collect();
    assert_eq!(start_level(&clears, MID), Ok(Some(tightest())));
}

/// No window holds five, so the baseline names no level and the club starts at the widest. Four
/// contacts on the widest window's boundary, two farther behind, two with no inches and two unclear.
#[test]
fn a_worked_baseline_holding_four_even_at_the_widest_names_no_level_and_starts_at_the_widest() {
    assert_premise();
    let widest = TOWEL_WINDOWS_IN[0];
    let baseline = vec![
        contacted(1, -widest),
        contacted(2, -widest),
        contacted(3, -widest),
        contacted(4, -widest),
        contacted(5, -(widest + 0.25)),
        contacted(6, -(widest + 1.0)),
        contacted_blank(7),
        contacted_blank(8),
        unclear(9),
        unclear(10),
    ];
    assert_eq!(start_level(&baseline, MID), Ok(None));
    assert_eq!(level_or_widest(start_level(&baseline, MID).unwrap()), 0);
    // One more on the boundary names the widest, and no tighter window holds any of them.
    let mut five = baseline;
    five[4] = contacted(5, -widest);
    assert_eq!(start_level(&five, MID), Ok(Some(0)));
}

#[test]
fn ten_unclear_strikes_are_a_baseline_and_each_one_counts() {
    let baseline: Vec<TowelStrike> = (1..=10).map(unclear).collect();
    assert_eq!(counted(&baseline).len(), 10);
    assert_eq!(start_level(&baseline, MID), Ok(None));
    // Nine is not a baseline, unclear included: an unclear is not dropped to leave the count short.
    let nine: Vec<TowelStrike> = (1..=9).map(unclear).collect();
    assert_eq!(
        start_level(&nine, MID).unwrap_err().field,
        "start_level.baseline"
    );
}

// --- A block (D12) --------------------------------------------------------------------------------

/// A worked block at 2.0 in (level 3). Seven inside: two clears, four contacts within the window
/// and one on its boundary. Outside: an unclear, a contact with no inches, and a contact a
/// hundredth farther behind. In a level.
fn worked_block_in() -> Vec<TowelStrike> {
    vec![
        cleared(1, Some(0.4)),
        cleared(2, None),
        contacted(3, -1.0),
        strike(4, TowelFlag::Contacted, Some(-0.5), TowelSource::Golfer),
        contacted(5, -1.5),
        contacted(6, -2.0),
        contacted(7, -1.9),
        unclear(8),
        contacted_blank(9),
        contacted(10, -2.01),
    ]
}

#[test]
fn a_worked_block_moves_the_window_in_at_seven_by_ladder_step() {
    assert_premise();
    assert_eq!(window_in(3), Some(2.0), "the case's premise");
    let block = worked_block_in();
    assert_eq!(counted(&block).len(), 10, "the case's premise");
    assert_eq!(ladder_step(7, BLOCK_SIZE).unwrap(), LadderStep::In);
    assert_eq!(
        judge_block(&block, 3, MID),
        Ok(judged(7, LadderStep::In, 4, false, false))
    );
}

#[test]
fn a_worked_block_stays_between_and_moves_out_at_three() {
    assert_premise();
    // Swap one inside contact for a second unclear: six inside stays.
    let mut six = worked_block_in();
    six[4] = unclear(5);
    assert_eq!(ladder_step(6, BLOCK_SIZE).unwrap(), LadderStep::Stay);
    assert_eq!(
        judge_block(&six, 3, MID),
        Ok(judged(6, LadderStep::Stay, 3, false, false))
    );
    // Three inside, on or within 2.0 in; the rest unclear, unmeasured or farther behind: out a level.
    let three = vec![
        cleared(1, None),
        contacted(2, -2.0),
        contacted(3, -1.0),
        unclear(4),
        contacted(5, -2.01),
        contacted_blank(6),
        contacted(7, -3.0),
        contacted(8, -4.0),
        unclear(9),
        contacted(10, -5.0),
    ];
    assert_eq!(ladder_step(3, BLOCK_SIZE).unwrap(), LadderStep::Out);
    assert_eq!(
        judge_block(&three, 3, MID),
        Ok(judged(3, LadderStep::Out, 2, false, false))
    );
}

/// `n_inside` clears, then contacts a quarter inch farther behind than `level`'s window, so the
/// rest are outside that window and every tighter one.
fn ladder_block(level: usize, n_inside: usize) -> Vec<TowelStrike> {
    let window = window_in(level).unwrap();
    (1..=10)
        .map(|n| {
            if n as usize <= n_inside {
                cleared(n, Some(0.25))
            } else {
                contacted(n, -(window + 0.25))
            }
        })
        .collect()
}

#[test]
fn a_move_off_either_end_of_the_table_stays_and_says_so() {
    let judge = |level, n_inside| judge_block(&ladder_block(level, n_inside), level, MID).unwrap();
    let tightest = tightest();
    // Ten inside earns a move in, and the tightest level stays.
    assert_eq!(ladder_step(10, BLOCK_SIZE).unwrap(), LadderStep::In);
    assert_eq!(
        judge(tightest, 10),
        judged(10, LadderStep::Stay, tightest, true, false)
    );
    assert_eq!(
        judge(tightest, 3),
        judged(3, LadderStep::Out, tightest - 1, false, false)
    );
    assert_eq!(judge(0, 7), judged(7, LadderStep::In, 1, false, false));
    // Three inside earns a move out, and the widest level stays.
    assert_eq!(ladder_step(3, BLOCK_SIZE).unwrap(), LadderStep::Out);
    assert_eq!(judge(0, 3), judged(3, LadderStep::Stay, 0, false, true));
}

#[test]
fn a_block_is_judged_at_its_levels_window_in_todays_table() {
    // Seven clears and three contacts midway between the widest window and the next: inside the
    // widest, outside every tighter window.
    let widest = window_in(0).unwrap();
    let next = window_in(1).unwrap();
    assert!(widest > next, "the case's premise");
    let between = -((widest + next) / 2.0);
    let block: Vec<TowelStrike> = (1..=10)
        .map(|n| {
            if n <= 7 {
                cleared(n, None)
            } else {
                contacted(n, between)
            }
        })
        .collect();
    assert_eq!(judge_block(&block, 0, MID).unwrap().inside, 10);
    assert_eq!(judge_block(&block, 1, MID).unwrap().inside, 7);
    assert_eq!(judge_block(&block, tightest(), MID).unwrap().inside, 7);
}

#[test]
fn unclear_counts_toward_the_block_and_is_outside() {
    // Seven clears and three unclear: the unclear make up the ten and none of them is inside.
    let block: Vec<TowelStrike> = (1..=10)
        .map(|n| if n <= 7 { cleared(n, None) } else { unclear(n) })
        .collect();
    assert_eq!(counted(&block).len(), 10);
    assert_eq!(
        judge_block(&block, 3, MID),
        Ok(judged(7, LadderStep::In, 4, false, false))
    );
}

// --- The table and the clubs it is offered for (D14) ---------------------------------------------

#[test]
fn every_category_the_drill_offers_climbs_the_one_table_and_the_others_are_refused_first() {
    let block = worked_block_in();
    let nine = &block[..9];
    assert_eq!(counted(nine).len(), 9, "the case's premise");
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
            for level in [3, TOWEL_WINDOWS_IN.len()] {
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
    let past = TOWEL_WINDOWS_IN.len();
    let field = |result: Result<BlockResult, ContractError>| result.unwrap_err().field;
    assert_eq!(field(judge_block(&block, past, MID)), "judge_block.level");
    assert_eq!(field(judge_block(nine, 3, MID)), "judge_block.block");
    // The level is refused before the short count, which is the shared order.
    assert_eq!(field(judge_block(nine, past, MID)), "judge_block.level");
}

// --- The shared rhythm (D12) ----------------------------------------------------------------------

#[test]
fn the_towel_block_and_baseline_are_the_shared_rhythm_over_the_table_and_inside() {
    let towel_inside = |strike: &TowelStrike, level: usize| inside(strike, TOWEL_WINDOWS_IN[level]);
    for level in 0..TOWEL_WINDOWS_IN.len() {
        for n_inside in 0..=BLOCK_SIZE {
            let block = ladder_block(level, n_inside);
            let judged = judge_block(&block, level, MID).unwrap();
            assert_eq!(
                judge_block(&block, level, MID),
                judge_block_by(
                    "judge_block",
                    &block,
                    level,
                    TOWEL_WINDOWS_IN.len(),
                    towel_inside
                ),
                "level {level}, {n_inside} inside"
            );
            // Off either end, the earned step stays put. Elsewhere the block moves by it.
            let earned = ladder_step(n_inside, BLOCK_SIZE).unwrap();
            let step = match earned {
                LadderStep::In if level == tightest() => LadderStep::Stay,
                LadderStep::Out if level == 0 => LadderStep::Stay,
                other => other,
            };
            assert_eq!(judged.step, step, "level {level}, {n_inside} inside");
            assert_eq!(judged.inside, n_inside);
        }
    }
    assert_eq!(
        start_level(&worked_baseline(), MID),
        start_level_by(
            "start_level",
            &worked_baseline(),
            TOWEL_WINDOWS_IN.len(),
            towel_inside
        )
    );
}
