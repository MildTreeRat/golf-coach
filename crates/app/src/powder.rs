//! The low-point drill by foot powder, on the phone: one photo of the line to the divots it shows,
//! stored with the strip each was read on, and the club's baseline or block judged when it fills
//! [M44 P10]. Then the golfer's two declarations on a strike that waits, two taps and "No divot"
//! [M44 P11]. Then the drill's actions and its progress views [M44 P12].
//!
//! This adds no reading, judging, storing or wording of its own. The photo is read by the reader
//! it is given (`impact::powder::read_powder` from P24), the baseline and a block are judged by
//! `analysis::powder`, the drill is stored by `storage::drill_store::PowderStore`, and every word is
//! `feedback::powder_rules`' or `PowderNotRead::sentence`'s. What is the phone's is the order they
//! run in, the counters the ids come from, the strikes that wait for the golfer, and the answer
//! Dart gets, as in `crate::drill`, whose shape this follows and whose photo helpers it shares.
//!
//! # The photo (C14)
//!
//! As the tape's: Swift writes raw RGBA under `<root>/.app/tmp/`, a path anywhere else is refused
//! before anything is touched, and past that check `TakenPhoto` removes the file whatever the
//! answer. **No photo is kept here**, where the tape keeps one with no label in `.app/failed/`:
//! Dart keeps every powder original (D16), so a photo the reader refused is already on the phone
//! for the desk.
//!
//! # The reader (C8), and why it is handed the reference's bytes
//!
//! [`Reader`] is `read_powder`'s seam, so a test stands in for it and P24 wires the real one in
//! `record`. Its answer, [`Reading`], is in this crate's terms (`contracts`' reasons, inches from
//! the line) so that P24 maps `impact::powder`'s outcome across once, as `crate::drill::read_photo`
//! maps the tape's.
//!
//! **The reference crosses as the bytes stored**, not as a `Frame`. `last/line.rgb` is raw RGB with
//! no size (the plan's P7 finding 4), and the strip's size is the reader's (C10), so only the reader
//! can rebuild it into a frame. Here it would need the strip's size from a constant this crate does
//! not own. Bytes of the wrong length are then the reader's to refuse into a pick, never a reading,
//! as the tape's diff does.
//!
//! # The line and its places (C4, C12, the plan's P6 finding 3)
//!
//! The line is the drill's, not the club's: every club hits off it and reads against its one
//! reference (`storage::drill_store`'s module doc). A photo's strikes land on the line in progress,
//! with two exceptions that open the next (`lines_issued`, [`line_id`]):
//!
//! - **The drill's first photo opens the first line**, whatever it shows, since a strike always
//!   names its line (`PowderStrike::line_id` is required).
//! - **A reading that says `new_line` opens one for its first divot**, since only a reading can say
//!   a line is new (C12). Only against a reference, though: with none, the reader had nothing to
//!   register with, so its answer says nothing about the line, and the photo stays on the line in
//!   progress. That is the line a photo not read opened, or one whose reference was lost.
//!
//! **Every strike takes the line's next place**, read or not, so `n_on_line` is the strike's order
//! on its line and no two strikes on a line share one. `PowderLine::n_on_line` is defined that way,
//! as the last strike's. This departs from the tape on purpose: a tape strike not read records the
//! place its mark would take and moves nothing, because the tape's place is the mark's on the label,
//! which a retake reads again. A divot's place on the grass is not stored at all.
//!
//! # The reference (C12)
//!
//! `last/line.rgb` is the strip of the last photo whose new divots are accounted for. It advances on
//! `Read` and on `NeedsPick` (whatever becomes of the pick, since the divot is on the grass either
//! way). It stays on `no_new_divot`, `divot_clipped` and every refusal before the strip, so that a
//! retake still shows the divot as new. **`divot_clipped` stays where the tape's `mark_clipped`
//! advances**: a divot runs out of the photo, which a wider photo fixes (`retake_helps`, the plan's
//! P6 finding 2), where a mark on the label's edge is clipped in every photo. A new line replaces
//! the reference whole.
//!
//! # Strikes that wait for the golfer (C15)
//!
//! A `NeedsPick`, or a `no_new_divot` with a strip, is held as a **pending** strike under
//! `.app/powder_pending/`, apart from the tape's `drill_pending/`, as the tape's are held: its id
//! issued when the photo is taken, holding the strike **as it is stored if nobody resolves it** (not
//! read, `not_picked` or `no_new_divot`, with its strip), and the strip's scale, which turns a tap
//! into inches. The club's next photo stores it as it stands, as the tape's next photo does.
//!
//! # The golfer's two declarations (C7, C11, M44 P11)
//!
//! `pick_divot` and `declare_no_divot` resolve a waiting strike into a stored one, counted, its id
//! and its place on the line kept from the photo, so neither moves the line. Both are refused, with
//! the strike left waiting, when the club's stage or window has changed since the photo, as the
//! tape's are: a strike is judged at the window it was hit at, and that window is no longer the
//! club's. The club's next photo then stores it as it stands.
//!
//! - **A pick takes a `NeedsPick` alone** (C11), where the tape's `pick_mark` also takes a
//!   `no_new_mark` (the M46 plan's P12 finding 9). The reason is the reference: it stays on
//!   `no_new_divot` (above), and a pending strike holds its strip as a JPEG, never as the raw bytes a
//!   reference must be. So a divot picked on a `no_new_divot` photo would still be new against the
//!   reference the next photo is read with, and once the reader sees it there it would be counted a
//!   second time. Left alone, the retake that the kept reference is for reads it, or the club's next
//!   photo reads it as a missed photo's second divot (C6), each once. A `NeedsPick` advanced the
//!   reference when its photo was taken, so its pick is never seen again.
//! - **"No divot" takes a `no_new_divot` alone** (C7), as the tape's "missed the tape" takes only a
//!   `no_new_mark`: a photo whose new divot was seen took turf. The declaration keeps its strip as its
//!   crop, which `PowderStrike` allows, so the photo it was declared on stays with it.
//! - **Each tap is a share across the strip** from its left edge, turned into inches through the
//!   strip's scale the pending strike holds. **The two are put in order**: a divot's start is its end
//!   away from the target, and the strip is turned with the target to the right (C10), so the start
//!   is the left tap whichever came first, and `PowderStrike` refuses an end before its start (the
//!   plan's P6 finding 2). Ordering them loses nothing, since the order the taps came in says nothing
//!   the strip does not. Two taps on one place are a divot of no length, which `PowderStrike` accepts
//!   as it accepts the reader's.
//!
//! # Blocks (C6)
//!
//! A strike counts when it is read, picked or declared "No divot". It joins the club's block, and at
//! the tenth the block is judged by its stage: a baseline sets the level
//! (`level_or_widest(analysis::powder::start_level(..))`, the plan's P8 finding 4) and moves the club
//! to the ladder; a ladder block moves the level by `analysis::powder::judge_block`. The history
//! gains its entry. There is no suggestion: the powder drill has no other stage to suggest (D14).
//!
//! **A photo with two new divots on a block of nine** closes the block with the first and opens the
//! next with the second, as the tape's does: the divots are stamped one at a time, so the second
//! carries the stage and the window the judgment left.
//!
//! # The order things are written in
//!
//! As the tape's (`crate::drill`'s doc says why each step is where it is): the counters first, alone;
//! then the pending strike, the crops and the strikes; then the reference, then the state with the
//! line, the blocks and the levels. The whole call holds `crate::record::one_writer()`.
//!
//! # The drill's actions (C6, C15, M44 P12)
//!
//! **Opening a club writes nothing** (`start`), as the tape's: a club with no drill state is shown
//! at the start of its baseline, as `Drill::open` makes it in memory, and its first stored strike
//! writes it. So browsing the picker leaves `state.json` as it was, and `powder_clubs` lists a club
//! as started only once it has a strike.
//!
//! **The one change of stage is the golfer's fresh baseline** (`fresh_baseline`), since the powder
//! drill suggests nothing (D14) and the ladder is reached only by a judged baseline. It goes as the
//! tape's `Drill::change_stage` does:
//!
//! 1. the club's waiting strike is stored as it stands (`discard_pending`): a `NeedsPick` as
//!    `not_picked` and a `no_new_divot` as itself, so a pick or "No divot" after the restart is
//!    refused as nothing waiting (the plan's P11 finding 4). The resolve's own stage-and-window check
//!    would not catch it alone, because a fresh baseline from the baseline moves neither;
//! 2. the block or baseline in progress is abandoned: its strikes stay stored and are never judged;
//! 3. the club goes to its baseline **at the level it has**, which the baseline's tenth strike
//!    replaces with the level it sets, as a tape club's fresh baseline does.
//!
//! **It differs from the tape's `set_stage` in one way, on purpose**: asked from the baseline it
//! restarts the baseline, where choosing the tape's stage a club is already in changes nothing. A
//! fresh baseline is the golfer saying the strikes so far do not count, which is as true of a
//! baseline as of a block. With nothing in progress and the club already in its baseline, the state
//! is not written, so a club with no drill state still has none.
//!
//! **The line does not move**: it is the drill's, not the club's (C4), and still lies on the grass.
//!
//! # The progress views (C18, M44 P12)
//!
//! `powder_progress` and `powder_category_progress` read the record strictly and write nothing, under
//! `one_writer()` as `start` does, so a view never sees half of a strike being stored.
//!
//! - **The diagram is a strip of one unit an inch** (`Across::diagram`), so the card's strip and the
//!   view's diagram are drawn through one formula, `Across::share`, into the same shapes. It runs from
//!   [`DIAGRAM_BEFORE_IN`] before the line to [`DIAGRAM_AFTER_IN`] after it, widened to hold every bar
//!   and the window, so no bar is clipped and the line never sits on an edge. A guesstimate drawn past
//!   the frame would hide the one divot most worth seeing, the far fat or long one.
//! - **The bars are every divot**, read or picked, in store order for a club, which for one club is
//!   photo order, and in photo order for a category, stably, because a strike waiting for the golfer
//!   is stored when it is resolved, which can follow another club's photo (the tape's reason).
//! - **The window is the club's level's**, in a fresh baseline too, matching the level line, where a
//!   `PowderView`'s `window_line` is the window its next strike is judged against, none in a baseline.
//!   A category has none, since each of its clubs has its own.
//! - **Each view says once that the inches are a guesstimate and what the estimate is** (rule 6),
//!   when it draws any bar, and neither when it draws none.
//! - **Lines the record could not read** are left out and named (`record_note`), never dropped
//!   silently.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use analysis::drill::level_or_widest;
use analysis::powder::{ball_first, inside, judge_block, low_point_estimate, start_level};
use contracts::club::{category_of, ClubId};
use contracts::drill::{crop_file, strike_id, LevelEntry, BLOCK_SIZE};
use contracts::intent::ClubCategory;
use contracts::low_point::POWDER_READER_VERSION;
use contracts::powder::{
    line_id, offers, window_in, PowderClubState, PowderLine, PowderNotRead, PowderSource,
    PowderStage, PowderState, PowderStrike,
};
use contracts::Timestamp;
use feedback::drill_rules::{category_name, skipped_lines, NO_LEVEL, NO_LEVEL_YET};
use feedback::powder_rules::{
    ball_first_line, baseline_progress, baseline_tip, block_result, ladder_progress, level_line,
    low_point_line, stage_name, strike_line, window_line, window_text, window_verdict,
    ESTIMATE_NOTE, GUESSTIMATE_NOTE, LINE_LABEL, NEW_LINE, NOT_OFFERED, NO_DIVOT, TAP_END,
    TAP_START, TARGET_SIDE,
};
use impact::tape::Handedness;
use impact::Frame;
use serde::{Deserialize, Serialize};
use storage::bag_store::BagStore;
use storage::drill_store::PowderStore;
use storage::StoreError;

use crate::api::powder::{
    PowderBar, PowderClubRow, PowderClubView, PowderHistoryRow, PowderIn, PowderOutcome,
    PowderProgressView, PowderStage as StageView, PowderStatus, PowderStrikeCard, PowderView,
    StripSpan, StripView,
};
use crate::drill::{
    decode_raw, golfer_hand, jpeg, write_file, TakenPhoto, CROP_JPEG_QUALITY, UNREADABLE,
    UNREADABLE_PROGRESS,
};
use crate::record::one_writer;
use crate::{club_id, parse_now, state, Dirs};

/// The pending strikes' directory, under `Dirs::app` (the module doc), apart from the tape's.
pub const PENDING_DIR: &str = "powder_pending";

/// Where Dart keeps every powder drill photo as the camera wrote it, under `Dirs::app`, once this
/// module has answered (`Photo.keep`, D16 and C14), apart from the tape's
/// (`crate::drill::TAPE_ORIGINALS_DIR`) so that `golf-lab read-powder` is handed one drill's photos.
/// Nothing here reads it. The export walks it and the lab copies it nowhere, as the tape's, and
/// `tests/export_roundtrip.rs` pins the name Dart must spell. [M44 P13]
pub const POWDER_ORIGINALS_DIR: &str = "powder_originals";

/// Where Dart keeps each photo collect mode takes (D15, C14): the camera's original, with no Rust
/// call and no strike stored. Apart from the drill's originals, because a collect photo was never
/// read and its line has no state, so the desk reads the two folders differently. The export walks
/// it and the lab copies it nowhere. [M44 P13]
pub const POWDER_COLLECT_DIR: &str = "powder_collect";

/// The least the progress diagram shows before the line, in inches (the module doc's progress
/// views). **Provisional, this phase's**: room for a fat start a little past the ball's own width,
/// so the line is never on the diagram's edge. What revises it is P27's first look at the diagram.
pub const DIAGRAM_BEFORE_IN: f64 = 2.0;

/// The least the progress diagram shows after the line, in inches. **Provisional, this phase's**:
/// the widest window (4.0 in, C5) with room for a divot started near its far edge to end on the
/// diagram. A divot running further widens the diagram rather than being clipped. What revises it is
/// P27's first look, then P29's real divots.
pub const DIAGRAM_AFTER_IN: f64 = 6.0;

/// What a pending strike's strip and record are named by: `<id>.jpg` and `<id>.json`.
const PENDING_JPEG: &str = "jpg";
const PENDING_RECORD: &str = "json";

/// The refusal every photo meets until P24 wires the reader (`record`'s doc).
const NO_READER: &str = "The foot-powder reader is not on this phone yet, so the photo was not \
                         read and nothing was stored.";

/// A waiting strike that can no longer be resolved, because its club has moved on (the module doc).
const MOVED_ON: &str = "This club's stage or window has changed since the photo, so its strike \
                        cannot be placed now. The club's next photo stores it as not read.";

/// A pick on a strike waiting with nothing new (the module doc says why it is refused).
const NOTHING_TO_TAP: &str = "Nothing new was seen by the line in this photo, so there is no \
                              divot to tap. Say there was no divot, or take the photo again.";

/// "No divot" on a strike whose new divot was seen.
const DIVOT_SEEN: &str = "A new divot was seen by the line in this photo, so the club took turf. \
                          Tap where it starts and where it ends.";

/// A pick on a strip the reader handed no scale with (`Across::of`).
const NO_SCALE_TO_TAP: &str = "This photo's strip has no scale to place a tap by, so its divot \
                               cannot be picked. Take the next photo.";

// --- The reader's seam (C8) ----------------------------------------------------------------------

/// The strip a reading was made on (C10): a band of the photo along the line, turned so that the
/// line runs up it with the target to the right, at a scale taken from the ball.
#[derive(Debug, Clone, PartialEq)]
pub struct Strip {
    /// The strip as RGB. Its bytes become `last/line.rgb` when the reference advances, and its JPEG
    /// the strike's crop.
    pub frame: Frame,
    /// Where the line runs, pixels from the strip's left edge.
    pub line_x_px: f64,
    /// Pixels an inch across the strip, along the target axis: the ball's diameter over 1.68 in.
    pub px_per_in: f64,
}

/// One new divot, inches from the line, + after it toward the target. The start is never after the
/// end (the plan's P6 finding 2): a reading with its ends swapped is refused when it is stored.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeenDivot {
    pub start_in: f64,
    pub end_in: f64,
}

/// What the reader answered for one photo (C8), in `contracts`' terms (the module doc).
#[derive(Debug, Clone, PartialEq)]
pub enum Reading {
    /// The newest divot or two found. `new_line` is the reader's: the photo did not register with
    /// the reference and shows one divot (C12).
    Read {
        strip: Strip,
        new_line: bool,
        divots: Vec<SeenDivot>,
    },
    /// The line and the ball were found and the strip cut, but the new divot cannot be told apart.
    NeedsPick { strip: Strip },
    /// Nothing placed. The strip is there when the reader got as far as cutting it: on
    /// `no_new_divot` and `divot_clipped`. **Never `not_picked`**, which is this module's alone.
    NotRead {
        reason: PowderNotRead,
        strip: Option<Strip>,
    },
}

/// Reads one photo: the line's last strip as stored (the module doc says why bytes), and the
/// golfer's hand. P24's reader is the phone's, and [`record_powder_photo_with`] takes another so that
/// a test can stand in for it.
pub type Reader<'a> = dyn FnMut(&Frame, Option<&[u8]>, Handedness) -> Reading + 'a;

/// `record_powder_photo`'s body. **There is no reader on the phone until P24**, which replaces this
/// body with `record_powder_photo_with(photo, &mut <the reader>)`. Until then the photo is taken,
/// and so removed, and refused, with nothing stored: a photo is never answered with a reading
/// nobody made (ADR-010 §2).
pub(crate) fn record(photo: PowderIn) -> Result<PowderOutcome, String> {
    let _taken = TakenPhoto::of(Path::new(&photo.root), &photo.raw_path)?;
    Err(NO_READER.to_string())
}

/// `record_powder_photo` with the reader given (the module doc, top to bottom). Outside `api`, so
/// the codegen never binds it.
pub fn record_powder_photo_with(
    photo: PowderIn,
    read: &mut Reader<'_>,
) -> Result<PowderOutcome, String> {
    let _one_at_a_time = one_writer();
    let root = PathBuf::from(&photo.root);
    let taken = TakenPhoto::of(&root, &photo.raw_path)?;
    let captured_at = parse_now(&photo.captured_at)?;
    let now = parse_now(&photo.now)?;
    let club = club_id(&photo.club)?;
    let drill = Drill::open(&root, &photo.player_id, club, now)?;
    discard_pending(&root, &drill.store, club)?;

    let frame = decode_raw(&taken.0, photo.width, photo.height);
    let reference = drill
        .store
        .last_line()
        .map_err(|failed| failed.to_string())?;
    let reading = match &frame {
        Some(frame) => read(frame, reference.as_deref(), drill.hand),
        None => Reading::NotRead {
            reason: PowderNotRead::DecodeFailed,
            strip: None,
        },
    };
    let registered = reference.is_some();

    let mut next = drill.state.clone();
    let mut club_strikes = drill.club_strikes()?;
    let mut plan = Plan::default();
    let status = match reading {
        Reading::Read {
            strip,
            new_line,
            divots,
        } => {
            if divots.is_empty() {
                return Err("the reader read no divot, which a reading cannot be".to_string());
            }
            let crop = jpeg(&strip.frame, CROP_JPEG_QUALITY)?;
            for (at, divot) in divots.iter().enumerate() {
                let id = issue(&mut next, &drill.install);
                let place = drill.place(&mut next, at == 0 && new_line && registered);
                let mut strike = drill.stamp(&next, id, place, captured_at);
                strike.divot_start_in = Some(divot.start_in);
                strike.divot_end_in = Some(divot.end_in);
                strike.source = Some(PowderSource::Read);
                strike.crop = Some(crop_file(&strike.strike_id));
                drill.land(
                    &mut next,
                    &mut club_strikes,
                    &mut plan,
                    strike,
                    Some(crop.clone()),
                    now,
                )?;
            }
            plan.across = Across::of(&strip);
            plan.reference = Some(strip.frame.rgb);
            PowderStatus::Read
        }
        Reading::NeedsPick { strip } => {
            let crop = jpeg(&strip.frame, CROP_JPEG_QUALITY)?;
            let id = issue(&mut next, &drill.install);
            let place = drill.place(&mut next, false);
            let mut strike = drill.stamp(&next, id, place, captured_at);
            strike.not_read = Some(PowderNotRead::NotPicked);
            strike.crop = Some(crop_file(&strike.strike_id));
            plan.across = Across::of(&strip);
            plan.pending = Some((
                Pending {
                    kind: PendingKind::NeedsPick,
                    across: plan.across,
                    strike,
                },
                crop,
            ));
            plan.reference = Some(strip.frame.rgb);
            PowderStatus::NeedsPick
        }
        Reading::NotRead { reason, strip } => {
            if reason == PowderNotRead::NotPicked {
                return Err(
                    "the reader gave 'not_picked', which only the facade gives (C8)".to_string(),
                );
            }
            let crop = strip
                .as_ref()
                .map(|strip| jpeg(&strip.frame, CROP_JPEG_QUALITY))
                .transpose()?;
            let id = issue(&mut next, &drill.install);
            let place = drill.place(&mut next, false);
            let mut strike = drill.stamp(&next, id, place, captured_at);
            strike.not_read = Some(reason);
            if crop.is_some() {
                strike.crop = Some(crop_file(&strike.strike_id));
            }
            plan.reason = Some(reason);
            plan.across = strip.as_ref().and_then(Across::of);
            match (reason, crop) {
                (PowderNotRead::NoNewDivot, Some(crop)) => {
                    plan.pending = Some((
                        Pending {
                            kind: PendingKind::NoNewDivot,
                            across: plan.across,
                            strike,
                        },
                        crop,
                    ));
                    PowderStatus::NoNewDivot
                }
                (_, crop) => {
                    drill.land(&mut next, &mut club_strikes, &mut plan, strike, crop, now)?;
                    PowderStatus::NotRead
                }
            }
        }
    };
    drill.commit(&mut next, now, &plan)?;
    drill.answer(&next, &club_strikes, &plan, status)
}

// --- The golfer's two declarations (C7, C11) ------------------------------------------------------

/// `pick_divot`'s body: two taps, each 0 to 1 across the strip from its left edge, the start's
/// first as the golfer was asked, though either order makes the same divot (the module doc).
pub(crate) fn pick(
    root: &str,
    pending_id: &str,
    start_x: f64,
    end_x: f64,
    now: &str,
) -> Result<PowderOutcome, String> {
    for tap in [start_x, end_x] {
        if !(tap.is_finite() && (0.0..=1.0).contains(&tap)) {
            return Err(format!(
                "a tap is from 0 to 1 across the strip, and {tap} is not on it"
            ));
        }
    }
    resolve(root, pending_id, Declared::Pick([start_x, end_x]), now)
}

/// `declare_no_divot`'s body.
pub(crate) fn declare(root: &str, pending_id: &str, now: &str) -> Result<PowderOutcome, String> {
    resolve(root, pending_id, Declared::NoDivot, now)
}

/// What the golfer said of a waiting strike.
enum Declared {
    /// The two taps, each 0 to 1 across the strip, in the order they were made.
    Pick([f64; 2]),
    NoDivot,
}

/// A waiting strike resolved by the golfer's declaration (the module doc), stored, counted and, at
/// a block's tenth, judged.
fn resolve(
    root: &str,
    pending_id: &str,
    declared: Declared,
    now: &str,
) -> Result<PowderOutcome, String> {
    let _one_at_a_time = one_writer();
    let now = parse_now(now)?;
    let root = PathBuf::from(root);
    let pending = read_pending(&root, pending_id)?
        .ok_or_else(|| format!("no strike is waiting under '{pending_id}'"))?;
    let mut strike = pending.strike.clone();
    let drill = Drill::open(&root, &strike.player_id, strike.club, now)?;
    let mut next = drill.state.clone();
    let club = drill.club_state(&next);
    if club.stage != strike.stage || window_of(club) != strike.window_in {
        return Err(MOVED_ON.to_string());
    }
    let mut club_strikes = drill.club_strikes()?;
    if club_strikes.iter().any(|held| held.strike_id == pending_id) {
        // An earlier call stored it and was cut off before it took the pending away.
        remove_pending(&root, pending_id)?;
        return Err(format!("strike '{pending_id}' is already stored"));
    }

    strike.not_read = None;
    let status = match declared {
        Declared::Pick(taps) => {
            if pending.kind != PendingKind::NeedsPick {
                return Err(NOTHING_TO_TAP.to_string());
            }
            // Held to `Across::of`'s test again, since the record is a file on the phone.
            let across = pending
                .across
                .filter(Across::drawable)
                .ok_or(NO_SCALE_TO_TAP)?;
            let [a, b] = taps.map(|tap| across.inches(tap));
            strike.divot_start_in = Some(a.min(b));
            strike.divot_end_in = Some(a.max(b));
            strike.source = Some(PowderSource::Picked);
            PowderStatus::Picked
        }
        Declared::NoDivot => {
            if pending.kind != PendingKind::NoNewDivot {
                return Err(DIVOT_SEEN.to_string());
            }
            strike.source = Some(PowderSource::DeclaredNoDivot);
            PowderStatus::NoDivot
        }
    };
    let crop = fs::read(pending_path(&root, pending_id, PENDING_JPEG)).ok();
    if crop.is_none() {
        if strike.source == Some(PowderSource::Picked) {
            return Err(format!(
                "the strip strike '{pending_id}' waited with is gone, so no tap on it can be stored"
            ));
        }
        strike.crop = None;
    }
    let mut plan = Plan {
        resolved: Some(pending_id.to_string()),
        // Nothing is drawn across a strip that is gone.
        across: pending.across.filter(|_| crop.is_some()),
        ..Plan::default()
    };
    drill.land(&mut next, &mut club_strikes, &mut plan, strike, crop, now)?;
    drill.commit(&mut next, now, &plan)?;
    drill.answer(&next, &club_strikes, &plan, status)
}

// --- One golfer's drill on one club --------------------------------------------------------------

/// One golfer's powder drill, on the club a call names, as the call finds it.
struct Drill {
    root: PathBuf,
    store: PowderStore,
    install: String,
    club: ClubId,
    category: ClubCategory,
    hand: Handedness,
    /// The state as read, with the club's entry made if it had none: a club's first photo starts its
    /// baseline (C6).
    state: PowderState,
}

impl Drill {
    /// Everything a strike is stamped with that is not the photo's own, or why it cannot be.
    fn open(root: &Path, player_id: &str, club: ClubId, now: Timestamp) -> Result<Drill, String> {
        let install = state::read(root)
            .install_id
            .ok_or("this phone has no install id yet, so no strike can be named")?;
        let hand = golfer_hand(root, player_id)?;
        let category = category_of(club);
        if !offers(category) {
            return Err(format!("{NOT_OFFERED} ({club})."));
        }
        let store =
            PowderStore::open_powder(root, player_id).map_err(|refused| refused.to_string())?;
        let mut state = store
            .state()
            .map_err(|unreadable| format!("{UNREADABLE} {unreadable}"))?
            .unwrap_or_else(|| PowderState {
                player_id: player_id.to_string(),
                strikes_issued: 0,
                lines_issued: 0,
                line: None,
                clubs: BTreeMap::new(),
                updated_at: now,
            });
        state.clubs.entry(club).or_insert_with(|| PowderClubState {
            stage: PowderStage::Baseline,
            level: None,
            block: Vec::new(),
            history: Vec::new(),
        });
        Ok(Drill {
            root: root.to_path_buf(),
            store,
            install,
            club,
            category,
            hand,
            state,
        })
    }

    fn club_state<'a>(&self, state: &'a PowderState) -> &'a PowderClubState {
        state
            .clubs
            .get(&self.club)
            .expect("Drill::open makes the club's entry")
    }

    fn club_state_mut<'a>(&self, state: &'a mut PowderState) -> &'a mut PowderClubState {
        state
            .clubs
            .get_mut(&self.club)
            .expect("Drill::open makes the club's entry")
    }

    /// The club's strikes as stored, oldest first.
    fn club_strikes(&self) -> Result<Vec<PowderStrike>, String> {
        Ok(self
            .store
            .strikes(self.club)
            .map_err(|failed| failed.to_string())?
            .strikes)
    }

    /// The line's next place (the module doc's places): the line in progress, or the next line when
    /// `opens` or when there is none. Every strike takes one.
    fn place(&self, next: &mut PowderState, opens: bool) -> (String, i64) {
        let line = match next.line.as_ref().filter(|_| !opens) {
            Some(line) => PowderLine {
                line_id: line.line_id.clone(),
                n_on_line: line.n_on_line + 1,
            },
            None => {
                next.lines_issued += 1;
                PowderLine {
                    line_id: line_id(&self.install, next.lines_issued),
                    n_on_line: 1,
                }
            }
        };
        let place = (line.line_id.clone(), line.n_on_line);
        next.line = Some(line);
        place
    }

    /// A strike as the club stands in `next`, with no divot, source or reason yet.
    fn stamp(
        &self,
        next: &PowderState,
        strike_id: String,
        (line_id, n_on_line): (String, i64),
        captured_at: Timestamp,
    ) -> PowderStrike {
        let club = self.club_state(next);
        PowderStrike {
            strike_id,
            player_id: next.player_id.clone(),
            club: self.club,
            category: self.category,
            line_id,
            n_on_line,
            captured_at,
            stage: club.stage,
            window_in: window_of(club),
            divot_start_in: None,
            divot_end_in: None,
            source: None,
            not_read: None,
            reader_version: POWDER_READER_VERSION,
            crop: None,
        }
    }

    /// A strike to store: into the plan, and, when it counts, into the club's block, which is judged
    /// at its tenth (the module doc's blocks).
    fn land(
        &self,
        next: &mut PowderState,
        club_strikes: &mut Vec<PowderStrike>,
        plan: &mut Plan,
        strike: PowderStrike,
        crop: Option<Vec<u8>>,
        now: Timestamp,
    ) -> Result<(), String> {
        let counts = strike.counts();
        let id = strike.strike_id.clone();
        club_strikes.push(strike.clone());
        plan.strikes.push((strike, crop));
        if !counts {
            return Ok(());
        }
        let club = self.club_state_mut(next);
        club.block.push(id);
        if club.block.len() >= BLOCK_SIZE {
            plan.judged = Some(self.judge(club, club_strikes, now)?);
        }
        Ok(())
    }

    /// The club's full block judged by its stage and its history entry pushed (the module doc's
    /// blocks). Answers the result, in `feedback`'s words.
    fn judge(
        &self,
        club: &mut PowderClubState,
        strikes: &[PowderStrike],
        now: Timestamp,
    ) -> Result<String, String> {
        let refused = |refusal: contracts::ContractError| refusal.to_string();
        let block = strikes_named(&club.block, strikes)?;
        let from = club.level;
        let result = match club.stage {
            PowderStage::Baseline => {
                let start = start_level(&block, self.category).map_err(refused)?;
                let to = level_or_widest(start);
                let window = window_at(to)?;
                let held = block
                    .iter()
                    .filter(|strike| inside(strike, window) == Some(true))
                    .count();
                club.level = Some(to);
                club.stage = PowderStage::Ladder;
                baseline_tip(held, window, start.is_some())
            }
            PowderStage::Ladder => {
                let level = level_or_widest(from);
                let judged = judge_block(&block, level, self.category).map_err(refused)?;
                club.level = Some(judged.new_level);
                block_result(
                    judged.inside,
                    judged.counted,
                    window_at(level)?,
                    window_at(judged.new_level)?,
                    judged.at_tightest_in,
                    judged.at_widest_out,
                )
            }
        };
        let block = std::mem::take(&mut club.block);
        club.history.push(LevelEntry {
            at: now,
            from,
            to: club.level,
            block,
        });
        Ok(result)
    }

    /// Everything the plan holds, written in the module doc's order.
    fn commit(&self, next: &mut PowderState, now: Timestamp, plan: &Plan) -> Result<(), String> {
        let failed = |what: &str, error: StoreError| format!("could not store {what}: {error}");
        next.updated_at = now;
        if (next.strikes_issued, next.lines_issued)
            != (self.state.strikes_issued, self.state.lines_issued)
        {
            let reserved = PowderState {
                strikes_issued: next.strikes_issued,
                lines_issued: next.lines_issued,
                updated_at: now,
                ..self.state.clone()
            };
            self.store
                .put_state(&reserved)
                .map_err(|error| failed("the drill's counters", error))?;
        }
        if let Some((pending, crop)) = &plan.pending {
            write_pending(&self.root, pending, crop)
                .map_err(|error| format!("could not hold the strike for the golfer: {error}"))?;
        }
        for (strike, crop) in &plan.strikes {
            if let Some(crop) = crop.as_ref().filter(|_| strike.crop.is_some()) {
                self.store
                    .put_crop(&strike.strike_id, crop)
                    .map_err(|error| failed("a strike's strip", error))?;
            }
        }
        for (strike, _) in &plan.strikes {
            self.store
                .append_strike(strike)
                .map_err(|error| failed("a strike", error))?;
        }
        if let Some(rgb) = &plan.reference {
            self.store
                .put_last_line(rgb)
                .map_err(|error| failed("the line's last strip", error))?;
        }
        self.store
            .put_state(next)
            .map_err(|error| failed("the drill's state", error))?;
        if let Some(id) = &plan.resolved {
            remove_pending(&self.root, id)?;
        }
        Ok(())
    }

    /// The card (C18): the strikes stored, the waiting one, and the club's block as it now stands.
    fn answer(
        &self,
        next: &PowderState,
        club_strikes: &[PowderStrike],
        plan: &Plan,
        status: PowderStatus,
    ) -> Result<PowderOutcome, String> {
        let club = self.club_state(next);
        let waiting = plan.pending.as_ref().map(|(pending, _)| &pending.strike);
        let shown: Vec<&PowderStrike> = plan
            .strikes
            .iter()
            .map(|(strike, _)| strike)
            .chain(waiting)
            .collect();
        // The window the photo was hit at: its first strike's, stored or waiting.
        let hit_at = shown.first().and_then(|strike| strike.window_in);
        let strip_path = match waiting {
            Some(strike) => Some(pending_path(&self.root, &strike.strike_id, PENDING_JPEG)),
            None => plan
                .strikes
                .iter()
                .find(|(strike, _)| strike.crop.is_some())
                .map(|(strike, _)| self.store.crop_path(&strike.strike_id)),
        };
        let shows_inches = plan
            .strikes
            .iter()
            .any(|(strike, _)| strike.divot().is_some());
        Ok(PowderOutcome {
            status,
            strikes: plan
                .strikes
                .iter()
                .map(|(strike, _)| card(strike, plan.across))
                .collect(),
            pending_id: waiting.map(|strike| strike.strike_id.clone()),
            strip_path: strip_path.map(|path| path.display().to_string()),
            strip: plan.across.map(|across| strip_view(across, hit_at)),
            message: plan.reason.map(|reason| reason.sentence().to_string()),
            retake_helps: plan.reason.is_some_and(PowderNotRead::retake_helps),
            tap_prompts: match status {
                PowderStatus::NeedsPick => vec![TAP_START.to_string(), TAP_END.to_string()],
                _ => Vec::new(),
            },
            no_divot_label: (status == PowderStatus::NoNewDivot).then(|| NO_DIVOT.to_string()),
            line_note: shown
                .iter()
                .any(|strike| strike.n_on_line == 1)
                .then(|| NEW_LINE.to_string()),
            guesstimate_note: shows_inches.then(|| GUESSTIMATE_NOTE.to_string()),
            block_line: block_line(club, club_strikes),
            block_result: plan.judged.clone(),
        })
    }

    /// The club's page between photos (C15's `PowderView`). `strikes` are the club's.
    fn view(&self, state: &PowderState, strikes: &[PowderStrike]) -> PowderView {
        let club = self.club_state(state);
        PowderView {
            club: self.club.as_str().to_string(),
            stage: stage_view(club.stage),
            stage_name: stage_name(club.stage).to_string(),
            level_line: level_text(club.level),
            window_line: window_of(club).map(window_line),
            block_line: block_line(club, strikes),
        }
    }

    /// The state written whole, stamped `now`: an action's one write.
    fn save(&self, next: &mut PowderState, now: Timestamp) -> Result<(), String> {
        next.updated_at = now;
        self.store
            .put_state(next)
            .map_err(|error| format!("could not store the drill's state: {error}"))
    }
}

// --- The drill's actions (C6, C15) [M44 P12] -----------------------------------------------------

/// `powder_clubs`' body: the bag in bag order, each club with whether the drill offers it and its
/// place in the drill.
pub(crate) fn clubs(root: &str, player_id: &str) -> Result<Vec<PowderClubView>, String> {
    let root = Path::new(root);
    let Some(bag) = BagStore::new(Dirs::of(root).golfers).get(player_id) else {
        return Ok(Vec::new());
    };
    let state = PowderStore::open_powder(root, player_id)
        .map_err(|refused| refused.to_string())?
        .state()
        .map_err(|unreadable| format!("{UNREADABLE} {unreadable}"))?;
    Ok(bag
        .club_ids()
        .into_iter()
        .map(|club| {
            let category = category_of(club);
            let offered = offers(category);
            // A validated `PowderState` holds no club the drill does not offer, so the filter only
            // says which line such a club shows.
            let held = state
                .as_ref()
                .and_then(|state| state.clubs.get(&club))
                .filter(|_| offered);
            let line = match (offered, held) {
                (false, _) => NOT_OFFERED.to_string(),
                (true, Some(held)) => level_text(held.level),
                (true, None) => NO_LEVEL_YET.to_string(),
            };
            PowderClubView {
                club: club.as_str().to_string(),
                category: category.as_str().to_string(),
                category_name: category_name(category).to_string(),
                can_start: offered,
                stage: held.map(|held| stage_view(held.stage)),
                stage_name: held.map(|held| stage_name(held.stage).to_string()),
                line,
            }
        })
        .collect())
}

/// `start_powder`'s body. Writes nothing (the module doc's actions).
pub(crate) fn start(
    root: &str,
    player_id: &str,
    club: &str,
    now: &str,
) -> Result<PowderView, String> {
    let _one_at_a_time = one_writer();
    let now = parse_now(now)?;
    let club = club_id(club)?;
    let drill = Drill::open(Path::new(root), player_id, club, now)?;
    Ok(drill.view(&drill.state, &drill.club_strikes()?))
}

/// `fresh_powder_baseline`'s body, in the module doc's three steps.
pub(crate) fn fresh_baseline(
    root: &str,
    player_id: &str,
    club: &str,
    now: &str,
) -> Result<PowderView, String> {
    let _one_at_a_time = one_writer();
    let now = parse_now(now)?;
    let club = club_id(club)?;
    let root = PathBuf::from(root);
    let drill = Drill::open(&root, player_id, club, now)?;
    discard_pending(&root, &drill.store, club)?;
    let mut next = drill.state.clone();
    let held = drill.club_state_mut(&mut next);
    held.stage = PowderStage::Baseline;
    held.block.clear();
    // `Drill::open` made the entry of a club with no drill state, in its baseline with no block, so
    // a restart with nothing to abandon compares equal and leaves `state.json` as it was.
    if next != drill.state {
        drill.save(&mut next, now)?;
    }
    Ok(drill.view(&next, &drill.club_strikes()?))
}

/// A club's level line, or [`NO_LEVEL_YET`] before its first baseline sets one. A validated
/// `PowderState` holds no level past the table, so `level_line`'s `None` is only ever that case's.
fn level_text(level: Option<usize>) -> String {
    level
        .and_then(level_line)
        .unwrap_or_else(|| NO_LEVEL_YET.to_string())
}

/// The stage as Dart sees it.
fn stage_view(stage: PowderStage) -> StageView {
    match stage {
        PowderStage::Baseline => StageView::Baseline,
        PowderStage::Ladder => StageView::Ladder,
    }
}

/// The window a strike in this club's stage is judged against: none in the baseline (C6). A
/// validated `PowderState` holds no level past the table, so the ladder's is always there.
fn window_of(club: &PowderClubState) -> Option<f64> {
    match club.stage {
        PowderStage::Baseline => None,
        PowderStage::Ladder => window_in(level_or_widest(club.level)),
    }
}

/// The window at `level`, or a refusal for a level past the table, which `PowderState` refuses and
/// the shared rhythm never leaves.
fn window_at(level: usize) -> Result<f64, String> {
    window_in(level).ok_or_else(|| format!("level {level} is past the powder drill's window table"))
}

/// The club's baseline or block so far, each strike against the window it is hit at.
fn block_line(club: &PowderClubState, strikes: &[PowderStrike]) -> String {
    let block: Vec<&PowderStrike> = club
        .block
        .iter()
        .filter_map(|id| strikes.iter().find(|strike| strike.strike_id == *id))
        .collect();
    match (club.stage, window_of(club)) {
        (PowderStage::Ladder, Some(window)) => ladder_progress(
            block.len(),
            block
                .iter()
                .filter(|strike| inside(strike, window) == Some(true))
                .count(),
        ),
        (PowderStage::Baseline, _) | (PowderStage::Ladder, None) => baseline_progress(block.len()),
    }
}

/// The strikes `ids` name, in that order, or a refusal naming one that is not stored.
fn strikes_named(ids: &[String], strikes: &[PowderStrike]) -> Result<Vec<PowderStrike>, String> {
    ids.iter()
        .map(|id| {
            strikes
                .iter()
                .find(|strike| strike.strike_id == *id)
                .cloned()
                .ok_or_else(|| {
                    format!("the drill's record names strike '{id}', which is not stored")
                })
        })
        .collect()
}

/// The next strike id, from the powder drill's own counter (C3).
fn issue(next: &mut PowderState, install: &str) -> String {
    next.strikes_issued += 1;
    strike_id(install, next.strikes_issued)
}

/// What one call writes, gathered before anything is (the module doc's order).
#[derive(Default)]
struct Plan {
    /// The strikes to append, in the order they landed, each with its strip's JPEG.
    strikes: Vec<(PowderStrike, Option<Vec<u8>>)>,
    /// A strike to hold for the golfer, and its strip's JPEG.
    pending: Option<(Pending, Vec<u8>)>,
    /// The pending strike this call resolved, to take away once it is stored.
    resolved: Option<String>,
    /// The line's next reference, raw RGB.
    reference: Option<Vec<u8>>,
    /// Why the photo placed nothing, for the card.
    reason: Option<PowderNotRead>,
    /// The result of a baseline or block this call finished.
    judged: Option<String>,
    /// The strip's scale, which draws this call's strikes across it.
    across: Option<Across>,
}

// --- Across the strip (C10, C18) ------------------------------------------------------------------

/// How inches from the line land across a strip: its width, where the line runs, and its scale,
/// all in the strip's pixels. Kept with a pending strike, since its JPEG holds none of them and a tap
/// on it is turned into inches through them ([`Across::inches`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Across {
    width_px: f64,
    line_x_px: f64,
    px_per_in: f64,
}

impl Across {
    /// The strip's scale, or `None` for one nothing can be drawn across: no width, or a line or a
    /// scale that is not a finite number. The strike's inches are the reader's own and are stored
    /// whatever this answers; only the drawing goes without.
    fn of(strip: &Strip) -> Option<Across> {
        Some(Across {
            width_px: strip.frame.width as f64,
            line_x_px: strip.line_x_px,
            px_per_in: strip.px_per_in,
        })
        .filter(Across::drawable)
    }

    /// A width, a line and a scale that are finite numbers, and a width and scale above nothing, so
    /// that a share and an inch each turn into the other as a finite number.
    fn drawable(&self) -> bool {
        self.width_px.is_finite()
            && self.width_px > 0.0
            && self.line_x_px.is_finite()
            && self.px_per_in.is_finite()
            && self.px_per_in > 0.0
    }

    /// Inches from the line, + after it, as a share across the strip from its left edge.
    fn share(self, inches: f64) -> f64 {
        (self.line_x_px + inches * self.px_per_in) / self.width_px
    }

    /// A share across the strip from its left edge, a tap, as inches from the line: `share`'s
    /// inverse (the plan's P10 finding 4).
    fn inches(self, share: f64) -> f64 {
        (share * self.width_px - self.line_x_px) / self.px_per_in
    }

    /// The progress diagram from `from_in` to `to_in` inches from the line (`from_in < 0 < to_in`),
    /// as a strip of one unit an inch, so that [`Across::share`] places a view's bars as it places a
    /// card's (the module doc's progress views).
    fn diagram(from_in: f64, to_in: f64) -> Across {
        Across {
            width_px: to_in - from_in,
            line_x_px: -from_in,
            px_per_in: 1.0,
        }
    }
}

/// One stored strike on the card, its divot drawn across the strip through `across`.
fn card(strike: &PowderStrike, across: Option<Across>) -> PowderStrikeCard {
    let estimate = low_point_estimate(strike);
    PowderStrikeCard {
        strike_id: strike.strike_id.clone(),
        divot: strike_line(strike),
        verdict: strike
            .window_in
            .and_then(|window| inside(strike, window).map(|inside| window_verdict(inside, window))),
        ball_first: ball_first(strike).map(|first| ball_first_line(first).to_string()),
        low_point: estimate.map(low_point_line),
        bar: across
            .zip(strike.divot())
            .map(|(across, (start, end))| StripSpan {
                from: across.share(start),
                to: across.share(end),
            }),
        low_point_at: across
            .zip(estimate)
            .map(|(across, estimate)| across.share(estimate)),
    }
}

/// The line, and the window the photo was hit at, across the strip.
fn strip_view(across: Across, window_in: Option<f64>) -> StripView {
    StripView {
        line_at: across.share(0.0),
        window: window_in.map(|window| StripSpan {
            from: across.share(0.0),
            to: across.share(window),
        }),
        line_label: LINE_LABEL.to_string(),
        target_side: TARGET_SIDE.to_string(),
    }
}

// --- The progress views (C18) [M44 P12] ----------------------------------------------------------

/// What a progress view reads, read strictly and once: the drill's state, and every stored strike in
/// the order it was stored.
struct Record {
    state: Option<PowderState>,
    strikes: Vec<PowderStrike>,
    /// `StrikeLog::skipped`: lines that could not be read, counted over the whole file.
    skipped: usize,
}

impl Record {
    fn read(root: &Path, player_id: &str) -> Result<Record, String> {
        // The hand draws nothing here, since every strip is turned target-right whichever hand took
        // it (C10). It is read for its refusal, a golfer not on this phone.
        golfer_hand(root, player_id)?;
        let store =
            PowderStore::open_powder(root, player_id).map_err(|refused| refused.to_string())?;
        let state = store
            .state()
            .map_err(|unreadable| format!("{UNREADABLE_PROGRESS} {unreadable}"))?;
        let log = store.all_strikes().map_err(|failed| failed.to_string())?;
        Ok(Record {
            state,
            strikes: log.strikes,
            skipped: log.skipped,
        })
    }
}

/// The view every progress view starts from: `strikes`' divots on the diagram, about the line and
/// `window_in`. The level line and history, or the category's clubs, are its caller's to add.
fn progress(
    title: String,
    strikes: &[&PowderStrike],
    window_in: Option<f64>,
    skipped: usize,
) -> PowderProgressView {
    // A read or picked strike holds its divot and so its estimate (`PowderStrike`'s check), and a
    // declaration or a strike not read holds neither: it has no place on the line.
    let divots: Vec<(&PowderStrike, (f64, f64), f64)> = strikes
        .iter()
        .filter_map(|strike| Some((*strike, strike.divot()?, low_point_estimate(strike)?)))
        .collect();
    let from = divots
        .iter()
        .map(|(_, (start, _), _)| *start)
        .fold(-DIAGRAM_BEFORE_IN, f64::min);
    let to = divots
        .iter()
        .map(|(_, (_, end), _)| *end)
        .chain(window_in)
        .fold(DIAGRAM_AFTER_IN, f64::max);
    let across = Across::diagram(from, to);
    let bars: Vec<PowderBar> = divots
        .iter()
        .map(|(strike, (start, end), estimate)| PowderBar {
            strike_id: strike.strike_id.clone(),
            stage: stage_view(strike.stage),
            bar: StripSpan {
                from: across.share(*start),
                to: across.share(*end),
            },
            low_point_at: across.share(*estimate),
        })
        .collect();
    let drawn = !bars.is_empty();
    PowderProgressView {
        title,
        strip: strip_view(across, window_in),
        window_line: window_in.map(window_line),
        level_line: None,
        bars,
        guesstimate_note: drawn.then(|| GUESSTIMATE_NOTE.to_string()),
        estimate_note: drawn.then(|| ESTIMATE_NOTE.to_string()),
        history: Vec::new(),
        clubs: Vec::new(),
        record_note: skipped_lines(skipped),
    }
}

/// A club's judged baselines and blocks as rows, each level as its window. A level is read through
/// today's table, as every level line is.
fn history(held: &PowderClubState, strikes: &[&PowderStrike]) -> Vec<PowderHistoryRow> {
    let window = |level: Option<usize>| match level.and_then(window_in) {
        Some(window) => window_text(window),
        None => NO_LEVEL.to_string(),
    };
    held.history
        .iter()
        .map(|entry| PowderHistoryRow {
            date: entry.at.date_ymd(),
            // A judged block holds one stage (the module doc's blocks), so its first strike found
            // names it.
            stage: entry
                .block
                .iter()
                .find_map(|id| strikes.iter().find(|strike| strike.strike_id == *id))
                .map(|strike| stage_name(strike.stage).to_string()),
            from: window(entry.from),
            to: window(entry.to),
        })
        .collect()
}

/// `powder_progress`'s body. Writes nothing.
pub(crate) fn club_progress(
    root: &str,
    player_id: &str,
    club: &str,
) -> Result<PowderProgressView, String> {
    let _one_at_a_time = one_writer();
    let club = club_id(club)?;
    if !offers(category_of(club)) {
        return Err(format!("{NOT_OFFERED} ({club})."));
    }
    let record = Record::read(Path::new(root), player_id)?;
    let strikes: Vec<&PowderStrike> = record
        .strikes
        .iter()
        .filter(|strike| strike.club == club)
        .collect();
    let held = record
        .state
        .as_ref()
        .and_then(|state| state.clubs.get(&club));
    let level = held.and_then(|held| held.level);
    let mut view = progress(
        club.as_str().to_string(),
        &strikes,
        level.and_then(window_in),
        record.skipped,
    );
    view.level_line = Some(level_text(level));
    view.history = held.map(|held| history(held, &strikes)).unwrap_or_default();
    Ok(view)
}

/// `powder_category_progress`'s body. Its clubs are those of the category with a drill state, in
/// bag order, whether or not they are in the bag today, since their strikes are in the pool. Writes
/// nothing.
pub(crate) fn category_progress(
    root: &str,
    player_id: &str,
    category: &str,
) -> Result<PowderProgressView, String> {
    let _one_at_a_time = one_writer();
    let wire = category;
    let category: ClubCategory = serde_json::from_value(serde_json::Value::from(wire))
        .map_err(|_| format!("'{wire}' is not a club category"))?;
    if !offers(category) {
        return Err(format!("{NOT_OFFERED} ({wire})."));
    }
    let record = Record::read(Path::new(root), player_id)?;
    let mut strikes: Vec<&PowderStrike> = record
        .strikes
        .iter()
        .filter(|strike| category_of(strike.club) == category)
        .collect();
    strikes.sort_by_key(|strike| strike.captured_at);
    let mut view = progress(
        category_name(category).to_string(),
        &strikes,
        None,
        record.skipped,
    );
    if let Some(state) = &record.state {
        view.clubs = ClubId::ALL
            .into_iter()
            .filter(|club| category_of(*club) == category)
            .filter_map(|club| {
                let held = state.clubs.get(&club)?;
                Some(PowderClubRow {
                    club: club.as_str().to_string(),
                    stage_name: stage_name(held.stage).to_string(),
                    level_line: level_text(held.level),
                })
            })
            .collect();
    }
    Ok(view)
}

// --- Pending strikes ------------------------------------------------------------------------------

/// A strike held for the golfer (the module doc). Never crosses to Dart and never leaves the phone.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Pending {
    kind: PendingKind,
    /// The strip's scale, which turns a tap into inches. Absent for a strip nothing can be drawn
    /// across ([`Across::of`]), which then takes no tap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    across: Option<Across>,
    /// The strike as it is stored if nobody resolves it: not read, with its reason and its strip.
    strike: PowderStrike,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum PendingKind {
    NeedsPick,
    NoNewDivot,
}

fn pending_path(root: &Path, id: &str, suffix: &str) -> PathBuf {
    crate::Dirs::of(root)
        .app
        .join(PENDING_DIR)
        .join(format!("{id}.{suffix}"))
}

/// The pending strike under `id`, or `None`. The id names files, so it is held to a strike id's
/// characters first, as the drill store holds a strike's.
fn read_pending(root: &Path, id: &str) -> Result<Option<Pending>, String> {
    let well_formed = !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !well_formed {
        return Err(format!("'{id}' is not a strike id"));
    }
    match fs::read(pending_path(root, id, PENDING_RECORD)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(|refused| {
            format!("the strike waiting under '{id}' cannot be read: {refused}")
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "could not read the strike waiting under '{id}': {error}"
        )),
    }
}

/// The strip first, then the record that names it, each renamed into place whole.
fn write_pending(root: &Path, pending: &Pending, crop: &[u8]) -> io::Result<()> {
    let id = &pending.strike.strike_id;
    write_file(&pending_path(root, id, PENDING_JPEG), crop)?;
    let record = serde_json::to_vec_pretty(pending).map_err(io::Error::other)?;
    write_file(&pending_path(root, id, PENDING_RECORD), &record)
}

/// The record first, so a crash between the two leaves a strip no record names, never a record
/// naming a strip that is gone.
fn remove_pending(root: &Path, id: &str) -> Result<(), String> {
    for suffix in [PENDING_RECORD, PENDING_JPEG] {
        match fs::remove_file(pending_path(root, id, suffix)) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("could not take away strike '{id}': {error}")),
        }
    }
    Ok(())
}

/// The club's pending strike stored as it stands, and taken away (the module doc): the club's next
/// photo discards it. One a call cut off had already stored is only taken away.
fn discard_pending(root: &Path, store: &PowderStore, club: ClubId) -> Result<(), String> {
    let dir = crate::Dirs::of(root).app.join(PENDING_DIR);
    let mut names: Vec<String> = match fs::read_dir(&dir) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .collect(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("could not look for a waiting strike: {error}")),
    };
    names.sort();
    let held: Vec<String> = store
        .strikes(club)
        .map_err(|failed| failed.to_string())?
        .strikes
        .into_iter()
        .map(|strike| strike.strike_id)
        .collect();
    for name in names {
        let Some(id) = name.strip_suffix(&format!(".{PENDING_RECORD}")) else {
            continue;
        };
        // One that cannot be read is left, since nothing can store it or resolve it.
        let Ok(Some(pending)) = read_pending(root, id) else {
            continue;
        };
        if pending.strike.player_id != store.player_id() || pending.strike.club != club {
            continue;
        }
        if !held.iter().any(|held| held == id) {
            let mut strike = pending.strike;
            match fs::read(pending_path(root, id, PENDING_JPEG)) {
                Ok(crop) if strike.crop.is_some() => {
                    store
                        .put_crop(id, &crop)
                        .map_err(|failed| format!("could not store a strike's strip: {failed}"))?;
                }
                _ => strike.crop = None,
            }
            store
                .append_strike(&strike)
                .map_err(|failed| format!("could not store a strike: {failed}"))?;
        }
        remove_pending(root, id)?;
    }
    Ok(())
}
