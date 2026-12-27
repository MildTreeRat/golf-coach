//! The impact drill by STRIKEPRO tape, on the phone: one photo of the label on the club to the
//! strikes it shows, stored with a crop each, the club's block judged when it fills, and the golfer's
//! two declarations, a tap on the new mark and "missed the tape" [M46 P18]. Then the drill's actions:
//! the clubs it runs on, a club's drill opened, a suggestion answered and a stage changed [M46 P19].
//! Then the progress views, a club's and its category's, and the card's geometry [M46 P20].
//!
//! This adds no reading, judging, storing or wording of its own. The photo is read by
//! `impact::tape::read_tape`, a block is judged by `analysis::drill`, the drill is stored by
//! `storage::drill_store`, and every word is `feedback::drill_rules`' or `TapeNotRead::sentence`'s.
//! What is the phone's is the order they run in, the counters the ids come from, the strikes that wait
//! for the golfer, and the answer Dart gets. `api::drill` holds the shapes and the one-line calls,
//! outside this module because the codegen binds every `pub` item in `api` (the M38 plan's rule 7).
//!
//! # The photo (C16)
//!
//! Swift decodes the photo as `ScreenReader.swift` does and writes it as raw RGBA under
//! `<root>/.app/tmp/`. A path anywhere else is refused before anything is touched, so a bug in a
//! caller cannot hand this a store's file to delete. Past that check the file is Rust's, and
//! `TakenPhoto` removes it whatever the answer, refusals included, so that nothing a photo leaves
//! piles up in `tmp/`. **That `Drop` is the one place a switch to keep originals would go** (the plan's
//! P3 finding 10, for P29, which may want them for a desk re-run).
//!
//! **A photo in which no label was found is kept**, as M38's C13 keeps a failed screen photo, because
//! those are the photos that improve the finder: in `.app/failed/`, which the export carries. It is
//! kept as a JPEG at [`FAILED_JPEG_QUALITY`] rather than as the raw file, which is 48 MB at 12 MP and
//! would ride in every export after it. The desk tool reads a JPEG (`golf-lab read-tape`).
//!
//! # The reference: the club's last crop (C16, the plan's P12 finding 3)
//!
//! Each photo is read against `last/<club>.rgb`, raw RGB at the label type's crop grid, because a
//! JPEG's artefacts would show up in a diff as marks. It advances on `Read`, on `NeedsPick` (whatever
//! becomes of the pick, since its mark is on the label either way) and on `mark_clipped`: every
//! outcome whose new marks are accounted for. It stays on `no_label`, `no_orientation` and
//! `decode_failed`, so that a retake still shows the strike.
//!
//! **A `no_new_mark` advances it once the golfer answers** (M47 P6): "Missed the tape?" is asked of
//! every one (the M47 plan's D2), and either answer, the miss or a tap on a mark on old ink, accounts
//! for the label as photographed, so the waiting strike keeps its crop raw beside its JPEG and the
//! answer makes it the reference. A retake, or the next photo with no answer, leaves it where it was.
//! `golf-lab read-tape --sequence` takes every `no_new_mark` as answered.
//!
//! # The two counters (C8)
//!
//! `strikes_issued` gives every stored or waiting strike its id, and never gives one twice.
//! `labels_issued` names each label applied, and the club's `AppliedLabel` holds the place on it of
//! the last mark. **The place advances with the reference**, by one a mark accounted for. A label is
//! new when the reader says so, or when it read with no reference at all (D4: a fresh label), and the
//! club then takes the next label id. A strike whose mark is not on the label, or not seen (declared
//! off the tape, or not read), records the place its mark would take, `n + 1` on the club's label or
//! the next label id at 1, and moves nothing, so the retake that reads it lands at the same place.
//!
//! # Strikes that wait for the golfer (C15)
//!
//! A `NeedsPick`, a `no_new_mark` with the label found, or since M47 a `mark_clipped` (whose mark the
//! golfer taps, as every strike counts), is held as a **pending** strike, under
//! `.app/drill_pending/` (which stays home: the export walks named paths, `crate::export`). Its id is
//! a strike id, issued when the photo is taken, and it holds the strike **as it is stored if nobody
//! resolves it**: not read, with its crop. `pick_mark` and `declare_off_tape` resolve it, and the
//! club's next photo discards it, storing it as it stands. So a retake after `no_new_mark` leaves
//! that photo's strike stored as `no_new_mark`, and a pick nobody made is stored as `not_picked`, the
//! one reason the facade gives rather than the reader (P6 finding 3 left it to P18). Nothing is
//! dropped, which is the milestone's exit 2.
//!
//! A pick also takes a `no_new_mark` (P12 finding 9: a strike on an old mark can look like nothing
//! new). Its crop's sides are not in the reader's `NotRead`, so [`read_photo`] asks `impact::tape::orient`
//! for them again, which the reader had just answered.
//!
//! **A pending strike is resolved only into the club as it was when the photo was taken.** A stage
//! or level changed since refuses the resolution, and the next photo stores the strike as not read.
//!
//! # Blocks (C10, C11, C13, the plan's P15 finding 5)
//!
//! A strike counts when it is read, picked or declared off the tape. It joins the club's block, and
//! the block is judged at its tenth by its stage: a baseline sets the level
//! (`level_or_widest(start_level(..))`, the user's rule for a baseline whose widest circle holds too
//! few) and moves the club to the ladder; a ladder block moves the level by `judge_block`; a recentre
//! or differential block keeps it. Then the history gains its entry and `suggestion` is asked, and its
//! answer stored, whatever was waiting before.
//!
//! **A photo with two new marks on a block of nine** closes the block with the first and opens the
//! next with the second, as C10's "a block is 10 counted strikes" reads (P14 finding 4, confirmed
//! here). The marks are stamped one at a time, so the second carries the stage and the circle the
//! judgment left, and a judged block never holds strikes of two stages.
//!
//! **Off the ladder** ([`crate::Ladder::Leave`], M50 D17) stores that same strike and leaves the
//! stage, the block and any waiting suggestion where they were. A full block is not judged, and
//! two marks on one photo both stay outside it. The label's place and the reference still advance,
//! because those are how the next photo is read, not the ladder. A strike that waits carries the
//! flag, so the tap or the miss that stores it leaves the block where the photo did.
//! [`crate::Ladder::Count`] is the paragraph above, and it is what [`record_tape_photo_with`] passes,
//! so every current caller keeps today's path.
//!
//! **The baseline's R50** (C11, P16 finding 3) is the median distance of its ten strikes from the
//! label's centre, worked here. A strike declared off the tape has no distance, but it lies past the
//! label's inscribed radius, so the median is still known when every distance it reads is inside that
//! radius (`baseline_r50`). Otherwise it is `None`, and the tip says the baseline had a miss.
//!
//! # The order things are written in
//!
//! `[root]/drills/` is written in an order that a crash at any point leaves usable:
//!
//! 1. **The counters first**, alone. A strike id that reached `strikes.jsonl` with the counter behind
//!    it would be issued again, and `DrillStore::append_strike` refuses an id it holds, so every later
//!    strike would be refused. A crash after this step costs only unused ids.
//! 2. The pending strike, the crops, then the strikes. A crop is never named by a strike before it is
//!    on disk.
//! 3. The reference, then the state with the blocks and the levels. A crash between leaves a strike
//!    stored and outside any block, where the other order would leave the reference behind and show
//!    the same mark as new on the next photo.
//!
//! The whole call holds `crate::record::one_writer()` (the plan's P17 finding 2), so no two calls draw
//! one counter, and the export never zips half a strike. The store's own lock is inner and short.
//!
//! # The drill's actions (C13, C15, the plan's P19)
//!
//! **A stage changes in two ways**: the golfer accepts a suggestion (`answer_suggestion`), or picks a
//! stage (`set_stage`). Both keep the level, and both go through `Drill::change_stage`, which:
//!
//! 1. stores the club's waiting strike as it stands (`discard_pending`), because a tap after the
//!    change would be refused, and the strike would wait for the next photo (the plan's P18 finding 4);
//! 2. abandons the block in progress. Its strikes stay stored, and it is never judged (C10);
//! 3. clears the waiting suggestion. A suggestion is about what follows the block that raised it, and
//!    the golfer has now said what follows. `analysis::drill::suggestion` works each one again after
//!    every block, so nothing is lost (C13).
//!
//! Choosing the stage the club is already in changes nothing, block included, and writes nothing.
//! **A club whose first baseline has not set a level stays in the baseline**, because
//! `ClubDrillState` refuses a later stage with no level. A judged baseline always leaves a level,
//! the widest when its widest circle held too few (`level_or_widest`, the user's rule), so after any
//! baseline every suggestion can be accepted.
//!
//! Declining a suggestion only clears it. The stage stays, so a waiting strike stays resolvable.
//!
//! **Opening a club writes nothing** (`start`). A club with no drill state is shown at the start of
//! its baseline, as `Drill::open` makes it in memory, and its first stored strike writes it. So
//! browsing the picker leaves `state.json` as it was, and `drill_clubs` lists a club as started only
//! once it has a strike.
//!
//! **The suggestion's sentence is worked again from the record** each time a view asks
//! (`Drill::suggestion_line`), never stored as words (the plan's P16 finding 4). Its inputs are read
//! as they stood when the suggestion was made: the pattern over the club's strikes through the last
//! judged block's last, at the club's level, which no later strike or change can have moved while the
//! suggestion waits.
//!
//! # The progress views (C20, C21, D10, D13, the plan's P20)
//!
//! `drill_progress` and `category_progress` read the record strictly and write nothing. They hold
//! `one_writer()` as `start` does, so a view never sees half of a strike being stored.
//!
//! - **Two frames, one coordinate system.** Every shape is a share of the crop, the frame a tap is
//!   read in. The card draws a strike through its photo's own sides, so its dot sits on its mark on
//!   the crop, which shows the label as printed. A progress view pools many photos, so it draws every
//!   strike through one orientation, `face_on`: the label stuck logo-up on the golfer's club and seen
//!   face-on, the toe on the left for a right-handed golfer (C4). A strike on a label stuck logo-down
//!   is drawn on the card where the crop shows it, and in a view where it sat on the face.
//! - **The dots are every placed strike**, differential ones included and marked by their stage. The
//!   pattern is `analysis::drill::pattern`'s, over the last 20 aimed at centre. The heat map is drawn
//!   from every strike the pattern would take before its window, through the same
//!   `analysis::drill::in_pattern`, so a differential strike is in neither. The heat map shows from
//!   the pattern's count, and each view's "needs N more" counts those strikes.
//! - **A category pools the strikes of every club in it with a drill state**, in or out of the bag
//!   today, since those strikes are in the pool, and lists each club's level. Pooled strikes are put
//!   in the order their photos were taken, because a strike waiting for a tap is stored when it is
//!   resolved, which can come after another club's photo. A club's own strikes are in store order,
//!   which for one club is photo order, and is the order the drill judged by.
//! - **Lines the record could not read** are left out and named (`record_note`), never dropped
//!   silently (the plan's P17 finding 3).
//! - **A club's view is also one physical club's** (since M45 P26): the club view's right drawer
//!   cuts the strikes and the judged blocks to the club's stint ([`stint_progress`]) and draws them
//!   through the builder `drill_progress` uses, so the two never draw one strike differently.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::Ladder;
use analysis::drill::{
    call_made, in_pattern, inside, judge_block, judge_differential, judge_recentre,
    level_or_widest, off_centre, pattern, start_level, suggestion,
};
use analysis::gear::{blocks_of, Credits, Stint};
use analysis::stats;
use contracts::club::{category_of, ClubId};
use contracts::drill::{
    crop_file, label_id, ladder_radii, strike_id, AppliedLabel, ClubDrillState, DrillStage,
    DrillState, LevelEntry, StrikeCall, StrikeSource, Suggestion, TapeNotRead, TapeStrike,
    BLOCK_SIZE,
};
use contracts::face_impact::TAPE_READER_VERSION;
use contracts::golfer::Handedness as GolferHand;
use contracts::intent::ClubCategory;
use contracts::Timestamp;
use feedback::drill_rules::{
    baseline_progress, baseline_tip, call_verdict, category_name, compare_side_line,
    compare_withheld, differential_progress, differential_result, differential_suggestion,
    fresh_baseline_suggestion, heat_map_needs, inside_verdict, ladder_progress, ladder_result,
    level_line, pattern_centre_line, pattern_needs, position_line, r50_line, radius_text,
    recentre_progress, recentre_result, recentre_suggestion, return_to_ladder_suggestion,
    skipped_lines, spread_change_line, spread_line, stage_name, DifferentialWhy, HEEL_SIDE,
    NO_LABEL_FITS, NO_LEVEL, NO_LEVEL_YET, TOE_SIDE,
};
use impact::tape::{
    self, CategoryLabel, CropGrid, Handedness, LabelType, Orientation, TapeRefusal, CROP_PX_PER_MM,
};
use impact::Frame;
use serde::{Deserialize, Serialize};
use storage::bag_store::BagStore;
use storage::drill_store::DrillStore;
use storage::golfer_store::GolferStore;
use storage::StoreError;

use crate::api::drill::{
    ClubLevelRow, DrillCall, DrillClubView, DrillStage as StageView, DrillView, HeatMapView,
    HistoryRow, LabelCircle, LabelPoint, LabelShape, PatternView, ProgressView, StrikeDot,
    StrikeRow, TapeCompareView, TapeIn, TapeOutcome, TapeStatus, TapeStrikeCard,
};
use crate::api::profile::NamedWindow;
use crate::record::one_writer;
use crate::{club_id, parse_now, state, Dirs};
use golf_core::profile::ProfileSpan;

/// The JPEG quality a strike's crop is kept at (D6). **P18's, provisional**: P7 measured the three
/// label types' crops at 36 to 58 KB at 75 and 47 to 76 KB at 85, D6's "tens of KB", and 80 is the
/// middle (the plan's P7 finding 4). What revises it is P29's first real crops: whether a mark's edge
/// survives it by eye on the desk tool's review, and what a session's crops weigh in an export. No
/// reading depends on it, since the diff's reference is raw.
pub const CROP_JPEG_QUALITY: u8 = 80;

/// The JPEG quality a photo with no label found is kept at in `.app/failed/` (the module doc). Higher
/// than a crop's, because the whole photo is the finder's evidence and only those photos are kept.
/// **P18's, provisional**, revised if P29's failed photos weigh too much in an export.
pub const FAILED_JPEG_QUALITY: u8 = 90;

/// The pending strikes' directory, under `Dirs::app` (the module doc).
pub const PENDING_DIR: &str = "drill_pending";

/// Where Dart keeps every drill photo as the camera wrote it, under `Dirs::app`, once this module has
/// answered (`Photo.keep`). The user chose at P29 to keep the originals rather than delete them as the
/// plan's C16 had it, so the desk can re-read a session and a real-photo gate has photos. Nothing here
/// reads it. The export walks it, and `tapeOriginalsPath` in `app/lib/src/state/drill_flow.dart`
/// spells the same name, pinned on each side by `tests/export_roundtrip.rs` and
/// `app/test/drills_test.dart`. [M46 P29]
pub const TAPE_ORIGINALS_DIR: &str = "tape_originals";

/// Where Swift writes each photo for this call, under `Dirs::app` (C16).
pub const TMP_DIR: &str = "tmp";

/// What a pending strike's crop and record are named by: `<id>.jpg` and `<id>.json`.
const PENDING_JPEG: &str = "jpg";
/// A waiting strike's crop as raw RGB, beside its JPEG: the club's next reference once the golfer
/// answers a `no_new_mark` (the module doc's reference). [M47 P6]
const PENDING_RAW: &str = "rgb";
const PENDING_RECORD: &str = "json";

/// The sentence for a drill state that cannot be read (the plan's P17 finding 4): never read as
/// absent, because the counters every id comes from live in it.
pub(crate) const UNREADABLE: &str =
    "The drill's record on this phone cannot be read, so nothing was stored.";

/// What reads one photo: the reader's outcome, and the label's sides where the outcome found them.
///
/// `impact::tape::TapeOutcome::NotRead` carries the label and not its orientation, which a tap on a
/// `no_new_mark` needs (the module doc), so the sides travel beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub outcome: tape::TapeOutcome,
    pub sides: Option<Orientation>,
}

/// Reads one photo: the club's last crop as `previous`, the golfer's hand. [`read_photo`] is the
/// phone's, and [`record_tape_photo_with`] takes another so that a test can stand in for the reader.
pub type Reader<'a> = dyn FnMut(&Frame, Option<&Frame>, &LabelType, Handedness) -> Reading + 'a;

/// The reader the phone runs: `read_tape` with the golfer's hand. A `no_new_mark` carries no
/// orientation in its outcome, and has the hand's, which is what every found label is oriented by
/// since M47 (`Orientation::of_hand`); M46 found it again from the shaft here.
pub fn read_photo(
    photo: &Frame,
    previous: Option<&Frame>,
    label: &LabelType,
    hand: Handedness,
) -> Reading {
    let outcome = tape::read_tape(photo, previous, label, hand);
    let sides = match &outcome {
        tape::TapeOutcome::Read(reading) => Some(reading.orientation),
        tape::TapeOutcome::NeedsPick(pick) => Some(pick.orientation),
        tape::TapeOutcome::NotRead {
            reason: TapeRefusal::NoNewMark | TapeRefusal::MarkClipped,
            found: Some(_),
        } => Some(Orientation::of_hand(hand)),
        tape::TapeOutcome::NotRead { .. } => None,
    };
    Reading { outcome, sides }
}

/// `record_tape_photo`'s body.
pub(crate) fn record(photo: TapeIn) -> Result<TapeOutcome, String> {
    record_tape_photo_with(photo, &mut read_photo)
}

/// `record_tape_photo` with the reader given (the module doc, top to bottom). Outside `api`, so the
/// codegen never binds it.
///
/// Counts toward the block ([`Ladder::Count`]), which is the path every current caller had.
pub fn record_tape_photo_with(photo: TapeIn, read: &mut Reader<'_>) -> Result<TapeOutcome, String> {
    record_tape_photo_with_ladder(photo, read, Ladder::Count)
}

/// [`record_tape_photo_with`] with the ladder named.
///
/// [`Ladder::Leave`] stores the strike and leaves the stage, the block and any waiting suggestion.
/// A strike that waits carries `ladder`, so [`pick`] and [`declare`] store it the same way. The
/// phone's drill does not call this: [`record`] keeps [`Ladder::Count`].
pub fn record_tape_photo_with_ladder(
    photo: TapeIn,
    read: &mut Reader<'_>,
    ladder: Ladder,
) -> Result<TapeOutcome, String> {
    let _one_at_a_time = one_writer();
    let root = PathBuf::from(&photo.root);
    let taken = TakenPhoto::of(&root, &photo.raw_path)?;
    let captured_at = parse_now(&photo.captured_at)?;
    let now = parse_now(&photo.now)?;
    let club = club_id(&photo.club)?;
    let call = photo.call.map(stored_call);
    let drill = Drill::open(&root, &photo.player_id, club, now)?;
    drill.check_call(call)?;
    discard_pending(&root, &drill.store, club)?;

    let frame = decode_raw(&taken.0, photo.width, photo.height);
    let reference = drill.reference()?;
    let reading = match &frame {
        Some(frame) => read(frame, reference.as_ref(), drill.label, drill.hand),
        None => Reading {
            outcome: tape::TapeOutcome::NotRead {
                reason: TapeRefusal::DecodeFailed,
                found: None,
            },
            sides: None,
        },
    };
    let fresh = reference.is_none();

    let mut next = drill.state.clone();
    let mut club_strikes = drill.club_strikes()?;
    let mut plan = Plan::default();
    let status = match reading.outcome {
        tape::TapeOutcome::Read(seen) => {
            plan.sides = Some(seen.orientation);
            let crop = jpeg(&seen.found.crop.frame, CROP_JPEG_QUALITY)?;
            for (at, mark) in seen.marks.iter().enumerate() {
                let id = issue(&mut next, &drill.install);
                let place = drill.place(&mut next, seen.new_label && at == 0, true);
                let mut strike = drill.stamp(&next, id, place, captured_at, call);
                strike.offset_h_mm = Some(mark.offset_h_mm);
                strike.offset_v_mm = Some(mark.offset_v_mm);
                strike.source = Some(StrikeSource::Read);
                strike.crop = Some(crop_file(&strike.strike_id));
                drill.land(
                    &mut next,
                    &mut club_strikes,
                    &mut plan,
                    strike,
                    Some(crop.clone()),
                    now,
                    ladder,
                )?;
            }
            plan.reference = Some(seen.found.crop.frame.rgb);
            TapeStatus::Read
        }
        tape::TapeOutcome::NeedsPick(pick) => {
            let id = issue(&mut next, &drill.install);
            let place = drill.place(&mut next, fresh, true);
            let mut strike = drill.stamp(&next, id, place, captured_at, call);
            strike.not_read = Some(TapeNotRead::NotPicked);
            strike.crop = Some(crop_file(&strike.strike_id));
            let crop = jpeg(&pick.found.crop.frame, CROP_JPEG_QUALITY)?;
            plan.pending = Some((
                Pending {
                    kind: PendingKind::NeedsPick,
                    sides: Some(Sides::of(pick.orientation)),
                    strike,
                    ladder,
                },
                crop,
            ));
            plan.reference = Some(pick.found.crop.frame.rgb);
            TapeStatus::NeedsPick
        }
        tape::TapeOutcome::NotRead { reason, found } => {
            let reason = stored_reason(reason)?;
            let id = issue(&mut next, &drill.install);
            // The one refusal whose mark is on the label and accounted for (the module doc).
            let clipped = reason == TapeNotRead::MarkClipped;
            let place = drill.place(&mut next, fresh && clipped, clipped);
            let mut strike = drill.stamp(&next, id, place, captured_at, call);
            strike.not_read = Some(reason);
            let crop = match &found {
                Some(found) => {
                    strike.crop = Some(crop_file(&strike.strike_id));
                    Some(jpeg(&found.crop.frame, CROP_JPEG_QUALITY)?)
                }
                None => None,
            };
            plan.reason = Some(reason);
            match (reason, crop) {
                (TapeNotRead::NoNewMark, Some(crop)) => {
                    plan.pending_raw = found.map(|found| found.crop.frame.rgb);
                    plan.pending = Some((
                        Pending {
                            kind: PendingKind::NoNewMark,
                            sides: reading.sides.map(Sides::of),
                            strike,
                            ladder,
                        },
                        crop,
                    ));
                    TapeStatus::NoNewMark
                }
                // Since M47 a clipped mark waits for a tap like a pick (the plan's P6): its mark is
                // on the label, so the reference moves now.
                (TapeNotRead::MarkClipped, Some(crop)) => {
                    plan.reference = found.map(|found| found.crop.frame.rgb);
                    plan.pending = Some((
                        Pending {
                            kind: PendingKind::Clipped,
                            sides: reading.sides.map(Sides::of),
                            strike,
                            ladder,
                        },
                        crop,
                    ));
                    TapeStatus::NeedsPick
                }
                (_, crop) => {
                    if clipped {
                        plan.reference = found.map(|found| found.crop.frame.rgb);
                    }
                    if reason == TapeNotRead::NoLabel {
                        if let Some(frame) = &frame {
                            plan.failed = Some((
                                format!("tape-{}.jpg", strike.strike_id),
                                jpeg(frame, FAILED_JPEG_QUALITY)?,
                            ));
                        }
                    }
                    drill.land(
                        &mut next,
                        &mut club_strikes,
                        &mut plan,
                        strike,
                        crop,
                        now,
                        ladder,
                    )?;
                    TapeStatus::NotRead
                }
            }
        }
    };
    drill.commit(&mut next, now, &plan)?;
    drill.answer(&next, &club_strikes, &plan, status)
}

/// `pick_mark`'s body: the tap is 0 to 1 across the crop, from its left and its top.
pub(crate) fn pick(
    root: &str,
    pending_id: &str,
    x: f64,
    y: f64,
    now: &str,
) -> Result<TapeOutcome, String> {
    let across = |value: f64| value.is_finite() && (0.0..=1.0).contains(&value);
    if !(across(x) && across(y)) {
        return Err(format!(
            "a tap is from 0 to 1 across the crop, and ({x}, {y}) is not on it"
        ));
    }
    resolve(root, pending_id, Declared::Pick([x, y]), now)
}

/// `declare_off_tape`'s body.
pub(crate) fn declare(root: &str, pending_id: &str, now: &str) -> Result<TapeOutcome, String> {
    resolve(root, pending_id, Declared::OffTape, now)
}

/// What the golfer said of a pending strike.
enum Declared {
    /// The tap, 0 to 1 across the crop.
    Pick([f64; 2]),
    OffTape,
}

/// A pending strike resolved by the golfer's declaration (the module doc).
fn resolve(
    root: &str,
    pending_id: &str,
    declared: Declared,
    now: &str,
) -> Result<TapeOutcome, String> {
    let _one_at_a_time = one_writer();
    let now = parse_now(now)?;
    let root = PathBuf::from(root);
    let pending = read_pending(&root, pending_id)?
        .ok_or_else(|| format!("no strike is waiting under '{pending_id}'"))?;
    let mut strike = pending.strike.clone();
    let drill = Drill::open(&root, &strike.player_id, strike.club, now)?;
    let mut next = drill.state.clone();
    let club = drill.club_state(&next);
    if club.stage != strike.stage || drill.radius_of(club) != strike.level_radius_mm {
        return Err(
            "This club's stage or level has changed since the photo, so its strike \
                    cannot be placed now. The club's next photo stores it as not read."
                .to_string(),
        );
    }
    let mut club_strikes = drill.club_strikes()?;
    if club_strikes.iter().any(|held| held.strike_id == pending_id) {
        // An earlier call stored it and was cut off before it took the pending away.
        remove_pending(&root, pending_id)?;
        return Err(format!("strike '{pending_id}' is already stored"));
    }

    strike.not_read = None;
    let mut drawn = None;
    let mut plan_reference = None;
    let status = match declared {
        Declared::Pick([x, y]) => {
            let sides = pending.sides.ok_or(
                "this photo's sides were not found, so a tap on it cannot be placed; take the \
                 next photo",
            )?;
            let grid = CropGrid::new(drill.label, CROP_PX_PER_MM);
            let printed = grid.to_label_mm([x * grid.width as f64, y * grid.height as f64]);
            let [h, v] = sides.orientation().to_reading_mm(printed);
            drawn = Some(sides.orientation());
            strike.offset_h_mm = Some(h);
            strike.offset_v_mm = Some(v);
            strike.source = Some(StrikeSource::Picked);
            // A `NeedsPick`'s or a clipped mark's place was kept when its photo was taken; a
            // `no_new_mark`'s mark is on the label only now that the golfer says so.
            if pending.kind == PendingKind::NoNewMark {
                (strike.label_id, strike.n_on_label) = drill.place(&mut next, false, true);
            }
            TapeStatus::Picked
        }
        Declared::OffTape => {
            if pending.kind != PendingKind::NoNewMark {
                return Err(
                    "A new mark was seen on this label, so the ball did not miss the \
                            tape. Tap the new mark."
                        .to_string(),
                );
            }
            strike.source = Some(StrikeSource::DeclaredOffTape);
            (strike.label_id, strike.n_on_label) = drill.place(&mut next, false, false);
            TapeStatus::OffTape
        }
    };
    // An answered `no_new_mark`, a miss or a tap on old ink, accounts for the label as photographed,
    // so its crop is the club's reference from here (the plan's P4 finding 5). Left behind, a mark
    // the reader had not counted came back as the next photo's strike.
    if pending.kind == PendingKind::NoNewMark {
        if let Ok(raw) = fs::read(pending_path(&root, pending_id, PENDING_RAW)) {
            plan_reference = Some(raw);
        }
    }
    let crop = fs::read(pending_path(&root, pending_id, PENDING_JPEG)).ok();
    if crop.is_none() {
        if strike.source == Some(StrikeSource::Picked) {
            return Err(format!(
                "the crop strike '{pending_id}' waited with is gone, so no tap on it can be stored"
            ));
        }
        strike.crop = None;
    }
    let mut plan = Plan {
        resolved: Some(pending_id.to_string()),
        sides: drawn,
        reference: plan_reference,
        ..Plan::default()
    };
    drill.land(
        &mut next,
        &mut club_strikes,
        &mut plan,
        strike,
        crop,
        now,
        pending.ladder,
    )?;
    drill.commit(&mut next, now, &plan)?;
    drill.answer(&next, &club_strikes, &plan, status)
}

/// One golfer's drill on one club, as a call finds it.
struct Drill {
    root: PathBuf,
    store: DrillStore,
    install: String,
    club: ClubId,
    category: ClubCategory,
    label: &'static LabelType,
    hand: Handedness,
    /// The state as read, with the club's entry made if it had none: a club's first photo starts its
    /// baseline (C11).
    state: DrillState,
}

impl Drill {
    /// Everything a strike is stamped with that is not the photo's own, or why it cannot be.
    fn open(root: &Path, player_id: &str, club: ClubId, now: Timestamp) -> Result<Drill, String> {
        let install = state::read(root)
            .install_id
            .ok_or("this phone has no install id yet, so no strike can be named")?;
        let hand = golfer_hand(root, player_id)?;
        let category = category_of(club);
        let label = tape_label(category).ok_or_else(|| format!("{NO_LABEL_FITS} ({club})."))?;
        let store = DrillStore::open(root, player_id).map_err(|refused| refused.to_string())?;
        let mut state = store
            .state()
            .map_err(|unreadable| format!("{UNREADABLE} {unreadable}"))?
            .unwrap_or_else(|| DrillState {
                player_id: player_id.to_string(),
                strikes_issued: 0,
                labels_issued: 0,
                clubs: BTreeMap::new(),
                updated_at: now,
            });
        state.clubs.entry(club).or_insert_with(|| ClubDrillState {
            stage: DrillStage::Baseline,
            level: None,
            block: Vec::new(),
            suggestion: None,
            history: Vec::new(),
            label: None,
        });
        Ok(Drill {
            root: root.to_path_buf(),
            store,
            install,
            club,
            category,
            label,
            hand,
            state,
        })
    }

    fn club_state<'a>(&self, state: &'a DrillState) -> &'a ClubDrillState {
        state
            .clubs
            .get(&self.club)
            .expect("Drill::open makes the club's entry")
    }

    fn club_state_mut<'a>(&self, state: &'a mut DrillState) -> &'a mut ClubDrillState {
        state
            .clubs
            .get_mut(&self.club)
            .expect("Drill::open makes the club's entry")
    }

    /// A differential strike is hit at a call, and no other strike is (C19).
    fn check_call(&self, call: Option<StrikeCall>) -> Result<(), String> {
        match (self.club_state(&self.state).stage, call) {
            (DrillStage::Differential, None) => Err(
                "this club is in differential practice, so each photo needs the call it was hit at"
                    .to_string(),
            ),
            (DrillStage::Baseline | DrillStage::Ladder | DrillStage::Recentre, Some(_)) => {
                Err("only a differential strike is hit at a call".to_string())
            }
            _ => Ok(()),
        }
    }

    /// The club's strikes as stored, oldest first.
    fn club_strikes(&self) -> Result<Vec<TapeStrike>, String> {
        Ok(self
            .store
            .strikes(self.club)
            .map_err(|failed| failed.to_string())?
            .strikes)
    }

    /// The club's last crop, at its label type's grid (the plan's P17 finding 5). Bytes of another
    /// length make a reference the reader's diff refuses into a pick, never a reading.
    fn reference(&self) -> Result<Option<Frame>, String> {
        let grid = CropGrid::new(self.label, CROP_PX_PER_MM);
        Ok(self
            .store
            .last(self.club)
            .map_err(|failed| failed.to_string())?
            .map(|rgb| Frame {
                width: grid.width,
                height: grid.height,
                rgb,
            }))
    }

    /// The circle a strike in this stage is judged against: none in the baseline (C11).
    fn radius_of(&self, club: &ClubDrillState) -> Option<f64> {
        match club.stage {
            DrillStage::Baseline => None,
            DrillStage::Ladder | DrillStage::Recentre | DrillStage::Differential => {
                Some(ladder_radii(self.category)[level_or_widest(club.level)])
            }
        }
    }

    /// Where the next mark lands on the club's label (the module doc's counters): a new label when
    /// `fresh` or when the club holds none. `advance` keeps the place, which only a mark accounted
    /// for on the label does.
    fn place(&self, next: &mut DrillState, fresh: bool, advance: bool) -> (String, i64) {
        let held = self.club_state(next).label.clone().filter(|_| !fresh);
        let (label, issued) = match held {
            Some(held) => (
                AppliedLabel {
                    n_on_label: held.n_on_label + 1,
                    ..held
                },
                false,
            ),
            None => (
                AppliedLabel {
                    label_id: label_id(&self.install, next.labels_issued + 1),
                    n_on_label: 1,
                },
                true,
            ),
        };
        let place = (label.label_id.clone(), label.n_on_label);
        if advance {
            if issued {
                next.labels_issued += 1;
            }
            self.club_state_mut(next).label = Some(label);
        }
        place
    }

    /// A strike as the club stands in `next`, with no position, source or reason yet.
    fn stamp(
        &self,
        next: &DrillState,
        strike_id: String,
        (label_id, n_on_label): (String, i64),
        captured_at: Timestamp,
        call: Option<StrikeCall>,
    ) -> TapeStrike {
        let club = self.club_state(next);
        TapeStrike {
            strike_id,
            player_id: next.player_id.clone(),
            club: self.club,
            category: self.category,
            label_type: self.label.id.to_string(),
            label_id,
            n_on_label,
            captured_at,
            stage: club.stage,
            level_radius_mm: self.radius_of(club),
            call,
            offset_h_mm: None,
            offset_v_mm: None,
            source: None,
            not_read: None,
            reader_version: TAPE_READER_VERSION,
            crop: None,
        }
    }

    /// A strike to store: into the plan, and, when it counts and `ladder` is [`Ladder::Count`],
    /// into the club's block, which is judged at its tenth (the module doc's blocks).
    /// [`Ladder::Leave`] stores it and leaves the block, so a full block is not judged and a
    /// waiting suggestion is not replaced.
    fn land(
        &self,
        next: &mut DrillState,
        club_strikes: &mut Vec<TapeStrike>,
        plan: &mut Plan,
        strike: TapeStrike,
        crop: Option<Vec<u8>>,
        now: Timestamp,
        ladder: Ladder,
    ) -> Result<(), String> {
        // Leave stores the strike and does not judge. The stage, the block and a waiting
        // suggestion stay where they were (M50 D17). Count is the path this function had.
        let counts = strike.counts() && ladder == Ladder::Count;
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

    /// The club's full block judged by its stage, its history entry pushed, and the suggestion asked
    /// for after it (the plan's P15 finding 5). Answers the block's result, in `feedback`'s words.
    fn judge(
        &self,
        club: &mut ClubDrillState,
        strikes: &[TapeStrike],
        now: Timestamp,
    ) -> Result<String, String> {
        let refused = |refusal: contracts::ContractError| refusal.to_string();
        let radii = ladder_radii(self.category);
        let block = strikes_named(&club.block, strikes)?;
        let from = club.level;
        let level = level_or_widest(from);
        let result = match club.stage {
            DrillStage::Baseline => {
                let start = start_level(&block, self.category).map_err(refused)?;
                let to = level_or_widest(start);
                club.level = Some(to);
                club.stage = DrillStage::Ladder;
                baseline_tip(
                    baseline_r50(&block, self.label.inscribed_radius_mm),
                    radii[to],
                    start.is_some(),
                )
            }
            DrillStage::Ladder => {
                let judged = judge_block(&block, level, self.category).map_err(refused)?;
                club.level = Some(judged.new_level);
                ladder_result(
                    judged.inside,
                    judged.counted,
                    radii[level],
                    radii[judged.new_level],
                    judged.at_tightest_in,
                    judged.at_widest_out,
                )
            }
            DrillStage::Recentre => {
                let judged = judge_recentre(&block, level, self.category).map_err(refused)?;
                recentre_result(judged.mean, judged.goal_met, radii[level])
            }
            DrillStage::Differential => {
                let judged = judge_differential(&block, level, self.category).map_err(refused)?;
                differential_result(judged.made, judged.counted, judged.fresh_baseline)
            }
        };
        let block = std::mem::take(&mut club.block);
        club.history.push(LevelEntry {
            at: now,
            from,
            to: club.level,
            block,
        });
        club.suggestion = suggestion(self.club, club, strikes).map_err(refused)?;
        Ok(result)
    }

    /// Everything the plan holds, written in the module doc's order.
    fn commit(&self, next: &mut DrillState, now: Timestamp, plan: &Plan) -> Result<(), String> {
        let failed = |what: &str, error: StoreError| format!("could not store {what}: {error}");
        next.updated_at = now;
        if let Some((name, bytes)) = &plan.failed {
            write_file(&Dirs::of(&self.root).app.join("failed").join(name), bytes)
                .map_err(|error| format!("could not keep the photo with no label: {error}"))?;
        }
        if (next.strikes_issued, next.labels_issued)
            != (self.state.strikes_issued, self.state.labels_issued)
        {
            let reserved = DrillState {
                strikes_issued: next.strikes_issued,
                labels_issued: next.labels_issued,
                updated_at: now,
                ..self.state.clone()
            };
            self.store
                .put_state(&reserved)
                .map_err(|error| failed("the drill's counters", error))?;
        }
        if let Some((pending, crop)) = &plan.pending {
            write_pending(&self.root, pending, crop, plan.pending_raw.as_deref())
                .map_err(|error| format!("could not hold the strike for the golfer: {error}"))?;
        }
        for (strike, crop) in &plan.strikes {
            if let Some(crop) = crop.as_ref().filter(|_| strike.crop.is_some()) {
                self.store
                    .put_crop(&strike.strike_id, crop)
                    .map_err(|error| failed("a strike's crop", error))?;
            }
        }
        for (strike, _) in &plan.strikes {
            self.store
                .append_strike(strike)
                .map_err(|error| failed("a strike", error))?;
        }
        if let Some(rgb) = &plan.reference {
            self.store
                .put_last(self.club, rgb)
                .map_err(|error| failed("the club's last crop", error))?;
        }
        self.store
            .put_state(next)
            .map_err(|error| failed("the drill's state", error))?;
        if let Some(id) = &plan.resolved {
            remove_pending(&self.root, id)?;
        }
        Ok(())
    }

    /// The card (C20): the strikes stored, the waiting one, the club's block as it now stands, and
    /// the suggestion a block finished here raised.
    fn answer(
        &self,
        next: &DrillState,
        club_strikes: &[TapeStrike],
        plan: &Plan,
        status: TapeStatus,
    ) -> Result<TapeOutcome, String> {
        let club = self.club_state(next);
        let grid = CropGrid::new(self.label, CROP_PX_PER_MM);
        // The circle the photo was hit at: its first stored strike's, or its waiting strike's.
        let hit_at = match (plan.strikes.first(), &plan.pending) {
            (Some((strike, _)), _) => strike.level_radius_mm,
            (None, Some((pending, _))) => pending.strike.level_radius_mm,
            (None, None) => None,
        };
        let suggestion = match plan.judged {
            Some(_) => self.suggestion_line(club, club_strikes)?,
            None => None,
        };
        let crop_path = match &plan.pending {
            Some((pending, _)) => Some(pending_path(
                &self.root,
                &pending.strike.strike_id,
                PENDING_JPEG,
            )),
            None => plan
                .strikes
                .iter()
                .find(|(strike, _)| strike.crop.is_some())
                .map(|(strike, _)| self.store.crop_path(&strike.strike_id)),
        };
        Ok(TapeOutcome {
            status,
            strikes: plan
                .strikes
                .iter()
                .map(|(strike, _)| card(strike, plan.sides, &grid))
                .collect(),
            pending_id: plan
                .pending
                .as_ref()
                .map(|(pending, _)| pending.strike.strike_id.clone()),
            crop_path: crop_path.map(|path| path.display().to_string()),
            message: plan.reason.map(|reason| reason.sentence().to_string()),
            retake_helps: plan.reason.is_some_and(TapeNotRead::retake_helps),
            block_line: self.block_line(club, club_strikes),
            block_result: plan.judged.clone(),
            suggestion,
            label: label_shape(self.label),
            circle: hit_at.map(|radius| circle_about(&grid, [0.0, 0.0], radius)),
        })
    }

    /// The club's baseline or block so far (C20), with each strike against the circle it is hit at.
    fn block_line(&self, club: &ClubDrillState, strikes: &[TapeStrike]) -> String {
        let block: Vec<&TapeStrike> = club
            .block
            .iter()
            .filter_map(|id| strikes.iter().find(|strike| strike.strike_id == *id))
            .collect();
        let radius = ladder_radii(self.category)[level_or_widest(club.level)];
        let counted = block.len();
        match club.stage {
            DrillStage::Baseline => baseline_progress(counted),
            DrillStage::Ladder => ladder_progress(
                counted,
                block
                    .iter()
                    .filter(|strike| inside(strike, radius) == Some(true))
                    .count(),
            ),
            DrillStage::Recentre => recentre_progress(counted),
            DrillStage::Differential => differential_progress(
                counted,
                block
                    .iter()
                    .filter(|strike| {
                        strike
                            .call
                            .and_then(|call| call_made(strike, call, radius))
                            .unwrap_or(false)
                    })
                    .count(),
            ),
        }
    }

    /// The club's page between photos (C15's `DrillView`).
    fn view(&self, state: &DrillState, strikes: &[TapeStrike]) -> Result<DrillView, String> {
        let club = self.club_state(state);
        Ok(DrillView {
            club: self.club.as_str().to_string(),
            stage: stage_view(club.stage),
            stage_name: stage_name(club.stage).to_string(),
            level_line: level_text(club.level, self.category),
            block_line: self.block_line(club, strikes),
            suggestion: self.suggestion_line(club, strikes)?,
            call_wanted: club.stage == DrillStage::Differential,
        })
    }

    /// The waiting suggestion in words, with why it was made (the plan's P16 finding 4), from the
    /// record as it stood when it was made (the module doc's actions). `strikes` is the club's.
    fn suggestion_line(
        &self,
        club: &ClubDrillState,
        strikes: &[TapeStrike],
    ) -> Result<Option<String>, String> {
        let Some(suggested) = club.suggestion else {
            return Ok(None);
        };
        let last = club
            .history
            .last()
            .ok_or("a suggestion is waiting with no judged block behind it")?;
        let block = strikes_named(&last.block, strikes)?;
        let radii = ladder_radii(self.category);
        let radius = radii[level_or_widest(club.level)];
        let sentence = match suggested {
            Suggestion::Recentre => {
                // The pattern `suggestion` saw: the club's strikes through the judged block's last.
                let through = strikes
                    .iter()
                    .rposition(|strike| last.block.last() == Some(&strike.strike_id))
                    .map_or(0, |end| end + 1);
                match pattern(&strikes[..through]) {
                    Some(found) => {
                        let off = off_centre(&found, radius);
                        recentre_suggestion(found.centre, off.heel_toe, off.high_low)
                    }
                    // Only a record changed since the suggestion was made lands here, and the words
                    // with no number in them still say why it was.
                    None => recentre_suggestion((0.0, 0.0), false, false),
                }
            }
            Suggestion::Differential => {
                let why = match block.first().map(|strike| strike.stage) {
                    Some(DrillStage::Baseline) => DifferentialWhy::Baseline,
                    // `analysis::drill::suggestion` raises it after a baseline or a ladder block only.
                    Some(DrillStage::Ladder | DrillStage::Recentre | DrillStage::Differential) => {
                        DifferentialWhy::AtWidest
                    }
                    None => {
                        return Err("a judged block in the drill's record names no strikes".into())
                    }
                };
                // Index 0 is every table's widest circle (`ladder_radii`'s doc).
                differential_suggestion(why, radii[0])
            }
            Suggestion::ReturnToLadder => return_to_ladder_suggestion(radius),
            Suggestion::FreshBaseline => {
                let judged = judge_differential(&block, level_or_widest(last.from), self.category)
                    .map_err(|refused| refused.to_string())?;
                fresh_baseline_suggestion(judged.made, judged.counted)
            }
        };
        Ok(Some(sentence))
    }

    /// The club moved to `stage` at its level (the module doc's actions): its waiting strike stored,
    /// its block abandoned and its suggestion cleared. The stage it is in changes nothing.
    fn change_stage(&self, next: &mut DrillState, stage: DrillStage) -> Result<(), String> {
        let club = self.club_state_mut(next);
        if club.stage == stage {
            return Ok(());
        }
        if club.level.is_none() && stage != DrillStage::Baseline {
            return Err(NO_LEVEL_TO_LEAVE.to_string());
        }
        discard_pending(&self.root, &self.store, self.club)?;
        club.stage = stage;
        club.block.clear();
        club.suggestion = None;
        Ok(())
    }

    /// The state written whole, stamped `now`: an action's one write.
    fn save(&self, next: &mut DrillState, now: Timestamp) -> Result<(), String> {
        next.updated_at = now;
        self.store
            .put_state(next)
            .map_err(|error| format!("could not store the drill's state: {error}"))
    }
}

/// The refusal for a stage past the baseline before the club's first baseline sets a level, which
/// `ClubDrillState` refuses (the module doc's actions).
const NO_LEVEL_TO_LEAVE: &str = "This club's first baseline has not set its level yet, so it \
                                 stays in the baseline until the baseline's last strike.";

/// The refusal for an answer when no suggestion waits.
const NO_SUGGESTION: &str = "No suggestion is waiting for this club.";

/// `drill_clubs`' body: the bag in bag order, each club with its label and its place in the drill.
pub(crate) fn clubs(root: &str, player_id: &str) -> Result<Vec<DrillClubView>, String> {
    let root = Path::new(root);
    let Some(bag) = BagStore::new(Dirs::of(root).golfers).get(player_id) else {
        return Ok(Vec::new());
    };
    let state = DrillStore::open(root, player_id)
        .map_err(|refused| refused.to_string())?
        .state()
        .map_err(|unreadable| format!("{UNREADABLE} {unreadable}"))?;
    Ok(bag
        .club_ids()
        .into_iter()
        .map(|club| {
            let category = category_of(club);
            let label = tape_label(category);
            let held = state.as_ref().and_then(|state| state.clubs.get(&club));
            let line = match (label, held) {
                (None, _) => NO_LABEL_FITS.to_string(),
                (Some(_), Some(held)) => level_text(held.level, category),
                (Some(_), None) => NO_LEVEL_YET.to_string(),
            };
            let held = held.filter(|_| label.is_some());
            DrillClubView {
                club: club.as_str().to_string(),
                category: category.as_str().to_string(),
                category_name: category_name(category).to_string(),
                label_type: label.map(|label| label.id.to_string()),
                can_start: label.is_some(),
                stage: held.map(|held| stage_view(held.stage)),
                stage_name: held.map(|held| stage_name(held.stage).to_string()),
                line,
            }
        })
        .collect())
}

/// `start_drill`'s body. Writes nothing (the module doc's actions).
pub(crate) fn start(
    root: &str,
    player_id: &str,
    club: &str,
    now: &str,
) -> Result<DrillView, String> {
    let _one_at_a_time = one_writer();
    let now = parse_now(now)?;
    let club = club_id(club)?;
    let drill = Drill::open(Path::new(root), player_id, club, now)?;
    drill.view(&drill.state, &drill.club_strikes()?)
}

/// `answer_suggestion`'s body.
pub(crate) fn answer_suggestion(
    root: &str,
    player_id: &str,
    club: &str,
    accept: bool,
    now: &str,
) -> Result<DrillView, String> {
    let _one_at_a_time = one_writer();
    let now = parse_now(now)?;
    let club = club_id(club)?;
    let drill = Drill::open(Path::new(root), player_id, club, now)?;
    let mut next = drill.state.clone();
    let suggested = drill.club_state(&next).suggestion.ok_or(NO_SUGGESTION)?;
    if accept {
        drill.change_stage(&mut next, stage_taken(suggested))?;
    }
    drill.club_state_mut(&mut next).suggestion = None;
    drill.save(&mut next, now)?;
    drill.view(&next, &drill.club_strikes()?)
}

/// `set_stage`'s body.
pub(crate) fn set_stage(
    root: &str,
    player_id: &str,
    club: &str,
    stage: StageView,
    now: &str,
) -> Result<DrillView, String> {
    let _one_at_a_time = one_writer();
    let now = parse_now(now)?;
    let club = club_id(club)?;
    let drill = Drill::open(Path::new(root), player_id, club, now)?;
    let mut next = drill.state.clone();
    let stage = stored_stage(stage);
    if drill.club_state(&next).stage != stage {
        drill.change_stage(&mut next, stage)?;
        drill.save(&mut next, now)?;
    }
    drill.view(&next, &drill.club_strikes()?)
}

/// The stage an accepted suggestion moves the club to (C13). A fresh baseline keeps the club's
/// level until it is judged, and the ladder starts from what it sets (the plan's P15 finding 5).
fn stage_taken(suggested: Suggestion) -> DrillStage {
    match suggested {
        Suggestion::Recentre => DrillStage::Recentre,
        Suggestion::Differential => DrillStage::Differential,
        Suggestion::ReturnToLadder => DrillStage::Ladder,
        Suggestion::FreshBaseline => DrillStage::Baseline,
    }
}

/// The label a club's category takes, or `None` for a category no label fits and so with no ladder
/// (the putter, the plan's P3 finding 8).
fn tape_label(category: ClubCategory) -> Option<&'static LabelType> {
    match tape::category_label(category.as_str()) {
        Some(CategoryLabel::Label(label)) if !ladder_radii(category).is_empty() => Some(label),
        _ => None,
    }
}

/// A club's level line, or [`NO_LEVEL_YET`] before its first baseline sets one. A validated
/// `DrillState` holds no level past its table, so `level_line`'s `None` is only ever that case's.
fn level_text(level: Option<usize>, category: ClubCategory) -> String {
    level
        .and_then(|level| level_line(level, category))
        .unwrap_or_else(|| NO_LEVEL_YET.to_string())
}

/// The stage as Dart sees it.
fn stage_view(stage: DrillStage) -> StageView {
    match stage {
        DrillStage::Baseline => StageView::Baseline,
        DrillStage::Ladder => StageView::Ladder,
        DrillStage::Recentre => StageView::Recentre,
        DrillStage::Differential => StageView::Differential,
    }
}

/// The stage as stored.
fn stored_stage(stage: StageView) -> DrillStage {
    match stage {
        StageView::Baseline => DrillStage::Baseline,
        StageView::Ladder => DrillStage::Ladder,
        StageView::Recentre => DrillStage::Recentre,
        StageView::Differential => DrillStage::Differential,
    }
}

/// The strikes `ids` name, in that order, or a refusal naming one that is not stored.
fn strikes_named(ids: &[String], strikes: &[TapeStrike]) -> Result<Vec<TapeStrike>, String> {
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

/// What one call writes, gathered before anything is (the module doc's order).
#[derive(Default)]
struct Plan {
    /// The strikes to append, in the order they landed, each with its crop's JPEG.
    strikes: Vec<(TapeStrike, Option<Vec<u8>>)>,
    /// A strike to hold for the golfer, and its crop's JPEG.
    pending: Option<(Pending, Vec<u8>)>,
    /// The held strike's crop as raw RGB, for a `no_new_mark`, so that the golfer's answer can make
    /// it the club's reference. [M47 P6]
    pending_raw: Option<Vec<u8>>,
    /// The club's next reference, raw RGB.
    reference: Option<Vec<u8>>,
    /// A photo kept in `.app/failed/`: its name and its JPEG.
    failed: Option<(String, Vec<u8>)>,
    /// The pending strike this call resolved, to take away once it is stored.
    resolved: Option<String>,
    /// Why the photo placed nothing, for the card.
    reason: Option<TapeNotRead>,
    /// The result of a block this call finished.
    judged: Option<String>,
    /// Which way the club lay across the crop of the strikes this call stored, when a reading or a
    /// tap placed them: what draws their dots on it.
    sides: Option<Orientation>,
}

/// One strike on the card, its dot drawn on the crop through `sides`.
fn card(strike: &TapeStrike, sides: Option<Orientation>, grid: &CropGrid) -> TapeStrikeCard {
    let verdict = match (strike.stage, strike.level_radius_mm) {
        (DrillStage::Differential, Some(radius)) => strike
            .call
            .and_then(|call| call_made(strike, call, radius).map(|made| call_verdict(call, made))),
        (DrillStage::Ladder | DrillStage::Recentre, Some(radius)) => {
            inside(strike, radius).map(|inside| inside_verdict(inside, radius))
        }
        _ => None,
    };
    TapeStrikeCard {
        strike_id: strike.strike_id.clone(),
        position: position_line(strike),
        verdict,
        dot: sides
            .zip(strike.position())
            .map(|(sides, (h, v))| across(grid, sides.to_printed_mm([h, v]))),
    }
}

/// The next strike id (C8).
fn issue(next: &mut DrillState, install: &str) -> String {
    next.strikes_issued += 1;
    strike_id(install, next.strikes_issued)
}

/// The baseline's R50 (C11): the median of its strikes' distances from the label's centre, or `None`
/// when a strike declared off the tape leaves the median unknown (the module doc, and the plan's P15
/// finding 4).
///
/// A declared strike lies past `inscribed_mm`, the label's inscribed radius, so it sorts after every
/// distance at or inside it. The median is known when the order statistics `stats::percentile` reads
/// all lie at or inside it: those are then the placed distances, in order. Each declared strike stands
/// in as `f64::MAX`, which sorts last and, when it is read at all, is read with no weight, so the
/// answer is `percentile`'s own.
pub(crate) fn baseline_r50(block: &[TapeStrike], inscribed_mm: f64) -> Option<f64> {
    let mut distances: Vec<f64> = block
        .iter()
        .filter_map(TapeStrike::position)
        .map(|(h, v)| h.hypot(v))
        .collect();
    let declared = block
        .iter()
        .filter(|strike| strike.source == Some(StrikeSource::DeclaredOffTape))
        .count();
    distances.sort_by(f64::total_cmp);
    if declared > 0 {
        let n = distances.len() + declared;
        // `percentile`'s position for the median, and the highest index it reads with weight.
        let highest = (0.5 * (n - 1) as f64).ceil() as usize;
        if distances
            .get(highest)
            .is_none_or(|&distance| distance > inscribed_mm)
        {
            return None;
        }
    }
    distances.extend(std::iter::repeat_n(f64::MAX, declared));
    stats::percentile(&distances, 0.5)
}

/// The call as stored.
fn stored_call(call: DrillCall) -> StrikeCall {
    match call {
        DrillCall::Heel => StrikeCall::Heel,
        DrillCall::Centre => StrikeCall::Centre,
        DrillCall::Toe => StrikeCall::Toe,
    }
}

/// The reader's reason as a stored one, by the wire name both spell (`contracts::drill`'s
/// `TapeNotRead` doc), as `golf-lab read-tape` maps it.
fn stored_reason(reason: TapeRefusal) -> Result<TapeNotRead, String> {
    serde_json::from_value(serde_json::Value::from(reason.as_str())).map_err(|_| {
        format!(
            "the reader gave '{}', which no stored strike can name",
            reason.as_str()
        )
    })
}

/// The photo Swift wrote for this call, Rust's once [`TakenPhoto::of`] accepts its path, and
/// removed when this is dropped, whatever the answer (the module doc).
pub(crate) struct TakenPhoto(pub(crate) PathBuf);

impl TakenPhoto {
    /// Refuses a path that is not a file directly under `<root>/.app/tmp/`, touching nothing.
    pub(crate) fn of(root: &Path, raw_path: &str) -> Result<TakenPhoto, String> {
        let path = PathBuf::from(raw_path);
        let tmp = Dirs::of(root).app.join(TMP_DIR);
        if path.parent() != Some(tmp.as_path()) || path.file_name().is_none() {
            return Err(format!(
                "a photo is taken from {}, where Swift writes it, and not from {raw_path}",
                tmp.display()
            ));
        }
        Ok(TakenPhoto(path))
    }
}

impl Drop for TakenPhoto {
    fn drop(&mut self) {
        // Already gone is what this wants; any other failure leaves a file in `tmp/`, which a
        // refusal here could not mend.
        let _ = fs::remove_file(&self.0);
    }
}

/// Raw RGBA, `width × height` pixels with no header, as RGB, or `None` when the file cannot be read
/// or is not that size: `decode_failed`. The alpha is dropped in place, since a 12 MP photo is 48 MB
/// before it and the finder holds more than that again (the plan's P9 finding 13).
pub(crate) fn decode_raw(path: &Path, width: i64, height: i64) -> Option<Frame> {
    let width = usize::try_from(width).ok().filter(|width| *width > 0)?;
    let height = usize::try_from(height).ok().filter(|height| *height > 0)?;
    let pixels = width.checked_mul(height)?;
    let mut bytes = fs::read(path).ok()?;
    if bytes.len() != pixels.checked_mul(4)? {
        return None;
    }
    for pixel in 1..pixels {
        bytes.copy_within(pixel * 4..pixel * 4 + 3, pixel * 3);
    }
    bytes.truncate(pixels * 3);
    Some(Frame {
        width,
        height,
        rgb: bytes,
    })
}

/// A frame as a JPEG at `quality` (C16's `jpeg-encoder`).
pub(crate) fn jpeg(frame: &Frame, quality: u8) -> Result<Vec<u8>, String> {
    let too_large = || {
        format!(
            "a {} by {} image is too large for a JPEG",
            frame.width, frame.height
        )
    };
    let width = u16::try_from(frame.width).map_err(|_| too_large())?;
    let height = u16::try_from(frame.height).map_err(|_| too_large())?;
    let mut bytes = Vec::new();
    jpeg_encoder::Encoder::new(&mut bytes, quality)
        .encode(&frame.rgb, width, height, jpeg_encoder::ColorType::Rgb)
        .map_err(|failed| format!("could not encode an image as JPEG: {failed}"))?;
    Ok(bytes)
}

/// The golfer's hand, as `impact` spells it, or a refusal for a golfer not on this phone.
pub(crate) fn golfer_hand(root: &Path, player_id: &str) -> Result<Handedness, String> {
    let golfer = GolferStore::new(Dirs::of(root).golfers)
        .get(player_id)
        .ok_or_else(|| format!("golfer '{player_id}' is not on this phone"))?;
    // `impact` cannot see `contracts`, so the two spellings of a hand meet here (P10 finding 10).
    Ok(match golfer.handedness {
        GolferHand::Right => Handedness::Right,
        GolferHand::Left => Handedness::Left,
    })
}

// --- Drawing the label (C20) [M46 P20] ---------------------------------------------------------------

/// A point in the label's printed frame, millimetres about the cross, as a point across the crop:
/// `api::drill`'s frame, the one [`pick`] reads a tap in. Through the crop's own grid rather than the
/// label's measured size, because the crop is that grid's pixels, rounded, and a tap is a share of them.
fn across(grid: &CropGrid, printed_mm: [f64; 2]) -> LabelPoint {
    let [x, y] = grid.to_crop_px(printed_mm);
    LabelPoint {
        x: x / grid.width as f64,
        y: y / grid.height as f64,
    }
}

/// A circle of `radius_mm` about a point in the printed frame, as [`LabelCircle`] spans it.
fn circle_about(grid: &CropGrid, centre_mm: [f64; 2], radius_mm: f64) -> LabelCircle {
    let centre = across(grid, centre_mm);
    let px = radius_mm * grid.px_per_mm;
    LabelCircle {
        x: centre.x,
        y: centre.y,
        rx: px / grid.width as f64,
        ry: px / grid.height as f64,
    }
}

/// A label type's outline and cross, across its crop.
fn label_shape(label: &LabelType) -> LabelShape {
    let grid = CropGrid::new(label, CROP_PX_PER_MM);
    LabelShape {
        label_type: label.id.to_string(),
        aspect: grid.width as f64 / grid.height as f64,
        outline: label
            .outline_mm
            .iter()
            .map(|&point| across(&grid, point))
            .collect(),
        cross: across(&grid, [0.0, 0.0]),
    }
}

// --- The progress views (C20, C21, D10, D13) [M46 P20] ---------------------------------------------

/// The heat map's cells, millimetres a side: C21's.
pub const HEAT_CELL_MM: f64 = 2.0;

/// The heat map's Gaussian kernel, its standard deviation in millimetres. **C21's, provisional**: about
/// one and a half cells, so a lone strike shows as a spot a few cells wide rather than one cell. What
/// revises it is P25's first look at a real heat map, and P29's measured reading error, since a
/// kernel narrower than the reader resolves draws a precision the readings do not have.
pub const HEAT_SIGMA_MM: f64 = 3.0;

/// The refusal for a progress view over a drill state that cannot be read (the plan's P17 finding
/// 4): never shown as no progress.
pub(crate) const UNREADABLE_PROGRESS: &str =
    "The drill's record on this phone cannot be read, so its progress cannot be shown.";

/// What a progress view reads, read strictly and once: the golfer's hand, the drill's state, and
/// every stored strike in the order it was stored. `pub(crate)` since M45 P26, for the club view's
/// right drawer, which reads it under the one lock it reads everything else under.
pub(crate) struct Record {
    hand: Handedness,
    state: Option<DrillState>,
    strikes: Vec<TapeStrike>,
    /// `StrikeLog::skipped`: lines that could not be read, counted over the whole file.
    skipped: usize,
    /// Where the strikes' crops are, which a strike row names. Opening it reads nothing.
    store: DrillStore,
}

impl Record {
    /// Read strictly: refused for a golfer not on this phone, or a state that cannot be read. Its
    /// caller holds `one_writer()`.
    pub(crate) fn read(root: &Path, player_id: &str) -> Result<Record, String> {
        let hand = golfer_hand(root, player_id)?;
        let store = DrillStore::open(root, player_id).map_err(|refused| refused.to_string())?;
        let state = store
            .state()
            .map_err(|unreadable| format!("{UNREADABLE_PROGRESS} {unreadable}"))?;
        let log = store.all_strikes().map_err(|failed| failed.to_string())?;
        Ok(Record {
            hand,
            state,
            strikes: log.strikes,
            skipped: log.skipped,
            store,
        })
    }
}

/// How a progress view lays the label: stuck logo-up on the golfer's club and seen face-on, shaft
/// up, so the toe is on the left for a right-handed golfer (C4). A strike's reading frame is the same
/// whichever way up its label was stuck (`impact::tape`'s module doc), so drawing every strike
/// through this one orientation puts it where it sat on its own label, on a label drawn as printed.
///
/// The golfer's hand rather than the reader's sides, because a view pools strikes from many photos
/// and needs one picture for all of them, and the hand is the one thing they share.
fn face_on(hand: Handedness) -> Orientation {
    Orientation {
        toe_printed_right: hand == Handedness::Left,
        top_line_printed_top: true,
    }
}

/// The view every progress view starts from: `strikes` on `label`, with their pattern and heat map.
/// The club's circle, level and history, or the category's clubs, are its caller's to add.
///
/// `strikes` are in the order the pattern's window reads them, oldest first.
fn progress(
    title: String,
    label: &LabelType,
    hand: Handedness,
    strikes: &[&TapeStrike],
    skipped: usize,
) -> ProgressView {
    let grid = CropGrid::new(label, CROP_PX_PER_MM);
    let drawn = face_on(hand);
    let printed = |(h, v): (f64, f64)| drawn.to_printed_mm([h, v]);
    let numbers = numbered(strikes);
    let dots = strikes
        .iter()
        .filter_map(|strike| {
            Some(StrikeDot {
                number: numbers(&strike.strike_id),
                at: across(&grid, printed(strike.position()?)),
                stage: stage_view(strike.stage),
            })
        })
        .collect();
    // The strikes the pattern takes before its window: placed, and aimed at centre (C12). The heat
    // map is drawn from every one of them, and both show from the same count (C21).
    let aimed: Vec<[f64; 2]> = strikes
        .iter()
        .filter(|strike| in_pattern(strike.stage))
        .filter_map(|strike| strike.position())
        .map(printed)
        .collect();
    let pattern = pattern(strikes.iter().copied()).map(|found| {
        let centre = printed(found.centre);
        PatternView {
            centre: across(&grid, centre),
            spread: circle_about(&grid, centre, found.spread),
            centre_line: pattern_centre_line(found.centre),
            spread_line: spread_line(found.spread),
            r50_line: r50_line(found.r50),
        }
    });
    let heat_map_needs = heat_map_needs(aimed.len());
    let heat_map = match heat_map_needs {
        Some(_) => None,
        None => heat_map(&grid, label, &aimed),
    };
    let (left_side, right_side) = if drawn.toe_printed_right {
        (HEEL_SIDE, TOE_SIDE)
    } else {
        (TOE_SIDE, HEEL_SIDE)
    };
    ProgressView {
        title,
        label: label_shape(label),
        left_side: left_side.to_string(),
        right_side: right_side.to_string(),
        circle: None,
        level_line: None,
        dots,
        pattern,
        pattern_needs: pattern_needs(aimed.len()),
        heat_map,
        heat_map_needs,
        history: Vec::new(),
        strikes: Vec::new(),
        clubs: Vec::new(),
        record_note: skipped_lines(skipped),
    }
}

/// `strikes` in the order their photos were taken, ties by the order they were issued (the strike
/// id's number): the order the golfer took them in (the M47 plan's D4). [M47 P6]
fn in_capture_order<'a>(strikes: &[&'a TapeStrike]) -> Vec<&'a TapeStrike> {
    let mut ordered = strikes.to_vec();
    ordered.sort_by(|a, b| {
        a.captured_at
            .cmp(&b.captured_at)
            .then_with(|| issued(&a.strike_id).cmp(&issued(&b.strike_id)))
    });
    ordered
}

/// A strike id's issue number, `<install>-<N>`'s `N`, or 0 for one that has none.
fn issued(strike_id: &str) -> u64 {
    strike_id
        .rsplit('-')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// Each strike's number among `strikes` by [`in_capture_order`], from 1, looked up by id.
fn numbered<'a>(strikes: &[&'a TapeStrike]) -> impl Fn(&str) -> i64 + 'a {
    let order: Vec<String> = in_capture_order(strikes)
        .into_iter()
        .map(|strike| strike.strike_id.clone())
        .collect();
    move |id: &str| {
        order
            .iter()
            .position(|held| held == id)
            .map_or(0, |at| at as i64 + 1)
    }
}

/// A club's strikes as the progress view lists them, numbered by [`in_capture_order`], each worded
/// as the card words it and drawn on its own crop, logo-up, by the golfer's hand. [M47 P6]
fn strike_rows(
    strikes: &[&TapeStrike],
    hand: Handedness,
    label: &LabelType,
    store: &DrillStore,
) -> Vec<StrikeRow> {
    let grid = CropGrid::new(label, CROP_PX_PER_MM);
    in_capture_order(strikes)
        .into_iter()
        .enumerate()
        .map(|(at, strike)| {
            let card = card(strike, Some(Orientation::of_hand(hand)), &grid);
            StrikeRow {
                number: at as i64 + 1,
                strike_id: strike.strike_id.clone(),
                taken: taken_text(&strike.captured_at),
                position: card.position,
                verdict: card.verdict,
                dot: card.dot,
                crop_path: strike
                    .crop
                    .as_ref()
                    .map(|_| store.crop_path(&strike.strike_id).display().to_string()),
            }
        })
        .collect()
}

/// When a photo was taken, at its own offset: "Nov 14, 3:24 pm". [M47 P6]
fn taken_text(at: &Timestamp) -> String {
    // `isoformat` writes the local time at the value's own offset: `2026-11-14T15:24:35-06:00`.
    let text = at.isoformat();
    let field = |from: usize, to: usize| text.get(from..to).and_then(|f| f.parse::<u32>().ok());
    let (Some(month), Some(day), Some(hour), Some(minute)) =
        (field(5, 7), field(8, 10), field(11, 13), field(14, 16))
    else {
        return text;
    };
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let name = MONTHS[(month.clamp(1, 12) - 1) as usize];
    let (twelve, half) = match hour {
        0 => (12, "am"),
        1..=11 => (hour, "am"),
        12 => (12, "pm"),
        _ => (hour - 12, "pm"),
    };
    format!("{name} {day}, {twelve}:{minute:02} {half}")
}

/// C21's heat map of `strikes`, printed-frame millimetres: each cell's sum of a Gaussian of
/// [`HEAT_SIGMA_MM`] about every strike, at the cell's centre, over the peak cell's, so the densest
/// cell is exactly 1 (a value over itself). `None` with no strike, whose peak is 0.
fn heat_map(grid: &CropGrid, label: &LabelType, strikes: &[[f64; 2]]) -> Option<HeatMapView> {
    let columns = (label.width_mm / HEAT_CELL_MM).ceil() as usize;
    let rows = (label.height_mm / HEAT_CELL_MM).ceil() as usize;
    let spread = 2.0 * HEAT_SIGMA_MM * HEAT_SIGMA_MM;
    let density: Vec<Vec<f64>> = (0..rows)
        .map(|row| {
            let y = grid.top_mm - (row as f64 + 0.5) * HEAT_CELL_MM;
            (0..columns)
                .map(|column| {
                    let x = grid.left_mm + (column as f64 + 0.5) * HEAT_CELL_MM;
                    strikes
                        .iter()
                        .map(|&[sx, sy]| (-((x - sx).powi(2) + (y - sy).powi(2)) / spread).exp())
                        .sum()
                })
                .collect()
        })
        .collect();
    let peak = density.iter().flatten().copied().fold(0.0, f64::max);
    if !(peak.is_finite() && peak > 0.0) {
        return None;
    }
    let cell_px = HEAT_CELL_MM * grid.px_per_mm;
    Some(HeatMapView {
        rows: density
            .into_iter()
            .map(|row| row.into_iter().map(|value| value / peak).collect())
            .collect(),
        cell_width: cell_px / grid.width as f64,
        cell_height: cell_px / grid.height as f64,
    })
}

/// A club's judged blocks as rows, each level as its circle (the plan's P16 finding 5). A level is
/// read through today's table, as every level line is.
fn history(
    judged: &[LevelEntry],
    strikes: &[&TapeStrike],
    category: ClubCategory,
) -> Vec<HistoryRow> {
    let radii = ladder_radii(category);
    let circle = |level: Option<usize>| match level.and_then(|level| radii.get(level)) {
        Some(&radius) => radius_text(radius),
        None => NO_LEVEL.to_string(),
    };
    judged
        .iter()
        .map(|entry| HistoryRow {
            date: entry.at.date_ymd(),
            // A judged block holds one stage (the module doc's blocks), so its first strike found
            // names it.
            stage: entry
                .block
                .iter()
                .find_map(|id| strikes.iter().find(|strike| strike.strike_id == *id))
                .map(|strike| stage_name(strike.stage).to_string()),
            from: circle(entry.from),
            to: circle(entry.to),
        })
        .collect()
}

/// `drill_progress`'s body. Reads under `one_writer()`, as `start` does, so that it never sees half
/// of a strike being stored. Writes nothing.
pub(crate) fn club_progress(
    root: &str,
    player_id: &str,
    club: &str,
) -> Result<ProgressView, String> {
    club_progress_cut(root, player_id, club, None)
}

/// [`club_progress`] inside a named window. All time is [`club_progress`]. Every other window is
/// [`golf_core::window::span_for_window`], so this body does not invent midnight. [M55 P5]
///
/// `now` is parsed even for All time, so a caller cannot pass a time the rest of the facade
/// would refuse. The offset is minutes east of UTC, the same unit as `Timestamp::offset_minutes`.
/// The cut is the strike's `captured_at`. A stamp at either end is inside.
pub(crate) fn club_progress_for_window(
    root: &str,
    player_id: &str,
    club: &str,
    window: NamedWindow,
    now: &str,
    offset_minutes: i64,
) -> Result<ProgressView, String> {
    let now = parse_now(now)?;
    let offset = i16::try_from(offset_minutes)
        .map_err(|_| format!("offset {offset_minutes} is not minutes east of UTC"))?;
    match golf_core::window::span_for_window(core_window(window), now, offset) {
        None => club_progress(root, player_id, club),
        Some(span) => club_progress_cut(root, player_id, club, Some(span)),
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

/// The walk [`club_progress`] and [`club_progress_for_window`] share. `span` of `None` is all time.
fn club_progress_cut(
    root: &str,
    player_id: &str,
    club: &str,
    span: Option<ProfileSpan>,
) -> Result<ProgressView, String> {
    let _one_at_a_time = one_writer();
    let club = club_id(club)?;
    let label =
        tape_label(category_of(club)).ok_or_else(|| format!("{NO_LABEL_FITS} ({club})."))?;
    let record = Record::read(Path::new(root), player_id)?;
    // In the order they were stored, which for one club is the order its photos were taken: a
    // waiting strike is stored before the club's next photo is read. So this is the pattern the
    // drill judged by.
    let all: Vec<&TapeStrike> = record
        .strikes
        .iter()
        .filter(|strike| strike.club == club)
        .collect();
    let strikes: Vec<&TapeStrike> = all
        .iter()
        .copied()
        .filter(|strike| span.is_none_or(|span| span.contains(strike.captured_at)))
        .collect();
    let held = record
        .state
        .as_ref()
        .and_then(|state| state.clubs.get(&club));
    let judged = held.map(|held| held.history.as_slice()).unwrap_or_default();
    let mut view = club_view(
        &record,
        club,
        label,
        &strikes,
        held.and_then(|held| held.level),
        judged,
    );
    // History names a judged block from the strikes it holds. A window that dropped those
    // strikes would leave the stage blank, so the lookup stays on every strike of the club.
    view.history = history(judged, &all, category_of(club));
    Ok(view)
}

/// One club's progress over `strikes`, the club's own in store order, at `level`, with `judged`'s
/// blocks as its history: `drill_progress`'s view, and since M45 P26 one stint's of it.
fn club_view(
    record: &Record,
    club: ClubId,
    label: &LabelType,
    strikes: &[&TapeStrike],
    level: Option<usize>,
    judged: &[LevelEntry],
) -> ProgressView {
    let category = category_of(club);
    let mut view = progress(
        club.as_str().to_string(),
        label,
        record.hand,
        strikes,
        record.skipped,
    );
    let grid = CropGrid::new(label, CROP_PX_PER_MM);
    view.circle = level
        .and_then(|level| ladder_radii(category).get(level))
        .map(|&radius| circle_about(&grid, [0.0, 0.0], radius));
    view.level_line = Some(level_text(level, category));
    view.history = history(judged, strikes, category);
    view.strikes = strike_rows(strikes, record.hand, label, &record.store);
    view
}

/// One physical club's progress, for the club view's right drawer (M45 P26): `drill_progress`'s
/// view of its slot, over the strikes the stint is credited with (`analysis::gear`'s cut, so a
/// strike before the slot's first entry is no club's) and the judged blocks it is credited with
/// (`blocks_of`), at the level the last of those left it. `None` for a club no label fits.
///
/// **The level is the stint's own, not the slot's.** The drill keeps one level per slot and steps
/// whichever club is in it, so after a swap the state's level is the earlier club's until the new
/// one finishes a block. A club's view shows what its own blocks did, so a club that never changed
/// answers `drill_progress`'s view exactly, and a new one says it has no level yet.
pub(crate) fn stint_progress(record: &Record, stint: &Stint) -> Option<ProgressView> {
    let club = stint.club();
    let label = tape_label(category_of(club))?;
    let strikes = credited(record, stint);
    let judged = record
        .state
        .as_ref()
        .and_then(|state| state.clubs.get(&club))
        .map(|held| blocks_of(&held.history, &record.strikes, stint))
        .unwrap_or_default();
    let level = judged.last().and_then(|entry| entry.to);
    Some(club_view(record, club, label, &strikes, level, &judged))
}

/// The strikes one stint is credited with, in the order they were stored: what [`stint_progress`]
/// draws and [`stint_placed`] places, cut in one place so the two cannot disagree. [M45 P27]
fn credited<'a>(record: &'a Record, stint: &Stint) -> Vec<&'a TapeStrike> {
    record
        .strikes
        .iter()
        .filter(|strike| stint.credits(*strike))
        .collect()
}

/// One strike as the club view's face map places it (M45 P27).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Placed {
    /// Its dot's number in [`stint_progress`]'s view, by when its photo was taken.
    pub(crate) number: i64,
    /// Where it landed on its label, `TapeStrike`'s own offsets: + toward the toe and + toward the
    /// top line, millimetres from the label's printed centre.
    pub(crate) offset_h_mm: f64,
    pub(crate) offset_v_mm: f64,
    /// Aimed at centre, so the heat map draws it (`in_pattern`, C12), as [`progress`]'s does.
    pub(crate) in_heat_map: bool,
}

/// The strikes [`stint_progress`] draws as dots, in the order it draws them, each with its dot's
/// number: every strike the stint is credited with that has a position. So the face map's dots and
/// the impact section's are one set under one numbering, and the two heat maps draw the same
/// strikes. [M45 P27]
pub(crate) fn stint_placed(record: &Record, stint: &Stint) -> Vec<Placed> {
    let strikes = credited(record, stint);
    let numbers = numbered(&strikes);
    strikes
        .iter()
        .filter_map(|strike| {
            let (offset_h_mm, offset_v_mm) = strike.position()?;
            Some(Placed {
                number: numbers(&strike.strike_id),
                offset_h_mm,
                offset_v_mm,
                in_heat_map: in_pattern(strike.stage),
            })
        })
        .collect()
}

/// Does the drill fit a label to this club, so that its strikes can be drawn at all? [M45 P26]
pub(crate) fn fits(club: ClubId) -> bool {
    tape_label(category_of(club)).is_some()
}

/// `photo_order`'s body. [M47 P6]
pub(crate) fn photo_order(captured_at: &[String]) -> Result<Vec<i64>, String> {
    let mut times = Vec::with_capacity(captured_at.len());
    for (at, text) in captured_at.iter().enumerate() {
        let time = Timestamp::parse(text)
            .map_err(|refused| format!("photo {} was taken at no time: {refused}", at + 1))?;
        times.push((time, at));
    }
    // Stable, so photos taken in the same instant keep the order they were picked in.
    times.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(times.into_iter().map(|(_, at)| at as i64).collect())
}

/// `category_progress`'s body (D10). Its clubs are those of the category with a drill state, in bag
/// order, whether or not they are in the bag today, since their strikes are in the pool. Writes
/// nothing.
pub(crate) fn category_progress(
    root: &str,
    player_id: &str,
    category: &str,
) -> Result<ProgressView, String> {
    category_progress_cut(root, player_id, category, None)
}

/// [`category_progress`] inside a named window. All time is [`category_progress`]. Every other
/// window is [`golf_core::window::span_for_window`], so this body does not invent midnight. [M55 P6]
///
/// `now` is parsed even for All time, so a caller cannot pass a time the rest of the facade
/// would refuse. The offset is minutes east of UTC, the same unit as `Timestamp::offset_minutes`.
/// The cut is the strike's `captured_at`. A stamp at either end is inside.
pub(crate) fn category_progress_for_window(
    root: &str,
    player_id: &str,
    category: &str,
    window: NamedWindow,
    now: &str,
    offset_minutes: i64,
) -> Result<ProgressView, String> {
    let now = parse_now(now)?;
    let offset = i16::try_from(offset_minutes)
        .map_err(|_| format!("offset {offset_minutes} is not minutes east of UTC"))?;
    match golf_core::window::span_for_window(core_window(window), now, offset) {
        None => category_progress(root, player_id, category),
        Some(span) => category_progress_cut(root, player_id, category, Some(span)),
    }
}

/// The walk [`category_progress`] and [`category_progress_for_window`] share. `span` of `None` is
/// all time. A category has no judged history of its own; its clubs' level rows stay current, as a
/// club's circle and level line do.
fn category_progress_cut(
    root: &str,
    player_id: &str,
    category: &str,
    span: Option<ProfileSpan>,
) -> Result<ProgressView, String> {
    let _one_at_a_time = one_writer();
    let wire = category;
    let category: ClubCategory = serde_json::from_value(serde_json::Value::from(wire))
        .map_err(|_| format!("'{wire}' is not a club category"))?;
    let label = tape_label(category).ok_or_else(|| format!("{NO_LABEL_FITS} ({wire})."))?;
    let record = Record::read(Path::new(root), player_id)?;
    // Pooled across clubs, store order is not quite photo order: a strike waiting for a tap is
    // stored when it is resolved, which can follow another club's photo (the plan's P18 finding 6).
    // So the pool is put in the order the photos were taken, stably, before the pattern's window
    // reads its last 20. The window cuts that pool on `captured_at`; a stamp at either end is inside.
    let mut strikes: Vec<&TapeStrike> = record
        .strikes
        .iter()
        .filter(|strike| category_of(strike.club) == category)
        .filter(|strike| span.is_none_or(|span| span.contains(strike.captured_at)))
        .collect();
    strikes.sort_by(|a, b| a.captured_at.cmp(&b.captured_at));
    let mut view = progress(
        category_name(category).to_string(),
        label,
        record.hand,
        &strikes,
        record.skipped,
    );
    if let Some(state) = &record.state {
        view.clubs = ClubId::ALL
            .into_iter()
            .filter(|club| category_of(*club) == category)
            .filter_map(|club| {
                let held = state.clubs.get(&club)?;
                Some(ClubLevelRow {
                    club: club.as_str().to_string(),
                    stage_name: stage_name(held.stage).to_string(),
                    level_line: level_text(held.level, category),
                })
            })
            .collect();
    }
    Ok(view)
}

/// The four titles Compare names a window by. Exhaustive, so a fifth variant stops the build.
fn window_title(window: NamedWindow) -> &'static str {
    match window {
        NamedWindow::AllTime => "All time",
        NamedWindow::ThisDay => "This day",
        NamedWindow::LastWeek => "Last week",
        NamedWindow::LastMonth => "Last month",
    }
}

/// How many of `strikes` the pattern would take before its last-20 window: placed, and aimed at
/// centre (C12). The floor of 10 is this count, as the progress view's `pattern_needs` is.
fn aimed_placed(strikes: &[&TapeStrike]) -> usize {
    strikes
        .iter()
        .filter(|strike| in_pattern(strike.stage))
        .filter(|strike| strike.position().is_some())
        .count()
}

/// One window's pattern spread, or `None` below the floor of 10.
fn window_spread(strikes: &[&TapeStrike]) -> Option<f64> {
    pattern(strikes.iter().copied()).map(|found| found.spread)
}

/// The comparison of two windows' spreads. Withheld if either side is short, naming which.
fn compare_spreads(
    left: NamedWindow,
    right: NamedWindow,
    left_strikes: &[&TapeStrike],
    right_strikes: &[&TapeStrike],
) -> TapeCompareView {
    let left_n = aimed_placed(left_strikes);
    let right_n = aimed_placed(right_strikes);
    let left_title = window_title(left);
    let right_title = window_title(right);
    let left_spread = window_spread(left_strikes);
    let right_spread = window_spread(right_strikes);
    let withheld = compare_withheld((left_title, left_n), (right_title, right_n));
    let (change, change_line) = match (withheld.as_ref(), left_spread, right_spread) {
        (None, Some(from), Some(to)) => (Some(to - from), Some(spread_change_line(from, to))),
        _ => (None, None),
    };
    TapeCompareView {
        left_window: left_title.to_string(),
        right_window: right_title.to_string(),
        left_spread,
        right_spread,
        left_line: left_spread.map(|spread| compare_side_line(left_title, spread)),
        right_line: right_spread.map(|spread| compare_side_line(right_title, spread)),
        change,
        change_line,
        withheld,
    }
}

/// `now` and the offset as each windowed read takes them, even for All time, so a caller cannot
/// pass a time the rest of the facade would refuse.
fn window_now(now: &str, offset_minutes: i64) -> Result<(Timestamp, i16), String> {
    let now = parse_now(now)?;
    let offset = i16::try_from(offset_minutes)
        .map_err(|_| format!("offset {offset_minutes} is not minutes east of UTC"))?;
    Ok((now, offset))
}

/// A club's strikes inside `window`, in store order, as [`club_progress_cut`] keeps them.
fn club_strikes_in_window<'a>(
    record: &'a Record,
    club: ClubId,
    window: NamedWindow,
    now: Timestamp,
    offset: i16,
) -> Vec<&'a TapeStrike> {
    let span = golf_core::window::span_for_window(core_window(window), now, offset);
    record
        .strikes
        .iter()
        .filter(|strike| strike.club == club)
        .filter(|strike| span.is_none_or(|span| span.contains(strike.captured_at)))
        .collect()
}

/// A category's pooled strikes inside `window`, in photo order, as [`category_progress_cut`]
/// keeps them.
fn category_strikes_in_window<'a>(
    record: &'a Record,
    category: ClubCategory,
    window: NamedWindow,
    now: Timestamp,
    offset: i16,
) -> Vec<&'a TapeStrike> {
    let span = golf_core::window::span_for_window(core_window(window), now, offset);
    let mut strikes: Vec<&TapeStrike> = record
        .strikes
        .iter()
        .filter(|strike| category_of(strike.club) == category)
        .filter(|strike| span.is_none_or(|span| span.contains(strike.captured_at)))
        .collect();
    strikes.sort_by(|a, b| a.captured_at.cmp(&b.captured_at));
    strikes
}

/// [`crate::api::drill::drill_compare`]'s body. Writes nothing. [M55 P7]
pub(crate) fn club_compare(
    root: &str,
    player_id: &str,
    club: &str,
    left: NamedWindow,
    right: NamedWindow,
    now: &str,
    offset_minutes: i64,
) -> Result<TapeCompareView, String> {
    let _one_at_a_time = one_writer();
    let (now, offset) = window_now(now, offset_minutes)?;
    let club = club_id(club)?;
    tape_label(category_of(club)).ok_or_else(|| format!("{NO_LABEL_FITS} ({club})."))?;
    let record = Record::read(Path::new(root), player_id)?;
    let left_strikes = club_strikes_in_window(&record, club, left, now, offset);
    let right_strikes = club_strikes_in_window(&record, club, right, now, offset);
    Ok(compare_spreads(left, right, &left_strikes, &right_strikes))
}

/// [`crate::api::drill::category_compare`]'s body. Writes nothing. [M55 P7]
pub(crate) fn category_compare(
    root: &str,
    player_id: &str,
    category: &str,
    left: NamedWindow,
    right: NamedWindow,
    now: &str,
    offset_minutes: i64,
) -> Result<TapeCompareView, String> {
    let _one_at_a_time = one_writer();
    let (now, offset) = window_now(now, offset_minutes)?;
    let wire = category;
    let category: ClubCategory = serde_json::from_value(serde_json::Value::from(wire))
        .map_err(|_| format!("'{wire}' is not a club category"))?;
    tape_label(category).ok_or_else(|| format!("{NO_LABEL_FITS} ({wire})."))?;
    let record = Record::read(Path::new(root), player_id)?;
    let left_strikes = category_strikes_in_window(&record, category, left, now, offset);
    let right_strikes = category_strikes_in_window(&record, category, right, now, offset);
    Ok(compare_spreads(left, right, &left_strikes, &right_strikes))
}

// --- Pending strikes ------------------------------------------------------------------------------

/// A strike held for the golfer (the module doc). Never crosses to Dart and never leaves the phone.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Pending {
    kind: PendingKind,
    /// Which way the club lay across the crop, which turns a tap into the reading frame. Absent only
    /// for a `no_new_mark` whose sides were not found again, which then takes no tap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sides: Option<Sides>,
    /// The strike as it is stored if nobody resolves it: not read, with its reason and its crop.
    strike: TapeStrike,
    /// Whether resolving this strike joins the block. Absent on a record written before the flag,
    /// which counted, so the default is [`Ladder::Count`].
    #[serde(default)]
    ladder: Ladder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum PendingKind {
    NeedsPick,
    NoNewMark,
    /// A mark cut by the label's edge, waiting for the golfer's tap since M47 (the plan's P6): its
    /// mark is on the label, so the reference moved when the photo was read, as a pick's does.
    Clipped,
}

/// An `Orientation`, which `impact` keeps free of `serde`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct Sides {
    toe_printed_right: bool,
    top_line_printed_top: bool,
}

impl Sides {
    fn of(orientation: Orientation) -> Sides {
        Sides {
            toe_printed_right: orientation.toe_printed_right,
            top_line_printed_top: orientation.top_line_printed_top,
        }
    }

    fn orientation(self) -> Orientation {
        Orientation {
            toe_printed_right: self.toe_printed_right,
            top_line_printed_top: self.top_line_printed_top,
        }
    }
}

fn pending_path(root: &Path, id: &str, suffix: &str) -> PathBuf {
    Dirs::of(root)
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

/// The crops first, then the record that names them, each renamed into place whole.
fn write_pending(
    root: &Path,
    pending: &Pending,
    crop: &[u8],
    raw: Option<&[u8]>,
) -> io::Result<()> {
    let id = &pending.strike.strike_id;
    if let Some(raw) = raw {
        write_file(&pending_path(root, id, PENDING_RAW), raw)?;
    }
    write_file(&pending_path(root, id, PENDING_JPEG), crop)?;
    let record = serde_json::to_vec_pretty(pending).map_err(io::Error::other)?;
    write_file(&pending_path(root, id, PENDING_RECORD), &record)
}

/// The record first, so a crash between the two leaves a crop no record names, never a record
/// naming a crop that is gone.
fn remove_pending(root: &Path, id: &str) -> Result<(), String> {
    for suffix in [PENDING_RECORD, PENDING_JPEG, PENDING_RAW] {
        match fs::remove_file(pending_path(root, id, suffix)) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("could not take away strike '{id}': {error}")),
        }
    }
    Ok(())
}

/// The club's pending strike stored as it stands, and taken away (the module doc): a new photo of
/// the club, or a change of its stage (P19), discards it. One a call cut off had already stored is
/// only taken away.
pub(crate) fn discard_pending(root: &Path, store: &DrillStore, club: ClubId) -> Result<(), String> {
    let dir = Dirs::of(root).app.join(PENDING_DIR);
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
                        .map_err(|failed| format!("could not store a strike's crop: {failed}"))?;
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

/// `bytes` at `path` through a `.tmp` beside it and a rename, as every store here writes.
pub(crate) fn write_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn baseline(placed: &[f64], declared: usize) -> Vec<TapeStrike> {
        let shell = |n: usize| TapeStrike {
            strike_id: strike_id("a1b2", n as i64 + 1),
            player_id: "aaron".into(),
            club: ClubId::SevenIron,
            category: ClubCategory::MidIron,
            label_type: "strikepro_iron".into(),
            label_id: "a1b2-L1".into(),
            n_on_label: 1,
            captured_at: Timestamp::parse("2026-11-13T07:00:00Z").unwrap(),
            stage: DrillStage::Baseline,
            level_radius_mm: None,
            call: None,
            offset_h_mm: None,
            offset_v_mm: None,
            source: Some(StrikeSource::DeclaredOffTape),
            not_read: None,
            reader_version: TAPE_READER_VERSION,
            crop: None,
        };
        let mut strikes: Vec<TapeStrike> = placed
            .iter()
            .enumerate()
            .map(|(n, &distance)| TapeStrike {
                offset_h_mm: Some(distance),
                offset_v_mm: Some(0.0),
                source: Some(StrikeSource::Read),
                ..shell(n)
            })
            .collect();
        strikes.extend((0..declared).map(|n| shell(placed.len() + n)));
        strikes
    }

    /// With no declaration it is the plain median of ten, `percentile`'s mean of the fifth and sixth.
    #[test]
    fn a_baseline_with_every_strike_placed_has_the_median_of_its_ten_distances() {
        let placed = [9.0, 1.0, 2.0, 8.0, 3.0, 4.0, 7.0, 5.0, 6.0, 20.0];
        assert_eq!(baseline_r50(&baseline(&placed, 0), 12.0), Some(5.5));
    }

    /// Four declarations, and the sixth smallest placed distance inside the label: the median is the
    /// placed fifth and sixth, whatever the declared strikes' distances were.
    #[test]
    fn declarations_past_the_median_leave_it_known() {
        let placed = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        assert_eq!(baseline_r50(&baseline(&placed, 4), 12.0), Some(5.5));
    }

    /// Five declarations reach the sixth order statistic, and a sixth placed distance past the
    /// inscribed radius (a label's corner) could sort either side of a declared one.
    #[test]
    fn a_declaration_the_median_could_read_leaves_it_unknown() {
        assert_eq!(
            baseline_r50(&baseline(&[1.0, 2.0, 3.0, 4.0, 5.0], 5), 12.0),
            None
        );
        let corner = [1.0, 2.0, 3.0, 4.0, 5.0, 13.0];
        assert_eq!(baseline_r50(&baseline(&corner, 4), 12.0), None);
        assert_eq!(baseline_r50(&baseline(&corner, 4), 13.0), Some(9.0));
    }
}
