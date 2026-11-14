//! The low-point drill by foot powder: one photo of the line in, the strikes it stored and the
//! card's words and geometry out [M44 P10]. Then the golfer's two declarations on a strike that
//! waits: two taps where its divot starts and ends, and "No divot" [M44 P11].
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
//! width it draws the strip at, and a tap by the same width back, and works out nothing. A span may run past either edge, a window wider than the strip for one,
//! so the painter clips to it.

/// One photo of the powder line and the next ball, decoded by Swift (C14).
#[derive(Debug, Clone, PartialEq)]
pub struct PowderIn {
    /// The data root, `<Documents>/processed/` on the phone.
    pub root: String,
    /// The golfer whose drill this is, a golfer on this phone: their hand says which side of the
    /// line the target is on (D5).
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
    /// Nothing was placed, and `message` says why. The strike is stored, and never counted.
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
/// `Err` is a refusal or a failure, never a photo read as nothing, which is `NotRead`: a time with
/// no offset, a club the drill does not offer, a golfer not on this phone, a drill record that
/// cannot be read, or a store that cannot be written.
///
/// **Until the reader is wired (M44 P24) every photo is refused**, removed and nothing stored,
/// because no reading is ever made up for one (`crate::powder::record`).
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
