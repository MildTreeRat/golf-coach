//! The low-point drill by foot powder: one photo of the line in, the strikes it stored and the
//! card's words and geometry out [M44 P10]. Then the golfer's two declarations on a strike that
//! waits: two taps where its divot starts and ends, and "No divot" [M44 P11]. Then the drill's
//! actions, the clubs it runs on, a club's drill opened and the golfer's fresh baseline, and the
//! progress views, a club's and its category's, with the strip diagram they draw [M44 P12]. Then
//! the photo read by `impact::powder`, and the golfer's answer to "Which direction were you hitting
//! in?" [M44 P24]. Then two named windows compared, each side's low-point spread and the change
//! [M55 P10].
//!
//! The shapes Dart sees and one-line calls (the M38 plan's rule 7). `crate::powder` holds what they
//! do, in what order and why, and every word on the card is `feedback::powder_rules`' or
//! `contracts::powder::PowderNotRead`'s (rule 8).
//!
//! # Drawing on the strip (C10, C18)
//!
//! The card is drawn over the photo's **strip**: the band of the photo along the powder line,
//! turned so that the line runs up it and the target is to the right. Every shape is in **one
//! frame, across the strip**: 0 at its left edge and 1 at its right, along the target axis, so a
//! divot, the line and the window are each a place or a span across it. Nothing is placed up or
//! down the strip, because a strike stores only where its divot starts and ends from the line,
//! and a pick is two taps across it (C11), each taken in the same frame. Dart scales a share by the
//! width it draws the strip at, and a tap by the same width back, and works out nothing. A span may
//! run past either edge, a window wider than the strip for one, so the painter clips to it.
//!
//! # Drawing the progress diagram (C18) [M44 P12]
//!
//! A progress view has no photo, so its **strip diagram** is drawn in shapes of the same kinds, a
//! [`StripView`] and a [`StripSpan`] per divot, across a frame of inches rather than of pixels: 0 at
//! the diagram's left edge and 1 at its right, the line upright and the target to the right, as on a
//! strip. The diagram runs from at least `crate::powder::DIAGRAM_BEFORE_IN` before the line to
//! `DIAGRAM_AFTER_IN` after it, widened to hold every divot it draws and the window, so **nothing
//! in a progress view runs past its edge**. Up and down mean nothing in it either: Dart lays the bars
//! out, one a row or over one another, and places each across by Rust's shares alone. One painter can
//! draw the card's strip and the view's diagram.

/// One photo of the powder line and the next ball, decoded by Swift (C14).
#[derive(Debug, Clone, PartialEq)]
pub struct PowderIn {
    /// The data root, `<Documents>/processed/` on the phone.
    pub root: String,
    /// The golfer whose drill this is, a golfer on this phone. **Their hand says nothing** about
    /// which side of the line the target is on: since D21 that is the photo's own, or the golfer's
    /// answer ([`PowderIn::toward`]).
    pub player_id: String,
    /// `ClubId`'s own spelling (`7i`). A club the drill does not offer, the driver or the putter,
    /// is refused (D9).
    pub club: String,
    /// The photo as raw RGBA, 4 bytes a pixel row by row with no header, as Swift wrote it **directly
    /// under `<root>/.app/tmp/`**, and refused anywhere else. Once that holds, the file is Rust's:
    /// it is deleted whatever the answer (C14). The original is Dart's to keep, in
    /// `.app/powder_originals/` (D16).
    pub raw_path: String,
    pub width: i64,
    pub height: i64,
    /// When the photo was taken, RFC 3339 with an offset: Swift's answer.
    pub captured_at: String,
    /// When it was recorded, RFC 3339 with an offset.
    pub now: String,
    /// The golfer's answer to "Which direction were you hitting in?" (D21 step 3): their one tap on
    /// **this photo**, on the target's side of the line [M44 P24]. Only which side of the line the
    /// tap lies on is read from it, and it wins over what the photo shows, as a declaration does.
    /// A tap on the powder itself says no side, and the photo is read as if there were none.
    ///
    /// **Pass it only when recording again the photo a `no_direction` card asked about**, and with
    /// no other: the line's next photos carry the side from it by registration (the plan's P22
    /// finding 9), and a tap made on one photo names a side in that photo's pixels alone. A photo
    /// recorded with it is a new strike, as a retake is, and the one the card stored stays not read.
    pub toward: Option<PhotoTap>,
}

/// A tap on the photo itself, as decoded into [`PowderIn::raw_path`]: `x` from 0 at its left edge
/// to 1 at its right, `y` from 0 at its top to 1 at its bottom, the photo upright as the golfer saw
/// it. [M44 P24]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhotoTap {
    pub x: f64,
    pub y: f64,
}

/// What became of a photo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowderStatus {
    /// One or two strikes stored where the reader placed their divots. Two means a photo was
    /// missed (C6).
    Read,
    /// The golfer's two taps stored the strike: `pick_divot`'s answer.
    Picked,
    /// The golfer said the club took no turf: `declare_no_divot`'s answer.
    NoDivot,
    /// The line and the ball were found, but the new divot could not be told from the old ones.
    /// The strip waits for the golfer to tap where it starts and ends (`pick_divot`), and nothing
    /// is counted until then.
    NeedsPick,
    /// The line and the ball were found, and nothing by the line is new. The strike waits for "No
    /// divot" (`declare_no_divot`) or a retake (C7). **No tap is taken** (`crate::powder`'s doc says
    /// why, unlike the tape's `NoNewMark`).
    NoNewDivot,
    /// Nothing was placed, and `message` says why. The strike is stored, and never counted. On
    /// `no_direction` the card also asks which way the golfer was hitting
    /// ([`PowderOutcome::direction_prompt`]).
    NotRead,
}

/// The answer to one photo: the reading card (C18).
#[derive(Debug, Clone, PartialEq)]
pub struct PowderOutcome {
    pub status: PowderStatus,
    /// The strikes this call stored, in the order they landed: one or two on `Read`, one on
    /// `Picked`, `NoDivot` and `NotRead`, and none while a strike waits.
    pub strikes: Vec<PowderStrikeCard>,
    /// The waiting strike's id, which `pick_divot` and `declare_no_divot` take: on `NeedsPick` and
    /// `NoNewDivot` only.
    pub pending_id: Option<String>,
    /// The strip, a JPEG: the one to tap on `NeedsPick`, and the stored strike's otherwise. `None`
    /// when the photo had no strip to cut: no line, no direction, no ball, or not decoded.
    ///
    /// **A tap is taken across this image**, 0 to 1 from its left edge, as it is drawn: Rust turns
    /// that into inches from the line.
    pub strip_path: Option<String>,
    /// The line, and the window this photo was hit at, across the strip at
    /// [`PowderOutcome::strip_path`] (the module doc). `None` with no strip.
    pub strip: Option<StripView>,
    /// Why nothing was placed: `NotRead`'s and `NoNewDivot`'s sentence.
    pub message: Option<String>,
    /// Whether another photo of this strike could be read: true only on `NotRead` and `NoNewDivot`
    /// when the reason says a retake helps.
    pub retake_helps: bool,
    /// What the golfer is asked over the strip on `NeedsPick`, for `pick_divot`'s two taps: where
    /// the divot starts, then where it ends. Empty on every other status.
    pub tap_prompts: Vec<String>,
    /// The "No divot" button's words on `NoNewDivot`, for `declare_no_divot`, and `None` on every
    /// other status.
    pub no_divot_label: Option<String>,
    /// What the golfer is asked over the photo on a `no_direction` card, for one tap on the target's
    /// side of the line, and `None` on every other card [M44 P24]. The answer is the same photo
    /// recorded again with [`PowderIn::toward`]: Swift decodes the kept original once more.
    pub direction_prompt: Option<String>,
    /// "New line: this strike is the first on it", when a strike this photo stored or holds opened
    /// a line, so that a line taken for new by mistake is seen (C12).
    pub line_note: Option<String>,
    /// That the inches are a guesstimate, **once a card** that shows a divot's inches (the plan's
    /// rule 6), and `None` on a card that shows none.
    pub guesstimate_note: Option<String>,
    /// The club's baseline or block so far, after this call ("Block: 6 of 10, 4 inside").
    pub block_line: String,
    /// The result of the baseline or block this call finished, and the next target, when it
    /// finished one.
    pub block_result: Option<String>,
}

/// One stored strike on the reading card.
#[derive(Debug, Clone, PartialEq)]
pub struct PowderStrikeCard {
    pub strike_id: String,
    /// Where its divot starts and ends ("Divot starts 1.2 in after the line, ends 4.0 in after
    /// it"), with "(picked)" after a tap, or "not read".
    pub divot: String,
    /// Against the window it was hit at ("Inside 2.0 in"). `None` in the baseline, which has no
    /// window, and for a strike not read.
    pub verdict: Option<String>,
    /// "Ball first", or the fat strike's line. `None` for a strike with no divot.
    pub ball_first: Option<String>,
    /// "Low point about 2.6 in after the line (estimated)": always named an estimate (C9). `None`
    /// for a strike with no divot.
    pub low_point: Option<String>,
    /// The divot, from its start to its end, across the strip. `None` with no divot or no strip.
    pub bar: Option<StripSpan>,
    /// The estimated low point across the strip, the dot on [`PowderStrikeCard::bar`]. `None` with
    /// it.
    pub low_point_at: Option<f64>,
}

/// The line and the window across the strip (the module doc).
#[derive(Debug, Clone, PartialEq)]
pub struct StripView {
    /// Where the line runs, a share across the strip from its left edge.
    pub line_at: f64,
    /// The window this photo was hit at, from the line to W inches after it. `None` in the
    /// baseline, which has no window.
    pub window: Option<StripSpan>,
    /// The line's label ("Line").
    pub line_label: String,
    /// The word for the strip's right-hand side, which is the target's ("Target").
    pub target_side: String,
}

/// A span across the strip, each end a share from its left edge (the module doc). `from` is never
/// to the right of `to`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripSpan {
    pub from: f64,
    pub to: f64,
}

/// Read one photo of the powder line, store what it shows, and judge the club's baseline or block
/// when it is full (`crate::powder`'s doc).
///
/// The photo is read by `impact::powder::read_powder` against the line's last strip [M44 P24]. A
/// photo recorded with the golfer's answer ([`PowderIn::toward`]) has its line found twice, once to
/// read the tap's side and once by the reader.
///
/// `Err` is a refusal or a failure, never a photo read as nothing, which is `NotRead`: a time with
/// no offset, a club the drill does not offer, a golfer not on this phone, a tap off the photo, a
/// drill record that cannot be read, or a store that cannot be written.
pub fn record_powder_photo(photo: PowderIn) -> Result<PowderOutcome, String> {
    crate::powder::record(photo)
}

/// The golfer's two taps on a waiting strike's strip (C11): where its divot starts and where it
/// ends, each from 0 to 1 across the image at [`PowderOutcome::strip_path`] from its left edge. The
/// strike is stored as picked, a declaration, and counted.
///
/// Taps in either order make the same divot: its start is the end away from the target, the left
/// one on the strip, so the two are put in that order (`crate::powder`'s doc). Refused, with the
/// strike still waiting, for a tap off the strip, a strike waiting with nothing new
/// (`NoNewDivot`), a strip with no scale to place a tap by, or a club whose stage or window has
/// moved since the photo. Refused too for an id no strike waits under.
pub fn pick_divot(
    root: String,
    pending_id: String,
    start_x: f64,
    end_x: f64,
    now: String,
) -> Result<PowderOutcome, String> {
    crate::powder::pick(&root, &pending_id, start_x, end_x, &now)
}

/// "No divot" for a strike waiting with nothing new by the line (C7, D13): thin, topped or a clean
/// pick. It is stored with no position, counted, and outside every window. Refused for a strike
/// whose new divot was seen (`NeedsPick`), which takes a pick, and for an id no strike waits under.
pub fn declare_no_divot(
    root: String,
    pending_id: String,
    now: String,
) -> Result<PowderOutcome, String> {
    crate::powder::declare(&root, &pending_id, &now)
}

// --- The drill's actions [M44 P12] ------------------------------------------------------------------

/// Where a club is in the powder drill, as `contracts::powder::PowderStage` spells it. Declared here
/// rather than taken from `contracts`, as `api::drill::DrillStage` is, because the codegen binds only
/// what `app::api` holds. Two stages, since the powder drill has no recentring or differential
/// stage (D14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowderStage {
    /// Ten counted strikes hit with no window, which set the club's level.
    Baseline,
    /// Blocks of ten against the club's window, moving in, out or staying.
    Ladder,
}

/// One club of the golfer's bag, as the powder drill's club picker lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct PowderClubView {
    /// `ClubId`'s spelling, which [`start_powder`] takes.
    pub club: String,
    /// The club's category as `ClubCategory` spells it (`mid_iron`), which
    /// [`powder_category_progress`] takes.
    pub category: String,
    /// The category in words ("Mid irons"), the title [`powder_category_progress`] gives it.
    pub category_name: String,
    /// Whether [`start_powder`] opens this club: false for the driver and the putter, which the
    /// drill does not offer (D9) and lists greyed out, so that the picker can say why.
    pub can_start: bool,
    /// Where the club is in the drill, or `None` before its first strike is stored and for a club
    /// the drill does not offer.
    pub stage: Option<PowderStage>,
    /// [`PowderClubView::stage`] in words ("Ladder"), with it.
    pub stage_name: Option<String>,
    /// The line under the club's name: its level ("Level 4 of 6: 2.0 in"), "No level yet: the
    /// baseline sets it", or why the drill does not offer it.
    pub line: String,
}

/// One club's drill as its page shows it, between photos.
#[derive(Debug, Clone, PartialEq)]
pub struct PowderView {
    /// `ClubId`'s spelling.
    pub club: String,
    pub stage: PowderStage,
    /// The stage in words ("Baseline").
    pub stage_name: String,
    /// The club's level ("Level 4 of 6: 2.0 in"), or "No level yet: the baseline sets it". A fresh
    /// baseline keeps the level until its tenth strike sets the next.
    pub level_line: String,
    /// The window the club's next strike is judged against, in words ("Window: the divot starts
    /// between the line and 2.0 in after it"). `None` in the baseline, which is hit with no window,
    /// a fresh baseline included.
    pub window_line: Option<String>,
    /// The baseline or block so far ("Block: 6 of 10, 4 inside"), as the card's after a photo.
    pub block_line: String,
}

/// Every club in the golfer's bag, in bag order, with where each is in the powder drill. The
/// driver and the putter are listed and cannot start (D9). Empty when the golfer has no bag.
///
/// `Err` only when the drill's record on this phone cannot be read, which is never shown as no
/// drill.
pub fn powder_clubs(root: String, player_id: String) -> Result<Vec<PowderClubView>, String> {
    crate::powder::clubs(&root, &player_id)
}

/// Open the club's drill, or resume it where it stands. A club with no drill yet is shown at the
/// start of its baseline, and **nothing is written**: the club's first stored strike starts it
/// (`record_powder_photo`), so opening a club and leaving it leaves no trace.
///
/// Refused for a club the drill does not offer, a golfer not on this phone, or a record that cannot
/// be read.
pub fn start_powder(
    root: String,
    player_id: String,
    club: String,
    now: String,
) -> Result<PowderView, String> {
    crate::powder::start(&root, &player_id, &club, &now)
}

/// The golfer's own restart (C6): the club starts a fresh baseline at the level it has, which the
/// baseline's tenth strike replaces. The block or baseline in progress is abandoned, its strikes
/// stored and never judged, and a strike waiting for the golfer is stored as it stands, so a pick
/// or "No divot" on it afterwards is refused. From the baseline it restarts the baseline. With
/// nothing in progress and the club in its baseline, nothing but a waiting strike is written.
///
/// Refused for a club the drill does not offer, a golfer not on this phone, or a record that cannot
/// be read.
pub fn fresh_powder_baseline(
    root: String,
    player_id: String,
    club: String,
    now: String,
) -> Result<PowderView, String> {
    crate::powder::fresh_baseline(&root, &player_id, &club, &now)
}

// --- The progress views [M44 P12] -------------------------------------------------------------------

/// One divot on the progress diagram (the module doc's frame): a bar from where it started to where
/// it ended, and a dot at its estimated low point.
#[derive(Debug, Clone, PartialEq)]
pub struct PowderBar {
    pub strike_id: String,
    /// The stage it was hit in: a baseline strike was hit with no window, so it can be drawn apart.
    pub stage: PowderStage,
    /// The divot, from its start to its end, across the diagram.
    pub bar: StripSpan,
    /// The estimated low point across the diagram, the divot's middle (C9): the dot on the bar.
    pub low_point_at: f64,
}

/// One judged baseline or block in a club's level history, in words.
#[derive(Debug, Clone, PartialEq)]
pub struct PowderHistoryRow {
    /// The day it was judged, `2026-11-14`, at the phone's offset when it was.
    pub date: String,
    /// The block's stage ("Ladder"), or `None` when the record holds none of its strikes any more: a
    /// line left out ([`PowderProgressView::record_note`]).
    pub stage: Option<String>,
    /// The window before ("2.0 in"), or "no level" before the club's first baseline set one.
    pub from: String,
    /// The window after.
    pub to: String,
}

/// One club in a category's view.
#[derive(Debug, Clone, PartialEq)]
pub struct PowderClubRow {
    /// `ClubId`'s spelling.
    pub club: String,
    /// Its stage in words ("Ladder").
    pub stage_name: String,
    /// Its level line ("Level 4 of 6: 2.0 in"), or "No level yet: the baseline sets it".
    pub level_line: String,
}

/// A club's powder progress, or a category's pooled over its clubs (C18).
///
/// The strip diagram is drawn in the module doc's frame: the line, the club's window as a band
/// after it, and each divot as a bar with a dot at its estimated low point. A strike declared "No
/// divot", or not read, has no place on the line and no bar.
#[derive(Debug, Clone, PartialEq)]
pub struct PowderProgressView {
    /// The club ("7i"), or the category ("Mid irons").
    pub title: String,
    /// The line and the club's window across the diagram, with their labels. Its window is the
    /// club's level's, in a fresh baseline too, as the level line is, and `None` before the club's
    /// first baseline sets a level and for a category, whose clubs each have their own
    /// ([`PowderProgressView::clubs`]).
    pub strip: StripView,
    /// The club's window in words, [`PowderProgressView::strip`]'s band, or `None` with it.
    pub window_line: Option<String>,
    /// The club's level line. `None` for a category.
    pub level_line: Option<String>,
    /// Every divot, read or picked, oldest first.
    pub bars: Vec<PowderBar>,
    /// That the bars' inches are a guesstimate, said once (the plan's rule 6), when any bar is drawn.
    pub guesstimate_note: Option<String>,
    /// What the dots' estimated low point is, when any bar is drawn (C9, rule 6).
    pub estimate_note: Option<String>,
    /// The club's judged baselines and blocks, oldest first. Empty for a category.
    pub history: Vec<PowderHistoryRow>,
    /// A category's clubs with a drill, in bag order. Empty for a club.
    pub clubs: Vec<PowderClubRow>,
    /// Lines of the drill's record that could not be read and are not in this view, or `None`.
    pub record_note: Option<String>,
}

/// One club's progress: its divots on the diagram, its window and level, and its level history. A
/// club with no strikes answers the line alone. **Writes nothing.**
///
/// Refused for a club the drill does not offer, a golfer not on this phone, or a record that cannot
/// be read.
pub fn powder_progress(
    root: String,
    player_id: String,
    club: String,
) -> Result<PowderProgressView, String> {
    crate::powder::club_progress(&root, &player_id, &club)
}

/// [`powder_progress`] inside a named window at `now`, in the phone's `offset_minutes` east of UTC.
/// [M55 P8]
///
/// All time is [`powder_progress`]: no cut. Every other window is `span_for_window`'s closed span, so
/// this call does not invent midnight. A divot is kept when its `captured_at` is inside, whether
/// Record stored it or Improve counted it (C6). The diagram uses only those divots. The window, the
/// level line and the judged history stay the club's current drill, because the ladder still scores
/// the baseline (D7). The window is the caller's, not the saved default: a visit pick does not read
/// `.app/time_window.json`. A time that is not RFC 3339 with an offset is the refusal, as every
/// other `now` is.
pub fn powder_progress_for_window(
    root: String,
    player_id: String,
    club: String,
    window: crate::api::profile::NamedWindow,
    now: String,
    offset_minutes: i64,
) -> Result<PowderProgressView, String> {
    crate::powder::club_progress_for_window(&root, &player_id, &club, window, &now, offset_minutes)
}

/// A category's progress: every club of it with a drill, their divots pooled on one diagram, and
/// each club's level listed. `category` is [`PowderClubView::category`]'s spelling. **Writes
/// nothing.**
///
/// Refused for a category that does not exist or that the drill does not offer, a golfer not on
/// this phone, or a record that cannot be read.
pub fn powder_category_progress(
    root: String,
    player_id: String,
    category: String,
) -> Result<PowderProgressView, String> {
    crate::powder::category_progress(&root, &player_id, &category)
}

/// [`powder_category_progress`] inside a named window at `now`, in the phone's `offset_minutes` east
/// of UTC. [M55 P9]
///
/// All time is [`powder_category_progress`]: no cut. Every other window is `span_for_window`'s closed
/// span, so this call does not invent midnight. A divot is kept when its `captured_at` is inside,
/// whether Record stored it or Improve counted it (C6). The pool and the diagram use only those
/// divots. Each club's level row stays that club's current drill, because the ladder still scores
/// the baseline (D7). The window is the caller's, not the saved default: a visit pick does not read
/// `.app/time_window.json`. A time that is not RFC 3339 with an offset is the refusal, as every
/// other `now` is.
pub fn powder_category_progress_for_window(
    root: String,
    player_id: String,
    category: String,
    window: crate::api::profile::NamedWindow,
    now: String,
    offset_minutes: i64,
) -> Result<PowderProgressView, String> {
    crate::powder::category_progress_for_window(
        &root,
        &player_id,
        &category,
        window,
        &now,
        offset_minutes,
    )
}

/// Two named windows of powder low-point spread, and the change. [M55 P10]
///
/// Each side is that window's low-point spread, `analysis::powder::low_point_spread` over the
/// divots the named window keeps. Below 10 divots on either side, [`PowderCompareView::withheld`]
/// names the short window and the change is absent. The same window twice is allowed (D8).
#[derive(Debug, Clone, PartialEq)]
pub struct PowderCompareView {
    /// "This day", as Compare names the first window.
    pub left_window: String,
    /// "Last week", as Compare names the second.
    pub right_window: String,
    /// The first window's low-point spread in inches, or `None` below the floor.
    pub left_spread: Option<f64>,
    /// The second window's, or `None` below the floor.
    pub right_spread: Option<f64>,
    /// "This day: half within 0.4 in of the low points' centre (estimated)", or `None` below the
    /// floor.
    pub left_line: Option<String>,
    /// As [`PowderCompareView::left_line`], for the second window.
    pub right_line: Option<String>,
    /// Second spread minus first, or `None` when the comparison is withheld.
    pub change: Option<f64>,
    /// "Spread fell 0.4 in.", or `None` when withheld.
    pub change_line: Option<String>,
    /// Names the short window, or `None` when both sides clear the floor.
    pub withheld: Option<String>,
}

/// One club's low-point spread in two named windows, and the change. **Writes nothing.**
///
/// Each side is one `span_for_window` call, then that club's divots cut on `captured_at`. All time
/// is no cut. Withheld if either side has fewer than 10 divots, naming which. The windows are the
/// caller's; the store is not read. A time that is not RFC 3339 with an offset is the refusal, as
/// every other `now` is.
pub fn powder_compare(
    root: String,
    player_id: String,
    club: String,
    left: crate::api::profile::NamedWindow,
    right: crate::api::profile::NamedWindow,
    now: String,
    offset_minutes: i64,
) -> Result<PowderCompareView, String> {
    crate::powder::club_compare(&root, &player_id, &club, left, right, &now, offset_minutes)
}

/// A category's low-point spread in two named windows, pooled as [`powder_category_progress`]
/// pools. **Writes nothing.**
///
/// The same floor, withhold and cuts as [`powder_compare`]. A comparison of a category uses the
/// pool; a comparison of a club uses that club's divots.
pub fn powder_category_compare(
    root: String,
    player_id: String,
    category: String,
    left: crate::api::profile::NamedWindow,
    right: crate::api::profile::NamedWindow,
    now: String,
    offset_minutes: i64,
) -> Result<PowderCompareView, String> {
    crate::powder::category_compare(
        &root,
        &player_id,
        &category,
        left,
        right,
        &now,
        offset_minutes,
    )
}
