//! The club view's right drawer: the golfer's own numbers with one physical club, in D9's four
//! sections, each cut to the club's stint, built by the view that already builds it, and absent
//! when its data is incomplete. [M45 P26]
//!
//! Outside `api` because the codegen binds what is `pub` there (rule 7). It adds no number and no
//! word. Each section is a view a tab already shows, built by the same builder over the records cut
//! to one club, so the drawer cannot draw a strike or word a grade differently from the drill tabs
//! and the Profile tab (C8). What this module holds is the cut and C9's four rules.
//!
//! # Which club, and what it is credited with
//!
//! The drawer is opened with the key the bag screen handed out and resolved as the left drawer
//! resolves it (`bag_scene::stint_named`, the plan's P25 finding 6), so both drawers describe one
//! club. What the club is credited with is `analysis::gear`'s rule (C8): a shot or drill strike of
//! the slot whose time one of the stint's windows holds. So a 7 iron swapped out keeps its own
//! numbers, the new one starts with none, an earlier entry the golfer joined to the club counts as
//! the club's, and a strike before the slot's first entry belongs to no club (D12, ADR-010 §2).
//!
//! **A drill's level and history are cut by the blocks it judged.** `state.json` keeps them per
//! slot, not per club (the plan's P21 finding 7), so a club's history is the judged blocks whose
//! strikes it hit (`analysis::gear::blocks_of`), and its level is the one the last of those left.
//! The state's level is the slot's. After a swap that is the earlier club's, until the new club
//! finishes a block of its own. Nothing else of the state reaches either view: the stage, the block
//! in progress, the suggestion and the label belong to the drill's next photo and show on its tab.
//!
//! # The four sections, and when each is absent (C9)
//!
//! - **Impact** is `drill::stint_progress`. It is present when its pattern is, which needs ten of
//!   this club's strikes placed on the label and aimed at centre (`ProgressView::pattern`).
//! - **Low point** is `powder::stint_progress`. It is present when its window is, and only a
//!   baseline or block judged on this club's own strikes sets one. C9's "the baseline is complete
//!   for the stint" is read that way, and not as "a baseline of its own": the drill never asks a
//!   club swapped in for a fresh baseline, so a new club's own ladder block also sets its window.
//! - **Numbers** are `profile_view`'s rows for the club, over the corpus cut to the stint. They are
//!   present when at least one row's spread is shown (`NumberRow::withheld` false).
//! - **Grades** are the same club's topics, blend and list. They are present when a topic's grade
//!   carries a percentage, or the list names a strength or a weakness. A shape topic counts by its
//!   grade, the on-line share, which is the one its blend takes, and not by its hit-shape share.
//!
//! Once a section is present it is the whole of its builder's view. A number whose spread still waits
//! keeps its row and says so, as it does on the Profile tab: C9 decides whether the section is
//! drawn, not which of its rows are. A club that no label fits, or that the powder drill does not
//! offer, has no drill section, and its record is not read.
//!
//! # One moment
//!
//! Everything is read under `crate::record::one_writer()`: the bag, the gear file, the corpus and
//! both drills' records. That is `crate::profile`'s footing and the drill views' footing at once,
//! so the four sections and the club they are cut to are one moment's. The lock is released before
//! anything is built, since building reads no file. **A writer must not call [`view`] while it holds
//! that lock**, for the reason `crate::history` gives.

use std::path::Path;

use analysis::gear::{corpus_of, Stint};
use contracts::bag::Bag;
use contracts::career::CareerCorpus;
use contracts::club::category_of;
use contracts::gear::EntryKey;
use contracts::powder::offers;
use golf_core::reports::profile::preamble;
use storage::corpus::read_corpus;

use crate::api::drill::ProgressView;
use crate::api::gear::{ClubGradesView, ClubNumbersView, ClubStatsView};
use crate::api::profile::ClubView;
use crate::bag_scene::stint_named;
use crate::gear::stores;
use crate::record::one_writer;
use crate::{club_id, drill, engine_versions, parse_now, powder, profile_view, Dirs};

/// `club_view_stats`'s body: the module doc's one moment, then the four sections.
pub(crate) fn view(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
) -> Result<ClubStatsView, String> {
    let asked = EntryKey {
        club: club_id(club)?,
        recorded_at: parse_now(recorded_at)?,
    };
    let held_nowhere = || {
        format!(
            "{player_id:?}'s bag holds no {} declared at {}",
            asked.club, asked.recorded_at
        )
    };
    let read = {
        let _one_moment = one_writer();
        let (bags, gears) = stores(root);
        let bag = bags.get(player_id).ok_or_else(held_nowhere)?;
        let gear = gears.get(player_id);
        let stint = stint_named(&bag, gear.as_ref(), asked).ok_or_else(held_nowhere)?;
        Read::of(root, player_id, bag, stint)?
    };

    let key = read.stint.key();
    let impact = read
        .tape
        .as_ref()
        .and_then(|record| impact_of(record, &read.stint));
    let low_point = read
        .powder
        .as_ref()
        .and_then(|record| powder::stint_progress(record, &read.stint))
        .filter(|view| view.window_line.is_some());
    let shots = club_shots(&read.corpus, &read.bag, &read.stint)?;
    Ok(ClubStatsView {
        club: key.club.as_str().to_string(),
        recorded_at: key.recorded_at.to_string(),
        impact,
        low_point,
        numbers: shots.as_ref().and_then(numbers_of),
        grades: shots.as_ref().and_then(grades_of),
    })
}

/// What the drawer reads in its one moment.
struct Read {
    bag: Bag,
    stint: Stint,
    corpus: CareerCorpus,
    /// `None` for a club no label fits, whose record is not read.
    tape: Option<drill::Record>,
    /// `None` for a club the powder drill does not offer.
    powder: Option<powder::Record>,
}

impl Read {
    /// The rest of the moment, once the key has named a club: its shots and its drills. A drill's
    /// record that cannot be read is refused in the drill tab's words, never shown as no data.
    fn of(root: &str, player_id: &str, bag: Bag, stint: Stint) -> Result<Read, String> {
        let club = stint.club();
        let at = Path::new(root);
        let tape = if drill::fits(club) {
            Some(drill::Record::read(at, player_id)?)
        } else {
            None
        };
        let powder = if offers(category_of(club)) {
            Some(powder::Record::read(at, player_id)?)
        } else {
            None
        };
        Ok(Read {
            corpus: read_corpus(&Dirs::of(root).sessions, player_id, engine_versions()),
            bag,
            stint,
            tape,
            powder,
        })
    }
}

/// D9's first section, present when its pattern is (C9). `pub(crate)` for the face map (M45 P27),
/// whose toggle is offered exactly when this is `Some`, so the face and the drawer never disagree on
/// whether the club has impact data.
pub(crate) fn impact_of(record: &drill::Record, stint: &Stint) -> Option<ProgressView> {
    drill::stint_progress(record, stint).filter(|view| view.pattern.is_some())
}

/// The Profile tab's view of this club over its own shots, or `None` with none: `profile_view` over
/// the corpus cut to the stint, which grades this slot's shots alone and so answers one club at
/// most. `Err` is `profile_view`'s, a profile that fails its own check. `pub(crate)` for the ball
/// view (M45 P27), which hands it the corpus already cut to one ball.
pub(crate) fn club_shots(
    corpus: &CareerCorpus,
    bag: &Bag,
    stint: &Stint,
) -> Result<Option<ClubView>, String> {
    let profile = profile_view(&corpus_of(corpus, stint), Some(bag))?;
    let club = stint.club().as_str();
    Ok(profile.clubs.into_iter().find(|view| view.club == club))
}

/// D9's third section, present when one number's spread is shown (C9). The ball view's rule for
/// each club too (M45 P27).
pub(crate) fn numbers_of(club: &ClubView) -> Option<ClubNumbersView> {
    club.numbers
        .iter()
        .any(|row| !row.withheld)
        .then(|| ClubNumbersView {
            n_shots: club.n_shots,
            shots: club.shots.clone(),
            numbers: club.numbers.clone(),
        })
}

/// D9's fourth section, present when one topic is graded or the list names something (C9).
fn grades_of(club: &ClubView) -> Option<ClubGradesView> {
    let graded = club
        .topics
        .iter()
        .any(|topic| topic.grade.percent.is_some());
    let listed = !(club.strengths.is_empty() && club.weaknesses.is_empty());
    (graded || listed).then(|| ClubGradesView {
        preamble: preamble(),
        n_shots: club.n_shots,
        shots: club.shots.clone(),
        topics: club.topics.clone(),
        no_topics: club.no_topics.clone(),
        blend: club.blend.clone(),
        strengths: club.strengths.clone(),
        weaknesses: club.weaknesses.clone(),
        nothing_listed: club.nothing_listed.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::profile::{FindingView, NumberRow, ShareView, TopicView};

    fn row(withheld: bool) -> NumberRow {
        NumberRow {
            name: "carry_distance_yds".into(),
            n: 12,
            center: Some("152.4".into()),
            spread: if withheld {
                "withheld: waits for 10".into()
            } else {
                "sd 4.2 yards".into()
            },
            withheld,
        }
    }

    fn topic(percent: Option<&str>) -> TopicView {
        TopicView {
            name: "low point".into(),
            criterion: "low point ahead of the ball".into(),
            grade: ShareView {
                percent: percent.map(str::to_string),
                text: "a share".into(),
            },
            unscored: Vec::new(),
            shape: None,
        }
    }

    fn club(numbers: Vec<NumberRow>, topics: Vec<TopicView>, weak: bool) -> ClubView {
        ClubView {
            club: "7i".into(),
            n_shots: 12,
            shots: "12 tracked shot photos".into(),
            numbers,
            topics,
            no_topics: None,
            blend: None,
            strengths: Vec::new(),
            weaknesses: weak
                .then(|| FindingView {
                    metric: "carry_distance_yds".into(),
                    text: "short".into(),
                })
                .into_iter()
                .collect(),
            nothing_listed: (!weak).then(|| "Nothing established yet.".into()),
        }
    }

    /// C9's numbers rule: one shown spread draws the section, with every row the tab shows, and
    /// none drawn leaves it out.
    #[test]
    fn the_numbers_are_drawn_from_one_shown_spread_with_every_row() {
        assert_eq!(
            numbers_of(&club(vec![row(true), row(true)], Vec::new(), false)),
            None
        );
        let drawn = numbers_of(&club(vec![row(true), row(false)], Vec::new(), false))
            .expect("a shown spread draws the numbers");
        assert_eq!(drawn.numbers, [row(true), row(false)]);
    }

    /// C9's grades rule: a graded topic or a listed finding draws the section, and topics that are
    /// all withheld with nothing listed do not.
    #[test]
    fn the_grades_are_drawn_from_one_graded_topic_or_one_listed_finding() {
        let withheld = || vec![topic(None), topic(None)];
        assert_eq!(grades_of(&club(Vec::new(), withheld(), false)), None);
        assert!(grades_of(&club(
            Vec::new(),
            vec![topic(None), topic(Some("58%"))],
            false
        ))
        .is_some());
        let listed = grades_of(&club(Vec::new(), withheld(), true)).expect("a weakness draws them");
        assert_eq!(listed.weaknesses.len(), 1);
        assert_eq!(listed.preamble, preamble());
    }
}
