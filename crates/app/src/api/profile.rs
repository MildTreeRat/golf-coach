//! What the Profile tab shows, as plain data. [M38 P11]
//!
//! The shapes Dart sees and one one-line call (rule 7). `crate::profile` holds how they are filled.
//! **Every sentence here is `golf-core profile`'s own**, and `tests/profile.rs` fails on one that is
//! not, so the phone cannot say what the lab's report does not.
//!
//! The one exception is [`NumberRow::center`], which is `golf-core club-profile`'s, since `golf-core
//! profile` prints no mean, and `tests/profile.rs` holds it to that verb's line instead. A
//! comparison's sentences (M55 P11) are `feedback::profile_rules`', because `golf-core profile`
//! prints no comparison.
//!
//! Three states, spelled three ways, as the report spells them (ADR-034 §5.5): a **graded** share has a
//! `percent`; a **withheld** one has `None` there and says what it waits for in `text`; and an **absent**
//! topic is not in `topics` at all, nor named anywhere. So `None` is never a 0, and nothing here needs
//! Dart to work out which it is holding.

/// One golfer's graded profile. A golfer with nothing recorded answers this too, with no clubs and no
/// player, and `no_clubs` saying so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileView {
    pub player_id: String,
    /// What a grade is and what it leaves out, for the head of the tab.
    pub preamble: String,
    /// Why no club is listed, or `None` if one is. It covers both nothing recorded at all and shots
    /// none of which name a club, the second with the player's grades still below it.
    pub no_clubs: Option<String>,
    /// One per club with a tracked shot, in bag order, and only those: a club in the bag with no shots
    /// is in `bag_slots` and not here.
    pub clubs: Vec<ClubView>,
    /// `None` with no tracked shot at all, where `golf-core profile` prints `no_clubs` and stops, since
    /// "these shots" and "0 across the bag" would be sentences about nothing.
    pub player: Option<PlayerView>,
}

/// One club's numbers, grades and list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClubView {
    /// `ClubId`'s own spelling, `7i`.
    pub club: String,
    /// Tracked shot photos of this club, the evidence every topic is judged from. Never gated.
    pub n_shots: i64,
    /// `n_shots` in words.
    pub shots: String,
    /// Ball speed, then carry and the other strike numbers the shots print, by name. A number no shot
    /// holds has no row.
    pub numbers: Vec<NumberRow>,
    /// The topics that exist for this club, in topic order. A topic not here is absent.
    pub topics: Vec<TopicView>,
    /// What to say in place of `topics` when there are none, and `None` otherwise.
    pub no_topics: Option<String>,
    /// The club blend. `None` when no topic is graded: there is no blend, and it is never 0.
    pub blend: Option<BlendView>,
    /// What is established as good. Never "nothing established": that is `nothing_listed`.
    pub strengths: Vec<FindingView>,
    /// What is established as a miss, the largest first.
    pub weaknesses: Vec<FindingView>,
    /// What to say when both lists are empty, and `None` otherwise.
    pub nothing_listed: Option<String>,
}

/// The player's grades: every club's shots, each judged by its own club's criterion. A club's view less
/// its numbers, because a driver-plus-wedge average is not a number about anybody (ADR-034 §4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerView {
    /// What these grades pool, which is not what a club's do.
    pub basis: String,
    /// Tracked shot photos across the bag, including any that name no club.
    pub n_shots: i64,
    /// `n_shots` in words, naming the shots with no club and what they count toward.
    pub shots: String,
    /// As [`ClubView::topics`].
    pub topics: Vec<TopicView>,
    /// As [`ClubView::no_topics`].
    pub no_topics: Option<String>,
    /// The player blend. `None` when no topic is graded, as [`ClubView::blend`].
    pub blend: Option<BlendView>,
    pub strengths: Vec<FindingView>,
    pub weaknesses: Vec<FindingView>,
    /// As [`ClubView::nothing_listed`].
    pub nothing_listed: Option<String>,
}

/// One raw number beside the grades.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberRow {
    /// The contract's name, `carry_distance_yds`, as the report's key column prints it. No label table
    /// exists for these, and one added here would say what the report does not.
    pub name: String,
    /// How many shots stand behind it.
    pub n: i64,
    /// The mean as `golf-core club-profile` prints it on its `center` row, `152.4   95% CI 149.0 ..
    /// 155.8   (median 153.0)`, in the metric's own unit. `None` until the mean clears its floor,
    /// which is lower than the spread's, so a club's carry shows here while `spread` still waits.
    /// **Held to that verb's text and not `golf-core profile`'s**, which prints no mean: the one
    /// field here from another report (the user's decision of 2026-11-05, on M38 P11's finding 5).
    pub center: Option<String>,
    /// `sd 4.2 yards, 95% CI 3.1 .. 6.4, n = 12`, or `withheld: ` and why.
    pub spread: String,
    /// True when `spread` is the refusal, so no SD is shown.
    pub withheld: bool,
}

/// One topic, for one club or for the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicView {
    /// `low point`, as a reader says it.
    pub name: String,
    /// What the grade is a share of, `low point ahead of the ball`.
    pub criterion: String,
    /// The topic's grade. On a shape topic this is the on-line share: hit the shape and finished on
    /// line, the one that enters the blend.
    pub grade: ShareView,
    /// Shots the topic was printed for and could not judge, one sentence a reason. **Not misses**: a
    /// blank or misread input is unscored for this topic and in no share (ADR-010 §2).
    pub unscored: Vec<String>,
    /// Present on a shape topic and only there.
    pub shape: Option<ShapeView>,
}

/// One share of shots, or why it is not shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareView {
    /// `58%`. `None` is withheld, and is never 0.
    pub percent: Option<String>,
    /// With a percentage, what of, how many and the interval. Withheld, what it waits for.
    pub text: String,
}

/// What a shape topic shows beside its grade (ADR-034 §5.3), so a golfer can tell the shaping failing
/// from the aiming.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShapeView {
    /// The other share, hit the shape wherever it finished. Never in a blend.
    pub hit_shape: ShareView,
    /// At least one landing behind the on-line share came from the flight model and was not printed.
    /// `landings` then says `projected`, and the screen must show that it is.
    pub on_line_projected: bool,
    /// Where the landings came from, or `None` if the on-line share rests on none.
    pub landings: Option<String>,
    /// Judged shots with no landing, one sentence a reason. In `hit_shape` and out of the on-line share.
    pub no_landing: Vec<String>,
}

/// A blend of a club's or the player's graded topics. No interval, because none has been derived.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlendView {
    /// `58%`.
    pub mean: String,
    /// The graded topics it averaged, by name, in topic order.
    pub averaged: Vec<String>,
    /// The withheld topics it left out, by name, in topic order. An absent topic is in neither list.
    pub excluded: Vec<String>,
    /// All of that as the report's sentence.
    pub text: String,
}

/// One entry on a strengths or weaknesses list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindingView {
    /// The contract's name, as [`NumberRow::name`].
    pub metric: String,
    /// What is established about it, and by how much.
    pub text: String,
}

/// The four windows Profile and every stored view share. [M55 P3]
///
/// Declared here rather than taken from `golf_core::window`, because the codegen binds only what
/// `app::api` holds (C1). The conversion is an exhaustive `match` in `crate::profile`, so a fifth
/// window stops the build until someone says what it means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamedWindow {
    AllTime,
    ThisDay,
    LastWeek,
    LastMonth,
}

/// One golfer's graded profile, each club in bag order and then the player. A golfer with no shots, or
/// an id nobody holds, answers an empty profile. `Err` is only a profile that fails its own check, which
/// is a bug in a builder and not a fact about the golfer.
pub fn graded_profile(root: String, player_id: String) -> Result<ProfileView, String> {
    crate::profile::graded(&root, &player_id)
}

/// [`graded_profile`] inside a named window at `now`, in the phone's `offset_minutes` east of UTC.
/// [M55 P3]
///
/// All time is [`graded_profile`]: no cut. Every other window is `span_for_window`'s closed span, so
/// this call does not invent midnight. The window is the caller's, not the saved default: a visit
/// pick does not read `.app/time_window.json`. Player grades and club grades are the same cut
/// (D13). A time that is not RFC 3339 with an offset is the refusal, as every other `now` is.
pub fn graded_profile_for_window(
    root: String,
    player_id: String,
    window: NamedWindow,
    now: String,
    offset_minutes: i64,
) -> Result<ProfileView, String> {
    crate::profile::graded_for_window(&root, &player_id, window, &now, offset_minutes)
}

/// [`graded_profile`] for the shots captured from `start` through `end`, both included.
///
/// The session strip's read (M50 P20): `start` is the session clock and `end` is now. The sentences
/// are still the report's, including each mean, because the window is applied once before the bag
/// profile and the grades. [`graded_profile`] stays the all-time profile. A time that is not RFC 3339
/// with an offset is the refusal, as every other `now` is.
pub fn graded_profile_for_span(
    root: String,
    player_id: String,
    start: String,
    end: String,
) -> Result<ProfileView, String> {
    crate::profile::graded_for_span(&root, &player_id, &start, &end)
}

/// One share or spread compared across two windows. [M55 P11]
///
/// A side is `None` when that window is short of the floor the number already uses. The change
/// is absent when either side is. Dart shows the strings and works out no percentage or yard.
#[derive(Debug, Clone, PartialEq)]
pub struct NumberCompare {
    /// `blend`, a topic's name (`consistency`), or a metric (`carry_distance_yds`).
    pub name: String,
    /// The first window's value: a share in [0, 1], or a spread in the metric's unit.
    pub left: Option<f64>,
    /// The second window's, on the same terms.
    pub right: Option<f64>,
    /// "This day: blend 58%", or `None` below the floor.
    pub left_line: Option<String>,
    /// As [`NumberCompare::left_line`], for the second window.
    pub right_line: Option<String>,
    /// Second minus first, or `None` when this number's comparison is withheld.
    pub change: Option<f64>,
    /// "Blend rose 8 points.", or `None` when withheld.
    pub change_line: Option<String>,
    /// Names the short window, or `None` when both sides clear this number's floor.
    pub withheld: Option<String>,
}

/// Two named windows of Profile, and the changes. [M55 P11]
///
/// Each side is that window's blend, topic grades, and, for a club, carry and offline
/// dispersion. Below 10 shots on either side, [`ProfileCompareView::withheld`] names the short
/// window. A number whose own floor is higher, or whose judged count is thinner than the shot
/// count, is withheld on that number alone. The same window twice is allowed (D8).
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileCompareView {
    /// "This day", as Compare names the first window.
    pub left_window: String,
    /// "Last week", as Compare names the second.
    pub right_window: String,
    /// The club compared, or `None` for the player.
    pub club: Option<String>,
    /// The blend, withheld when either side has none.
    pub blend: NumberCompare,
    /// Each topic present on either side, in topic order.
    pub topics: Vec<NumberCompare>,
    /// Carry dispersion. `None` on a player comparison: carry scales with the club.
    pub carry: Option<NumberCompare>,
    /// Start-line offline dispersion. `None` on a player comparison, as [`Self::carry`].
    pub offline: Option<NumberCompare>,
    /// Names the short window when either side has fewer than 10 shots, or `None` when both
    /// clear that floor. A number can still be withheld on its own after this is `None`.
    pub withheld: Option<String>,
}

/// The player's blend and topic grades in two named windows, and the changes. **Writes nothing.**
///
/// Each side is one [`graded_profile_for_window`] (the same span path). All time is today's
/// all-time profile. Carry and offline are club numbers and are not on this view (D9, D13).
/// The windows are the caller's; the store is not read. A time that is not RFC 3339 with an
/// offset is the refusal, as every other `now` is.
pub fn profile_compare(
    root: String,
    player_id: String,
    left: NamedWindow,
    right: NamedWindow,
    now: String,
    offset_minutes: i64,
) -> Result<ProfileCompareView, String> {
    crate::profile::compare(&root, &player_id, None, left, right, &now, offset_minutes)
}

/// One club's blend, topic grades, carry and offline dispersion in two named windows, and the
/// changes. **Writes nothing.**
///
/// The same floors, withhold and cuts as [`profile_compare`]. A club with no shots in a window
/// is short of the floor on that side.
pub fn profile_club_compare(
    root: String,
    player_id: String,
    club: String,
    left: NamedWindow,
    right: NamedWindow,
    now: String,
    offset_minutes: i64,
) -> Result<ProfileCompareView, String> {
    crate::profile::compare(
        &root,
        &player_id,
        Some(&club),
        left,
        right,
        &now,
        offset_minutes,
    )
}
