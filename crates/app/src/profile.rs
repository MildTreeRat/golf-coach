//! How a corpus becomes what the Profile tab shows. [M38 P11]
//!
//! Outside `api` because the codegen binds what is `pub` there (rule 7). This grades nothing and words
//! nothing: the grades and the list are `golf_core::profile::run_profile`'s (C23), and every sentence is
//! a helper of `golf_core::reports::profile`, the one `golf-core profile` itself prints through, but a
//! club's mean, which is `golf_core::reports::club_profile`'s (below).
//!
//! # Why [`profile_view`] is `pub` at the crate root
//!
//! The gate in `tests/profile.rs` runs it over `spec/vectors/profile/`, whose inputs are corpora and not
//! stores, and a test is outside the crate. That is `parse_now`'s footing: public, outside `api`, and so
//! not something Dart can call.
//!
//! # The one number from another report
//!
//! A club's mean is `golf-core club-profile`'s `center` row, through its own helper
//! (`reports::club_profile::center_text`), read off the `BagProfile` that `run_profile` builds its
//! grades from ([`run_profile_and_bag_profile`]). `golf-core profile` prints no mean, and the graded
//! profile carries none for carry, whose dispersion has no target and so no `center`. Added at the
//! user's decision on M38 P11's finding 5, so the tab can say how far a club goes once its mean clears
//! the floor, which comes before its spread's.
//!
//! # What the report prints and the view leaves out, each on purpose
//!
//! - **The impact map and its lean.** The view still does not draw the grid. Strike location itself
//!   is drawn, and since M50 a stored tape offset fills it (ADR-034's M50 addendum). A monitor that
//!   printed no offset used to leave the topic absent; the tape is why it can be present.
//! - **The player's raw numbers**, by the plan's Do line. What the player's strike profile holds is
//!   club-independent, and the player's list already names what is established in it.
//! - **The sentence for a missing blend.** A missing blend is no card at all (rule 8), and the report's
//!   sentence would be one more thing to read beside nothing.
//!
//! # The bag is read and moves nothing today
//!
//! `run_profile` takes it, `golf-core profile` passes it, and so does [`profile_view`]: a grade that
//! came to read the bag would otherwise differ between the phone and the lab with nothing to say so.
//! A club in the bag with no shots, no tape and no powder is no club of this profile (M38 P11's
//! finding). A club with tape and no shots is one, graded on strike location alone (M50 P22). A
//! club with powder and no shots is one, graded on low point alone, unless low point refuses its
//! category (M50 P23). [`graded`] reads both stores; [`profile_view`] does not, because its caller
//! is a corpus vector with no store.
//!
//! # One moment
//!
//! The stores are read under `crate::record::one_writer()`, as `crate::history`'s reads are, **though not
//! for its reason**. The corpus reads manifests and analyses, each replaced whole, and not the shot store,
//! whose in-place write is what tears. What is left for the lock to stop is a read landing between two
//! writes: a retag analyses first and stores second, so in between a read pools the new club's flight under
//! the old club's name. The next read is right either way, and no test here can see the difference
//! (`tests/profile.rs`' race says so). It is held because it costs one wait and leaves every read of the
//! stores on this phone under one rule. It is let go before the grading, which reads no file. **A writer
//! must not call [`graded`] while it holds that lock**, for the reason `crate::history` gives.

use std::path::Path;

use contracts::bag::Bag;
use contracts::career::CareerCorpus;
use contracts::club_profile::{BagProfile, ClubProfile};
use contracts::strike::{Blend, GradedProfile, ProfileFinding, Share, TopicGrade};
use contracts::ContractError;
use golf_core::profile::{
    run_profile_and_bag_profile, run_profile_and_bag_profile_for_span_with_tape,
    stored_powder_positions, stored_tape_offsets, ProfileSpan,
};
use golf_core::reports::club_profile::center_text;
use golf_core::reports::profile::{
    blend_text, club_shots, criterion, finding_text, landings_text, no_clubs_note, no_landing,
    not_judged, percent, player_shots, preamble, shape_rule, share_text, spread_rows, topic_name,
    NOTHING_LISTED, NO_TOPICS, PLAYER_BASIS,
};
use storage::bag_store::BagStore;
use storage::corpus::read_corpus;

use crate::api::profile::{
    BlendView, ClubView, FindingView, NamedWindow, NumberRow, PlayerView, ProfileView, ShapeView,
    ShareView, TopicView,
};
use crate::record::one_writer;
use crate::{engine_versions, Dirs};

/// `graded_profile`'s body: the module doc's one moment, then the all-time view.
pub(crate) fn graded(root: &str, player_id: &str) -> Result<ProfileView, String> {
    let (corpus, bag, tape, powder) = load(root, player_id);
    view_of(run_profile_and_bag_profile_for_span_with_tape(
        &corpus,
        bag.as_ref(),
        None,
        &tape,
        &powder,
    ))
}

/// [`graded`] inside a closed window on `captured_at`. The sentences are the same report's.
/// A shot stamped on either end is inside. [M50 P20]
pub(crate) fn graded_for_span(
    root: &str,
    player_id: &str,
    start: &str,
    end: &str,
) -> Result<ProfileView, String> {
    let span = ProfileSpan {
        start: crate::parse_now(start)?,
        end: crate::parse_now(end)?,
    };
    let (corpus, bag, tape, powder) = load(root, player_id);
    profile_for_span(&corpus, bag.as_ref(), span, &tape, &powder)
}

/// [`graded`] inside a named window. All time is [`graded`]. Every other window is
/// [`golf_core::window::span_for_window`], so this body does not invent midnight. [M55 P3]
///
/// `now` is parsed even for All time, so a caller cannot pass a time the rest of the facade
/// would refuse. The offset is minutes east of UTC, the same unit as `Timestamp::offset_minutes`.
pub(crate) fn graded_for_window(
    root: &str,
    player_id: &str,
    window: NamedWindow,
    now: &str,
    offset_minutes: i64,
) -> Result<ProfileView, String> {
    let now = crate::parse_now(now)?;
    let offset = i16::try_from(offset_minutes)
        .map_err(|_| format!("offset {offset_minutes} is not minutes east of UTC"))?;
    match golf_core::window::span_for_window(core_window(window), now, offset) {
        None => graded(root, player_id),
        Some(span) => {
            let (corpus, bag, tape, powder) = load(root, player_id);
            profile_for_span(&corpus, bag.as_ref(), span, &tape, &powder)
        }
    }
}

/// The facade's window as the one `span_for_window` takes. Exhaustive, so a fifth variant
/// stops the build.
fn core_window(window: NamedWindow) -> golf_core::window::NamedWindow {
    match window {
        NamedWindow::AllTime => golf_core::window::NamedWindow::AllTime,
        NamedWindow::ThisDay => golf_core::window::NamedWindow::ThisDay,
        NamedWindow::LastWeek => golf_core::window::NamedWindow::LastWeek,
        NamedWindow::LastMonth => golf_core::window::NamedWindow::LastMonth,
    }
}

/// The stores, under the one moment the module doc names. Tape and powder are read inside it,
/// after the corpus: a writer holds this lock and then the drill store's, so the same order
/// cannot deadlock.
fn load(
    root: &str,
    player_id: &str,
) -> (
    CareerCorpus,
    Option<Bag>,
    Vec<analysis::strike::TapeOffset>,
    Vec<analysis::strike::PowderPosition>,
) {
    let dirs = Dirs::of(root);
    let _one_moment = one_writer();
    (
        read_corpus(&dirs.sessions, player_id, engine_versions()),
        BagStore::new(&dirs.golfers).get(player_id),
        stored_tape_offsets(Path::new(root), player_id),
        stored_powder_positions(Path::new(root), player_id),
    )
}

/// One corpus and bag as the view, through `run_profile`. Not a screen's to call: see the module doc.
///
/// This is the all-time profile. [`profile_for_span`] is the same view inside a window, and a caller
/// that shows a mean uses the bag profile from that same build.
///
/// `Err` is `run_profile`'s, a profile that fails its own check.
pub fn profile_view(corpus: &CareerCorpus, bag: Option<&Bag>) -> Result<ProfileView, String> {
    view_of(run_profile_and_bag_profile(corpus, bag))
}

/// [`profile_view`] over the swings captured inside `span`. The bag profile and the grades are that
/// one build, so a mean beside a grade still comes from the shots the grade read. [M50 P19, M50 P20]
fn profile_for_span(
    corpus: &CareerCorpus,
    bag: Option<&Bag>,
    span: ProfileSpan,
    tape: &[analysis::strike::TapeOffset],
    powder: &[analysis::strike::PowderPosition],
) -> Result<ProfileView, String> {
    view_of(run_profile_and_bag_profile_for_span_with_tape(
        corpus,
        bag,
        Some(span),
        tape,
        powder,
    ))
}

/// The report's view of one build. `Err` names the field the builder broke.
fn view_of(
    built: Result<(GradedProfile, BagProfile), ContractError>,
) -> Result<ProfileView, String> {
    let (profile, bag_profile) = built.map_err(|refused| {
        format!(
            "the graded profile failed its own check, {refused}. That is a bug in a builder, not a \
             fact about the golfer."
        )
    })?;
    let no_clubs = no_clubs_note(&profile).map(str::to_string);
    let clubs = profile
        .clubs
        .iter()
        .map(|graded| {
            let grades = &graded.grades;
            let (strengths, weaknesses, nothing_listed) = list_of(&graded.list);
            // A tape-only or powder-only club the bag never declared has no `ClubProfile`. Its
            // strike profile carries no dispersion, so the rows below are empty and the mean is
            // never asked.
            let club_profile = bag_profile.profile_for(grades.club);
            ClubView {
                club: grades.club.as_str().to_string(),
                n_shots: grades.n_shots,
                shots: club_shots(grades.n_shots),
                numbers: spread_rows(&grades.strike)
                    .into_iter()
                    .map(|spread| NumberRow {
                        center: club_profile.and_then(|club| center_of(club, &spread.name)),
                        name: spread.name,
                        n: spread.n,
                        spread: spread.text,
                        withheld: spread.withheld,
                    })
                    .collect(),
                topics: topics_of(&grades.topics),
                no_topics: no_topics(&grades.topics),
                blend: grades.blend.as_ref().map(blend_of),
                strengths,
                weaknesses,
                nothing_listed,
            }
        })
        .collect();
    let grades = &profile.player.grades;
    let player = (grades.n_shots > 0).then(|| {
        let (strengths, weaknesses, nothing_listed) = list_of(&profile.player.list);
        PlayerView {
            basis: PLAYER_BASIS.to_string(),
            n_shots: grades.n_shots,
            shots: player_shots(grades),
            topics: topics_of(&grades.topics),
            no_topics: no_topics(&grades.topics),
            blend: grades.blend.as_ref().map(blend_of),
            strengths,
            weaknesses,
            nothing_listed,
        }
    });
    Ok(ProfileView {
        player_id: profile.player_id,
        preamble: preamble(),
        no_clubs,
        clubs,
        player,
    })
}

/// A number's mean as `golf-core club-profile` prints it for this club, or `None` while it is
/// withheld. Every number row is a metric of the club's own baselines, since the grades copy each one
/// from them, so a row with no baseline would be a builder's bug, and it shows no mean rather than a
/// guessed one.
fn center_of(club: &ClubProfile, metric: &str) -> Option<String> {
    club.metrics.get(metric).and_then(center_text)
}

fn no_topics(topics: &[TopicGrade]) -> Option<String> {
    topics.is_empty().then(|| NO_TOPICS.to_string())
}

fn topics_of(topics: &[TopicGrade]) -> Vec<TopicView> {
    topics.iter().map(topic_of).collect()
}

fn topic_of(grade: &TopicGrade) -> TopicView {
    let what = criterion(grade.topic);
    TopicView {
        name: topic_name(grade.topic),
        grade: share_of(&grade.grade, &what),
        criterion: what,
        unscored: not_judged(&grade.unscored),
        shape: grade.shape.as_ref().map(|shape| ShapeView {
            hit_shape: share_of(&shape.hit_shape, &shape_rule(grade.topic)),
            on_line_projected: shape.projected > 0,
            landings: landings_text(shape),
            no_landing: no_landing(&shape.landing_unscored),
        }),
    }
}

/// One share as the report words it, its percentage split out for the screen to set large.
fn share_of(share: &Share, what: &str) -> ShareView {
    ShareView {
        percent: share.graded().map(|rate| percent(rate.share)),
        text: share_text(share, what),
    }
}

fn blend_of(blend: &Blend) -> BlendView {
    let names = |topics: &[contracts::strike::Topic]| -> Vec<String> {
        topics.iter().map(|topic| topic_name(*topic)).collect()
    };
    BlendView {
        mean: percent(blend.mean),
        averaged: names(&blend.averaged),
        excluded: names(&blend.excluded),
        text: blend_text(blend),
    }
}

/// A list split by what each entry is, each side keeping the list's own order, with what to say if
/// the whole list is empty.
fn list_of(list: &[ProfileFinding]) -> (Vec<FindingView>, Vec<FindingView>, Option<String>) {
    let side = |weakness: bool| -> Vec<FindingView> {
        list.iter()
            .filter(|finding| finding.kind.is_weakness() == weakness)
            .map(|finding| FindingView {
                metric: finding.metric.clone(),
                text: finding_text(finding),
            })
            .collect()
    };
    let nothing = list.is_empty().then(|| NOTHING_LISTED.to_string());
    (side(false), side(true), nothing)
}
