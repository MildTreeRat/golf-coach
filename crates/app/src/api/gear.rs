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
//! **The bag is drawn** (D1, D7, D14, since M45 P24): [`bag_scene`] answers every mesh of the bag
//! with its clubs standing in it, the ball in its pocket, the same clubs fanned out in a row, and
//! the past-clubs shelf, each mesh a `.gmesh` file already in the cache when the answer arrives, so
//! Swift reads files and decides nothing. `crate::bag_scene`'s module doc says what is drawn from
//! what and why the shelf has a frame of its own.
//!
//! **A club opens its own view** (D8, since M45 P25): [`club_view_specs`] is its left drawer, every
//! value the club's specification and its finding state, each with where it came from, and none for
//! a blank (the plan's rule 6). It takes the key the bag screen handed out, so the drawer is the
//! club the bag draws, and says in one line when the drawing used a typical loft, lie or length
//! (C21). `crate::club_specs`' module doc says which values are rows and what each is cited to.
//!
//! **And its right drawer** (D9, since M45 P26): [`club_view_stats`] is the golfer's own numbers
//! with that one physical club, cut to its stint so a club swapped out keeps its own, in four
//! sections, each the view the drill tabs or the Profile tab already build, and each `None` when
//! its data is incomplete (C9). `crate::club_stats`' module doc says what each section is cut to.
//!
//! **Its face shows the strikes** (C10, D10, since M45 P27): [`face_map`] places that club's tape
//! strikes on its drawn face and paints them, as dots and as a heat map, into two images over the
//! face's UVs, offered exactly when the right drawer's impact section is. `crate::face_map`'s module
//! doc says where a strike lands and how each image is laid out.
//!
//! **And a ball opens its own view** (D13, since M45 P27): [`ball_view`] is the ball's
//! specification and look, each value with its source, and the launch numbers of every physical
//! club that hit it while it was in play. `crate::ball_view`'s module doc says what is cut to what.
//!
//! **And a club's head can be scanned** (D3, C14, since M45 P36): [`begin_scan`] mints a scan's id
//! and makes the empty folder its capture images go to, Swift's capture writes the images and the
//! model where the answer says, and [`keep_scan`] records the scan in the gear file only once both
//! are there. [`import_scan`] keeps a USDZ the golfer picked in Files, which came with no images, and
//! [`club_scans`] lists what one club holds. `crate::scan`'s module doc says why the files come
//! before the record, and what is checked of a model.
//!
//! **And a scan is fitted onto the drawn shaft** (C15, since M45 P37): [`fit_scan`] is the automatic
//! fit, worked from the box Swift measured round the scan, [`nudge_scan`] the golfer's three turns
//! and a slide, each kept as it is made, and [`draw_scan`] draws a fitted scan in place of the
//! drawn head, or with none puts the drawn head back, deleting no scan. [`scan_fit`] is the fit
//! screen's answer. `gear::fit`'s module doc says how a fit is worked, and `crate::scan`'s which
//! entry a scan is drawn for.
//!
//! Every sentence and title here is Rust's (rule 8), and every id and time crosses as text Dart
//! passes back unparsed (rule 9).

use super::setup::Handedness;
use crate::api::drill::ProgressView;
use crate::api::powder::PowderProgressView;
use crate::api::profile::{BlendView, FindingView, NumberRow, TopicView};
use crate::{
    bag_scene as scene, ball_view as ball, club_specs, club_stats, face_map as face, gear, scan,
};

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

/// How a drawn surface is finished, as `contracts::gear::Finish` spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GearFinish {
    Chrome,
    Satin,
    Black,
    Raw,
}

/// One material of a node's mesh and what it is drawn in.
#[derive(Debug, Clone, PartialEq)]
pub struct GearPaintView {
    /// The material's name, as the `.gmesh` file's groups name it.
    pub material: String,
    /// sRGB red, green and blue, each 0 to 255, where the finding gives a colour. `None` is Swift's
    /// default for the material (P29), never black.
    pub rgb: Option<Vec<i64>>,
    /// `None` is Swift's default for the material.
    pub finish: Option<GearFinish>,
}

/// The words for one lettering region of a node's mesh (C4), which Swift draws with CoreText. A
/// region with no words has none, and its plate is drawn plain.
#[derive(Debug, Clone, PartialEq)]
pub struct GearWordsView {
    /// The mesh group the words are drawn on.
    pub group: String,
    pub text: String,
    /// As [`GearPaintView::rgb`].
    pub rgb: Option<Vec<i64>>,
    /// The region in that group's UVs, `[u, v]`: the words run along `u` and stand up along `v`.
    pub uv_min: Vec<f64>,
    pub uv_max: Vec<f64>,
    /// The region's size on the part, along `u` and along `v`, so the words keep their shape.
    pub width_mm: f64,
    pub height_mm: f64,
}

/// One drawn thing: a mesh file, what it is drawn in, and where it stands in each state.
///
/// A placement is a 4×4 matrix of 16 numbers **row by row**, the translation in the fourth column,
/// in millimetres, from the node's frame to the state's (Swift's `simd_float4x4` is built from
/// columns, so it takes the transpose, and the root takes the 0.001 scale each file's unit says). A
/// state a node has no placement in is one it is hidden in. `in_bag` and `fanned` share the bag's
/// frame; `shelved` is the shelf's own (`crate::bag_scene`'s module doc).
#[derive(Debug, Clone, PartialEq)]
pub struct GearNodeView {
    /// What a tap's hit-test answers (C3), unique in the answer.
    pub name: String,
    /// The `.gmesh` file, written before the answer: a path Swift reads, passed unparsed.
    pub gmesh: String,
    pub paints: Vec<GearPaintView>,
    pub words: Vec<GearWordsView>,
    /// With the clubs in the bag. `None` for a shelf node, and for a club the bag does not hold.
    pub in_bag: Option<Vec<f64>>,
    /// With the clubs fanned out in a row in front of the bag (D7). `None` for a shelf node.
    pub fanned: Option<Vec<f64>>,
    /// On the past-clubs shelf (D14). `None` but for a shelf node.
    pub shelved: Option<Vec<f64>>,
    /// The golfer's scan, drawn in place of this head (C15). `None` for every node but the head of
    /// a club whose fitted scan the golfer chose to draw. Swift draws [`GearNodeView::gmesh`] when
    /// the scan will not load. [M45 P37]
    pub scan: Option<GearScanView>,
}

/// A scanned head, as Swift draws it over a head node (C15). [M45 P37]
#[derive(Debug, Clone, PartialEq)]
pub struct GearScanView {
    /// The model, a path Swift reads, passed unparsed.
    pub usdz: String,
    /// From the scan's own units, as RealityKit reads the file, to the head node's frame: 16
    /// numbers row by row, millimetres, as a placement is, with the scale in the first three
    /// columns. Set inside the node, so it stands on the head wherever the node's placement puts
    /// it. `None` for a scan not fitted yet, which Swift reads and measures and does not show.
    pub fit: Option<Vec<f64>>,
}

/// One club the bag screen shows, in the bag or on the shelf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneClubView {
    /// `ClubId`'s spelling.
    pub club: String,
    /// When the bag entry that stands for this club was declared, RFC 3339: what the club's own
    /// view is opened with, handed back unparsed.
    pub recorded_at: String,
    /// What it was chosen as, `Titleist T150 (2023)`, or what it was typed in as.
    pub title: String,
    /// `In the bag since 2026-11-04`, or for a club on the shelf `In the bag 2026-01-04 to
    /// 2026-11-04`.
    pub dates: String,
    /// Its two nodes, `None` when it is not drawn.
    pub head_node: Option<String>,
    pub shaft_node: Option<String>,
    /// One line when it is not drawn and why, or when it stands only in the row.
    pub note: Option<String>,
    /// One line when its head is drawn from the golfer's scan (C15): which scan, and that the
    /// strikes are painted on the drawn head only. [M45 P37]
    pub scan: Option<String>,
}

/// The bag carried, or a ball, as the bag screen names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneGearView {
    /// `PING Hoofer 14, Navy/Grey`, or `No bag chosen`.
    pub title: String,
    /// For a ball, when it went into play, RFC 3339: what the ball's own view is opened with,
    /// handed back unparsed. `None` for the bag, and for a ball not chosen.
    pub from: Option<String>,
    /// For a ball, `In play since 2026-11-04` or `Played 2026-01-04 to 2026-11-04`. `None` for the
    /// bag, and for a ball not chosen.
    pub dates: Option<String>,
    /// Its node, `None` when it is not drawn.
    pub node: Option<String>,
    /// One line when something plain is drawn in its place, or when it is not drawn and why.
    pub note: Option<String>,
}

/// The bag screen's scene (D1, D7, D14): every mesh, and what each one is.
#[derive(Debug, Clone, PartialEq)]
pub struct BagSceneView {
    pub player_id: String,
    /// Which hand the clubs are drawn for. Right when the gear file does not say (M45 P45b).
    pub handedness: Handedness,
    /// `Clubs drawn right-handed` or `Clubs drawn left-handed`, the bag screen's control.
    pub hand_line: String,
    /// The bag, the ball, each club's head and shaft in bag order, then the shelf's clubs and balls.
    pub nodes: Vec<GearNodeView>,
    pub bag: SceneGearView,
    /// The ball in play.
    pub ball: SceneGearView,
    /// Every club in the bag, in bag order, drawn or not.
    pub clubs: Vec<SceneClubView>,
    /// The past-clubs shelf: every club that has left the bag, in bag order and the oldest first
    /// within a slot. A club the golfer said is the one now in the bag is not on it.
    pub shelf_clubs: Vec<SceneClubView>,
    /// Then every ball no longer in play, the oldest first.
    pub shelf_balls: Vec<SceneGearView>,
}

/// The golfer's bag drawn: each mesh made, or found already made, in the cache under the data root
/// (C18), so a second call writes no file. Reads the bag, the gear file and the database, and
/// writes nothing else.
pub fn bag_scene(root: String, player_id: String) -> Result<BagSceneView, String> {
    scene::view(&root, &player_id)
}

/// Draw this golfer's clubs for `handedness` (M45 P45b). Right is the mesh as built, left is that
/// mesh mirrored, and the next [`bag_scene`] draws it. A file that does not exist yet is written
/// only when the hand is left, since right is what a missing file already means.
pub fn set_club_hand(
    root: String,
    player_id: String,
    handedness: Handedness,
    now: String,
) -> Result<(), String> {
    gear::set_handedness(&root, &player_id, handedness, &now)
}

/// One value a club's specification or look states, as the left drawer shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecRowView {
    /// The contract's name for the field, `loft_deg` or `head_colours`, unique in the drawer.
    pub field: String,
    /// `Loft`, `Flex`, as the drawer labels it.
    pub label: String,
    /// The whole of what is shown, unit and all: `32°`, `37 in`, `Stiff`, `Yes`.
    pub display: String,
    /// The unit `display` states the value in, `°`, `mm`, `in` or `g`, for a screen that sets units
    /// apart. `None` for a word, a count or a ratio.
    pub unit: Option<String>,
    /// For a colour field, each colour's sRGB red, green and blue, 0 to 255, the main one first, for
    /// swatches beside `display`'s `#rrggbb`. Empty for every other field.
    pub swatches: Vec<Vec<i64>>,
    /// Where the value came from, in one line: the page that said it, and how many more did, or for
    /// a value no finding now says, how the bag's entry was made, `Typed in on 2026-11-04`.
    pub source: String,
}

/// One heading of the left drawer and its rows. A heading with no row is not given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecSectionView {
    /// `Head`, `Shaft`, `Look`.
    pub title: String,
    pub rows: Vec<SpecRowView>,
}

/// The club view's left drawer (D8): the club's specification, and its look where it was chosen
/// from a finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClubSpecsView {
    /// `ClubId`'s spelling.
    pub club: String,
    /// The entry that stands for the club, RFC 3339, as [`SceneClubView::recorded_at`] says: the one
    /// asked for, or the club's in-bag entry when an earlier one the golfer joined to it was asked.
    pub recorded_at: String,
    /// What it was chosen as, `Titleist T150 (2023)`, or typed in as, as the bag screen titles it:
    /// the club's make, model, year and variant, which are not rows.
    pub title: String,
    /// `Model`, `Head`, `Shaft`, `Assembly`, `Performance` and `Look`, in that order, each only where
    /// it has a row. Empty for a club whose spec and finding state nothing.
    pub sections: Vec<SpecSectionView>,
    /// The one line under the club about its drawing: that it was drawn with a typical loft, lie or
    /// length its spec does not give, and which (C21), or that it is not drawn and why. `None` when it
    /// is drawn from its own numbers.
    pub drawing_note: Option<String>,
}

/// One club's left drawer, opened with the [`SceneClubView`]'s `club` and `recorded_at` the bag
/// screen handed out, in the bag or on the shelf. Refused when the golfer's bag holds no such
/// entry. Reads the bag, the gear file and the database, and writes nothing.
pub fn club_view_specs(
    root: String,
    player_id: String,
    club: String,
    recorded_at: String,
) -> Result<ClubSpecsView, String> {
    club_specs::view(&root, &player_id, &club, &recorded_at)
}

/// The launch-monitor numbers of one club's shots, D9's third section: the Profile tab's rows for a
/// club, over this club's shots alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClubNumbersView {
    /// Tracked shot photos of this club, as [`crate::api::profile::ClubView::n_shots`].
    pub n_shots: i64,
    /// `n_shots` in words.
    pub shots: String,
    /// Every number its shots print, the Profile tab's rows: at least one has its spread shown,
    /// and a row whose spread waits says so in its own words, as it does on that tab.
    pub numbers: Vec<NumberRow>,
}

/// One club's grades and list, D9's fourth section: the Profile tab's for a club, over this club's
/// shots alone. At least one topic carries a percentage, or the list names something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClubGradesView {
    /// What a grade is and what it leaves out, the Profile tab's head.
    pub preamble: String,
    pub n_shots: i64,
    pub shots: String,
    /// As [`crate::api::profile::ClubView`]'s fields of the same names.
    pub topics: Vec<TopicView>,
    pub no_topics: Option<String>,
    pub blend: Option<BlendView>,
    pub strengths: Vec<FindingView>,
    pub weaknesses: Vec<FindingView>,
    pub nothing_listed: Option<String>,
}

/// The club view's right drawer (D8, D9): the golfer's own numbers with one physical club, each
/// section `None` when its data is incomplete (C9), so a section is never drawn half empty. All four
/// `None` is a drawer not offered.
#[derive(Debug, Clone, PartialEq)]
pub struct ClubStatsView {
    /// `ClubId`'s spelling.
    pub club: String,
    /// The entry that stands for the club, RFC 3339, as [`ClubSpecsView::recorded_at`] says.
    pub recorded_at: String,
    /// Where on the face, the impact drill's view of this club's strikes. Present once its pattern
    /// is, from its tenth strike placed on the label and aimed at centre.
    pub impact: Option<ProgressView>,
    /// Where the club met the ground, the low-point drill's view of this club's strikes. Present
    /// once a baseline or block of this club's own is judged, which sets its window.
    pub low_point: Option<PowderProgressView>,
    /// Present once one number's spread is shown.
    pub numbers: Option<ClubNumbersView>,
    /// Present once one topic is graded or the list names something.
    pub grades: Option<ClubGradesView>,
}

/// One club's right drawer, opened with the [`SceneClubView`]'s `club` and `recorded_at` the bag
/// screen handed out, in the bag or on the shelf: only what that physical club hit, so a 7 iron
/// swapped out keeps its numbers and the new one starts with none (D12). Refused when the golfer's
/// bag holds no such entry, or when a drill's record on this phone cannot be read, which is never
/// shown as no data. Reads the bag, the gear file, the shots and both drills, and writes nothing.
pub fn club_view_stats(
    root: String,
    player_id: String,
    club: String,
    recorded_at: String,
) -> Result<ClubStatsView, String> {
    club_stats::view(&root, &player_id, &club, &recorded_at)
}

/// One strike on the face map, where it lands on the drawn face.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceDotView {
    /// Its number, as its dot and its row in the impact section carry it: by when its photo was
    /// taken, from 1.
    pub number: i64,
    /// Where it lands in the face group's UVs, `[u, v]`, `u` toe to heel and `v` up the face. Outside
    /// 0 to 1 when it landed off the face's box.
    pub uv: Vec<f64>,
    /// Where it lands on the face's plane, `[x, y, z]` in millimetres, in the head's own frame (its
    /// `.gmesh`'s, the club's address frame), for a marker drawn in 3D.
    pub at_mm: Vec<f64>,
    /// False when it landed off the face's box, so neither image paints it.
    pub on_face: bool,
}

/// One image painted over the face group's UVs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaceImageView {
    pub width: i64,
    pub height: i64,
    /// `width × height × 4` bytes, red, green, blue and alpha, straight (not premultiplied) alpha,
    /// transparent where nothing is painted. **Row 0 is the face's top edge** (`v = 1`), and each row
    /// runs toe (`u = 0`) to heel, so the image looks as the face does from in front.
    pub rgba: Vec<u8>,
}

/// The club view's face map (C10, D10): the club's tape strikes on its drawn face. Offered exactly
/// when [`ClubStatsView::impact`] is, so the toggle and the drawer agree.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceMapView {
    /// `ClubId`'s spelling.
    pub club: String,
    /// The entry that stands for the club, RFC 3339, as [`ClubSpecsView::recorded_at`] says.
    pub recorded_at: String,
    /// The head mesh's group the images are painted over, `face`, named alike on every head.
    pub group: String,
    /// The face's UV box on the head, millimetres along `u` and along `v`, which both images span.
    pub width_mm: f64,
    pub height_mm: f64,
    /// C10's face frame in the head's own frame: 16 numbers row by row, the translation in the
    /// fourth column, in millimetres, as [`GearNodeView`]'s placements are. Its `x` runs toe to
    /// heel, `y` up the face and `z` out of it.
    pub frame: Vec<f64>,
    /// Every strike with a position, the earliest first.
    pub dots: Vec<FaceDotView>,
    /// The dots painted, the latest on top, in the drill tab's dot colours.
    pub dots_image: FaceImageView,
    /// The heat map painted in the drill tab's ramp, `None` while the impact section's heat map is
    /// withheld.
    pub heat_image: Option<FaceImageView>,
    /// What the heat map still needs, the impact section's own sentence. `None` once it is painted.
    pub heat_map_needs: Option<String>,
    /// One line when strikes landed off the drawn face, saying how many are not painted. `None`
    /// when every one is on it.
    pub off_face: Option<String>,
}

/// One club's face map, opened with the [`SceneClubView`]'s `club` and `recorded_at` the bag screen
/// handed out: that physical club's tape strikes on its drawn face. `None` when the toggle is not
/// offered: no impact section (C9's impact rule), no label fits the club, or the club is not drawn,
/// which its left drawer says. Refused as [`club_view_stats`] refuses. Reads the bag, the gear file,
/// the database and the impact drill, and writes nothing.
pub fn face_map(
    root: String,
    player_id: String,
    club: String,
    recorded_at: String,
) -> Result<Option<FaceMapView>, String> {
    face::view(&root, &player_id, &club, &recorded_at)
}

/// One physical club's launch numbers with one ball.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BallClubView {
    /// `ClubId`'s spelling.
    pub club: String,
    /// The entry that stands for the club, RFC 3339: the key its own view is opened with, as
    /// [`SceneClubView::recorded_at`].
    pub recorded_at: String,
    /// What it was chosen or typed in as, as the bag screen titles it.
    pub title: String,
    /// The Profile tab's rows over the shots this club hit with this ball, at least one with its
    /// spread shown.
    pub numbers: ClubNumbersView,
}

/// The ball view (D13): a ball's specification and look, and the golfer's launch numbers with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BallView {
    /// When this spell of play began, RFC 3339, as [`SceneGearView::from`] handed it out.
    pub from: String,
    /// `Titleist Pro V1 (2025), White`, as the bag screen titles the ball.
    pub title: String,
    /// `In play since 2026-11-04`, or `Played 2026-01-04 to 2026-11-04`.
    pub dates: String,
    /// `Ball` and `Look`, each only where it has a row, as the left drawer's sections. Empty for a
    /// finding the database read does not hold.
    pub sections: Vec<SpecSectionView>,
    /// The one line about its drawing: drawn with a typical dimple count, not drawn and why, or a
    /// plain ball drawn in its place. `None` when it is drawn from its own spec.
    pub drawing_note: Option<String>,
    /// Each physical club with a spread shown over the shots it hit with this ball, in bag order and
    /// each slot's oldest first. Empty when none has.
    pub clubs: Vec<BallClubView>,
}

/// One ball's view, opened with the `from` the bag screen handed out for it, in play or on the
/// shelf: only the shots hit in that spell of play. Refused when the golfer put no ball in play
/// then. Reads the gear file, the bag, the database and the shots, and writes nothing.
pub fn ball_view(root: String, player_id: String, from: String) -> Result<BallView, String> {
    ball::view(&root, &player_id, &from)
}

/// One scan of a club's head, as the scan screen lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanView {
    /// The id it is kept and fitted by.
    pub scan_id: String,
    /// The model, a path Swift reads, passed unparsed.
    pub usdz: String,
    /// When it was captured, or imported, RFC 3339, as kept.
    pub captured_at: String,
    /// How many capture images are kept with it on this phone. 0 for a model imported from Files,
    /// which came with none.
    pub images: i64,
    /// Placed on the drawn shaft (C15), which a scan must be before it can be drawn.
    pub fitted: bool,
    /// Drawn in place of the head Rust generates.
    pub drawn: bool,
    /// `Scanned on 2026-11-25 at 19:40, 212 photos kept`, or `Imported on 2026-11-25 at 19:40`.
    pub title: String,
    /// One line for under the title: whether it is fitted, and which head is drawn.
    pub status: String,
}

/// One club's scans, the scan screen's list (D3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClubScansView {
    /// `ClubId`'s spelling.
    pub club: String,
    /// The entry that stands for the club, RFC 3339, as [`ClubSpecsView::recorded_at`] says: the key
    /// each scan is kept under.
    pub recorded_at: String,
    /// What a scan is and what is kept of it, for the top of the screen.
    pub about: String,
    /// Every scan of this club, the newest first.
    pub scans: Vec<ScanView>,
    /// The one line shown in the list's place when there is none.
    pub none: Option<String>,
}

/// Where one capture writes, answered before it starts (C14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanSlotView {
    /// What [`keep_scan`] is handed back.
    pub scan_id: String,
    /// The folder every capture image goes to, made and empty, a path passed unparsed.
    pub images_dir: String,
    /// Where the model is written, its folder made, a path passed unparsed.
    pub usdz: String,
    /// When the capture began, RFC 3339, the `now` it was begun with: what [`keep_scan`] is handed
    /// back as the scan's time.
    pub captured_at: String,
}

/// One club's scans, opened with the [`SceneClubView`]'s `club` and `recorded_at` the bag screen
/// handed out, in the bag or on the shelf. Refused when the golfer's bag holds no such entry. Reads
/// the bag and the gear file, and writes nothing.
pub fn club_scans(
    root: String,
    player_id: String,
    club: String,
    recorded_at: String,
) -> Result<ClubScansView, String> {
    scan::club_scans(&root, &player_id, &club, &recorded_at)
}

/// Begin a capture of one club's head: its scan's id, and the folders its images and its model are
/// written to, the images' made empty. Records nothing, so a capture cancelled or cut off leaves
/// files no scan names, never a scan naming no file. Refused as [`club_scans`] is.
pub fn begin_scan(
    root: String,
    player_id: String,
    club: String,
    recorded_at: String,
    now: String,
) -> Result<ScanSlotView, String> {
    scan::begin(&root, &player_id, &club, &recorded_at, &now)
}

/// Keep a capture [`begin_scan`] began, once Swift has written its images and its model: the scan
/// recorded in the gear file, not fitted, so the drawn head is still drawn (C15). Refused, and
/// nothing recorded, when the model is missing or is not a USDZ, or no image is in its folder.
/// Answers the club's scans, this one first.
pub fn keep_scan(
    root: String,
    player_id: String,
    club: String,
    recorded_at: String,
    scan_id: String,
    captured_at: String,
    now: String,
) -> Result<ClubScansView, String> {
    scan::keep(
        &root,
        &player_id,
        &club,
        &recorded_at,
        &scan_id,
        &captured_at,
        &now,
    )
}

/// Keep a USDZ the golfer picked (C14's "Import a scan (USDZ)"), a path passed unparsed: copied
/// under the data root, never moved, and recorded as a scan with no images, not fitted. Refused, and
/// nothing kept, when the file is not a USDZ. Answers the club's scans, this one first.
pub fn import_scan(
    root: String,
    player_id: String,
    club: String,
    recorded_at: String,
    usdz: String,
    now: String,
) -> Result<ClubScansView, String> {
    scan::import(&root, &player_id, &club, &recorded_at, &usdz, &now)
}

/// Which of the golfer's moves a nudge is (C15's three rotations and a slide). [M45 P37]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanNudge {
    /// A turn about the vertical through the face's centre, positive opening the face.
    FaceAngle,
    /// A turn about the line heel to toe, positive adding loft.
    Loft,
    /// A turn about the line out of the face, positive lifting the toe (more upright).
    Lie,
    /// Along the shaft's axis, positive up it.
    Slide,
}

/// One button of a nudge control: what [`nudge_scan`] is handed back, unparsed, when it is tapped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanStepView {
    pub nudge: ScanNudge,
    /// Whole degrees for a turn, whole millimetres for the slide, in [`ScanNudge`]'s positive
    /// sense.
    pub by: i64,
    /// `Open 2°`, `More 1°`, `Up 5 mm`.
    pub label: String,
}

/// One of the four controls, in the order the fit screen lays them out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanControlView {
    /// `Face angle`, `Loft`, `Lie`, `Along the shaft`.
    pub name: String,
    /// Its buttons, left to right: the other way first, the big step outside the small.
    pub steps: Vec<ScanStepView>,
}

/// One scan on its fit screen (C15). [M45 P37]
#[derive(Debug, Clone, PartialEq)]
pub struct ScanFitView {
    /// `ClubId`'s spelling.
    pub club: String,
    /// The entry that stands for the club, as [`ClubScansView::recorded_at`].
    pub recorded_at: String,
    /// The scan, as the scan screen lists it, its status saying whether it is fitted and drawn.
    pub scan: ScanView,
    /// The scan as the club's head node draws it, the fit set: laid over the head node of the
    /// club's own view.
    pub model: GearScanView,
    /// What the automatic fit did and what the controls are for, for under the club.
    pub how: String,
    /// The nudges, offered once the scan is fitted. Empty before.
    pub controls: Vec<ScanControlView>,
}

/// One scan's fit screen, opened with the [`SceneClubView`]'s `club` and `recorded_at` and a
/// [`ScanView::scan_id`] of that club's. Refused when the bag holds no such entry, or the club no
/// such scan. Reads the bag, the gear file and the database, and writes nothing.
pub fn scan_fit(
    root: String,
    player_id: String,
    club: String,
    recorded_at: String,
    scan_id: String,
) -> Result<ScanFitView, String> {
    scan::fit_view_of(&root, &player_id, &club, &recorded_at, &scan_id)
}

/// The automatic fit (C15), worked from `bounds`, the box Swift measured round the scan's
/// vertices in the units it read the file in, low corner then high, six numbers: as long heel to
/// toe as the drawn head, top up, and centred where the drawn head is. Kept in the gear file, in
/// place of any fit the scan had, so "fit it again" is this call too. Refused, and nothing kept,
/// for a box with no size.
pub fn fit_scan(
    root: String,
    player_id: String,
    club: String,
    recorded_at: String,
    scan_id: String,
    bounds: Vec<f64>,
    now: String,
) -> Result<ScanFitView, String> {
    scan::fit_automatically(
        &root,
        &player_id,
        &club,
        &recorded_at,
        &scan_id,
        &bounds,
        &now,
    )
}

/// One of the golfer's nudges composed into a fitted scan's fit and kept: `step` is one of
/// [`ScanFitView::controls`]' buttons, handed back as it came. Refused for a scan not fitted yet.
pub fn nudge_scan(
    root: String,
    player_id: String,
    club: String,
    recorded_at: String,
    scan_id: String,
    step: ScanStepView,
    now: String,
) -> Result<ScanFitView, String> {
    scan::nudge(
        &root,
        &player_id,
        &club,
        &recorded_at,
        &scan_id,
        &step,
        &now,
    )
}

/// Draw a fitted scan of this club in place of its drawn head, in the bag, the row, the shelf and
/// the club's own view; or with `None` draw the head Rust generates again ("Use the drawn head",
/// C15). No scan is deleted either way. Refused for a scan not fitted, or not this club's. Answers
/// the club's scans.
pub fn draw_scan(
    root: String,
    player_id: String,
    club: String,
    recorded_at: String,
    scan_id: Option<String>,
    now: String,
) -> Result<ClubScansView, String> {
    scan::draw(
        &root,
        &player_id,
        &club,
        &recorded_at,
        scan_id.as_deref(),
        &now,
    )
}
