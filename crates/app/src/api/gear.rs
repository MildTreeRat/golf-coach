//! The gear picker: search the database the phone carries, and choose a bag, a set, a club and a
//! ball from it. [M45 P22]
//!
//! The shapes Dart sees and one-line calls (rule 7). `crate::gear` holds how each is filled, and
//! its module doc says which database copy is read and why a choice is two writes under one lock.
//!
//! **A choice writes through the stores the lab reads** (the M45 plan's C7). A club chosen is its
//! finding's `ClubSpec` written into the bag through `BagStore`, with the finding's method as the
//! entry's provenance and its id in the provenance's notes, so the flight's loft and every reader
//! that exists see it as any declared club. Everything the spec has no field for (which finding,
//! which variant, the bag carried, the ball in play) goes to the gear file through `GearStore`.
//! A different club in a slot retires the one there, as `BagStore`'s rule has it, and the retired
//! entry keeps its own link.
//!
//! **When a choice retires a club, the golfer is asked whether it is the same club** (the user's
//! decision of 2026-11-24 on the plan's P1 finding 3). A choice's answer carries the question in
//! [`GearChoices::ask`], and a yes is [`confirm_same_club`], which links the two entries so their
//! shots stay one club's. A no is nothing at all: the earlier entry goes to the past-clubs shelf
//! with its own shots, as before the decision.
//!
//! **A golfer who cannot find something asks the lab** (D6, since M45 P23): [`request_gear`] keeps
//! the request and a copy of its photo under the data root's `gear/requests/`, the next export
//! carries both (C17), and `golf-lab import-export` merges them into the lab's. [`gear_requests`]
//! lists what the golfer asked and what the database the phone reads now holds for each.
//!
//! Every sentence and title here is Rust's (rule 8), and every id and time crosses as text Dart
//! passes back unparsed (rule 9).

use crate::gear;

/// Which kind of gear a finding is, as `contracts::gear::GearKind` spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GearKind {
    ClubSet,
    Bag,
    Ball,
}

/// Which copy of the gear database the phone reads (the plan's C6), for the screen that says so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearDatabaseView {
    /// The copy's revision, which `golf-lab gear-bundle` raises on each change.
    pub revision: i64,
    /// True when the copy pushed from the lab is read, false for the one built into the app.
    pub pushed: bool,
    /// How many findings it holds.
    pub findings: i64,
    /// One line saying which copy, its revision and its size.
    pub summary: String,
    /// Why a pushed copy on the phone was not read: no newer than the built-in one, or not one this
    /// build can read. `None` when none was passed over.
    pub passed_over: Option<String>,
}

/// One finding a search found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearHit {
    pub finding_id: String,
    pub kind: GearKind,
    /// `Titleist T150 (2023)`, or with no year where none was established.
    pub title: String,
    /// What tells two hits apart: the clubs a set sells, a bag's type, a ball's build, and how many
    /// variants. `None` when the finding says none of these.
    pub detail: Option<String>,
}

/// One variant a finding is sold in: a loft, a set's loft spec, a colourway or a colour (C22).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearVariantView {
    /// What a choice names the variant by.
    pub id: String,
    /// The maker's words, `10.5°` or `Navy/Grey`.
    pub name: String,
    /// The clubs the set sells in this variant, in bag order and `ClubId`'s spelling. Empty for a bag
    /// or a ball.
    pub clubs: Vec<String>,
}

/// One finding, as the picker needs it to choose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearFindingView {
    pub finding_id: String,
    pub kind: GearKind,
    /// As [`GearHit::title`].
    pub title: String,
    pub make: String,
    pub model: String,
    /// `None` is a year nobody established, never 0.
    pub model_year: Option<i64>,
    /// The clubs the set sells with no variant chosen, in bag order. Empty for a bag or a ball, and
    /// for a set sold only in variants (a driver in three lofts).
    pub clubs: Vec<String>,
    /// Every variant, in the finding's order.
    pub variants: Vec<GearVariantView>,
}

/// One thing chosen: a finding, and the variant of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenView {
    pub finding_id: String,
    pub variant: Option<String>,
    /// As [`GearHit::title`]. A finding the database read does not hold is named by its id, saying so.
    pub title: String,
    /// The variant's name, or `None` for the finding's base.
    pub variant_name: Option<String>,
}

/// One club in the bag and what it was chosen from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenClub {
    /// `ClubId`'s spelling.
    pub club: String,
    /// `None` for a club declared by hand (setup's slot and loft), chosen from no finding.
    pub chosen: Option<ChosenView>,
}

/// A choice that retired the club in a slot asks whether the new one is that same club.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SameClubQuestion {
    /// `ClubId`'s spelling.
    pub club: String,
    /// When the earlier entry was declared, RFC 3339: what [`confirm_same_club`] is handed back.
    pub earlier: String,
    pub question: String,
    /// What a yes does, and what a no does, for under the question.
    pub explanation: String,
    pub yes: String,
    pub no: String,
}

/// What one golfer has chosen: the bag carried, the ball in play, and each club in the bag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearChoices {
    pub player_id: String,
    pub bag: Option<ChosenView>,
    pub ball: Option<ChosenView>,
    /// Every club in the bag, in bag order, chosen or not.
    pub clubs: Vec<ChosenClub>,
    /// One question per club the call just retired, in bag order. Empty but on a choice's answer.
    pub ask: Vec<SameClubQuestion>,
}

/// The database the phone reads: the copy pushed from the lab if it is newer and reads, else the
/// one built into the app.
pub fn gear_database(root: String) -> Result<GearDatabaseView, String> {
    gear::database_view(&root)
}

/// The findings of one kind whose make, model, year or variant names hold every word of `query`, in
/// any case, by make, model and newest year. An empty query lists the kind.
pub fn gear_search(root: String, kind: GearKind, query: String) -> Result<Vec<GearHit>, String> {
    gear::search(&root, kind, &query)
}

/// One finding, refused if the database holds no such id.
pub fn gear_finding(root: String, finding_id: String) -> Result<GearFindingView, String> {
    gear::finding_view(&root, &finding_id)
}

/// What the golfer has chosen, with no question.
pub fn gear_choices(root: String, player_id: String) -> Result<GearChoices, String> {
    gear::choices_now(&root, &player_id)
}

/// Choose the bag carried and its colourway (`None` for the base look). Another bag replaces it,
/// since a bag credits no shot.
pub fn choose_bag(
    root: String,
    player_id: String,
    finding_id: String,
    variant: Option<String>,
    now: String,
) -> Result<GearChoices, String> {
    gear::choose_bag(&root, &player_id, &finding_id, variant.as_deref(), &now)
}

/// Choose several clubs of one set at once, each as [`choose_club`] does. Every club is checked
/// against the set before anything is written, so a club the set does not sell writes nothing.
pub fn choose_set(
    root: String,
    player_id: String,
    finding_id: String,
    variant: Option<String>,
    clubs: Vec<String>,
    now: String,
) -> Result<GearChoices, String> {
    gear::choose_clubs(
        &root,
        &player_id,
        &finding_id,
        variant.as_deref(),
        &clubs,
        &now,
    )
}

/// Choose one club of a set for its slot. The same club again writes nothing, and a different one
/// retires the club there and asks whether it is the same club ([`GearChoices::ask`]).
pub fn choose_club(
    root: String,
    player_id: String,
    club: String,
    finding_id: String,
    variant: Option<String>,
    now: String,
) -> Result<GearChoices, String> {
    gear::choose_clubs(
        &root,
        &player_id,
        &finding_id,
        variant.as_deref(),
        &[club],
        &now,
    )
}

/// Put a ball in play from `now`. The ball in play, if another, ends at that instant.
pub fn choose_ball(
    root: String,
    player_id: String,
    finding_id: String,
    variant: Option<String>,
    now: String,
) -> Result<GearChoices, String> {
    gear::choose_ball(&root, &player_id, &finding_id, variant.as_deref(), &now)
}

/// The golfer's yes to a [`SameClubQuestion`]: the club now in the slot is the one declared at
/// `earlier`, so the two are one club with one history. Refused for a club typed by hand, which has
/// no link to say it with.
pub fn confirm_same_club(
    root: String,
    player_id: String,
    club: String,
    earlier: String,
    now: String,
) -> Result<GearChoices, String> {
    gear::confirm_same_club(&root, &player_id, &club, &earlier, &now)
}

/// What a golfer asks the lab to find (D6), as they typed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearAsk {
    /// The data root, `<Documents>/processed/` on the phone.
    pub root: String,
    pub player_id: String,
    pub kind: GearKind,
    /// The maker, as typed. Empty when the golfer does not know it.
    pub make: String,
    /// The model, as typed. Empty when the golfer does not know it.
    pub model: String,
    /// `None` when the golfer did not say.
    pub model_year: Option<i64>,
    /// Anything else they said: what is printed on it, where it came from.
    pub notes: String,
    /// A photo of it, a path passed unparsed. It is copied beside the request, never moved.
    pub photo: Option<String>,
    /// RFC 3339 with an offset.
    pub now: String,
}

/// One request a golfer made, as the phone shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearRequestView {
    /// The id the request is kept and answered by, at the lab too.
    pub request_id: String,
    pub kind: GearKind,
    /// What was asked, in the golfer's words, `Titleist T150 (2023)`, or what it was asked from when
    /// they named no maker or model, `A club set, from your photo`.
    pub title: String,
    pub notes: String,
    /// The photo kept with the request, a path for showing it. `None` when it came with none.
    pub photo: Option<String>,
    /// When it was asked, RFC 3339, as kept.
    pub requested_at: String,
    /// One line for under the title: that it waits for the lab, or what the database now holds.
    pub status: String,
    /// The findings the database the phone reads holds for it, to open from the request. Empty
    /// while it waits.
    pub found: Vec<GearHit>,
}

/// Ask the lab to find a club set, a bag or a ball the database does not hold. Refused, and nothing
/// kept, when it asks for nothing (no maker, model or words, and no photo), or when the photo's
/// name has no extension to keep it by.
pub fn request_gear(ask: GearAsk) -> Result<GearRequestView, String> {
    gear::request(&ask)
}

/// Every request this golfer made, the newest first, each with what the database now holds for it.
pub fn gear_requests(root: String, player_id: String) -> Result<Vec<GearRequestView>, String> {
    gear::requests_of(&root, &player_id)
}
