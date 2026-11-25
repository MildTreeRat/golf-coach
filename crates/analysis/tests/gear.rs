//! `analysis::gear`: which club and which ball hit each shot, derived by time. [M45 P21]
//!
//! **No vector and no Python twin** (the module doc), so this is the module's gate. It pins what
//! the M45 plan's P21 asks for: a shot at the instant a club was declared belongs to it, one at the
//! instant it retired does not, and one before any entry is unattributed. And it pins the user's
//! decision of 2026-11-24 that P21 builds: two entries the gear file links are one club, so a shot
//! under the earlier entry stays with the club after the link, and the shelf leaves the earlier
//! entry out. Then what follows from the rule rather than from the plan: a link naming nothing
//! joins nothing, an instant two clubs hold is credited to neither, a ball window is half-open as a
//! stint is, and the filters cut a corpus (counts recomputed) and both drills' strikes alike.

use analysis::gear::{
    ball_of, ball_window, blocks_of, corpus_of, hits_of, past_clubs, stint_of, stints, Credits,
    Window,
};
use contracts::bag::{Bag, BagEntry};
use contracts::career::CareerCorpus;
use contracts::club::ClubId;
use contracts::club_spec::ClubSpec;
use contracts::drill::{crop_file, strike_id, DrillStage, LevelEntry, StrikeSource, TapeStrike};
use contracts::face_impact::TAPE_READER_VERSION;
use contracts::gear::{BallStint, EntryKey, PlayerGear, SlotLink};
use contracts::intent::ClubCategory;
use contracts::low_point::POWDER_READER_VERSION;
use contracts::powder::{PowderSource, PowderStage, PowderStrike};
use contracts::{Timestamp, Validate};
use serde_json::json;

const T150: &str = "club-set-titleist-t150-2023";
const PRO_V1: &str = "ball-titleist-pro-v1-2025";

/// Minutes past ten on the day P21 ran; a negative minute is before the first entry.
fn minute(m: i32) -> Timestamp {
    let base = Timestamp::parse("2026-11-24T10:00:00Z").unwrap();
    Timestamp::from_utc_micros(base.utc_micros() + i64::from(m) * 60_000_000)
}

/// A club declared at `from` and, if `to`, retired then. `loft` tells two clubs of a slot apart, as
/// `BagEntry::same_club_as` does.
fn entry(club: ClubId, loft: f64, from: i32, to: Option<i32>) -> BagEntry {
    BagEntry {
        spec: ClubSpec {
            loft_deg: Some(loft),
            ..ClubSpec::blank(club)
        },
        recorded_at: minute(from),
        retired_at: to.map(minute),
        provenance: None,
    }
}

/// A bag of these entries, each live one in its slot and each retired one on the shelf in the
/// order given, held to the contract `BagStore` writes by.
fn bag(entries: Vec<BagEntry>) -> Bag {
    let (retired, live): (Vec<_>, Vec<_>) = entries
        .into_iter()
        .partition(|entry| entry.retired_at.is_some());
    let bag = Bag {
        player_id: "aaron".into(),
        entries: live
            .into_iter()
            .map(|entry| (entry.spec.club, entry))
            .collect(),
        retired,
        updated_at: minute(59),
    };
    bag.validate().unwrap_or_else(|e| panic!("{e}"));
    bag
}

/// A gear file linking `links`, each `(club, the later entry's minute, the earlier's)`.
fn linked(links: &[(ClubId, i32, Option<i32>)]) -> PlayerGear {
    let gear = PlayerGear {
        slots: links
            .iter()
            .map(|&(club, at, continues)| SlotLink {
                club,
                recorded_at: minute(at),
                finding_id: T150.into(),
                variant: None,
                continues: continues.map(minute),
            })
            .collect(),
        ..PlayerGear::new("aaron", minute(59))
    };
    gear.validate().unwrap_or_else(|e| panic!("{e}"));
    gear
}

fn key(club: ClubId, at: i32) -> EntryKey {
    EntryKey {
        club,
        recorded_at: minute(at),
    }
}

/// The name of the club `stint_of` credits, or `None` for unattributed.
fn credited(bag: &Bag, gear: Option<&PlayerGear>, club: ClubId, at: i32) -> Option<EntryKey> {
    stint_of(bag, gear, club, minute(at)).map(|stint| stint.key())
}

/// A 7 iron replaced at minute 20 by another.
fn swapped() -> Bag {
    bag(vec![
        entry(ClubId::SevenIron, 34.0, 0, Some(20)),
        entry(ClubId::SevenIron, 33.0, 20, None),
    ])
}

const SEVEN: ClubId = ClubId::SevenIron;

#[test]
fn a_shot_at_the_instant_a_club_was_declared_is_that_clubs() {
    let bag = swapped();
    assert_eq!(credited(&bag, None, SEVEN, 0), Some(key(SEVEN, 0)));
    assert_eq!(credited(&bag, None, SEVEN, 10), Some(key(SEVEN, 0)));
    assert_eq!(credited(&bag, None, SEVEN, 20), Some(key(SEVEN, 20)));
}

#[test]
fn a_shot_at_the_instant_a_club_retired_is_not_its() {
    let bag = swapped();
    assert_ne!(credited(&bag, None, SEVEN, 20), Some(key(SEVEN, 0)));

    // A club removed with no successor credits nothing from the instant it left.
    let removed = bag_with_removed_eight();
    assert_eq!(
        credited(&removed, None, ClubId::EightIron, 29),
        Some(key(ClubId::EightIron, 5))
    );
    assert_eq!(credited(&removed, None, ClubId::EightIron, 30), None);
}

fn bag_with_removed_eight() -> Bag {
    bag(vec![
        entry(SEVEN, 34.0, 0, None),
        entry(ClubId::EightIron, 38.0, 5, Some(30)),
    ])
}

#[test]
fn a_shot_before_any_entry_is_unattributed() {
    let bag = swapped();
    assert_eq!(credited(&bag, None, SEVEN, -1), None);
    assert_eq!(
        credited(&bag, None, ClubId::PitchingWedge, 10),
        None,
        "a slot never declared holds no club"
    );
}

/// The user's decision: a 7 iron typed with its loft at minute 0, and the finding chosen over it
/// at minute 20 that the golfer said is the club already in the slot.
#[test]
fn a_linked_pair_is_one_club_and_a_shot_under_the_earlier_entry_stays_with_it() {
    let bag = swapped();
    let gear = linked(&[(SEVEN, 20, Some(0))]);

    let before = stint_of(&bag, Some(&gear), SEVEN, minute(10)).unwrap();
    let after = stint_of(&bag, Some(&gear), SEVEN, minute(30)).unwrap();
    assert_eq!(before, after);
    assert_eq!(
        before.key(),
        key(SEVEN, 20),
        "named by the entry in the bag"
    );
    assert_eq!(before.keys(), vec![key(SEVEN, 0), key(SEVEN, 20)]);
    assert!(before.in_bag());
    assert_eq!(stints(&bag, Some(&gear), SEVEN).len(), 1);
    assert!(
        past_clubs(&bag, Some(&gear)).is_empty(),
        "the shelf leaves it out"
    );

    // Unlinked, as every entry was before the decision: two clubs, the first on the shelf.
    assert_eq!(credited(&bag, None, SEVEN, 10), Some(key(SEVEN, 0)));
    assert_eq!(stints(&bag, None, SEVEN).len(), 2);
    let shelf = past_clubs(&bag, None);
    assert_eq!(shelf.len(), 1);
    assert_eq!(shelf[0].key(), key(SEVEN, 0));
    let unlinked = linked(&[(SEVEN, 20, None)]);
    assert_eq!(
        credited(&bag, Some(&unlinked), SEVEN, 10),
        Some(key(SEVEN, 0))
    );
}

/// A 7 iron out at minute 10, another in until 20, and the first put back from the shelf under a
/// fresh `recorded_at`, which the golfer said is the same club.
#[test]
fn a_club_back_from_the_shelf_and_linked_is_one_club_across_its_time_out() {
    let bag = bag(vec![
        entry(SEVEN, 34.0, 0, Some(10)),
        entry(SEVEN, 33.0, 10, Some(20)),
        entry(SEVEN, 34.0, 20, None),
    ]);
    let gear = linked(&[(SEVEN, 20, Some(0))]);

    assert_eq!(credited(&bag, Some(&gear), SEVEN, 5), Some(key(SEVEN, 20)));
    assert_eq!(credited(&bag, Some(&gear), SEVEN, 15), Some(key(SEVEN, 10)));
    assert_eq!(credited(&bag, Some(&gear), SEVEN, 25), Some(key(SEVEN, 20)));
    let shelf = past_clubs(&bag, Some(&gear));
    assert_eq!(shelf.len(), 1);
    assert_eq!(shelf[0].key(), key(SEVEN, 10));

    // Out, back and out again, each time the golfer saying so: still one club, now on the shelf
    // under its last entry.
    let bag = self::bag(vec![
        entry(SEVEN, 34.0, 0, Some(10)),
        entry(SEVEN, 33.0, 10, Some(20)),
        entry(SEVEN, 34.0, 20, Some(30)),
        entry(SEVEN, 33.0, 30, None),
    ]);
    let gear = linked(&[(SEVEN, 20, Some(0)), (SEVEN, 30, Some(10))]);
    let shelf = past_clubs(&bag, Some(&gear));
    assert_eq!(shelf.len(), 1);
    assert_eq!(shelf[0].key(), key(SEVEN, 20));
    assert_eq!(shelf[0].keys(), vec![key(SEVEN, 0), key(SEVEN, 20)]);
    assert_eq!(credited(&bag, Some(&gear), SEVEN, 15), Some(key(SEVEN, 30)));
}

#[test]
fn the_shelf_is_in_bag_order_and_oldest_first_within_a_slot() {
    let bag = bag(vec![
        entry(ClubId::EightIron, 38.0, 0, Some(10)),
        entry(SEVEN, 35.0, 0, Some(5)),
        entry(SEVEN, 34.0, 5, Some(15)),
        entry(SEVEN, 33.0, 15, None),
    ]);
    let names: Vec<EntryKey> = past_clubs(&bag, None)
        .iter()
        .map(|stint| stint.key())
        .collect();
    assert_eq!(
        names,
        vec![key(SEVEN, 0), key(SEVEN, 5), key(ClubId::EightIron, 0)]
    );
}

#[test]
fn a_link_naming_no_entry_of_its_slot_joins_nothing() {
    let bag = swapped();
    for gear in [
        linked(&[(SEVEN, 20, Some(5))]),
        linked(&[(SEVEN, 25, Some(0))]),
        linked(&[(ClubId::EightIron, 20, Some(0))]),
    ] {
        assert_eq!(stints(&bag, Some(&gear), SEVEN).len(), 2, "{gear:?}");
        assert_eq!(credited(&bag, Some(&gear), SEVEN, 10), Some(key(SEVEN, 0)));
    }
}

/// A 7 iron removed at minute 30 on a clock that had gone back, so that the next was declared at
/// minute 20: a shot between was one of two clubs, and nothing says which.
#[test]
fn an_instant_two_clubs_hold_is_credited_to_neither() {
    let bag = bag(vec![
        entry(SEVEN, 34.0, 0, Some(30)),
        entry(SEVEN, 33.0, 20, None),
    ]);
    assert_eq!(credited(&bag, None, SEVEN, 10), Some(key(SEVEN, 0)));
    assert_eq!(credited(&bag, None, SEVEN, 20), None);
    assert_eq!(credited(&bag, None, SEVEN, 29), None);
    assert_eq!(credited(&bag, None, SEVEN, 30), Some(key(SEVEN, 20)));
    let shared = Window {
        from: minute(20),
        to: Some(minute(30)),
    };
    for stint in stints(&bag, None, SEVEN) {
        assert_eq!(stint.contested(), &[shared]);
    }

    // Linked, the two are one club, and nothing is contested.
    let gear = linked(&[(SEVEN, 20, Some(0))]);
    let one = stint_of(&bag, Some(&gear), SEVEN, minute(25)).unwrap();
    assert!(one.contested().is_empty());
}

/// A white ball until minute 10, a yellow one chosen and replaced at that instant, then an orange
/// one until 20, and none in play after.
fn balls() -> PlayerGear {
    let ball = |variant: &str, from: i32, to: Option<i32>| BallStint {
        finding_id: PRO_V1.into(),
        variant: Some(variant.into()),
        from: minute(from),
        to: to.map(minute),
    };
    let gear = PlayerGear {
        balls: vec![
            ball("white", 0, Some(10)),
            ball("yellow", 10, Some(10)),
            ball("orange", 10, Some(20)),
        ],
        ..PlayerGear::new("aaron", minute(59))
    };
    gear.validate().unwrap_or_else(|e| panic!("{e}"));
    gear
}

fn ball_at(gear: &PlayerGear, at: i32) -> Option<&str> {
    ball_of(gear, minute(at)).and_then(|ball| ball.variant.as_deref())
}

#[test]
fn a_ball_window_holds_its_start_and_not_its_end() {
    let gear = balls();
    assert_eq!(ball_at(&gear, -1), None);
    assert_eq!(ball_at(&gear, 0), Some("white"));
    assert_eq!(ball_at(&gear, 9), Some("white"));
    assert_eq!(
        ball_at(&gear, 10),
        Some("orange"),
        "a ball replaced as it began holds no shot"
    );
    assert_eq!(
        ball_at(&gear, 20),
        None,
        "no ball in play after the last ended"
    );
    assert_eq!(
        ball_window(&gear.balls[2]),
        Window {
            from: minute(10),
            to: Some(minute(20))
        }
    );
}

/// One analysed swing, measured once by pose on its own clip.
fn swing(id: &str, club: Option<&str>, at: i32) -> serde_json::Value {
    json!({
        "player_id": "aaron",
        "session_id": "s1",
        "swing_id": id,
        "captured_at": minute(at).isoformat(),
        "face_on_sha256": format!("clip-{id}"),
        "club": club,
        "analyzed": true,
        "analysis_version": 1,
        "measurements": [
            {"name": "head_sway", "value": 1.0, "unit": "cm", "source": "pose:mediapipe"}
        ],
    })
}

fn corpus() -> CareerCorpus {
    let corpus: CareerCorpus = serde_json::from_value(json!({
        "player_id": "aaron",
        "swings": [
            swing("before", Some("7i"), -1),
            swing("old", Some("7i"), 5),
            swing("new", Some("7i"), 25),
            swing("eight", Some("8i"), 25),
            swing("untagged", None, 26),
        ],
        "metric_counts": {"head_sway": 5},
    }))
    .unwrap();
    corpus
}

fn ids(corpus: &CareerCorpus) -> Vec<&str> {
    corpus
        .swings
        .iter()
        .map(|swing| swing.swing_id.as_str())
        .collect()
}

#[test]
fn a_corpus_cut_to_a_club_keeps_its_shots_and_counts_them_again() {
    let bag = bag(vec![
        entry(SEVEN, 34.0, 0, Some(20)),
        entry(SEVEN, 33.0, 20, None),
        entry(ClubId::EightIron, 38.0, 0, None),
    ]);
    let corpus = corpus();

    let new_seven = stint_of(&bag, None, SEVEN, minute(30)).unwrap();
    let cut = corpus_of(&corpus, &new_seven);
    assert_eq!(ids(&cut), vec!["new"]);
    assert_eq!(
        cut.metric_counts["head_sway"], 1,
        "counted again, not carried"
    );

    let gear = linked(&[(SEVEN, 20, Some(0))]);
    let one_seven = stint_of(&bag, Some(&gear), SEVEN, minute(30)).unwrap();
    let cut = corpus_of(&corpus, &one_seven);
    assert_eq!(ids(&cut), vec!["old", "new"]);
    assert_eq!(cut.metric_counts["head_sway"], 2);

    // A ball credits every club's shot in its window, and an untagged one.
    let ball = BallStint {
        finding_id: PRO_V1.into(),
        variant: None,
        from: minute(0),
        to: Some(minute(30)),
    };
    assert!(ball.credits(&corpus.swings[4]));
    let cut = corpus_of(&corpus, &ball);
    assert_eq!(ids(&cut), vec!["old", "new", "eight", "untagged"]);
    assert_eq!(cut.metric_counts["head_sway"], 4);
    let white = &balls().balls[0];
    assert_eq!(ids(&corpus_of(&corpus, white)), vec!["old"]);
}

fn tape(n: i64, club: ClubId, at: i32) -> TapeStrike {
    let strike = TapeStrike {
        strike_id: strike_id("3fa2", n),
        player_id: "aaron".into(),
        club,
        category: ClubCategory::MidIron,
        label_type: "strikepro_iron".into(),
        label_id: "3fa2-L1".into(),
        n_on_label: n,
        captured_at: minute(at),
        stage: DrillStage::Baseline,
        level_radius_mm: None,
        call: None,
        offset_h_mm: None,
        offset_v_mm: None,
        source: Some(StrikeSource::DeclaredOffTape),
        not_read: None,
        reader_version: TAPE_READER_VERSION,
        crop: None,
    };
    strike.validate().unwrap_or_else(|e| panic!("{e}"));
    strike
}

fn powder(n: i64, club: ClubId, at: i32) -> PowderStrike {
    let strike = PowderStrike {
        strike_id: strike_id("3fa2", n),
        player_id: "aaron".into(),
        club,
        category: ClubCategory::MidIron,
        line_id: "3fa2-P1".into(),
        n_on_line: n,
        captured_at: minute(at),
        stage: PowderStage::Baseline,
        window_in: None,
        divot_start_in: Some(1.0),
        divot_end_in: Some(4.0),
        source: Some(PowderSource::Picked),
        not_read: None,
        reader_version: POWDER_READER_VERSION,
        crop: Some(crop_file(&strike_id("3fa2", n))),
    };
    strike.validate().unwrap_or_else(|e| panic!("{e}"));
    strike
}

#[test]
fn both_drills_strikes_are_cut_to_a_club_and_a_ball_alike() {
    let bag = swapped();
    let old_seven = stint_of(&bag, None, SEVEN, minute(0)).unwrap();
    let tapes = vec![
        tape(1, SEVEN, -1),
        tape(2, SEVEN, 0),
        tape(3, SEVEN, 20),
        tape(4, ClubId::EightIron, 9),
    ];
    let kept: Vec<i64> = hits_of(&tapes, &old_seven)
        .iter()
        .map(|strike| strike.n_on_label)
        .collect();
    assert_eq!(kept, vec![2]);
    let powders = vec![powder(1, SEVEN, 5), powder(2, SEVEN, 25)];
    let kept: Vec<i64> = hits_of(&powders, &old_seven)
        .iter()
        .map(|strike| strike.n_on_line)
        .collect();
    assert_eq!(kept, vec![1]);

    let gear = balls();
    let white = &gear.balls[0];
    let kept: Vec<i64> = hits_of(&tapes, white)
        .iter()
        .map(|strike| strike.n_on_label)
        .collect();
    assert_eq!(kept, vec![2, 4], "a ball credits every club's strike");
}

/// A judged block of the strikes numbered `block` (by [`tape`]'s and [`powder`]'s ids), leaving the
/// club at `to`. [M45 P26]
fn judged(at: i32, block: &[i64], to: usize) -> LevelEntry {
    LevelEntry {
        at: minute(at),
        from: None,
        to: Some(to),
        block: block.iter().map(|&n| strike_id("3fa2", n)).collect(),
    }
}

fn levels(blocks: &[LevelEntry]) -> Vec<Option<usize>> {
    blocks.iter().map(|entry| entry.to).collect()
}

/// The drawer's cut of a drill's history (M45 P26): a block is the club's that hit every strike it
/// judged, and a block judged across the swap is neither club's until the golfer says the two are
/// one. A block none of whose strikes the record holds is no club's, and one with a strike missing
/// is the club's that hit the rest.
#[test]
fn a_judged_block_is_the_clubs_that_hit_every_strike_of_it_and_one_across_a_swap_is_neithers() {
    let bag = swapped();
    let tapes: Vec<TapeStrike> = (1..=3)
        .map(|n| tape(n, SEVEN, 5))
        .chain((4..=6).map(|n| tape(n, SEVEN, 25)))
        .collect();
    let history = vec![
        judged(6, &[1, 2, 3], 1),
        judged(26, &[2, 3, 4], 2),
        judged(27, &[4, 5, 6], 3),
        judged(28, &[90, 91], 4),
        judged(29, &[5, 92], 5),
    ];
    let old = stint_of(&bag, None, SEVEN, minute(0)).unwrap();
    let new = stint_of(&bag, None, SEVEN, minute(20)).unwrap();
    assert_eq!(levels(&blocks_of(&history, &tapes, &old)), [Some(1)]);
    assert_eq!(
        levels(&blocks_of(&history, &tapes, &new)),
        [Some(3), Some(5)]
    );

    let gear = linked(&[(SEVEN, 20, Some(0))]);
    let one = stint_of(&bag, Some(&gear), SEVEN, minute(0)).unwrap();
    assert_eq!(
        levels(&blocks_of(&history, &tapes, &one)),
        [Some(1), Some(2), Some(3), Some(5)],
        "joined, the block across the swap is the one club's"
    );

    // The powder drill's history is cut by the same rule.
    let powders = vec![powder(1, SEVEN, 5), powder(2, SEVEN, 25)];
    let history = vec![judged(6, &[1], 1), judged(26, &[1, 2], 2)];
    assert_eq!(levels(&blocks_of(&history, &powders, &old)), [Some(1)]);
    assert_eq!(
        levels(&blocks_of(&history, &powders, &new)),
        Vec::<Option<usize>>::new()
    );
}

/// A slot that never changed club keeps its whole history, so its last block's level is the
/// drill's own. [M45 P26]
#[test]
fn a_slot_that_never_changed_club_keeps_its_whole_history() {
    let bag = bag(vec![entry(SEVEN, 34.0, 0, None)]);
    let tapes: Vec<TapeStrike> = (1..=4).map(|n| tape(n, SEVEN, n as i32)).collect();
    let history = vec![judged(2, &[1, 2], 2), judged(4, &[3, 4], 3)];
    let stint = stint_of(&bag, None, SEVEN, minute(0)).unwrap();
    assert_eq!(blocks_of(&history, &tapes, &stint), history);
}
