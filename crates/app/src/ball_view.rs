//! The ball view: one ball's specification and the golfer's launch numbers with it, club by club
//! (D13). [M45 P27]
//!
//! Outside `api` because the codegen binds what is `pub` there (rule 7). It adds no number and no
//! rule about which shot is whose. The rows are `club_specs::ball_sections`, by the left drawer's
//! rules. Which shot was hit with which ball and which club is `analysis::gear`'s (C8). Each club's
//! numbers are the right drawer's numbers section, built by the same builder over the shots it hit
//! with this ball. What this module holds is the cut and its order.
//!
//! # Which ball
//!
//! The view is opened with the `from` the bag screen handed out for a ball (`SceneGearView::from`),
//! in play or on the shelf. That names one `BallStint` of the gear file, one spell of play. A ball
//! replaced at the instant it began holds no instant (`analysis::gear::ball_window`), and it shares
//! its `from` with the ball that replaced it, so that `from` opens the ball that was played.
//!
//! **One spell, not every spell of the same ball.** A golfer who goes back to a ball has a
//! `BallStint` for each spell. The shelf shows each spell (P24's finding 3), and each opens its own
//! numbers, so the view cuts by the one window it was opened with (P21's finding 8). Pooling a
//! finding and variant's spells would make every one of them open the same numbers, which is P34's
//! to decide if the pile shows.
//!
//! # The numbers, club by club
//!
//! The shots hit while the ball was in play are the corpus cut to its window, by time alone,
//! whatever the club (`corpus_of` over the `BallStint`). They are cut again to each physical club's
//! stint (`analysis::gear::stints`), so two 7 irons that both hit this ball are never pooled (D12),
//! and a shot no club is credited with (before its slot's first entry, or at an instant two of its
//! clubs hold) is under none (C8, ADR-010 §2). Each club's numbers are `club_stats::club_shots`
//! and `numbers_of` over those shots: the Profile tab's rows, present once one row's spread is shown
//! (C9's numbers rule, which a club's right drawer holds too). A club with none shown is not
//! listed, and a ball no club shows a spread with lists none. The clubs come in bag order, each
//! slot's oldest first, each with the key that opens its own view.
//!
//! The numbers are the launch numbers alone, as the plan's P27 asks. A ball's grades would pool
//! each club's topics, which `profile_view` grades club by club, so a ball's "blend" would be a
//! number about no club (ADR-034 §4's reason for leaving the player's numbers out).
//!
//! # The drawing's line
//!
//! As the left drawer's ([`drawing_note`]): a ball drawn with `gear::TYPICAL_DIMPLES` says so and
//! has no `Dimples` row (P19's finding 6, the plan's rule 6), one the shapes refuse says why it is not
//! drawn, and one whose finding or variant the database read does not hold is drawn plain, in the
//! bag screen's words.
//!
//! # One moment
//!
//! The gear file, the bag and the corpus are read under `crate::record::one_writer()`, as the right
//! drawer reads them, and the view is built after the lock is let go. **A writer must not call
//! [`view`] while it holds that lock**, for the reason `crate::history` gives.

use ::gear::{BallInput, GolfBall};
use analysis::gear::{ball_window, corpus_of, stints, Credits};
use contracts::bag::Bag;
use contracts::career::CareerCorpus;
use contracts::club::ClubId;
use contracts::gear::{BallStint, PlayerGear};
use contracts::Timestamp;
use storage::corpus::read_corpus;
use storage::findings::GearDatabase;

use crate::api::gear::{BallClubView, BallView};
use crate::bag_scene::{
    ball_dates, ball_input, chosen_title, club_title, entry_named, not_drawn, PLAIN_BALL,
};
use crate::club_specs::ball_sections;
use crate::club_stats::{club_shots, numbers_of};
use crate::gear::{database, stores};
use crate::record::one_writer;
use crate::{engine_versions, parse_now, Dirs};

/// The line under a ball drawn with `gear::TYPICAL_DIMPLES` (P19's finding 6's words).
const TYPICAL_DIMPLES_LINE: &str =
    "Drawn with a typical dimple count: this ball's dimple count is not known";

/// `ball_view`'s body: the module doc's one moment, then the rows, the line and the numbers.
pub(crate) fn view(root: &str, player_id: &str, from: &str) -> Result<BallView, String> {
    let from = parse_now(from)?;
    let played_nowhere = || format!("{player_id:?} put no ball in play at {from}");
    let database = database(root)?.database;
    let (ball, gear, bag, corpus) = {
        let _one_moment = one_writer();
        let (bags, gears) = stores(root);
        let gear = gears.get(player_id).ok_or_else(played_nowhere)?;
        let ball = played_from(&gear, from).ok_or_else(played_nowhere)?.clone();
        let corpus = read_corpus(&Dirs::of(root).sessions, player_id, engine_versions());
        (ball, gear, bags.get(player_id), corpus)
    };

    let variant = ball.variant.as_deref();
    let clubs = match &bag {
        Some(bag) => clubs_with(&corpus_of(&corpus, &ball), bag, &gear, &database)?,
        None => Vec::new(),
    };
    Ok(BallView {
        from: ball.from.to_string(),
        title: chosen_title(&database, &ball.finding_id, variant),
        dates: ball_dates(&ball),
        sections: database
            .get(&ball.finding_id)
            .map(|finding| ball_sections(finding, variant))
            .unwrap_or_default(),
        drawing_note: drawing_note(ball_input(&database, &ball).as_ref()),
        clubs,
    })
}

/// The spell of play `from` names: the one that holds that instant, which a ball replaced as it
/// began does not, else the first that began then.
fn played_from(gear: &PlayerGear, from: Timestamp) -> Option<&BallStint> {
    let began: Vec<&BallStint> = gear.balls.iter().filter(|ball| ball.from == from).collect();
    began
        .iter()
        .find(|ball| ball_window(ball).holds(from))
        .or(began.first())
        .copied()
}

/// Each physical club's numbers over `played`, the shots hit with the ball, in bag order and each
/// slot's oldest first: only the clubs with a spread shown (the module doc's third section).
fn clubs_with(
    played: &CareerCorpus,
    bag: &Bag,
    gear: &PlayerGear,
    database: &GearDatabase,
) -> Result<Vec<BallClubView>, String> {
    let mut clubs = Vec::new();
    for club in ClubId::ALL {
        for stint in stints(bag, Some(gear), club) {
            // `profile_view` over nothing answers nothing, so a club that never hit the ball is
            // passed over before it is built.
            if !played.swings.iter().any(|swing| stint.credits(swing)) {
                continue;
            }
            let Some(numbers) = club_shots(played, bag, &stint)?
                .as_ref()
                .and_then(numbers_of)
            else {
                continue;
            };
            let key = stint.key();
            let Some(entry) = entry_named(bag, key) else {
                continue;
            };
            clubs.push(BallClubView {
                club: key.club.as_str().to_string(),
                recorded_at: key.recorded_at.to_string(),
                title: club_title(database, Some(gear), key, entry),
                numbers,
            });
        }
    }
    Ok(clubs)
}

/// The one line under the ball about its drawing (the module doc's fourth section), or `None` when
/// it is drawn from its own spec.
fn drawing_note(ball: Option<&BallInput>) -> Option<String> {
    let Some(ball) = ball else {
        return Some(PLAIN_BALL.to_string());
    };
    let drawn = GolfBall::from_spec(&ball.spec);
    match drawn.drawn() {
        Err(refused) => Some(not_drawn(&refused.to_string())),
        Ok(_) if drawn.dimples_are_typical() => Some(TYPICAL_DIMPLES_LINE.to_string()),
        Ok(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contracts::gear::{Appearance, BallSpec};

    fn input(dimples: Option<i64>) -> BallInput {
        BallInput {
            spec: BallSpec {
                dimples,
                ..BallSpec::default()
            },
            appearance: Appearance::default(),
        }
    }

    /// The line names a typical dimple count, says why a ball is not drawn, says a plain one is
    /// drawn for a finding not held, and is nothing for a ball drawn from its own count.
    #[test]
    fn the_drawings_line_is_the_typical_count_a_refusal_a_plain_ball_or_nothing() {
        assert_eq!(drawing_note(Some(&input(Some(388)))), None);
        assert_eq!(
            drawing_note(Some(&input(None))).as_deref(),
            Some(TYPICAL_DIMPLES_LINE)
        );
        let refused = drawing_note(Some(&input(Some(100_000)))).expect("a refusal");
        assert!(refused.starts_with("Not drawn: "), "{refused}");
        assert_eq!(drawing_note(None).as_deref(), Some(PLAIN_BALL));
    }

    fn spell(from: &str, to: Option<&str>) -> BallStint {
        BallStint {
            finding_id: format!("ball-{from}"),
            variant: None,
            from: Timestamp::parse(from).unwrap(),
            to: to.map(|to| Timestamp::parse(to).unwrap()),
        }
    }

    /// A ball replaced as it began shares its `from` with the ball that replaced it, and the ball
    /// that was played is the one opened.
    #[test]
    fn a_from_two_balls_share_opens_the_one_that_was_played() {
        let early = "2026-11-01T09:00:00-05:00";
        let now = "2026-11-13T09:00:00-05:00";
        let at = |text: &str| Timestamp::parse(text).unwrap();
        let mut gear = PlayerGear::new("aaron", at(now));
        let mut played = spell(now, None);
        played.finding_id = "ball-played".to_string();
        gear.balls = vec![spell(early, Some(now)), spell(now, Some(now)), played];
        assert_eq!(
            played_from(&gear, at(now)).map(|ball| ball.finding_id.as_str()),
            Some("ball-played")
        );
        assert_eq!(played_from(&gear, at(early)), gear.balls.first());
        assert_eq!(played_from(&gear, at("2026-11-02T09:00:00-05:00")), None);
    }
}
