//! The newest divot on a line's later photo: this photo's strip registered to the line's last strip,
//! and each run of soil by the line judged new or old against it (D3, C12). [M44 P21]
//!
//! D3 is one photo a swing, compared with the photo before, so on a line already hit off the newest
//! divot is what has changed since the line's last strip (C12's `last/line.rgb`). That strip arrives
//! as bare RGB, [`STRIP_WIDTH_PX`] wide and, since P23b, as long as the line ran in its photo: the
//! last photo's whole search strip ([`SearchStrip::reference`]), not the 24 in strip its golfer saw.
//! The photo arrives whole, so the diff runs on this photo's [`SearchStrip`], the strip's geometry
//! along the line's whole length, and finds where along it the last strip lies.
//!
//! # How the newest divot is found
//!
//! 1. **Each strip's turf, relative to its own grass.** Each pixel's luminance is smoothed as the
//!    divot's soil is (`divot.rs`'s [`super::SOIL_SMOOTH_IN`] box) and divided by the strip's own
//!    bright grass, the smoothed pixel at [`super::SOIL_REF_PERCENTILE`] of its seen ones, so two
//!    photos exposed differently compare. Unseen is a pixel off the photo, a pure black pixel of the
//!    last strip (P20 finding 2: it carries no mask, and the strip writes off-photo pixels black),
//!    and a strongly coloured thing ([`is_a_thing`]): the ball, which is the next ball in every
//!    photo and never in the same place, the alignment stick and a shoe.
//! 2. **The registration** ([`register`]): every whole-pixel shift of the last strip along this
//!    photo's search strip, and up to [`DIFF_SEARCH_ACROSS_IN`] either way across it, coarse to fine
//!    over a pyramid, for the least mean difference over the pixels both see. **The line's own band
//!    is left out** ([`DIFF_LINE_BAND_IN`]): each strip puts its line down its own column, so the
//!    powder would line the two lines up whatever the turf said. **So is the soil, in both strips**
//!    ([`super::SOIL_LUM_RATIO`] or darker, since P28b): a new divot is soil in this photo over the
//!    last strip's grass, so soil in the cost penalises the true shift by every new divot and draws
//!    the shift that lays the new divots over old ones. Two new divots 4 in apart, photographed
//!    three balls on, lay over two old ones 4 in apart 12 in back, and the photo was no new divot
//!    (the plan's P24 finding 4). The anchor is the turf alone: its paler and darker grass at the
//!    soil's scale, which lines up each of P16's pairs of one turf as the soil did (the plan's P28b
//!    findings). A shift counts only where it leaves [`DIFF_MIN_OVERLAP`] of the last strip's turf
//!    over this photo's; until P28b half of its soil had to lie over this photo too, which a photo
//!    framed past the older divots cannot give. Then, in order, the best shift is refused:
//!    - as [`DiffMiss::Unaligned`] on the search's edge across, where the turf may line up further
//!      still, or when the turf did not pick it out ([`DIFF_MAX_SHARE`]);
//!    - as [`DiffMiss::AnotherLine`] when it puts the last strip's line more than
//!      [`DIFF_ACROSS_IN`] from this photo's: a line sprayed beside the last, on the same turf;
//!    - as [`DiffMiss::Gone`] when one of the last strip's divots that this photo sees is not soil
//!      here ([`DIFF_KEPT_SHARE`]): a divot never leaves the turf. A photo that sees none of them,
//!      framed past them, has none to hold, and stands on the turf alone;
//!    - as [`DiffMiss::Unlike`] when the two turfs do not vary together, the soil left out here
//!      too ([`DIFF_MIN_CORRELATION`]): other turf whose patches happen to line up, which on P16's
//!      photos the share lets through.
//! 3. **Each run, new or old.** The runs are the fresh line's (`divot.rs`'s steps, on the photo's
//!    own soil floor), and each pixel of a run is **old** where the last strip had soil, and **new**
//!    where the place has grown [`DIFF_DARKER`] darker since and lies more than [`DIFF_SLACK_IN`]
//!    from the last strip's soil; anything else is neither, as round every old divot a registration
//!    a pixel or two out, or a divot's edge crumbling, leaves. A run holds something new, or old,
//!    when at least [`DIFF_PART_MIN_SQ_IN`] of it is ([`Holds`]).
//! 4. **The new run's ends.** A new run is the fresh line's run, measured whole in this photo, with
//!    one change: step 5's flood through loose soil does not pass where the last strip had soil or
//!    loose soil, so a new divot whose end runs on into an old trough is the golfer's to place, not
//!    cut by the photo's edge where only the old trough is.
//!
//! # Why the reading is the run's, not the change's
//!
//! As the tape's (`tape::diff`'s module doc): the change only decides which of this photo's runs
//! are new, and a new divot is measured where its run is, on this photo alone. The registration is
//! to a whole strip pixel on a smoothed turf, so a divot's ends taken from the change would carry
//! its error, and an end that meets an old divot would be cut where the old soil starts.
//!
//! # The outcomes ([`Change::newest`])
//!
//! - **Every run old, or none by the line**: no new divot, D20's miss.
//! - **A new run cut by the photo's edge**: `divot_clipped`, even beside a whole one, the tape's
//!   rule (a reading of the whole one alone would leave a strike uncounted).
//! - **A run holding both, or one that cannot be told** ([`Holds::Unclear`]), more than two new
//!   runs, or a new run whose end runs on into loose soil: the golfer's pick.
//! - **One or two new runs, whole**: read, each in its own right (C6: two are a photo missed).
//!
//! # Which side, and which line ([`against`])
//!
//! **The side is carried by the registration** (D21 step 2): the search strip is cut both ways
//! round, the target to either side of the line, and the way that registers is the line's, from its
//! first photo through every photo since. It wins where this photo's own soil shows no side (a
//! divot centred on the line, or none by it), and a side the golfer gave wins over both, so only its
//! way round is tried. **When the photo's own soil shows the other side**, the photo is
//! `no_direction` and the golfer is asked (D21 step 3): the turf was wrong about the registration,
//! or a later photo's trough misled its own rule (the plan's P19 finding 6), and which, the photo
//! cannot say, while a guessed side is a guessed sign (rule 6). So is a photo whose two ways round
//! both register, neither by [`DIFF_SIDE_MARGIN`]. On P16's photos no carried side opposes its
//! photo's own.
//!
//! **A photo that registers neither way round is a new line** (C12): the golfer has sprayed one.
//! Its strip is read as a fresh line's, and a reading of it says `new_line`. A last strip that is
//! not the strip's size, or holds no grass to measure against, is not a strip (the plan's P7
//! finding 4), and the photo is the golfer's pick, never a reading.
//!
//! # What it cannot tell
//!
//! - **A new divot inside an old one.** Soil on soil is not new, so a divot taken wholly inside an
//!   old trough is no new divot, and one running out of it holds both and is a pick. P16's trough
//!   (IMG_3008 to IMG_3021) is many divots in one place, which the drill as planned is not.
//! - **A used line on turf with nothing but soil to line up on.** Since P28b the soil is left out of
//!   the registration, so on even grass a photo of the line registers neither way round and is read
//!   as a new line's: after a swing that took no divot (D20), its old divot reads as new, with
//!   `new_line`. **That is a wrong reading**, and it is pinned in `tests/powder_diff.rs` so that a
//!   change to it is seen. Until P28b the old divot lined the photo up and it was no new divot; the
//!   case it got wrong instead, a fresh line whose one divot matched the last strip's, now reads as
//!   the new line it is. P16's turf registers on its own, and how bare a range's turf gets is P29's
//!   to measure (the plan's P28b findings).
//! - **A turn or a scale between the two strips.** Only a translation is searched. Each strip is
//!   cut along its own line at its own ball's scale, so the two lie within those finds of each
//!   other: P18's line within a quarter degree on its scenes, and P19's ball within 2 %. Over 12 in
//!   either side of where the two line up best, 2 % is a quarter inch, which the smoothing and
//!   [`DIFF_SLACK_IN`] take up. **Since P23b the last strip is the whole line its photo saw**, 45.5
//!   in on P16's IMG_2999, where 2 % is 0.45 in at its ends, past the slack, and perspective's own
//!   error (C10 takes none out) grows the same way. An old divot that far out can then show an
//!   edge as new, which holds both and makes the photo a pick; reading an old divot as new would
//!   take an error near a divot's width. P29's real session is the measure (the plan's P23b
//!   findings, where IMG_3005 no longer registers with IMG_3003's 31 in).
//! - **Soil the last strip already showed, darker now.** A place that was soil is old whatever it
//!   looks like since, so a divot taken where the last strip shows a scrape reads as that scrape.
//! - **A divot further along the line than the last photo showed.** An older divot the last strip
//!   never saw is [`Holds::Unclear`], so the photo is the golfer's pick however plainly its new
//!   divot reads. Until P23b the last strip was [`super::STRIP_ALONG_IN`] of the line, centred on
//!   its photo's newest divot, while a phone held at the chest shows two or three times that, so a
//!   photo framed so was a pick once the line held divots a foot behind the newest, and a pick's
//!   strip, centred on the old divot, could make the next photo a pick too (the plan's P22 finding
//!   3). **Since P23b the last strip is its photo's whole search strip**, so this is left only to a
//!   photo framed further back along the line than the one before it, whose oldest divots the last
//!   photo did not show. `tests/powder_synthetic.rs` pins both: a wide photo after a wide one reads,
//!   and a wide photo after a close one is a pick. [M44 P22; P23b]

use super::divot::{box_mean, box_sum, run_of, runs_with_pixels, SoilMap};
use super::strip::SearchStrip;
use super::{
    FoundLine, ScaleBall, SideFrom, SoilRun, TargetSide, LOOSE_SOIL_RATIO, SOIL_LUM_RATIO,
    SOIL_REF_PERCENTILE, SOIL_SMOOTH_IN, STRIP_LINE_X_PX, STRIP_PX_PER_IN, STRIP_WIDTH_PX,
};
use crate::component::components_with_pixels;
use crate::frame::{luminance, Frame, Rect};
use crate::mask::Mask;

// --- The tunables. -------------------------------------------------------------------------------
//
// Set at M44 P21 on P16's photos and the synthetic pairs (`tests/powder_diff.rs`), and each swept
// one at a time over both: twelve pairs of P16's photos, read one against another's strip, and the
// synthetic file. Each names its bracket, as `divot.rs`'s do, and "every answer held" means every
// pair's outcome and every synthetic test.
//
// **Re-swept at P28b**, when the registration left the soil out (the plan's P28b findings): each one
// at a time, either side, over the real gate's sixteen pairs and its sequence
// (`crates/lab/tests/powder_real.rs`), `tests/powder_diff.rs` and `tests/powder_synthetic.rs`'s
// drills. "Every answer held" is every outcome and every synthetic test; a registration's refusal
// turning into another refusal on a pair that registered neither way is named where it happened.

/// How far across the line the turf may put the last strip's line from this photo's for the two to
/// be one line, inches. Each strip puts its own line down its own column, so two strips of one line
/// lie within the two finds of it: the line's axis within a tenth of its band on P18's scenes, and
/// its band at most about an inch and a half wide on P16's photos. A line re-sprayed beside the old
/// one on the same turf lies further, and is another line ([`DiffMiss::AnotherLine`]): P16's
/// IMG_3011 is about 3 in behind IMG_3008's line. Bracket `(1.15, 2.5]`, every answer held from 1.5
/// to 2.5: at 1 IMG_3005's line, 1.15 in from IMG_3003's, is another. Provisional, P21's. **At
/// P28b** IMG_3005 no longer registers with IMG_3003, and the pairs that do lie 0.05 to 0.3 in
/// across: every answer held at 1.15 and at 2.5 (where IMG_3023's other way round against IMG_3019
/// is `Gone`, not `AnotherLine`).
pub const DIFF_ACROSS_IN: f64 = 1.5;

/// How far across the line the registration searches either way, inches: past
/// [`DIFF_ACROSS_IN`], so that the turf of a line re-sprayed beside the last is lined up where it
/// truly lies and the line called another, rather than a best shift taken at a reach too short for
/// it. A best shift on this reach's edge is refused, since the turf may line up further still.
/// Swept at 2 and 4, every answer held. Provisional, P21's. At P28b likewise, with four refusals
/// turned `AnotherLine` at 4.
pub const DIFF_SEARCH_ACROSS_IN: f64 = 3.0;

/// How far either side of a strip's line column the registration leaves out, inches. Each strip
/// puts its own line down that column, so the powder would line the two lines up whatever the turf
/// said, and whether they are one line is the question the registration answers (the module doc's
/// step 2). About the half-width of P16's bands. **Tight** at P21: bracket `(0.5, 1)`. At 0.5 and at
/// 1 IMG_3005 no longer registered with IMG_3003 (the pair was the least sure of the six, at 1.15 in
/// across), and at 1 the synthetic old divot off the photo's edge was lost too. Provisional, P21's.
/// **At P28b** that pair registers at no band, and every answer held at 0.5 and at 1, with two
/// refusals' reasons moved at each.
pub const DIFF_LINE_BAND_IN: f64 = 0.75;

/// The most the best shift's cost may be of the median over every shift searched, at the
/// pyramid's top, for the turf to have picked the shift out. The shift that lines the turf up leaves
/// the grass's own grain; every other leaves its paler and darker patches out of place as well, so
/// the share is well under 1 on one turf and near 1 when nothing lines up. At P21, with the soil in
/// the cost, P16's six pairs of one turf were 0.43 to 0.63, and 0.65 and 0.9 answered alike. **Since
/// P28b the soil is left out**, the share is the turf's alone, and it decides: P16's five pairs of
/// one turf that register are 0.50 to 0.67, and other turf 0.62 to 0.93. **Tight**: bracket `(0.7,
/// 0.8)`. At 0.65 IMG_3008 and IMG_3019 no longer register (both 0.67); at 0.7 the synthetic new
/// divot inside an old one off the photo's edge (`tests/powder_diff.rs`) is a pick, not read; at
/// 0.8 the synthetic photo showing 3 in of turf after its line registers, `divot_clipped` where it
/// is a pick (two refusals' reasons move on the real pairs too). Provisional, P21's; P28b's.
pub const DIFF_MAX_SHARE: f64 = 0.75;

/// The least share of the last strip's seen turf a shift must leave over this photo's seen turf for
/// its cost to be counted: two photos framed differently share less than all of the strip. Until
/// P28b half of the last strip's soil had to lie over this photo too, because with the soil in the
/// cost a shift leaving the older divots off the photo matched grass with grass, which was any
/// shift. Since P28b the soil is out of the cost and the turf is the anchor, so a photo framed past
/// the older divots registers on the turf it shares (the plan's P24 finding 4). Bracket at P21 `(0.2,
/// 0.5]`. **At P28b** `(0.2, 0.5)`: at 0.2 eight of `tests/powder_diff.rs`'s twelve tests fail,
/// and at 0.5 IMG_3008 and IMG_3019 no longer register, the synthetic new divot inside an old one
/// off the photo's edge is a pick, and `up_the_photo`'s clipping photo is a pick and its retake no
/// new divot, where both should read. Provisional, P21's.
pub const DIFF_MIN_OVERLAP: f64 = 0.35;

/// The least share of the last strip's soil, where this photo sees it at the registered shift, that
/// must be soil or loose soil here: a divot never leaves the turf (the tape's "a mark does not leave
/// a label"). Half, because an old divot is all of it there, give or take its edge, and on other
/// turf it is there only where a divot happens to lie. Bracket `[0.35, 0.63)`: at 0.65 IMG_3008 no
/// longer registers with IMG_3005 (its least-kept divot is 0.63 kept) and IMG_3019's pair becomes a
/// pick. Provisional, P21's. **Since P28b** it holds only the divots this photo sees at the shift,
/// and a photo that sees none has none to hold ([`Registered::kept_share`] is `None`). Re-swept,
/// bracket `[0.35, 0.61)`: at 0.65 the same two pairs move, now kept 0.62 and 0.61.
pub const DIFF_KEPT_SHARE: f64 = 0.5;

/// The least correlation of this photo's turf with the last strip's at the best shift, the line's
/// band and the soil left out (since P28b), for the two to be one turf. Two photos of one turf vary
/// together, its darker and paler grass alike, and two of other turf do not. The grass's own
/// texture, finer than the soil's smoothing, does not correlate between two real photos at all (0.01
/// to 0.13 on P21's six), so this is the turf at the soil's scale.
///
/// At P21 the soil was in it, and the floor was 0.55: one turf's six pairs were 0.63 to 0.77, other
/// turf's 0.34 and 0.49. **Since P28b the soil is out**, which takes the divots' own agreement away,
/// and the floor is re-set on the turf alone: P16's five pairs of one turf that register are 0.47
/// (IMG_3008 to IMG_3005) to 0.65, and other turf that the share lets through 0.17 (IMG_3011 to
/// IMG_3008, the wrong way round) and 0.19 (IMG_3023 to IMG_3019); the synthetic pairs of one turf
/// are 0.60 and up, and of other turf 0.36 and down. Bracket `(0.19, 0.47)`, every answer held at
/// 0.2 and 0.45: at 0.15 IMG_3023 registers with IMG_3019, a pick where its fresh line reads, and at
/// 0.5 IMG_3008 no longer registers with IMG_3005. Provisional, P28b's; P29's whole-line pairs
/// revise it.
pub const DIFF_MIN_CORRELATION: f64 = 0.35;

/// How far round the last strip's soil a pixel is neither new nor old, inches (the module doc's
/// step 3): a registration a strip pixel or two out, the scale's 2 %, and a divot's edge
/// crumbling between swings. Bracket `(0.15, 0.5]`: at 0.15 the edge round IMG_3003's divot is new
/// on IMG_3005, and its pair is a pick, not no new divot. Provisional, P21's. **At P28b** that pair
/// no longer registers, and every answer held at 0.15 and 0.5: no real pair guards it now.
pub const DIFF_SLACK_IN: f64 = 0.3;

/// How much darker, relative to its own photo's grass, a place must have grown since the last strip
/// for this photo's soil there to be new: the tape's "newly dark" (`tape::diff`'s change, a mark's
/// step). A step and not a level, because P16's IMG_3005 took its upper lobe of turf where IMG_3003
/// showed dark grass already at loose soil's level, which a level calls old. Swept at 0.1 and 0.2,
/// every answer held, at P21 and at P28b. Provisional, P21's.
pub const DIFF_DARKER: f64 = 0.15;

/// The least area, square inches, of a run's new part for it to hold something new, and of its old
/// part for it to hold an old divot: `side.rs`'s [`super::SOIL_MIN_AREA_SQ_IN`], a divot being
/// larger and a shadow under a clump of blades not. Bracket `(0.5, 1.5]`: at 0.5 IMG_3005's and
/// IMG_3019's pairs are picks, not no new divot, on slivers round old soil. Provisional, P21's. At
/// P28b the same bracket: at 0.5 IMG_3019's pair is a new line's pick, a sliver of old soil not kept.
pub const DIFF_PART_MIN_SQ_IN: f64 = 1.0;

/// How far along the line from the best shift another must lie to be its rival, inches: past the
/// best's own basin, which at the pyramid's top is a block or two either way. Swept at 1 and 2.5,
/// every answer held, at P21 and at P28b. Provisional, P21's.
pub const DIFF_RIVAL_APART_IN: f64 = 1.5;

/// The most [`Registered::rival_share`] may be for the registration to say which of this photo's
/// runs are old: above it the last strip lines up nearly as well somewhere else along the line, as
/// a line of like divots evenly spaced can, where taking either place would read an old divot as
/// the new one. The photo is then the golfer's pick. On P16's photos the six pairs of one turf are
/// 0.57 to 0.86, a photo against its own strip 0.04, a synthetic photo with two new divots up to
/// 0.86, and a line of two like divots on the synthetic scenes' even grass 0.957 and up. Bracket
/// `(0.86, 0.95]`: at 0.85 IMG_3005's pair is a pick and the synthetic photo missed loses a pose.
/// Provisional, P21's. **At P28b**, on the turf alone, P16's five pairs that register are 0.60 to
/// 0.82, and like divots on even grass register no more. Bracket `(0.85, 0.95]`: at 0.85 the
/// synthetic photo missed loses a pose, and so does the synthetic new divot on a used line.
pub const DIFF_MAX_RIVAL: f64 = 0.9;

/// The least ratio of the other way round's cost to the registered way's for the side to be
/// carried, when both register. **Not exercised**: no pair of P16's photos, and no synthetic one,
/// registers both ways round, so 1.1 and 1.5 answered alike, at P21 and at P28b. Provisional, P21's.
pub const DIFF_SIDE_MARGIN: f64 = 1.25;

/// A pixel at least this bright in its brightest channel, and with at least [`THING_SATURATION`] of
/// that as the spread between its channels, is a coloured thing and not turf ([`is_a_thing`]).
const THING_MIN_VALUE: u8 = 120;

/// The spread between a pixel's channels, as a share of its brightest, from which it is a thing:
/// the ball (216, 228, 52) is 0.77 and the stick 0.86, tan grass 0.33 and soil about 0.4.
const THING_SATURATION: f64 = 0.6;

/// Halvings from the strip to the pyramid's top, where the whole reach is searched: from the
/// strip's 20 px an inch to 2.5, a pixel there being 0.4 in, about `side.rs`'s soil block.
const PYRAMID_STEPS: usize = 3;

/// How far either way each finer level searches about the coarser level's best, doubled.
const REFINE_RADIUS: i64 = 2;

/// The most a relative value is taken at: powder, a white shoe and a sunlit blade are brighter than
/// grass by more than soil is darker, and would outweigh it.
const VALUE_CAP: f64 = 1.5;

/// Why a photo's strip could not be registered to the line's last. [M44 P21]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffMiss {
    /// The last strip is not [`STRIP_WIDTH_PX`] wide, has no rows, or is not well formed: the plan's
    /// P7 finding 4's bytes of the wrong length, which since P23b is a count that is not a whole
    /// number of rows (its height is its photo's, so no one height is a strip's).
    OtherSize,
    /// One strip shows no turf to measure against.
    NoGrass,
    /// No shift leaves enough of the last strip over this photo's, the best lies on the search's
    /// edge across the line, or the turf did not pick it out ([`DIFF_MAX_SHARE`]).
    Unaligned,
    /// The turf lines up with the last strip's line more than [`DIFF_ACROSS_IN`] from this photo's:
    /// a line sprayed beside the last one, on the same turf.
    AnotherLine,
    /// One of the last strip's divots is not soil here at the best shift ([`DIFF_KEPT_SHARE`]), or
    /// this photo sees none of them well enough to say.
    Gone,
    /// The turf does not vary with the last strip's at the best shift ([`DIFF_MIN_CORRELATION`]):
    /// other turf, whose soil happens to lie where the last strip's did.
    Unlike,
}

/// The shift that lines the last strip up on this photo's search strip, and how well. [M44 P21]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Registered {
    /// The last strip's pixel `(x, y)` lies at `(x + dx, y + dy)` on this photo's search strip.
    pub shift_px: [i64; 2],
    /// The mean difference in relative luminance at that shift, over the pixels both see.
    pub cost: f64,
    /// The least cost at the pyramid's top as a share of the median there: at most
    /// [`DIFF_MAX_SHARE`].
    pub match_share: f64,
    /// The least cost as a share of the least at any shift further along the line than
    /// [`DIFF_RIVAL_APART_IN`], both at the pyramid's top: near 1 when the last strip lines up as
    /// well in two places, as a line of like divots evenly spaced can. 0 with no rival.
    pub rival_share: f64,
    /// The least share, over the last strip's divots this photo sees, of a divot that is soil here
    /// at the shift: at least [`DIFF_KEPT_SHARE`]. `None` when this photo sees none of them, at
    /// least half of one, at the shift: a photo framed past the older divots has none to hold, and
    /// is registered on the turf alone (since P28b; until then it was [`DiffMiss::Gone`]).
    pub kept_share: Option<f64>,
    /// The correlation of the two turfs at the shift, the line and (since P28b) the soil left out:
    /// at least [`DIFF_MIN_CORRELATION`].
    pub correlation: f64,
}

/// What one of this photo's runs of soil holds, by the registration. [M44 P21]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    /// Soil where the last strip had grass, and none where it had soil: a new divot.
    New,
    /// Soil where the last strip had soil: an old divot.
    Old,
    /// Both: a new divot run into an old one, or an old one grown.
    Both,
    /// Too little of it seen by the last strip to say, as a divot further along the line than the
    /// last photo showed; or too little of it new or old, with more new than old, as a new divot
    /// lying mostly in the slack round an old one.
    Unclear,
}

/// This photo's runs judged against the line's last strip. [M44 P21]
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub registered: Registered,
    /// Every run of soil by the line, [`super::soil_runs`]'s, each with what it holds. A new run's
    /// `clipped` is its flood's with the last strip's soil blocked (the module doc's step 4).
    pub runs: Vec<(SoilRun, Holds)>,
}

/// What a photo holds that is new: the reader's answer before the scene is put round it. A fresh
/// line's rule (`divot.rs`'s [`super::Fresh`]) answers in the same terms. [M44 P21]
#[derive(Debug, Clone, PartialEq)]
pub enum Newest {
    /// One or two new divots, whole.
    Divots(Vec<SoilRun>),
    /// A new divot cut by the photo's edge or the strip's.
    Clipped(SoilRun),
    /// Nothing new by the line.
    NoDivot,
    /// Which is new, or where it ends, is the golfer's to say; the runs to be told apart.
    Pick(Vec<SoilRun>),
}

impl Change {
    /// The outcome the module doc's list gives this change. [M44 P21]
    pub fn newest(&self) -> Newest {
        if self.registered.rival_share > DIFF_MAX_RIVAL {
            // The last strip lines up as well elsewhere along the line: which runs are old is not
            // known, so every run is the golfer's to tell apart.
            return Newest::Pick(self.runs.iter().map(|(run, _)| *run).collect());
        }
        let new: Vec<SoilRun> = self
            .runs
            .iter()
            .filter(|(_, holds)| *holds == Holds::New)
            .map(|(run, _)| *run)
            .collect();
        let unclear: Vec<SoilRun> = self
            .runs
            .iter()
            .filter(|(_, holds)| matches!(holds, Holds::Both | Holds::Unclear))
            .map(|(run, _)| *run)
            .collect();
        if new.is_empty() && unclear.is_empty() {
            return Newest::NoDivot;
        }
        if let Some(clipped) = new.iter().find(|run| run.clipped) {
            return Newest::Clipped(*clipped);
        }
        if !unclear.is_empty() || new.len() > 2 || new.iter().any(|run| !run.end_clear) {
            return Newest::Pick(new.into_iter().chain(unclear).collect());
        }
        Newest::Divots(new)
    }
}

/// Whether a pixel is a strongly coloured thing and not turf: the ball, the stick, a shoe's colour
/// (the module doc's step 1).
pub(super) fn is_a_thing([r, g, b]: [u8; 3]) -> bool {
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    high >= THING_MIN_VALUE && f64::from(high - low) >= THING_SATURATION * f64::from(high)
}

/// A strip's turf relative to its own grass (the module doc's step 1): `NaN` where unseen.
#[derive(Debug, Clone, PartialEq)]
struct Relative {
    width: usize,
    height: usize,
    value: Vec<f64>,
}

impl Relative {
    /// `frame`'s turf where `seen` holds and no thing is, or `None` when none is seen.
    fn of(frame: &Frame, seen: impl Fn(usize) -> bool) -> Option<Relative> {
        let (width, height) = (frame.width, frame.height);
        let mut on = vec![false; width * height];
        let mut lum = vec![0.0; width * height];
        for (index, (on, lum)) in on.iter_mut().zip(lum.iter_mut()).enumerate() {
            let pixel = frame.pixel(index % width, index / width);
            *on = seen(index) && !is_a_thing(pixel);
            *lum = luminance(pixel);
        }
        let radius = (SOIL_SMOOTH_IN * STRIP_PX_PER_IN).round() as usize;
        let smoothed = box_mean(&lum, &on, width, height, radius);
        let mut seen_values: Vec<f64> = smoothed
            .iter()
            .zip(&on)
            .filter(|(_, &on)| on)
            .map(|(&value, _)| value)
            .collect();
        if seen_values.is_empty() {
            return None;
        }
        seen_values.sort_by(f64::total_cmp);
        let at = ((seen_values.len() - 1) as f64 * SOIL_REF_PERCENTILE).round() as usize;
        let grass = seen_values[at];
        if !grass.is_finite() || grass <= 0.0 {
            return None;
        }
        let value = smoothed
            .iter()
            .zip(&on)
            .map(|(&value, &on)| {
                if on {
                    (value / grass).min(VALUE_CAP)
                } else {
                    f64::NAN
                }
            })
            .collect();
        Some(Relative {
            width,
            height,
            value,
        })
    }

    /// Itself with the band [`DIFF_LINE_BAND_IN`] either side of the line's column unseen, and every
    /// pixel of soil ([`SOIL_LUM_RATIO`] or darker): the turf the registration searches on (the module
    /// doc's step 2). [M44 P21; the soil since P28b]
    fn turf(&self) -> Relative {
        let band = DIFF_LINE_BAND_IN * STRIP_PX_PER_IN;
        let mut turf = self.clone();
        for (index, value) in turf.value.iter_mut().enumerate() {
            let x = (index % self.width) as f64 + 0.5;
            if (x - STRIP_LINE_X_PX).abs() <= band || *value <= SOIL_LUM_RATIO {
                *value = f64::NAN;
            }
        }
        turf
    }

    fn seen(&self) -> usize {
        self.value.iter().filter(|v| !v.is_nan()).count()
    }

    /// Each 2 × 2 block's mean over its seen pixels, seen when two or more are. An odd last row or
    /// column is dropped.
    fn halved(&self) -> Relative {
        let (width, height) = (self.width / 2, self.height / 2);
        let mut value = vec![f64::NAN; width * height];
        for y in 0..height {
            for x in 0..width {
                let (mut sum, mut count) = (0.0, 0);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let v = self.value[(2 * y + dy) * self.width + 2 * x + dx];
                    if !v.is_nan() {
                        sum += v;
                        count += 1;
                    }
                }
                if count >= 2 {
                    value[y * width + x] = sum / f64::from(count);
                }
            }
        }
        Relative {
            width,
            height,
            value,
        }
    }

    /// The correlation between the last strip's pixel `p` (`self`) and `p + shift` on `current`,
    /// over the pairs both see: 1 where the two vary together, as one turf does, and toward 0 where
    /// they do not. `NaN` with fewer than two pairs or no variation.
    fn correlation(&self, current: &Relative, [dx, dy]: [i64; 2]) -> f64 {
        let mut sums = [0.0; 5];
        let mut n = 0.0;
        for (index, &a) in self.value.iter().enumerate() {
            let (x, y) = (
                (index % self.width) as i64 + dx,
                (index / self.width) as i64 + dy,
            );
            if a.is_nan()
                || !(0..current.width as i64).contains(&x)
                || !(0..current.height as i64).contains(&y)
            {
                continue;
            }
            let b = current.value[y as usize * current.width + x as usize];
            if b.is_nan() {
                continue;
            }
            for (sum, term) in sums.iter_mut().zip([a, b, a * a, b * b, a * b]) {
                *sum += term;
            }
            n += 1.0;
        }
        let [a, b, aa, bb, ab] = sums.map(|sum| sum / n);
        (ab - a * b) / ((aa - a * a) * (bb - b * b)).sqrt()
    }

    /// The mean absolute difference between the last strip's pixel `p` (`self`) and `p + shift` on
    /// `current`, over the pairs both see, or `None` when fewer than `needed` are.
    fn cost(&self, current: &Relative, [dx, dy]: [i64; 2], needed: usize) -> Option<f64> {
        let from = (-dx).max(0);
        let to = (current.width as i64 - dx).min(self.width as i64);
        if to <= from {
            return None;
        }
        let (from, span) = (from as usize, (to - from) as usize);
        let (mut sum, mut count) = (0.0, 0usize);
        for y in 0..self.height {
            let there = y as i64 + dy;
            if !(0..current.height as i64).contains(&there) {
                continue;
            }
            let here = &self.value[y * self.width + from..][..span];
            let start = there as usize * current.width + (from as i64 + dx) as usize;
            for (a, b) in here.iter().zip(&current.value[start..][..span]) {
                let difference = (a - b).abs();
                if !difference.is_nan() {
                    sum += difference;
                    count += 1;
                }
            }
        }
        (count >= needed.max(1)).then(|| sum / count as f64)
    }
}

/// Whether `previous` is a last strip: [`STRIP_WIDTH_PX`] wide, at least a row tall, and well
/// formed. Any height is one, since P23b's reference is as long as its photo's line, and a P22 strip
/// of [`super::STRIP_HEIGHT_PX`] rows is one too, a line's reference that showed 24 in of it.
pub(super) fn is_a_strip(previous: &Frame) -> bool {
    previous.width == STRIP_WIDTH_PX && previous.height > 0 && previous.is_well_formed()
}

/// The last strip's turf: every pixel but pure black is seen (the module doc's step 1).
fn last_strip(previous: &Frame) -> Result<Relative, DiffMiss> {
    if !is_a_strip(previous) {
        return Err(DiffMiss::OtherSize);
    }
    Relative::of(previous, |index| {
        previous.rgb[index * 3..index * 3 + 3] != [0, 0, 0]
    })
    .ok_or(DiffMiss::NoGrass)
}

/// This photo's search strip's turf.
fn this_strip(search: &SearchStrip) -> Result<Relative, DiffMiss> {
    if search.frame.width != STRIP_WIDTH_PX
        || search.on_photo.len() != search.frame.width * search.frame.height
        || !search.frame.is_well_formed()
    {
        return Err(DiffMiss::NoGrass);
    }
    Relative::of(&search.frame, |index| search.on_photo[index]).ok_or(DiffMiss::NoGrass)
}

/// The shift that lines `previous`, the line's last strip, up on `search` (the module doc's step
/// 2). [M44 P21]
pub fn register(search: &SearchStrip, previous: &Frame) -> Result<Registered, DiffMiss> {
    let then = last_strip(previous)?;
    let now = this_strip(search)?;
    register_relative(&now, &then)
}

fn register_relative(now: &Relative, then: &Relative) -> Result<Registered, DiffMiss> {
    let mut pyramid = vec![(now.turf(), then.turf())];
    for _ in 0..PYRAMID_STEPS {
        let (now, then) = pyramid.last().expect("the base is there");
        let next = (now.halved(), then.halved());
        pyramid.push(next);
    }
    let reach = (DIFF_SEARCH_ACROSS_IN * STRIP_PX_PER_IN).round() as i64;
    let mut centre = [0_i64, 0];
    let mut best: Option<([i64; 2], f64)> = None;
    let mut match_share = 1.0;
    let mut rival_share = 0.0;
    for (step, (now, then)) in pyramid.iter().enumerate().rev() {
        let scale = 1_i64 << step;
        let limit = reach.div_euclid(scale) + i64::from(reach.rem_euclid(scale) != 0);
        // Enough of the last strip's turf must lie over this photo's for a shift's cost to say
        // anything. Until P28b half of its soil had to as well, the older divots being the anchor
        // along the line; the turf is the anchor now, and a photo framed past the older divots, as
        // the next ball's is three balls on, has to register on the turf it shares.
        let needed = (DIFF_MIN_OVERLAP * then.seen() as f64).ceil() as usize;
        let top = step == PYRAMID_STEPS;
        let (rows, columns) = if top {
            (-(then.height as i64)..=now.height as i64, -limit..=limit)
        } else {
            (
                centre[1] - REFINE_RADIUS..=centre[1] + REFINE_RADIUS,
                (centre[0] - REFINE_RADIUS).max(-limit)..=(centre[0] + REFINE_RADIUS).min(limit),
            )
        };
        let mut costs = Vec::new();
        best = None;
        for dy in rows {
            for dx in columns.clone() {
                if let Some(cost) = then.cost(now, [dx, dy], needed) {
                    costs.push(([dx, dy], cost));
                    if best.is_none_or(|(_, least)| cost < least) {
                        best = Some(([dx, dy], cost));
                    }
                }
            }
        }
        let (shift, least) = best.ok_or(DiffMiss::Unaligned)?;
        if top {
            // The best shift lying further along the line than a divot's half-width from this one:
            // another place the last strip could lie.
            let apart = (DIFF_RIVAL_APART_IN * STRIP_PX_PER_IN / scale as f64).ceil() as i64;
            let rival = costs
                .iter()
                .filter(|(at, _)| (at[1] - shift[1]).abs() > apart)
                .map(|&(_, cost)| cost)
                .reduce(f64::min);
            rival_share = rival.map_or(0.0, |rival| if rival > 0.0 { least / rival } else { 1.0 });
            let typical = crate::median(costs.into_iter().map(|(_, cost)| cost).collect())
                .ok_or(DiffMiss::Unaligned)?;
            match_share = if typical > 0.0 { least / typical } else { 1.0 };
        }
        centre = [2 * shift[0], 2 * shift[1]];
    }
    let (shift, cost) = best.ok_or(DiffMiss::Unaligned)?;
    if shift[0].abs() >= reach || match_share > DIFF_MAX_SHARE {
        return Err(DiffMiss::Unaligned);
    }
    if shift[0].abs() as f64 > DIFF_ACROSS_IN * STRIP_PX_PER_IN {
        return Err(DiffMiss::AnotherLine);
    }
    // A divot never leaves the turf, so every older divot this photo sees at the shift must be
    // soil here. One that sees none of them has none to hold, and stands on the turf alone.
    let kept_share = kept(now, then, shift);
    if kept_share.is_some_and(|share| share < DIFF_KEPT_SHARE) {
        return Err(DiffMiss::Gone);
    }
    let (now_turf, then_turf) = &pyramid[0];
    let correlation = then_turf.correlation(now_turf, shift);
    if correlation.is_nan() || correlation < DIFF_MIN_CORRELATION {
        return Err(DiffMiss::Unlike);
    }
    Ok(Registered {
        shift_px: shift,
        cost,
        match_share,
        rival_share,
        kept_share,
        correlation,
    })
}

/// The least share, over the last strip's divots, of a divot that is soil or loose soil here at
/// `shift`, counting only the divots this photo sees at least half of; `None` when it sees none so.
/// A divot is a component of the last strip's soil of at least [`DIFF_PART_MIN_SQ_IN`]. Each is held
/// on its own, as the tape holds each old mark, because a shift that lays one divot over another
/// keeps a pooled share high while the rest fall on grass.
fn kept(now: &Relative, then: &Relative, [dx, dy]: [i64; 2]) -> Option<f64> {
    let mask = Mask {
        rect: Rect {
            x0: 0,
            y0: 0,
            x1: then.width,
            y1: then.height,
        },
        bits: then
            .value
            .iter()
            .map(|&value| !value.is_nan() && value <= SOIL_LUM_RATIO)
            .collect(),
    };
    let least = (DIFF_PART_MIN_SQ_IN * STRIP_PX_PER_IN * STRIP_PX_PER_IN).ceil() as usize;
    let mut shares: Vec<f64> = Vec::new();
    for (_, pixels) in components_with_pixels(&mask, least) {
        let (mut seen, mut kept) = (0usize, 0usize);
        for index in pixels.iter().copied() {
            let (x, y) = (
                (index % then.width) as i64 + dx,
                (index / then.width) as i64 + dy,
            );
            if !(0..now.width as i64).contains(&x) || !(0..now.height as i64).contains(&y) {
                continue;
            }
            let here = now.value[y as usize * now.width + x as usize];
            if here.is_nan() {
                continue;
            }
            seen += 1;
            kept += usize::from(here <= LOOSE_SOIL_RATIO);
        }
        if 2 * seen >= pixels.len() {
            shares.push(kept as f64 / seen as f64);
        }
    }
    shares.into_iter().reduce(f64::min)
}

/// Each of this photo's runs judged against the last strip at `registered`'s shift (the module
/// doc's steps 3 and 4). [M44 P21]
fn judge(
    search: &SearchStrip,
    map: &SoilMap,
    [now, then]: [&Relative; 2],
    registered: Registered,
) -> Vec<(SoilRun, Holds)> {
    let width = search.frame.width;
    // The last strip's soil, and the slack round it, in its own pixels.
    let at_most = |level: f64| -> Vec<bool> {
        then.value
            .iter()
            .map(|&value| !value.is_nan() && value <= level)
            .collect()
    };
    let (old_there, loose_there) = (at_most(SOIL_LUM_RATIO), at_most(LOOSE_SOIL_RATIO));
    let slack = (DIFF_SLACK_IN * STRIP_PX_PER_IN).round() as usize;
    let near_old = box_sum(
        &old_there
            .iter()
            .map(|&old| f64::from(u8::from(old)))
            .collect::<Vec<f64>>(),
        then.width,
        then.height,
        slack,
    );
    let [dx, dy] = registered.shift_px;
    // A search strip pixel's partner on the last strip, when the last strip saw it.
    let partner = |index: usize| -> Option<usize> {
        let x = (index % width) as i64 - dx;
        let y = (index / width) as i64 - dy;
        let inside = (0..then.width as i64).contains(&x) && (0..then.height as i64).contains(&y);
        let at = inside.then(|| y as usize * then.width + x as usize)?;
        (!then.value[at].is_nan()).then_some(at)
    };
    // This photo's pixels the last strip had soil or loose soil at, which a new run's flood may not
    // pass: what was turned before is not where a new divot runs on.
    let blocked: Vec<bool> = (0..search.on_photo.len())
        .map(|index| partner(index).is_some_and(|at| loose_there[at]))
        .collect();
    let part_min = (DIFF_PART_MIN_SQ_IN * STRIP_PX_PER_IN * STRIP_PX_PER_IN).ceil() as usize;
    runs_with_pixels(search, map)
        .into_iter()
        .map(|(run, pixels)| {
            let (mut new, mut old, mut seen) = (0usize, 0usize, 0usize);
            for &index in &pixels {
                let Some(at) = partner(index) else {
                    continue;
                };
                seen += 1;
                if old_there[at] {
                    old += 1;
                } else if near_old[at] == 0.0 && then.value[at] - now.value[index] >= DIFF_DARKER {
                    new += 1;
                }
            }
            let holds = match (new >= part_min, old >= part_min) {
                (true, false) => Holds::New,
                (false, true) => Holds::Old,
                (true, true) => Holds::Both,
                // Seen, and lying in the slack round old soil, more of it old than new: an old
                // divot's edge.
                (false, false) if 2 * seen >= pixels.len() && old >= new => Holds::Old,
                (false, false) => Holds::Unclear,
            };
            let run = if holds == Holds::New {
                run_of(&pixels, search, map, Some(&blocked))
            } else {
                run
            };
            (run, holds)
        })
        .collect()
}

/// This photo's search strip diffed against `previous`, the line's last strip: the registration and
/// each run judged (the module doc). `floor` is the photo's soil floor. [M44 P21]
pub fn diff_strips(search: &SearchStrip, floor: f64, previous: &Frame) -> Result<Change, DiffMiss> {
    let then = last_strip(previous)?;
    let now = this_strip(search)?;
    let registered = register_relative(&now, &then)?;
    let map = SoilMap::of(search, floor).ok_or(DiffMiss::NoGrass)?;
    Ok(Change {
        registered,
        runs: judge(search, &map, [&now, &then], registered),
    })
}

/// What a line's later photo is, against the line's last strip (the module doc's *Which side, and
/// which line*). [M44 P21]
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Against {
    /// It registers one way round: the side, its search strip, and what is new on it.
    Same {
        side: TargetSide,
        search: Box<SearchStrip>,
        newest: Newest,
    },
    /// Both ways round register, neither by [`DIFF_SIDE_MARGIN`]; or the way that registers puts
    /// the target opposite to where this photo's own soil puts it. Either way the side is not
    /// known, and the golfer is asked (D21 step 3).
    Undecided,
    /// Neither way round registers: a new line.
    NewLine,
    /// The last strip is not a strip, or shows no turf: the golfer's pick.
    NotAStrip,
}

/// Register `photo`'s line to `previous` each way round, or only the way `given` says, and judge
/// the way that registers. `own` is the side this photo's own soil shows ([`super::find_side`]'s
/// rule), when it shows one, and `floor` its soil floor. [M44 P21]
pub(super) fn against(
    photo: &Frame,
    line: &FoundLine,
    ball: &ScaleBall,
    [given, own]: [Option<TargetSide>; 2],
    floor: Option<f64>,
    previous: &Frame,
) -> Against {
    let then = match last_strip(previous) {
        Ok(then) => then,
        Err(_) => return Against::NotAStrip,
    };
    let sides = match given {
        Some(side) => vec![side],
        None => {
            let up = line.up();
            let across = [-up[1], up[0]];
            [1.0, -1.0]
                .map(|sign| TargetSide {
                    toward: [sign * across[0], sign * across[1]],
                    from: SideFrom::Carried,
                })
                .to_vec()
        }
    };
    let mut registered: Vec<(TargetSide, SearchStrip, Relative, Registered)> = Vec::new();
    for side in sides {
        let Some(search) = SearchStrip::cut(photo, line, ball, &side) else {
            continue;
        };
        let Ok(now) = this_strip(&search) else {
            continue;
        };
        if let Ok(at) = register_relative(&now, &then) {
            registered.push((side, search, now, at));
        }
    }
    registered.sort_by(|a, b| a.3.cost.total_cmp(&b.3.cost));
    let mut ways = registered.into_iter();
    let Some((side, search, now, at)) = ways.next() else {
        return Against::NewLine;
    };
    if let Some((_, _, _, other)) = ways.next() {
        if other.cost < DIFF_SIDE_MARGIN * at.cost {
            return Against::Undecided;
        }
    }
    // A carried side the photo's own soil contradicts is a registration the turf was wrong about,
    // or a later photo's trough misleading its own rule; which, the photo cannot say, and a
    // guessed side is a guessed sign (rule 6).
    let toward = |side: &TargetSide| side.toward;
    let opposed = own.is_some_and(|own| {
        let [a, b] = [toward(&own), toward(&side)];
        a[0] * b[0] + a[1] * b[1] < 0.0
    });
    if given.is_none() && opposed {
        return Against::Undecided;
    }
    let newest = match floor.and_then(|floor| SoilMap::of(&search, floor)) {
        Some(map) => Change {
            registered: at,
            runs: judge(&search, &map, [&now, &then], at),
        }
        .newest(),
        // A photo too small to say what soil is: the golfer's, as on a fresh line.
        None => Newest::Pick(Vec::new()),
    };
    Against::Same {
        side,
        search: Box::new(search),
        newest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::powder::STRIP_HEIGHT_PX;

    fn run(clipped: bool, end_clear: bool) -> SoilRun {
        SoilRun {
            start_px: [140.0, 50.0],
            end_px: [240.0, 52.0],
            rows: [30.0, 70.0],
            area_sq_in: 6.0,
            clipped,
            end_clear,
        }
    }

    fn change(runs: &[(SoilRun, Holds)]) -> Change {
        Change {
            registered: Registered {
                shift_px: [0, 0],
                cost: 0.05,
                match_share: 0.4,
                rival_share: 0.5,
                kept_share: Some(0.9),
                correlation: 0.7,
            },
            runs: runs.to_vec(),
        }
    }

    #[test]
    fn old_runs_alone_are_no_new_divot_and_one_or_two_new_runs_are_read() {
        let (whole, old) = (run(false, true), run(true, false));
        assert_eq!(change(&[]).newest(), Newest::NoDivot);
        assert_eq!(change(&[(old, Holds::Old)]).newest(), Newest::NoDivot);
        assert_eq!(
            change(&[(old, Holds::Old), (whole, Holds::New)]).newest(),
            Newest::Divots(vec![whole])
        );
        assert_eq!(
            change(&[(whole, Holds::New), (whole, Holds::New)]).newest(),
            Newest::Divots(vec![whole, whole])
        );
    }

    #[test]
    fn a_new_run_clipped_refuses_the_photo_and_anything_unclear_is_a_pick() {
        let (whole, clipped, runs_on) = (run(false, true), run(true, false), run(false, false));
        assert_eq!(
            change(&[(whole, Holds::New), (clipped, Holds::New)]).newest(),
            Newest::Clipped(clipped)
        );
        assert_eq!(
            change(&[(whole, Holds::Both)]).newest(),
            Newest::Pick(vec![whole])
        );
        assert_eq!(
            change(&[(whole, Holds::New), (runs_on, Holds::Unclear)]).newest(),
            Newest::Pick(vec![whole, runs_on])
        );
        assert_eq!(
            change(&[(runs_on, Holds::New)]).newest(),
            Newest::Pick(vec![runs_on])
        );
        assert_eq!(
            change(&[(whole, Holds::New); 3]).newest(),
            Newest::Pick(vec![whole; 3])
        );
    }

    #[test]
    fn the_ball_and_the_stick_are_things_and_grass_and_soil_are_not() {
        assert!(is_a_thing([216, 228, 52]));
        assert!(is_a_thing([236, 132, 32]));
        assert!(!is_a_thing([150, 135, 100]));
        assert!(!is_a_thing([78, 62, 46]));
        assert!(!is_a_thing([214, 222, 233]));
        assert!(
            !is_a_thing([40, 30, 10]),
            "dark soil is too dark to be a thing"
        );
    }

    #[test]
    fn a_last_strip_of_another_width_no_rows_or_all_black_is_not_a_strip() {
        let other = Frame {
            width: STRIP_WIDTH_PX + 1,
            height: STRIP_HEIGHT_PX,
            rgb: vec![120; (STRIP_WIDTH_PX + 1) * STRIP_HEIGHT_PX * 3],
        };
        assert_eq!(last_strip(&other), Err(DiffMiss::OtherSize));
        let short = Frame {
            width: STRIP_WIDTH_PX,
            height: STRIP_HEIGHT_PX,
            rgb: vec![120; 5],
        };
        assert_eq!(last_strip(&short), Err(DiffMiss::OtherSize));
        let empty = Frame {
            width: STRIP_WIDTH_PX,
            height: 0,
            rgb: Vec::new(),
        };
        assert_eq!(last_strip(&empty), Err(DiffMiss::OtherSize));
        // Any height is a last strip since P23b: the line as long as its photo ran it.
        for height in [
            1,
            STRIP_HEIGHT_PX - 1,
            STRIP_HEIGHT_PX,
            3 * STRIP_HEIGHT_PX + 7,
        ] {
            let grass = Frame {
                width: STRIP_WIDTH_PX,
                height,
                rgb: vec![120; STRIP_WIDTH_PX * height * 3],
            };
            assert!(last_strip(&grass).is_ok(), "{height} rows");
        }
        let black = Frame {
            width: STRIP_WIDTH_PX,
            height: STRIP_HEIGHT_PX,
            rgb: vec![0; STRIP_WIDTH_PX * STRIP_HEIGHT_PX * 3],
        };
        assert_eq!(last_strip(&black), Err(DiffMiss::NoGrass));
    }

    /// A relative map from a function of the pixel, every pixel seen.
    fn relative(width: usize, height: usize, f: impl Fn(i64, i64) -> f64) -> Relative {
        Relative {
            width,
            height,
            value: (0..width * height)
                .map(|at| f((at % width) as i64, (at / width) as i64))
                .collect(),
        }
    }

    #[test]
    fn the_registration_lines_the_turf_up_with_the_divots_left_out_and_refuses_another_line() {
        // A strip's line down column 160 and two old divots after it, on grass in patches 2 in
        // square, each paler or darker by a hash of its place, with a finer grain over them; the
        // search strip is the same turf 400 rows longer, the last strip lying `truth` along it.
        let turf = |x: i64, y: i64| {
            let line = (x - 160).abs() <= 8;
            let divot = |cx: i64, cy: i64| {
                let (u, v) = ((x - cx) as f64 / 60.0, (y - cy) as f64 / 25.0);
                u * u + v * v <= 1.0
            };
            let hash = |a: i64, b: i64| {
                ((a * 7919 + b * 104_729) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40
            };
            if divot(200, 300) || divot(230, 420) {
                0.45
            } else if line {
                1.2
            } else {
                let patch = 0.86 + 0.04 * (hash(x.div_euclid(40), y.div_euclid(40)) % 3) as f64;
                patch + 0.04 * (hash(x, y) % 5) as f64 / 4.0 - 0.02
            }
        };
        let (width, height) = (STRIP_WIDTH_PX, STRIP_HEIGHT_PX);
        for truth in [[0, 0], [3, 210], [-6, 400]] {
            let then = relative(width, height, turf);
            let now = relative(width, height + 400, |x, y| turf(x - truth[0], y - truth[1]));
            let at = register_relative(&now, &then).expect("registered");
            assert_eq!(at.shift_px, truth);
            assert!(at.kept_share.is_some_and(|kept| kept > 0.99), "{at:?}");
            assert!(at.match_share < DIFF_MAX_SHARE, "{at:?}");
        }
        // Framed past both old divots, the photo shares only turf with the last strip: it lines up
        // on that alone, with no divot to hold (P28b; until then a shift had to keep half of the
        // last strip's soil over this photo, and none here does).
        let then = relative(width, height, turf);
        let now = relative(width, 450, |x, y| turf(x, y - 200));
        let at = register_relative(&now, &then).expect("registered on the turf");
        assert_eq!(at.shift_px, [0, 200]);
        assert_eq!(at.kept_share, None, "{at:?}");
        // The same turf with the line 2.5 in away: the best shift is on the reach's edge.
        let then = relative(width, height, turf);
        let now = relative(width, height, |x, y| {
            let x = x + 50;
            if (x - 160).abs() <= 8 {
                0.9
            } else if (x - 210).abs() <= 8 {
                1.2
            } else {
                turf(x, y)
            }
        });
        assert_eq!(register_relative(&now, &then), Err(DiffMiss::AnotherLine));
        // Grass with only a line: nothing picks a shift out along it.
        let bare = relative(width, height + 400, |x, _| {
            if (x - 160).abs() <= 8 {
                1.2
            } else {
                0.9
            }
        });
        assert!(register_relative(&bare, &then).is_err());
    }
}
