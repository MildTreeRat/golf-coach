//! A golfer's graded profile in one call: each club's grades and list, then the player's. [M37 P9]
//!
//! **No Python twin, and none is coming.** Like `contracts::strike`, `analysis::strike` and
//! `feedback::profile_rules`, which it joins, this is M37's and Rust's alone: frozen Python gains
//! nothing (ADR-035 clause 4), and what it must answer is worked by hand in
//! `spec/vectors/profile/hand/` rather than recorded from an oracle.
//!
//! # Why the shell joins them
//!
//! The grades are `analysis`' (`strike::build_grades`) and the strengths and weaknesses list is
//! `feedback`'s (`profile_rules::rank_profile` and `rank_player`), and ADR-008 as a cargo edge keeps
//! each from reaching the other (`crates/feedback/Cargo.toml`). The two do not feed each other
//! either (ADR-034 §5.7): the grade says how often a club's shots were good, and the list says what
//! its dispersion established. So, as with `build_feedback` beside `analyze_swing_bundle` in
//! [`crate::run`], the crate above both makes the calls (the M37 plan's call 13).
//!
//! # The three steps, and why each reads what it reads
//!
//! 1. `build_bag_profile(corpus, bag)`: each club's baseline and dispersion, which the grades copy
//!    (ball speed, and the three strike dispersions) and the club's list ranks. One build serves
//!    both, so a club's grades and its list cannot read two different spreads. Since M38 P26
//!    [`run_profile_and_bag_profile`] hands the same build to the phone, for the means it shows.
//! 2. `build_grades(corpus, &bag_profile)`: every club with a shot photo, in bag order, then the
//!    player's grades, which judge the whole corpus once (the plan's P7 finding 2). A club the bag
//!    declares and the golfer never photographed is profiled by step 1 and is no club of this
//!    profile (P5 finding 5).
//! 3. The lists: each graded club's from its own `ClubProfile`, and the player's from
//!    `build_dispersion` over the **whole** corpus, kept to club-independent metrics by
//!    `rank_player`. `build_player_grades` builds that same dispersion for the player's strike
//!    numbers and keeps only what it shows (P7 finding 4), so it is built a second time here rather
//!    than threaded out: the same function over the same corpus gives the same bits, and a builder
//!    that returned a dispersion it does not grade would hand the phone a second spelling of it.
//!
//! The grades carry no player id, so the profile takes the corpus's.
//!
//! # A span is the same three steps over fewer swings
//!
//! [`run_profile_for_span`] keeps the swings captured inside a [`ProfileSpan`] and runs the three
//! steps on that corpus. The window is applied once, before the bag profile, so the grades and both
//! lists describe the shots it kept and no others: filtering only inside `build_grades` would pair a
//! session's grades with an all-time list. It is [`CareerCorpus::retained`], not a new field on
//! `Narrowing`: that shape is the storage family's three keys, and a fourth would be a value the
//! vectors write. No span is [`run_profile`], and that is the all-time profile
//! `spec/vectors/profile/` records. The family calls that one, so a window cannot move a recorded
//! vector.
//!
//! # The answer is validated once, whole
//!
//! `GradedProfile`'s `Validate` holds every part of a profile to the others: a blend to its graded
//! topics, heel/toe to its grid, a list to its own ordering and scope rules, the clubs to bag order
//! (P1 finding 11). Each builder promises all of it; [`run_profile`] checks it in one pass before
//! anything reads the answer, and a refusal is an `Err` rather than a panic so that `golf-core
//! profile` over `data/` reports a builder bug instead of aborting on one. Nothing here re-decides a
//! grade or a finding.

use std::path::Path;

use analysis::club_profile::build_bag_profile;
use analysis::dispersion::build_dispersion;
use analysis::powder::low_point_estimate;
use analysis::strike::{build_grades_with_towel, PowderPosition, TapeOffset, TowelPosition};
use contracts::bag::Bag;
use contracts::career::CareerCorpus;
use contracts::club_profile::BagProfile;
use contracts::strike::{GradedClub, GradedPlayer, GradedProfile};
use contracts::{ContractError, Timestamp, Validate};
use feedback::profile_rules::{rank_player, rank_profile};
use storage::drill_store::{DrillStore, PowderStore, TowelStore};

/// A closed window on a swing's `captured_at`. [M50 P19]
///
/// A shot at `start` or at `end` is inside. The session's window is this, from the first stored
/// photo's instant to now (D15): that photo starts the clock and belongs to the session, so the
/// start is closed, and "to now" includes a photo stamped on the end instant.
///
/// A window whose `start` is after its `end` holds nothing. The ends are not swapped: a reversed
/// clock is an empty session, and swapping it would grade the whole history under that clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProfileSpan {
    pub start: Timestamp,
    pub end: Timestamp,
}

impl ProfileSpan {
    /// Whether `at` falls on or between the two ends.
    pub fn contains(self, at: Timestamp) -> bool {
        self.start <= at && at <= self.end
    }
}

/// Every graded club with its list, then the player's grades with theirs, for one golfer's corpus
/// and declared bag (`None` for a golfer with no bag). The module doc gives the three steps.
///
/// This is the all-time profile: no window. [`run_profile_for_span`] is the same read inside one,
/// and the profile family calls this one so a window cannot move a recorded vector.
///
/// `Err` only when the assembled profile fails its own `Validate`, which the builders promise it
/// cannot: a refusal is a bug in one of them, named by the field it broke.
pub fn run_profile(
    corpus: &CareerCorpus,
    bag: Option<&Bag>,
) -> Result<GradedProfile, ContractError> {
    run_profile_for_span(corpus, bag, None)
}

/// [`run_profile`] over the swings captured inside `span`, or the all-time profile when `span` is
/// `None`.
///
/// The window is applied once, before the bag profile (the module doc). A shot outside it is not
/// graded and is not in `n_shots`.
pub fn run_profile_for_span(
    corpus: &CareerCorpus,
    bag: Option<&Bag>,
    span: Option<ProfileSpan>,
) -> Result<GradedProfile, ContractError> {
    run_profile_and_bag_profile_for_span(corpus, bag, span).map(|(profile, _)| profile)
}

/// [`run_profile`], and the `BagProfile` its step 1 built, for a caller that shows a number that
/// profile holds and the graded one does not. [M38 P26]
///
/// The phone's Profile tab is that caller: it shows each club's mean carry as `golf-core
/// club-profile` prints it, from the club's baseline, and the graded profile carries a dispersion
/// for carry whose `center` stays empty, since carry has no target to be biased from
/// (`contracts::dispersion::METRIC_TARGETS`). Handing out the one build, rather than the phone
/// calling `build_bag_profile` again, keeps the number beside a grade from the same build the grade
/// read, and keeps `analysis` off the phone's crate's edges. The `BagProfile` is not validated
/// here: it is the career builder's answer, which `golf-core club-profile` prints as it stands.
///
/// No window, as [`run_profile`]. [`run_profile_and_bag_profile_for_span`] is the same pair inside one.
pub fn run_profile_and_bag_profile(
    corpus: &CareerCorpus,
    bag: Option<&Bag>,
) -> Result<(GradedProfile, BagProfile), ContractError> {
    run_profile_and_bag_profile_for_span(corpus, bag, None)
}

/// [`run_profile_and_bag_profile`] over the swings captured inside `span`, or the all-time pair when
/// `span` is `None`. The bag profile and the graded profile are built from that same corpus, so a
/// mean beside a grade still comes from the build the grade read.
pub fn run_profile_and_bag_profile_for_span(
    corpus: &CareerCorpus,
    bag: Option<&Bag>,
    span: Option<ProfileSpan>,
) -> Result<(GradedProfile, BagProfile), ContractError> {
    // Tape, powder and towel stay empty. This is the profile the vectors record: a towel
    // position is not one of them, and an empty slice grades as `build_grades` does.
    assemble(corpus, bag, span, &[], &[], &[])
}

/// [`run_profile_and_bag_profile_for_span`] with the golfer's tape offsets joined into strike
/// location, powder positions joined into low point, and towel positions joined into low point
/// after the powder. A span keeps a mark whose `captured_at` is inside it and drops the rest,
/// the same window the swings are kept by. [M50 P22, M50 P23, M54 P9]
pub fn run_profile_and_bag_profile_for_span_with_tape(
    corpus: &CareerCorpus,
    bag: Option<&Bag>,
    span: Option<ProfileSpan>,
    tape: &[TapeOffset],
    powder: &[PowderPosition],
    towel: &[TowelPosition],
) -> Result<(GradedProfile, BagProfile), ContractError> {
    assemble(corpus, bag, span, tape, powder, towel)
}

/// The positions in `player_id`'s tape store under the data root `root`. A strike with no
/// position — not read, or declared off the tape — is not one. The ladder is not read: a strike
/// stored off it is the same offset (D17). An absent store is no tape.
pub fn stored_tape_offsets(root: &Path, player_id: &str) -> Vec<TapeOffset> {
    let Ok(store) = DrillStore::open(root, player_id) else {
        return Vec::new();
    };
    let Ok(log) = store.all_strikes() else {
        return Vec::new();
    };
    log.strikes
        .into_iter()
        .filter_map(|strike| {
            let (horizontal, vertical) = strike.position()?;
            Some(TapeOffset {
                club: strike.club,
                offset_h_mm: horizontal,
                offset_v_mm: vertical,
                captured_at: strike.captured_at,
            })
        })
        .collect()
}

/// The positions in `player_id`'s powder store under the data root `root`. A strike with no
/// divot — not read, or declared with none — has no estimated low point and is not one
/// ([`low_point_estimate`]). The ladder is not read: a strike stored off it is the same position
/// (D17). An absent store is no powder.
pub fn stored_powder_positions(root: &Path, player_id: &str) -> Vec<PowderPosition> {
    let Ok(store) = PowderStore::open_powder(root, player_id) else {
        return Vec::new();
    };
    let Ok(log) = store.all_strikes() else {
        return Vec::new();
    };
    log.strikes
        .into_iter()
        .filter_map(|strike| {
            let low_point_in = low_point_estimate(&strike)?;
            Some(PowderPosition {
                club: strike.club,
                low_point_in,
                captured_at: strike.captured_at,
            })
        })
        .collect()
}

/// The positions in `player_id`'s towel store under the data root `root`. Unclear is not a
/// position, and neither is a number that is not finite ([`TowelPosition::from_flag`]): `None`
/// is left out, not counted as a miss. The ladder is not read: a strike stored off it is the
/// same position (D17). An absent store is no towel.
pub fn stored_towel_positions(root: &Path, player_id: &str) -> Vec<TowelPosition> {
    let Ok(store) = TowelStore::open_towel(root, player_id) else {
        return Vec::new();
    };
    let Ok(log) = store.all_strikes() else {
        return Vec::new();
    };
    log.strikes
        .into_iter()
        .filter_map(|strike| {
            TowelPosition::from_flag(
                strike.club,
                strike.flag,
                strike.low_point_in,
                strike.captured_at,
            )
        })
        .collect()
}

fn assemble(
    corpus: &CareerCorpus,
    bag: Option<&Bag>,
    span: Option<ProfileSpan>,
    tape: &[TapeOffset],
    powder: &[PowderPosition],
    towel: &[TowelPosition],
) -> Result<(GradedProfile, BagProfile), ContractError> {
    let spanned = span.map(|span| corpus.retained(|swing| span.contains(swing.captured_at)));
    let corpus = spanned.as_ref().unwrap_or(corpus);
    let tape: Vec<TapeOffset> = tape
        .iter()
        .copied()
        .filter(|offset| span.is_none_or(|span| span.contains(offset.captured_at)))
        .collect();
    let powder: Vec<PowderPosition> = powder
        .iter()
        .copied()
        .filter(|position| span.is_none_or(|span| span.contains(position.captured_at)))
        .collect();
    let towel: Vec<TowelPosition> = towel
        .iter()
        .copied()
        .filter(|position| span.is_none_or(|span| span.contains(position.captured_at)))
        .collect();
    let bag_profile = build_bag_profile(corpus, bag);
    let grades = build_grades_with_towel(corpus, &bag_profile, &tape, &powder, &towel);
    let clubs = grades
        .clubs
        .into_iter()
        .map(|club| {
            // A tape-only, powder-only or towel-only club the bag never declared has no
            // `ClubProfile`, and so no list: the list ranks a dispersion, and none of those
            // captures has one.
            let list = bag_profile
                .profile_for(club.club)
                .map(rank_profile)
                .unwrap_or_default();
            GradedClub { list, grades: club }
        })
        .collect();
    let profile = GradedProfile {
        player_id: corpus.player_id.clone(),
        clubs,
        player: GradedPlayer {
            grades: grades.player,
            list: rank_player(&build_dispersion(corpus)),
        },
    };
    profile.validate()?;
    Ok((profile, bag_profile))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_corpus() -> CareerCorpus {
        serde_json::from_value(serde_json::json!({"player_id": "nobody"}))
            .expect("an empty corpus reads")
    }

    /// A golfer with no swings has a profile, and it is empty rather than refused: no club, no
    /// topic, no blend, nothing listed. The verb prints "nothing to grade" from this rather than an
    /// error.
    #[test]
    fn an_empty_corpus_answers_an_empty_profile() {
        let profile = run_profile(&empty_corpus(), None).expect("an empty profile validates");
        assert_eq!(profile.player_id, "nobody");
        assert!(profile.clubs.is_empty());
        assert_eq!(profile.player.grades.n_shots, 0);
        assert!(profile.player.grades.topics.is_empty());
        assert!(profile.player.grades.blend.is_none());
        assert!(profile.player.list.is_empty());
    }

    /// A window keeps the shot it covers and drops the one it does not, on both the grades and the
    /// bag profile those grades were copied from. A window over every shot is the all-time profile:
    /// keeping a shot does not change what was read of it. [M50 P19]
    #[test]
    fn a_span_keeps_the_shot_inside_it_and_drops_the_one_outside() {
        use contracts::club::ClubId;

        let early = Timestamp::parse("2026-06-01T12:00:00Z").expect("the early instant");
        let late = Timestamp::parse("2026-06-01T12:00:01Z").expect("the late instant");
        // `retained` recomputes the counts a reader would have stored. The all-time read and a
        // window over both shots then start from the same counts, so their equality is about the
        // window rather than about an empty default map the window would have filled in.
        let corpus = two_shots().retained(|_| true);

        let all = run_profile(&corpus, None).expect("the all-time profile validates");
        assert_eq!(
            clubs_of(&all),
            vec![ClubId::Driver, ClubId::SevenIron],
            "no window grades both shots, in bag order"
        );
        assert_eq!(all.player.grades.n_shots, 2);

        let (only_early, early_bag) = run_profile_and_bag_profile_for_span(
            &corpus,
            None,
            Some(ProfileSpan {
                start: early,
                end: early,
            }),
        )
        .expect("the early window validates");
        assert_eq!(clubs_of(&only_early), vec![ClubId::SevenIron]);
        assert_eq!(only_early.player.grades.n_shots, 1);
        assert_eq!(only_early.clubs[0].grades.n_shots, 1);
        assert_eq!(
            early_bag
                .profile_for(ClubId::SevenIron)
                .map(|club| club.n_shots),
            Some(1)
        );
        assert!(early_bag.profile_for(ClubId::Driver).is_none());

        let only_late = run_profile_for_span(
            &corpus,
            None,
            Some(ProfileSpan {
                start: late,
                end: late,
            }),
        )
        .expect("the late window validates");
        assert_eq!(clubs_of(&only_late), vec![ClubId::Driver]);
        assert_eq!(only_late.player.grades.n_shots, 1);

        let both = run_profile_for_span(
            &corpus,
            None,
            Some(ProfileSpan {
                start: early,
                end: late,
            }),
        )
        .expect("the window over both validates");
        assert_eq!(both, all);

        let before = Timestamp::parse("2026-06-01T11:59:59Z").expect("an instant before either");
        let none = run_profile_for_span(
            &corpus,
            None,
            Some(ProfileSpan {
                start: before,
                end: before,
            }),
        )
        .expect("an empty window validates");
        assert!(none.clubs.is_empty());
        assert_eq!(none.player.grades.n_shots, 0);

        let reversed = run_profile_for_span(
            &corpus,
            None,
            Some(ProfileSpan {
                start: late,
                end: early,
            }),
        )
        .expect("a reversed window validates");
        assert!(reversed.clubs.is_empty());
        assert_eq!(reversed.player.grades.n_shots, 0);
    }

    /// A window keeps the tape mark it covers and drops the one it does not. The mark is not a
    /// swing, so the shot window alone would have left both out. [M50 P22]
    #[test]
    fn a_span_keeps_the_tape_inside_it_and_drops_the_one_outside() {
        use analysis::strike::TapeOffset;
        use contracts::club::ClubId;
        use contracts::strike::Topic;

        let early = Timestamp::parse("2026-06-01T12:00:00Z").expect("the early instant");
        let late = Timestamp::parse("2026-06-01T12:00:01Z").expect("the late instant");
        let corpus = empty_corpus();
        let tape = [
            TapeOffset {
                club: ClubId::SevenIron,
                offset_h_mm: 0.0,
                offset_v_mm: 0.0,
                captured_at: early,
            },
            TapeOffset {
                club: ClubId::Driver,
                offset_h_mm: 20.0,
                offset_v_mm: 0.0,
                captured_at: late,
            },
        ];
        let all =
            run_profile_and_bag_profile_for_span_with_tape(&corpus, None, None, &tape, &[], &[])
                .expect("both marks validate")
                .0;
        assert_eq!(clubs_of(&all), vec![ClubId::Driver, ClubId::SevenIron]);
        assert!(all
            .clubs
            .iter()
            .all(|club| club.grades.strike.dispersion.is_empty()));

        let only = run_profile_and_bag_profile_for_span_with_tape(
            &corpus,
            None,
            Some(ProfileSpan {
                start: early,
                end: early,
            }),
            &tape,
            &[],
            &[],
        )
        .expect("the early window validates")
        .0;
        assert_eq!(clubs_of(&only), vec![ClubId::SevenIron]);
        assert_eq!(only.clubs[0].grades.tape_strikes, 1);
        assert!(only.clubs[0]
            .grades
            .topics
            .iter()
            .any(|topic| topic.topic == Topic::StrikeLocation));
        assert!(only.clubs[0].grades.strike.dispersion.is_empty());
    }

    /// A window keeps the powder position it covers and drops the one it does not. A driver
    /// inside the window is still refused. [M50 P23]
    #[test]
    fn a_span_keeps_the_powder_inside_it_and_drops_the_one_outside() {
        use analysis::strike::PowderPosition;
        use contracts::club::ClubId;
        use contracts::strike::Topic;

        let early = Timestamp::parse("2026-06-01T12:00:00Z").expect("the early instant");
        let late = Timestamp::parse("2026-06-01T12:00:01Z").expect("the late instant");
        let corpus = empty_corpus();
        let powder = [
            PowderPosition {
                club: ClubId::SevenIron,
                low_point_in: 2.0,
                captured_at: early,
            },
            PowderPosition {
                club: ClubId::PitchingWedge,
                low_point_in: 1.0,
                captured_at: late,
            },
            PowderPosition {
                club: ClubId::Driver,
                low_point_in: 2.0,
                captured_at: early,
            },
        ];
        let all =
            run_profile_and_bag_profile_for_span_with_tape(&corpus, None, None, &[], &powder, &[])
                .expect("the positions validate")
                .0;
        assert_eq!(
            clubs_of(&all),
            vec![ClubId::SevenIron, ClubId::PitchingWedge],
            "a driver stays ungraded on low point"
        );
        assert!(all
            .clubs
            .iter()
            .all(|club| club.grades.strike.dispersion.is_empty()));

        let only = run_profile_and_bag_profile_for_span_with_tape(
            &corpus,
            None,
            Some(ProfileSpan {
                start: early,
                end: early,
            }),
            &[],
            &powder,
            &[],
        )
        .expect("the early window validates")
        .0;
        assert_eq!(clubs_of(&only), vec![ClubId::SevenIron]);
        assert_eq!(only.clubs[0].grades.powder_strikes, 1);
        assert!(only.clubs[0]
            .grades
            .topics
            .iter()
            .any(|topic| topic.topic == Topic::LowPoint));
        assert!(only.clubs[0].grades.strike.dispersion.is_empty());
    }

    /// A window keeps the towel position it covers and drops the one it does not. A clear with
    /// no inches and a contact with no inches are both positions. A driver inside the window is
    /// still refused, and the vector profile, which passes no towel, does not list the club.
    /// [M54 P9]
    #[test]
    fn a_span_keeps_the_towel_inside_it_and_drops_the_one_outside() {
        use analysis::strike::TowelPosition;
        use contracts::club::ClubId;
        use contracts::strike::Topic;

        let early = Timestamp::parse("2026-06-01T12:00:00Z").expect("the early instant");
        let late = Timestamp::parse("2026-06-01T12:00:01Z").expect("the late instant");
        let corpus = empty_corpus();
        let towel = [
            TowelPosition {
                club: ClubId::SevenIron,
                ahead: true,
                low_point_in: None,
                captured_at: early,
            },
            TowelPosition {
                club: ClubId::PitchingWedge,
                ahead: false,
                low_point_in: None,
                captured_at: late,
            },
            TowelPosition {
                club: ClubId::Driver,
                ahead: true,
                low_point_in: None,
                captured_at: early,
            },
        ];
        let bare = run_profile(&corpus, None).expect("the vector profile validates");
        assert!(
            bare.clubs.is_empty(),
            "a towel position does not reach the profile the vectors record"
        );

        let all =
            run_profile_and_bag_profile_for_span_with_tape(&corpus, None, None, &[], &[], &towel)
                .expect("the positions validate")
                .0;
        assert_eq!(
            clubs_of(&all),
            vec![ClubId::SevenIron, ClubId::PitchingWedge],
            "a driver stays ungraded on low point"
        );
        assert!(all
            .clubs
            .iter()
            .all(|club| club.grades.strike.dispersion.is_empty()));

        let only = run_profile_and_bag_profile_for_span_with_tape(
            &corpus,
            None,
            Some(ProfileSpan {
                start: early,
                end: early,
            }),
            &[],
            &[],
            &towel,
        )
        .expect("the early window validates")
        .0;
        assert_eq!(clubs_of(&only), vec![ClubId::SevenIron]);
        assert_eq!(only.clubs[0].grades.towel_strikes, 1);
        assert_eq!(only.clubs[0].grades.powder_strikes, 0);
        let low_point = only.clubs[0]
            .grades
            .topics
            .iter()
            .find(|topic| topic.topic == Topic::LowPoint)
            .expect("the towel is the grade");
        assert_eq!(low_point.judged, 1);
        assert!(only.clubs[0].grades.strike.dispersion.is_empty());
    }

    fn two_shots() -> CareerCorpus {
        serde_json::from_value(serde_json::json!({
            "player_id": "ada",
            "swings": [
                {
                    "player_id": "ada",
                    "session_id": "s-early",
                    "swing_id": "1",
                    "captured_at": "2026-06-01T12:00:00Z",
                    "shot_sha256": "photo-early",
                    "club": "7i",
                    "analyzed": true
                },
                {
                    "player_id": "ada",
                    "session_id": "s-late",
                    "swing_id": "2",
                    "captured_at": "2026-06-01T12:00:01Z",
                    "shot_sha256": "photo-late",
                    "club": "driver",
                    "analyzed": true
                }
            ]
        }))
        .expect("two shots read")
    }

    fn clubs_of(profile: &GradedProfile) -> Vec<contracts::club::ClubId> {
        profile.clubs.iter().map(|club| club.grades.club).collect()
    }
}
