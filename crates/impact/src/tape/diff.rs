//! What is new on a used label since the last photo: this crop diffed against the club's last.
//! [M46 P12]
//!
//! **Since M47 the new marks are the new ink itself** ([`Change::new_marks`], [`Change::newest`]'s
//! doc). On a real label a strike's ink runs into the old ink beside it, so M46's rule, a spot
//! holding something new and nothing old, sent nearly every photo to a pick. The alignment still
//! refines the crops by a pixel or two, and where it cannot decide, the crops are taken as cut,
//! since both are cut from the label's own cross. A label is new only when it had marks and none
//! is left, with no veto for a strike where an old mark stood. The steps and outcomes below are
//! M46's; where M47 changed one, the code's comment says so.
//!
//! D4's rule is one photo a strike, so on a used label the strike is what has changed since the
//! last photo. The previous crop is the club's last (C16's `last/<club>.rgb`, ADR-037 clause 3), cut
//! at the same [`CROP_PX_PER_MM`] from the same label type, so both crops are the label's box in its
//! printed frame on one [`CropGrid`] (P7 finding 6), and the diff is pixel to pixel.
//!
//! # How the newest mark is found
//!
//! 1. **Each crop's darkening and marks**, by `mark.rs` alone: its interior, its own white, each
//!    pixel's darkening against that white, and its spots. Each crop is measured against its own
//!    white so that two photos lit or exposed differently compare.
//! 2. **The alignment.** Each crop was cut through its own fit of the label, so one printed point
//!    lies a little apart in the two. Every whole-pixel translation up to [`DIFF_SEARCH_MM`] either
//!    way is tried, coarse to fine over a pyramid, for the least mean difference in darkening over
//!    the pixels where neither crop is dark and wide. So the crops are aligned on the label's
//!    printing, which every label of a type shares, and never on the marks, which differ by the very
//!    strike being looked for. Two answers are refused as [`DiffMiss::Unaligned`] rather than taken:
//!    a best shift on the search's edge, which may be the edge of a slope that runs on past it, and
//!    one the printing did not pick out ([`ALIGN_MAX_SHARE`]).
//! 3. **The change**: each pixel's darkening less the previous crop's at the aligned pixel. A pixel
//!    is newly dark at [`MARK_MIN_CONTRAST`] or more of change, the same step a mark is dark by.
//! 4. **What each spot holds.** Each of this crop's spots ([`find_marks`]'s) holds something new when
//!    at least [`PART_MIN_AREA_MM2`] of it is newly dark, and an old mark when as much of it lies on
//!    one of the previous crop's spots. Holding both is an overlap. Holding neither is a spot dark
//!    now that was neither a mark before nor darkened since, and cannot be told.
//! 5. **Which label.** A previous mark is still here when half of it lies on what is dark and wide
//!    here. When none is, the label is new (the plan's P12): the golfer has stuck on a fresh one,
//!    and the fresh label's rule (`mark.rs`) reads it. When some are and some are not, it cannot be
//!    told, since a mark does not leave a label.
//!
//! # Why the reading is the spot's, not the change's
//!
//! The plan's P12 names the change's components as the new marks. Here the change only decides
//! which of this crop's spots are new, and a new mark is read where its spot is, as on a fresh label.
//! Two reasons. The alignment is to a whole pixel and was searched on the printing, so a reading
//! taken from the change would carry its error, while a spot's centroid is measured in this crop
//! alone. And a mark is lighter than the printing it covers (P3 finding 4, P11), so the change has a
//! hole along every stroke under a new mark, which would pull a centroid taken from it. The spot's
//! is P11's, held within 0.2 mm over the printing.
//!
//! # The outcomes ([`Change::newest`])
//!
//! - **A new label** (every previous mark gone, or none before): the fresh label's rule, with
//!   `new_label`. One whole spot is read; two or more need a pick (P2 finding 3: the skipped photo
//!   is never a label's first).
//! - **Some previous marks gone and some not**, or **an overlap**, or **a spot that cannot be
//!   told**: the golfer's pick.
//! - **The same label**: no new spot is `no_new_mark`. One or two new spots are read, each in its own
//!   right (C10: two are a photo missed). A new spot cut by the label's edge makes the photo
//!   `mark_clipped`, even beside a whole one, since a reading of the whole one alone would leave a
//!   strike uncounted and unrecorded. A streak on that edge longer than [`FRINGE_ELONGATION`] is
//!   the outline's fringe, not a strike, and is left out (M49). One only a little longer than a
//!   single mark, and the only new ink, is read at its centre (P6). Two balls that touch across a
//!   neck thinner than [`SPLIT_NECK_MM`] are read as two strikes. A new spot too long to be one
//!   mark, or more than two, needs a pick.
//!
//! # What it cannot tell
//!
//! - **A strike landing on an old mark and adding only a sliver.** The new ink is the crescent
//!   outside the old mark. Since M49 that crescent is read when it holds [`DIFF_OPEN_RADIUS_MM`]'s
//!   disc and covers at least a mark's area ([`MARK_MIN_AREA_MM2`](super::MARK_MIN_AREA_MM2)): two
//!   marks 5 mm in radius with centres 4.5 mm apart leave a patch about 4.5 mm thick, and it is read
//!   at that patch. A crescent under a mark's area is still `no_new_mark`. A pending `no_new_mark`
//!   can still be picked (C15).
//! - **A strike over an old mark that darkens it.** The renderer lays a mark over a mark as the same
//!   colour, so the synthetic tests never see this. A real strike may darken an old mark, and the
//!   change would then show it as new there, holding both: an overlap, and a pick.
//! - **A false shift.** Printing that repeats inside the reach can line up at a wrong shift when
//!   the true one lies beyond it, and [`ALIGN_MAX_SHARE`] does not see a partial match. An old mark
//!   is still more than half on itself when the shift is wrong by up to about 2.6 mm, so it holds
//!   an old mark or both and is never new. Wrong by more, every old mark is gone, and the label
//!   would be called new: so a new label is called only when no spot stands where an old mark stood
//!   (`PLACE_TAKEN_MM`), and otherwise the golfer picks.
//! - **A turn or a scale between the two fits.** Only a translation is searched, as the plan says.
//!   The finder lands within 0.25 mm on synthetic photos (P9), where a turn would not show, and P29's
//!   photos are the first that can say whether the real fits need more.
//!
//! # The previous crop's outside
//!
//! The previous crop arrives as a bare [`Frame`] (C5, and C16's raw RGB), without [`Crop::outside`].
//! [`rectify`](super::rectify) writes an outside pixel as pure black, so a pure black pixel is taken
//! for outside and left out of the diff (P7 finding 6, P8 finding 5). A photo's own pure black on a
//! white label would be left out with it, which only loses that pixel.

use super::mark::{
    darkening, on_a_fresh_label, spot_pixels, wide_dark, Fresh, Interior, White,
    MARK_MAX_ELONGATION, MARK_MIN_AREA_MM2, MARK_MIN_CONTRAST,
};
use super::orient::{opening, squared_distance};
#[cfg(doc)]
use super::{find_marks, CROP_PX_PER_MM};
use super::{Crop, CropGrid, LabelType, Spot};
use crate::frame::Frame;

// --- The tunables. -------------------------------------------------------------------------------
//
// Set at M46 P12 on synthetic photos only, since no label is hit before P29 (P3 finding 10). Each
// names the bracket P29 may move it within.

/// How far the alignment searches either way on each axis, millimetres: the plan's ±2 mm, for the
/// label's re-find error.
///
/// The finder lands within 0.25 mm on synthetic photos (P9), and two drawn photos of one label from
/// different poses were fitted within 0.05 mm of each other at the cross (P12's finding), so every
/// shift found there was 0. A real fit's error is unknown, and a shift beyond the search is refused
/// rather than taken at its edge. P29 brackets it at `[1, 4]`.
pub const DIFF_SEARCH_MM: f64 = 2.0;

/// The radius of the disc the difference is opened by, millimetres. [M49 P1]
///
/// Not the mark finder's [`MARK_OPEN_RADIUS_MM`](super::MARK_OPEN_RADIUS_MM). That disc strips the
/// logo from one photo, and it is wider than the crescent a strike leaves on an old mark: two marks
/// 5 mm in radius with centres 4.5 mm apart leave a patch about 4.5 mm thick, and a 6 mm disc cannot
/// sit in it, so the patch came back with no new mark. The logo has already cancelled in the
/// difference. What remains to eat is the fringe an old mark shows when it is photographed twice,
/// at most 0.06 mm² round its edge (P12). A disc of this radius takes a sliver under a millimetre
/// wide and still sits inside that crescent. Above about 2 mm the crescent loses its inscribed disc
/// and the miss returns.
pub const DIFF_OPEN_RADIUS_MM: f64 = 0.5;

/// The least area, square millimetres, of a spot's newly dark part for the spot to hold something
/// new, and of its part on a previous mark for it to hold an old one.
///
/// About the opening's own disc (12.6 mm², [`MARK_OPEN_RADIUS_MM`](super::MARK_OPEN_RADIUS_MM)).
/// On the synthetic photos an old mark seen twice showed at most 0.06 mm² newly dark round its edge,
/// a new mark 5 mm in radius was 31 mm² new and up, and an old mark on its own place 0 mm² (P12's
/// finding). A real mark seen in two photos will differ by more, and how much is P29's to measure.
/// The cost of the floor is a strike landing within about 1.2 mm of an old mark's centre, whose new
/// crescent is under it (the module doc). P29 brackets it at `[5, 30]`.
pub const PART_MIN_AREA_MM2: f64 = 12.0;

/// The most the best shift's cost may be of the median cost over the whole reach, both at the
/// pyramid's top, for the alignment to stand.
///
/// A shift that lines the printing up leaves the label's noise, and every other shift leaves the
/// printing's strokes twice over as well, so the share is well under 1 when the printing picked a
/// shift and near 1 when none lines it up: the true shift beyond the reach, or a crop that is not
/// this label's. A best shift inside the reach is then any shift.
///
/// It is set loose, to refuse only a crop the printing does not match at all, because a refusal
/// sends every marked photo to a pick, and what a false shift risks is guarded by the old marks
/// themselves and by `PLACE_TAKEN_MM` (the module doc's limits). On the synthetic photos an aligned
/// pair came to 0.07 to 0.15, and 0.22 for a shift that is not a whole number of the top's blocks.
/// A reference moved 2.5 mm, half a millimetre beyond the reach, came to 0.49 at the reach's edge,
/// which the edge refused, and a partial match of repeated strokes to 0.48 (P12's finding). Real
/// photos' noise raises every share toward 1. P29 brackets it at `[0.3, 0.9]`.
pub const ALIGN_MAX_SHARE: f64 = 0.7;

/// A previous mark is still on the label when this share of its pixels lies on what is dark and wide
/// here. Half, because a mark that stayed is all of it there, give or take its edge, and one on a
/// label that was peeled off is none of it, unless a new mark happens to land on its place.
const OLD_PRESENT_SHARE: f64 = 0.5;

/// A clipped new mark longer than this is the outline's fringe, not a strike. [M49 P6]
///
/// P1 left out the tilted-driver streaks it measured, elongation 2.14 and longer, by comparing
/// with [`MARK_MAX_ELONGATION`] (2.0). A strike the edge cuts can sit between the two: the
/// comparison then said `no_new_mark` of a patch that is there. `ba90-45` is that patch, 73 mm²,
/// elongation 2.05, its centre 3.25 mm from the tap. This floor stays under the shortest streak
/// P1 measured and over that strike. A shorter clipped mark is still the edge's question.
const FRINGE_ELONGATION: f64 = 2.12;

/// The least area, square millimetres, of that in-between mark before it is read. [M49 P6]
///
/// A drawn mark 5 mm in radius, centred 1 mm inside the edge, leaves 41.8 mm² on the iron and
/// must stay an ask: half of it is off the label. A whole patch is larger. `ba90-45` is 73 mm².
/// Below this the in-between mark is left out with the fringe, which is what that drawn mark was.
const EDGE_STRIKE_MIN_AREA_MM2: f64 = 60.0;

/// How long a clipped ball may be before it is the outline, not the strike. [M49 P6]
///
/// `ba90-57` and `ba90-131` are balls the edge cuts: 89 mm² at elongation 3.20 and 78 mm² at
/// 3.01, each larger than the interior mark beside it and each centre inside 5 mm of the tap.
/// The fringe floor (2.12) left them out with the streaks, and the smaller mark was read instead.
/// This stays under the long outline streaks P1 measured (up to 5.6) and under `ba90-142`'s
/// streak at 7.58. A clipped mark in the band is read only when it is larger than every mark the
/// fringe rule would have kept, so a streak that is not the largest ink is still left out.
const CUT_BALL_ELONGATION: f64 = 3.40;

/// The most area, square millimetres, of a second mark that is a speck beside a much larger one.
/// [M49 P6]
///
/// `ba90-96` reads a 170 mm² ball 3 mm from the tap and a 34 mm² mark on the other side of the
/// label. The small one is just over a mark's minimum (30) and about a fifth of the ball. Two
/// strikes are still read when the smaller one is a ball of its own.
const SPECK_MAX_MM2: f64 = 36.0;

/// How many times the ball a speck must sit under before it is left out. `ba90-96` is about five.
const SPECK_RATIO: f64 = 4.0;

/// A shift is scored only where this share of this crop's aligning pixels have a partner in the
/// previous crop. Every shift in reach leaves most of a label to compare.
const ALIGN_MIN_OVERLAP: f64 = 0.5;

/// Halvings from the crop to the pyramid's top, where the whole reach is searched: at
/// [`CROP_PX_PER_MM`]'s 10, the top is 2.5 pixels a millimetre and the reach 5 pixels either way.
/// The printing's 0.45 mm dashes still darken the blocks they cross there.
const PYRAMID_STEPS: usize = 2;

/// How far either way each finer level searches about the coarser level's best, doubled. One
/// coarse pixel is two fine ones, so 2 covers it with a pixel to spare.
const REFINE_RADIUS: i64 = 2;

/// Why two crops could not be compared. [M46 P12]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffMiss {
    /// The previous crop is not this label type's grid: another size, or not well formed.
    OtherGrid,
    /// One crop's white could not be told ([`super::MarkMiss::NoWhite`]'s reasons).
    NoWhite,
    /// No shift in reach leaves enough of the label to compare, or the best lies on the search's
    /// edge, so the two crops may lie further apart than it reaches.
    Unaligned,
}

/// What one of this crop's spots holds, by the change. [M46 P12]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    /// It is newly dark and lies on no previous mark: a new mark.
    New,
    /// It lies on a previous mark and has not darkened: an old mark.
    Old,
    /// Both: a new mark touching or over an old one.
    Both,
    /// Neither: dark now, yet neither a previous mark nor darkened since.
    Unclear,
}

/// The diff of this crop against the previous one. [M46 P12]
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// The alignment, crop pixels: the printed point at pixel `p` here is at `p + shift_px` in the
    /// previous crop.
    pub shift_px: [i64; 2],
    /// The mean difference in darkening at that shift, over the pixels it was searched on: the
    /// label's noise and what the two photos sample differently. For P29 to read, gating nothing.
    pub residual: f64,
    /// The least cost at the pyramid's top as a share of the median over the whole reach: near 1
    /// when no shift lines the printing up, and at most [`ALIGN_MAX_SHARE`] here.
    pub match_share: f64,
    /// The previous crop's spots, in its own pixels, each with whether it is still on this label.
    pub old: Vec<(Spot, bool)>,
    /// This crop's spots, [`find_marks`]'s, each with what it holds.
    pub spots: Vec<(Spot, Holds)>,
    /// **The new marks themselves**, since M47: the components of what is newly inked since the
    /// previous crop, opened as a mark is, each a [`Spot`] in this crop. What [`Change::newest`]
    /// reads on a label that stayed on. [M47 P4]
    pub new_marks: Vec<Spot>,
}

/// What a photo's crop holds that is new: the reader's answer before the label and orientation are
/// put round it. [M46 P12]
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Newest {
    /// One or two new marks, and whether the label holds nothing else.
    Marks {
        spots: Vec<Spot>,
        new_label: bool,
    },
    /// A new mark is cut by the label's edge.
    Clipped,
    Unmarked,
    /// Which is new is the golfer's to say.
    Pick,
}

/// The fresh label's rule (`mark.rs`), as a newest: P11's reader with no previous crop, and this
/// one's when the label is new.
pub(super) fn fresh(spots: &[Spot]) -> Newest {
    match on_a_fresh_label(spots) {
        Fresh::Mark(spot) => Newest::Marks {
            spots: vec![spot],
            new_label: true,
        },
        Fresh::Clipped => Newest::Clipped,
        Fresh::Unmarked => Newest::Unmarked,
        Fresh::Pick => Newest::Pick,
    }
}

impl Change {
    /// The outcome the module doc's list gives this change. [M46 P12; M47 P4]
    ///
    /// **Since M47 a label that stayed on is read from its new ink**, [`Change::new_marks`], and not
    /// from which of its spots hold something new. On a real label a strike's ink runs into the old
    /// ink beside it, so nearly every spot held both and went to a pick (the M47 plan's P4
    /// findings). And a label is new only when none of its old marks is still on it, with no veto
    /// for a spot where an old mark stood: a golfer who strikes the same place twice does that on
    /// every label, and M47's crops, cut from the print, are not the fits a false shift came from.
    pub(super) fn newest(&self) -> Newest {
        let still = self.old.iter().filter(|(_, here)| *here).count();
        // A label is replaced when it had marks and none is left. With none before there is
        // nothing to lose, and the new ink is the change: a mark the previous photo's reader did
        // not count is not read as this photo's strike (the 6 iron's second photo, the plan's P4
        // findings).
        if still == 0 && !self.old.is_empty() {
            let spots: Vec<Spot> = self.spots.iter().map(|(spot, _)| *spot).collect();
            return fresh(&spots);
        }
        // A streak along the outline is cut by the edge and longer than [`FRINGE_ELONGATION`].
        // The mark finder's disc used to eat it; the smaller disc that keeps a crescent on an old
        // mark keeps the streak too, and treating it as `mark_clipped` would hide the strike
        // beside it (M49). A mark the edge cuts that is only a little over
        // [`MARK_MAX_ELONGATION`] is that strike when it is the only new ink, and is read at its
        // centre (P6). A shorter clipped mark is still the edge's question. A gap mark beside
        // another is left out, so it does not hide the other.
        let in_between = |spot: &Spot| {
            spot.clipped
                && spot.elongation > MARK_MAX_ELONGATION
                && spot.elongation <= FRINGE_ELONGATION
        };
        // A half-off mark sits in that gap and is smaller than a whole patch. It stays out, so
        // the drawn edge is still an ask. A whole patch is the strike.
        let edge_strike =
            |spot: &Spot| in_between(spot) && spot.area_mm2 >= EDGE_STRIKE_MIN_AREA_MM2;
        let fringe = |spot: &Spot| {
            (spot.clipped && spot.elongation > FRINGE_ELONGATION)
                || (in_between(spot) && !edge_strike(spot))
        };
        let others = self
            .new_marks
            .iter()
            .filter(|spot| !fringe(spot) && !edge_strike(spot))
            .count();
        let mut new: Vec<Spot> = self
            .new_marks
            .iter()
            .copied()
            .filter(|spot| !fringe(spot) && !(edge_strike(spot) && others > 0))
            .collect();
        // A ball the edge cuts sits past the fringe floor and was dropped, so the smaller mark
        // beside it was read. It is the strike when it is the largest new ink (P6). A lone one,
        // or one no larger than the mark already kept, stays with the streaks.
        let cut_ball = |spot: &Spot| {
            spot.clipped
                && spot.area_mm2 >= EDGE_STRIKE_MIN_AREA_MM2
                && spot.elongation > FRINGE_ELONGATION
                && spot.elongation <= CUT_BALL_ELONGATION
        };
        if let Some(ball) = self
            .new_marks
            .iter()
            .copied()
            .filter(cut_ball)
            .max_by(|left, right| left.area_mm2.total_cmp(&right.area_mm2))
        {
            let smaller_noise =
                !new.is_empty() && new.iter().all(|spot| spot.area_mm2 < ball.area_mm2);
            if smaller_noise {
                new = vec![ball];
            }
        }
        // A speck on the other side of a much larger ball is not a second strike (P6). Two
        // ball-sized marks are still both read.
        if new.len() == 2 {
            let big = usize::from(new[1].area_mm2 > new[0].area_mm2);
            let small = 1 - big;
            if new[small].area_mm2 <= SPECK_MAX_MM2
                && new[big].area_mm2 >= SPECK_RATIO * new[small].area_mm2
            {
                new = vec![new[big]];
            }
        }
        if new.is_empty() {
            Newest::Unmarked
        } else if new.len() == 1 && (edge_strike(&new[0]) || cut_ball(&new[0])) {
            // The cut ball is clipped, and longer than the one-mark cap. It is still the strike:
            // returning `Clipped` here would hide the centre the rule just chose.
            Newest::Marks {
                spots: new,
                new_label: false,
            }
        } else if new.iter().any(|spot| spot.clipped) {
            Newest::Clipped
        } else if new.len() > 2 || new.iter().any(|s| s.elongation > MARK_MAX_ELONGATION) {
            Newest::Pick
        } else {
            Newest::Marks {
                spots: new,
                new_label: false,
            }
        }
    }
}

/// One crop measured as `mark.rs` measures it, with what the diff needs kept. [`read_tape`]
/// measures the photo's crop once and hands it to both the marks and the diff.
///
/// [`read_tape`]: super::read_tape
pub(super) struct Measured {
    interior: Interior,
    darkening: Vec<f64>,
    wide: Vec<bool>,
    spots: Vec<(Spot, Vec<usize>)>,
}

impl Measured {
    pub(super) fn of(crop: &Crop, label: &LabelType) -> Result<Measured, DiffMiss> {
        let interior = Interior::of(crop, label);
        let white = White::fit(crop, &interior).ok_or(DiffMiss::NoWhite)?;
        let darkening = darkening(crop, &interior, &white);
        let wide = wide_dark(&darkening, &interior, crop.grid);
        let spots = spot_pixels(&darkening, &wide, &interior, crop.grid);
        Ok(Measured {
            interior,
            darkening,
            wide,
            spots,
        })
    }

    /// The crop's spots, [`find_marks`]'s.
    pub(super) fn spots(&self) -> Vec<Spot> {
        self.spots.iter().map(|(spot, _)| *spot).collect()
    }

    /// The pyramid's base: the darkening where the label is and no mark is.
    fn aligning(&self) -> Vec<bool> {
        (0..self.wide.len())
            .map(|at| self.interior.holds(at) && !self.wide[at])
            .collect()
    }
}

/// Diff `crop` against `previous`, the club's last crop of the same label type (the module doc).
/// [M46 P12]
pub fn diff_marks(crop: &Crop, previous: &Frame, label: &LabelType) -> Result<Change, DiffMiss> {
    same_grid(crop, previous)?;
    diff_measured(crop, &Measured::of(crop, label)?, previous, label)
}

/// Pixels darkened by [`MARK_MIN_CONTRAST`] against the aligned previous crop, before and after
/// [`DIFF_OPEN_RADIUS_MM`]'s opening. The same two steps [`diff_marks`] builds a new mark from.
/// A count, not a reading: no constant moves. [M49 P5]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NewInk {
    /// The crop, before the opening, square millimetres.
    pub crop_before_mm2: f64,
    /// The crop, after the opening.
    pub crop_after_mm2: f64,
    /// Pixels inside the disc about `at`, before the opening.
    pub at_tap_before_mm2: f64,
    /// Those the opening keeps.
    pub at_tap_after_mm2: f64,
    /// The largest pre-opening component that meets the disc, its whole area. 0 when none does.
    pub patch_before_mm2: f64,
    /// How much of that component the opening keeps.
    pub patch_after_mm2: f64,
    /// The largest opened component that meets that patch. What the area floor would see of it.
    pub patch_opened_mm2: f64,
    /// Distance from `at` to the nearest pre-opening darkened pixel. Infinite when the crop has none.
    pub nearest_mm: f64,
    /// The pre-opening component that holds that nearest pixel, its whole area. 0 when the crop
    /// has no new ink.
    pub nearest_patch_mm2: f64,
    /// How much of that component the opening keeps.
    pub nearest_patch_after_mm2: f64,
    /// Its centroid in the printed frame. `None` when the crop has no new ink.
    pub nearest_centre_mm: Option<[f64; 2]>,
}

/// Count the new ink [`diff_marks`] would see, over the crop and inside a disc.
///
/// `at_printed_mm` is a point in the printed frame (a tap, once the hand's flips are undone) and
/// `radius_mm` is the disc about it. The darkening is [`MARK_MIN_CONTRAST`] against the aligned
/// previous crop, not raw luminance, and the opening is [`DIFF_OPEN_RADIUS_MM`]. Read-only.
/// [M49 P5]
///
/// # Panics
///
/// When `radius_mm` is negative or not finite. The caller names the disc; a bad radius is a
/// wiring bug (`docs/CODE_STANDARDS.md` R8).
pub fn count_new_ink(
    crop: &Crop,
    previous: &Frame,
    label: &LabelType,
    at_printed_mm: [f64; 2],
    radius_mm: f64,
) -> Result<NewInk, DiffMiss> {
    assert!(
        radius_mm.is_finite() && radius_mm >= 0.0,
        "the disc about a tap must be a finite radius that is not negative, not {radius_mm}"
    );
    same_grid(crop, previous)?;
    let now = Measured::of(crop, label)?;
    let compared = compare(crop, &now, previous, label)?;
    Ok(ink_near(&compared, at_printed_mm, radius_mm))
}

/// One opened new-ink component: its centroid, and where it is thickest. [M49 P6]
///
/// The centroid is what a mark is read at. A tail pulls it off the ball, and two balls that touch
/// share one centroid. The peak is the pixel farthest from the component's edge. `others` are
/// further thickness peaks at least a ball apart, strongest first, each with the thinnest point
/// on the widest path back to the strongest peak. Printed frame, as
/// [`NewInk::nearest_centre_mm`]. A count of shape, not a reading.
#[derive(Debug, Clone, PartialEq)]
struct InkPeak {
    /// The component's centroid.
    pub centre_mm: [f64; 2],
    /// The thickest pixel.
    pub peak_mm: [f64; 2],
    /// The component, square millimetres.
    pub area_mm2: f64,
    /// How far the thickest pixel is from the edge, millimetres.
    pub radius_mm: f64,
    /// Other peaks at least [`PEAK_APART_MM`] from each one already kept.
    pub others: Vec<SidePeak>,
}

/// A lesser thickness peak of one component, and the neck back to the strongest. [M49 P6]
#[derive(Debug, Clone, PartialEq)]
struct SidePeak {
    /// The peak, printed frame.
    pub at_mm: [f64; 2],
    /// How far it is from the component's edge, millimetres.
    pub radius_mm: f64,
    /// The thinnest point on the widest path to the strongest peak, millimetres.
    pub saddle_mm: f64,
}

/// Two balls in one component are at least this far apart before both peaks are kept.
const PEAK_APART_MM: f64 = 8.0;

/// How thick a lesser peak must be before a thin neck makes it a second ball. [M49 P6]
///
/// `ba90-111` is two stored strikes in one patch: the smaller is 2.27 mm thick.
/// `ba90-142`'s tail is 0.72 mm and is not a ball. A lump on `ba90-57`'s ball is 1.90 mm.
const SPLIT_MIN_RADIUS_MM: f64 = 2.0;

/// The thickest neck at which that peak is read as its own strike. [M49 P6]
///
/// `ba90-111` joins across 0.54 mm. `ba90-96` is one strike: its lump joins across 1.20 mm,
/// and lowering this to meet that lump would cut a ball that already lands within 5 mm.
const SPLIT_NECK_MM: f64 = 0.8;

/// The thickness peaks of the new ink [`diff_marks`] would read. The same opened mask. Read-only.
fn ink_peaks(crop: &Crop, previous: &Frame, label: &LabelType) -> Result<Vec<InkPeak>, DiffMiss> {
    same_grid(crop, previous)?;
    let now = Measured::of(crop, label)?;
    let compared = compare(crop, &now, previous, label)?;
    let grid = compared.grid;
    let (width, height) = (grid.width, grid.height);
    let outside: Vec<bool> = compared.after.iter().map(|pixel| !pixel).collect();
    let distance = squared_distance(&outside, width, height);
    let min_area = (MARK_MIN_AREA_MM2 * grid.px_per_mm * grid.px_per_mm).ceil() as usize;
    let mut seen = vec![false; width * height];
    let mut peaks = Vec::new();
    for start in 0..width * height {
        if !compared.after[start] || seen[start] {
            continue;
        }
        let pixels = flood(&compared.after, width, height, start, &mut seen);
        if pixels.len() < min_area {
            continue;
        }
        let (mut sx, mut sy) = (0.0, 0.0);
        let mut thickest = pixels[0];
        for &pixel in &pixels {
            let [x, y] = [(pixel % width) as f64 + 0.5, (pixel / width) as f64 + 0.5];
            sx += x;
            sy += y;
            if distance[pixel] > distance[thickest] {
                thickest = pixel;
            }
        }
        let count = pixels.len() as f64;
        let kept = kept_peaks(
            &distance,
            &compared.after,
            &pixels,
            width,
            height,
            PEAK_APART_MM * grid.px_per_mm,
        );
        let to_mm = |pixel: usize| {
            grid.to_label_mm([(pixel % width) as f64 + 0.5, (pixel / width) as f64 + 0.5])
        };
        let radius_of = |pixel: usize| distance[pixel].sqrt() / grid.px_per_mm;
        let radii: Vec<f64> = kept.iter().copied().map(radius_of).collect();
        let (necks, _) = necks_and_lobes(
            &distance,
            width,
            height,
            &pixels,
            &kept,
            &radii,
            grid.px_per_mm,
        );
        let others = kept
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, pixel)| pixel != thickest)
            .map(|(index, pixel)| SidePeak {
                at_mm: to_mm(pixel),
                radius_mm: radius_of(pixel),
                saddle_mm: necks[index] / grid.px_per_mm,
            })
            .collect();
        peaks.push(InkPeak {
            centre_mm: grid.to_label_mm([sx / count, sy / count]),
            peak_mm: to_mm(thickest),
            area_mm2: count / (grid.px_per_mm * grid.px_per_mm),
            radius_mm: radius_of(thickest),
            others,
        });
    }
    Ok(peaks)
}

/// Necks back to the thickest peak, in pixels, and the pixels of each lobe the split rule
/// takes off that peak. The transform stores squared distance. Peaks are added from thick to
/// thin and joined as 4-connected pixels, the same neighbourhood [`flood`] uses, so a curved
/// bridge counts. A lobe is a lesser peak at least [`SPLIT_MIN_RADIUS_MM`] thick whose neck is
/// at most [`SPLIT_NECK_MM`].
fn necks_and_lobes(
    distance: &[f64],
    width: usize,
    height: usize,
    pixels: &[usize],
    kept: &[usize],
    radius_mm: &[f64],
    px_per_mm: f64,
) -> (Vec<f64>, Vec<Vec<usize>>) {
    let mut order = pixels.to_vec();
    order.sort_by(|&left, &right| distance[right].total_cmp(&distance[left]));
    #[derive(Default)]
    struct Group {
        peaks: Vec<usize>,
        pixels: Vec<usize>,
    }
    let n = width * height;
    let mut parent: Vec<usize> = (0..n).collect();
    let mut added = vec![false; n];
    let mut groups: Vec<Group> = (0..n)
        .map(|_| Group {
            peaks: Vec::new(),
            pixels: Vec::new(),
        })
        .collect();
    for (index, &pixel) in kept.iter().enumerate() {
        groups[pixel].peaks.push(index);
    }
    let mut neck = vec![0.0; kept.len()];
    let mut joined = vec![false; kept.len()];
    let mut lobes = Vec::new();
    for pixel in order {
        added[pixel] = true;
        parent[pixel] = pixel;
        groups[pixel].pixels.push(pixel);
        let x = pixel % width;
        let y = pixel / width;
        let mut neighbours = Vec::with_capacity(4);
        if x > 0 {
            neighbours.push(pixel - 1);
        }
        if x + 1 < width {
            neighbours.push(pixel + 1);
        }
        if y > 0 {
            neighbours.push(pixel - width);
        }
        if y + 1 < height {
            neighbours.push(pixel + width);
        }
        for next in neighbours {
            if !added[next] {
                continue;
            }
            let left = compress(&mut parent, pixel);
            let right = compress(&mut parent, next);
            if left == right {
                continue;
            }
            parent[right] = left;
            let incoming = std::mem::take(&mut groups[right]);
            let left_thickest = groups[left].peaks.contains(&0);
            let right_thickest = incoming.peaks.contains(&0);
            if left_thickest != right_thickest {
                let side_is_incoming = left_thickest;
                let side_peaks: Vec<usize> = if side_is_incoming {
                    incoming.peaks.clone()
                } else {
                    groups[left].peaks.clone()
                };
                let here_mm = distance[pixel].sqrt() / px_per_mm;
                let mut split = false;
                for &index in &side_peaks {
                    if index != 0 && !joined[index] {
                        neck[index] = distance[pixel].sqrt();
                        joined[index] = true;
                        if radius_mm[index] >= SPLIT_MIN_RADIUS_MM && here_mm <= SPLIT_NECK_MM {
                            split = true;
                        }
                    }
                }
                if split {
                    lobes.push(if side_is_incoming {
                        incoming.pixels.clone()
                    } else {
                        groups[left].pixels.clone()
                    });
                }
            }
            groups[left].peaks.extend(incoming.peaks);
            groups[left].pixels.extend(incoming.pixels);
        }
    }
    (neck, lobes)
}

fn kept_peaks(
    distance: &[f64],
    mask: &[bool],
    pixels: &[usize],
    width: usize,
    height: usize,
    apart_px: f64,
) -> Vec<usize> {
    let mut local: Vec<usize> = pixels
        .iter()
        .copied()
        .filter(|&pixel| {
            let x = pixel % width;
            let y = pixel / width;
            let here = distance[pixel];
            (x.saturating_sub(1)..=(x + 1).min(width - 1)).all(|nx| {
                (y.saturating_sub(1)..=(y + 1).min(height - 1)).all(|ny| {
                    let next = ny * width + nx;
                    !mask[next] || distance[next] <= here
                })
            })
        })
        .collect();
    local.sort_by(|&left, &right| distance[right].total_cmp(&distance[left]));
    let mut kept = Vec::new();
    for pixel in local {
        let [x, y] = [(pixel % width) as f64 + 0.5, (pixel / width) as f64 + 0.5];
        let clear = kept.iter().all(|&other: &usize| {
            let [ox, oy] = [(other % width) as f64 + 0.5, (other / width) as f64 + 0.5];
            (x - ox).hypot(y - oy) >= apart_px
        });
        if clear {
            kept.push(pixel);
        }
    }
    kept
}

/// One spot per ball. A lobe [`necks_and_lobes`] splits off is its own spot when it still
/// covers a mark's area; the pixels it leaves keep the rest. A patch with no such lobe is
/// unchanged.
fn separate_joined_balls(
    field: &[f64],
    mask: &[bool],
    interior: &Interior,
    grid: CropGrid,
    parts: Vec<(Spot, Vec<usize>)>,
) -> Vec<Spot> {
    let (width, height) = (grid.width, grid.height);
    let outside: Vec<bool> = mask.iter().copied().map(|pixel| !pixel).collect();
    let distance = squared_distance(&outside, width, height);
    let mut marks = Vec::new();
    for (spot, pixels) in parts {
        let kept = kept_peaks(
            &distance,
            mask,
            &pixels,
            width,
            height,
            PEAK_APART_MM * grid.px_per_mm,
        );
        let radii: Vec<f64> = kept
            .iter()
            .map(|&pixel| distance[pixel].sqrt() / grid.px_per_mm)
            .collect();
        let (_, lobes) = necks_and_lobes(
            &distance,
            width,
            height,
            &pixels,
            &kept,
            &radii,
            grid.px_per_mm,
        );
        if lobes.is_empty() {
            marks.push(spot);
            continue;
        }
        let mut claimed = vec![false; width * height];
        for lobe in &lobes {
            for &pixel in lobe {
                claimed[pixel] = true;
            }
        }
        let main: Vec<usize> = pixels
            .into_iter()
            .filter(|&pixel| !claimed[pixel])
            .collect();
        for (lobe, part) in
            std::iter::once((false, main)).chain(lobes.into_iter().map(|lobe| (true, lobe)))
        {
            let mut piece = vec![false; width * height];
            for pixel in part {
                piece[pixel] = true;
            }
            marks.extend(spot_pixels(field, &piece, interior, grid).into_iter().map(
                |(mut piece, _)| {
                    // [`Change::newest`] sends a mark longer than one ball to a pick. The neck
                    // already decided this lobe is one ball: `ba90-111`'s is 37 mm² at
                    // elongation 2.83, and its centre is on the tap. The cap is that decision's
                    // threshold, not this piece's shape.
                    if lobe && piece.elongation > MARK_MAX_ELONGATION {
                        piece.elongation = MARK_MAX_ELONGATION;
                    }
                    piece
                },
            ));
        }
    }
    marks
}

/// Whether a ball is centred within `radius_mm` of `at_printed_mm` on both axes.
///
/// A ball is the thickest peak of a new patch, at least [`SPLIT_MIN_RADIUS_MM`] thick, or a
/// lesser peak the split rule would read on its own. A tail thinner than that is not a ball,
/// so a tap on it is not a place the comparison has to land. Printed frame, as [`count_new_ink`].
pub fn ball_within(
    crop: &Crop,
    previous: &Frame,
    label: &LabelType,
    at_printed_mm: [f64; 2],
    radius_mm: f64,
) -> Result<bool, DiffMiss> {
    let near = |at: [f64; 2]| {
        (at[0] - at_printed_mm[0]).abs() <= radius_mm
            && (at[1] - at_printed_mm[1]).abs() <= radius_mm
    };
    Ok(ink_peaks(crop, previous, label)?.iter().any(|peak| {
        (peak.radius_mm >= SPLIT_MIN_RADIUS_MM && near(peak.peak_mm))
            || peak.others.iter().any(|side| {
                side.radius_mm >= SPLIT_MIN_RADIUS_MM
                    && side.saddle_mm <= SPLIT_NECK_MM
                    && near(side.at_mm)
            })
    }))
}

fn compress(parent: &mut [usize], mut at: usize) -> usize {
    while parent[at] != at {
        parent[at] = parent[parent[at]];
        at = parent[at];
    }
    at
}

fn same_grid(crop: &Crop, previous: &Frame) -> Result<(), DiffMiss> {
    let grid = crop.grid;
    let same = previous.width == grid.width && previous.height == grid.height;
    if previous.is_well_formed() && same {
        Ok(())
    } else {
        Err(DiffMiss::OtherGrid)
    }
}

/// [`diff_marks`] with this crop already measured.
pub(super) fn diff_measured(
    crop: &Crop,
    now: &Measured,
    previous: &Frame,
    label: &LabelType,
) -> Result<Change, DiffMiss> {
    Ok(compare(crop, now, previous, label)?.change)
}

/// The diff and the new-ink masks it was read from, so the counter and the reading share one
/// darkening.
struct Compared {
    change: Change,
    before: Vec<bool>,
    after: Vec<bool>,
    grid: CropGrid,
}

fn compare(
    crop: &Crop,
    now: &Measured,
    previous: &Frame,
    label: &LabelType,
) -> Result<Compared, DiffMiss> {
    same_grid(crop, previous)?;
    let grid = crop.grid;
    let before = Crop {
        grid,
        frame: previous.clone(),
        outside: previous.rgb.chunks_exact(3).map(|p| p == [0; 3]).collect(),
    };
    let then = Measured::of(&before, label)?;
    let reach = (DIFF_SEARCH_MM * grid.px_per_mm).round() as i64;
    // Since M47 both crops are cut from the label's own cross, so they already lie within the
    // ring's fit of each other. The search refines that by a pixel or two where the printing can
    // say, and where it cannot (ink over much of the printing, two photos lit differently: every
    // iron photo of the range session after its first), the crops are taken as cut rather than the
    // photo handed to a pick. [M47 P4]
    let aligned = align(
        Level::base(grid, &now.darkening, &now.aligning()),
        Level::base(grid, &then.darkening, &then.aligning()),
        reach,
    )
    .unwrap_or(Aligned {
        shift: [0, 0],
        residual: f64::NAN,
        match_share: f64::NAN,
    });
    let shift = aligned.shift;
    let partner = |at: usize, [dx, dy]: [i64; 2]| -> Option<usize> {
        let x = (at % grid.width) as i64 + dx;
        let y = (at / grid.width) as i64 + dy;
        let inside = (0..grid.width as i64).contains(&x) && (0..grid.height as i64).contains(&y);
        inside.then(|| y as usize * grid.width + x as usize)
    };
    let mut on_old = vec![false; grid.width * grid.height];
    for (_, pixels) in &then.spots {
        for &at in pixels {
            on_old[at] = true;
        }
    }
    let part_min = (PART_MIN_AREA_MM2 * grid.px_per_mm * grid.px_per_mm).ceil() as usize;
    let spots = now
        .spots
        .iter()
        .map(|(spot, pixels)| {
            let (mut new, mut old) = (0, 0);
            for &at in pixels {
                let Some(there) = partner(at, shift) else {
                    continue;
                };
                let change = now.darkening[at] - then.darkening[there];
                new += usize::from(then.interior.holds(there) && change >= MARK_MIN_CONTRAST);
                old += usize::from(on_old[there]);
            }
            let holds = match (new >= part_min, old >= part_min) {
                (true, false) => Holds::New,
                (false, true) => Holds::Old,
                (true, true) => Holds::Both,
                (false, false) => Holds::Unclear,
            };
            (*spot, holds)
        })
        .collect();
    let back = [-shift[0], -shift[1]];
    let old = then
        .spots
        .iter()
        .map(|(spot, pixels)| {
            let here = pixels
                .iter()
                .filter(|&&at| partner(at, back).is_some_and(|p| now.wide[p]))
                .count();
            (
                *spot,
                here as f64 >= OLD_PRESENT_SHARE * pixels.len() as f64,
            )
        })
        .collect();
    // What is newly inked: inked here by a mark's step more than at the aligned place before, on
    // both labels' interiors, opened by [`DIFF_OPEN_RADIUS_MM`] rather than the mark finder's disc
    // (that disc is wider than a crescent on an old mark, M49), and taken in components. A smaller
    // disc also keeps a thin fringe at the label's edge; [`MARK_MIN_AREA_MM2`] still drops it.
    // [M47 P4; M49 P1]
    let newly: Vec<bool> = (0..grid.width * grid.height)
        .map(|at| {
            now.interior.holds(at)
                && partner(at, shift).is_some_and(|there| {
                    then.interior.holds(there)
                        && now.darkening[at] - then.darkening[there] >= MARK_MIN_CONTRAST
                })
        })
        .collect();
    let wide_new = opening(
        &newly,
        grid.width,
        grid.height,
        DIFF_OPEN_RADIUS_MM * grid.px_per_mm,
    );
    let new_marks = separate_joined_balls(
        &now.darkening,
        &wide_new,
        &now.interior,
        grid,
        spot_pixels(&now.darkening, &wide_new, &now.interior, grid),
    );
    Ok(Compared {
        change: Change {
            shift_px: shift,
            residual: aligned.residual,
            match_share: aligned.match_share,
            old,
            spots,
            new_marks,
        },
        before: newly,
        after: wide_new,
        grid,
    })
}

/// The areas [`NewInk`] names, from the masks [`compare`] already opened.
fn ink_near(compared: &Compared, at_printed_mm: [f64; 2], radius_mm: f64) -> NewInk {
    let grid = compared.grid;
    let (width, height) = (grid.width, grid.height);
    let n = width * height;
    let at = grid.to_crop_px(at_printed_mm);
    let radius_px = radius_mm * grid.px_per_mm;
    let radius_sq = radius_px * radius_px;
    let centre =
        |index: usize| -> [f64; 2] { [(index % width) as f64 + 0.5, (index / width) as f64 + 0.5] };
    let in_disc = |index: usize| {
        let [x, y] = centre(index);
        let (dx, dy) = (x - at[0], y - at[1]);
        dx * dx + dy * dy <= radius_sq
    };
    let mut crop_before = 0usize;
    let mut crop_after = 0usize;
    let mut at_tap_before = 0usize;
    let mut at_tap_after = 0usize;
    let mut nearest = f64::INFINITY;
    let mut nearest_at = None;
    let mut disc = vec![false; n];
    for index in 0..n {
        let darkened = compared.before[index];
        let kept = compared.after[index];
        crop_before += usize::from(darkened);
        crop_after += usize::from(kept);
        if !darkened {
            continue;
        }
        let [x, y] = centre(index);
        let distance = (x - at[0]).hypot(y - at[1]) / grid.px_per_mm;
        if distance < nearest {
            nearest = distance;
            nearest_at = Some(index);
        }
        if in_disc(index) {
            disc[index] = true;
            at_tap_before += 1;
            at_tap_after += usize::from(kept);
        }
    }
    let (nearest_patch, nearest_patch_after, nearest_centre) = match nearest_at {
        None => (0, 0, None),
        Some(start) => {
            let mut seen = vec![false; n];
            let pixels = flood(&compared.before, width, height, start, &mut seen);
            let kept = pixels
                .iter()
                .filter(|&&pixel| compared.after[pixel])
                .count();
            let (mut sx, mut sy) = (0.0, 0.0);
            for &pixel in &pixels {
                let [x, y] = centre(pixel);
                sx += x;
                sy += y;
            }
            let count = pixels.len() as f64;
            (
                pixels.len(),
                kept,
                Some(grid.to_label_mm([sx / count, sy / count])),
            )
        }
    };
    let mut seen = vec![false; n];
    let mut patch = vec![false; n];
    let mut patch_count = 0usize;
    for start in 0..n {
        if !compared.before[start] || seen[start] {
            continue;
        }
        let pixels = flood(&compared.before, width, height, start, &mut seen);
        let meets = pixels.iter().any(|&pixel| disc[pixel]);
        if meets && pixels.len() > patch_count {
            patch.fill(false);
            for &pixel in &pixels {
                patch[pixel] = true;
            }
            patch_count = pixels.len();
        }
    }
    let patch_after = patch
        .iter()
        .zip(&compared.after)
        .filter(|(&in_patch, &kept)| in_patch && kept)
        .count();
    let mut seen = vec![false; n];
    let mut patch_opened = 0usize;
    for start in 0..n {
        if !compared.after[start] || seen[start] {
            continue;
        }
        let pixels = flood(&compared.after, width, height, start, &mut seen);
        if patch_count > 0 && pixels.iter().any(|&pixel| patch[pixel]) {
            patch_opened = patch_opened.max(pixels.len());
        }
    }
    let mm2 = |count: usize| count as f64 / (grid.px_per_mm * grid.px_per_mm);
    NewInk {
        crop_before_mm2: mm2(crop_before),
        crop_after_mm2: mm2(crop_after),
        at_tap_before_mm2: mm2(at_tap_before),
        at_tap_after_mm2: mm2(at_tap_after),
        patch_before_mm2: mm2(patch_count),
        patch_after_mm2: mm2(patch_after),
        patch_opened_mm2: mm2(patch_opened),
        nearest_mm: nearest,
        nearest_patch_mm2: mm2(nearest_patch),
        nearest_patch_after_mm2: mm2(nearest_patch_after),
        nearest_centre_mm: nearest_centre,
    }
}

/// One 4-connected component of `mask`, starting at `start`, which the caller has not yet seen.
fn flood(
    mask: &[bool],
    width: usize,
    height: usize,
    start: usize,
    seen: &mut [bool],
) -> Vec<usize> {
    let mut stack = vec![start];
    let mut pixels = Vec::new();
    seen[start] = true;
    while let Some(at) = stack.pop() {
        pixels.push(at);
        let x = at % width;
        let y = at / width;
        let mut push = |next: usize| {
            if mask[next] && !seen[next] {
                seen[next] = true;
                stack.push(next);
            }
        };
        if x > 0 {
            push(at - 1);
        }
        if x + 1 < width {
            push(at + 1);
        }
        if y > 0 {
            push(at - width);
        }
        if y + 1 < height {
            push(at + width);
        }
    }
    pixels
}

/// One level of the alignment's pyramid: a darkening, `NaN` where a pixel does not align, so that
/// the cost's inner loop reads one array a side.
struct Level {
    width: usize,
    height: usize,
    value: Vec<f64>,
}

impl Level {
    fn base(grid: CropGrid, value: &[f64], aligning: &[bool]) -> Level {
        Level {
            width: grid.width,
            height: grid.height,
            value: value
                .iter()
                .zip(aligning)
                .map(|(&v, &a)| if a { v } else { f64::NAN })
                .collect(),
        }
    }

    fn aligning(&self) -> usize {
        self.value.iter().filter(|v| !v.is_nan()).count()
    }

    /// Each 2 × 2 block's mean over its aligning pixels, aligning when two or more are. An odd last
    /// row or column is dropped, which only trims the reach's far edge.
    fn halved(&self) -> Level {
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
        Level {
            width,
            height,
            value,
        }
    }

    /// The mean absolute difference between pixel `p` here and `p + shift` in `other`, over the
    /// pairs aligning in both, or `None` when fewer than `needed` are.
    fn cost(&self, other: &Level, [dx, dy]: [i64; 2], needed: usize) -> Option<f64> {
        let (mut sum, mut count) = (0.0, 0usize);
        let from = (-dx).max(0);
        let to = (other.width as i64 - dx).min(self.width as i64).max(from);
        let (from, span) = (from as usize, (to - from) as usize);
        for y in 0..self.height {
            let there_y = y as i64 + dy;
            if !(0..other.height as i64).contains(&there_y) {
                continue;
            }
            let here = &self.value[y * self.width + from..][..span];
            let there_from = there_y as usize * other.width + (from as i64 + dx) as usize;
            for (a, b) in here.iter().zip(&other.value[there_from..][..span]) {
                // `NaN` on either side drops the pair.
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

/// The alignment's answer: the shift, its cost at the crop's scale, and how clearly the printing
/// picked it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Aligned {
    shift: [i64; 2],
    residual: f64,
    match_share: f64,
}

/// The shift that aligns `previous` on `current`, whole crop pixels within `reach` either way: the
/// whole reach searched at the pyramid's top, then each finer level about the coarser's best (the
/// module doc's step 2).
fn align(current: Level, previous: Level, reach: i64) -> Result<Aligned, DiffMiss> {
    let mut pyramid = vec![(current, previous)];
    for _ in 0..PYRAMID_STEPS {
        let (current, previous) = pyramid.last().expect("the base is there");
        let next = (current.halved(), previous.halved());
        pyramid.push(next);
    }
    let mut centre = [0, 0];
    let mut best = None;
    let mut match_share = 1.0;
    for (step, (current, previous)) in pyramid.iter().enumerate().rev() {
        let scale = 1_i64 << step;
        let limit = reach.div_euclid(scale) + i64::from(reach.rem_euclid(scale) != 0);
        let top = step == PYRAMID_STEPS;
        let radius = if top { limit } else { REFINE_RADIUS };
        let needed = (ALIGN_MIN_OVERLAP * current.aligning() as f64).ceil() as usize;
        let mut costs = Vec::new();
        best = None;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let shift = [centre[0] + dx, centre[1] + dy];
                if shift[0].abs() > limit || shift[1].abs() > limit {
                    continue;
                }
                if let Some(cost) = current.cost(previous, shift, needed) {
                    costs.push(cost);
                    if best.is_none_or(|(_, least)| cost < least) {
                        best = Some((shift, cost));
                    }
                }
            }
        }
        let (shift, least) = best.ok_or(DiffMiss::Unaligned)?;
        if top {
            let typical = crate::median(costs).ok_or(DiffMiss::Unaligned)?;
            match_share = if typical > 0.0 { least / typical } else { 1.0 };
        }
        centre = [2 * shift[0], 2 * shift[1]];
    }
    let (shift, residual) = best.ok_or(DiffMiss::Unaligned)?;
    let on_edge = shift[0].abs() >= reach || shift[1].abs() >= reach;
    if on_edge || match_share > ALIGN_MAX_SHARE {
        return Err(DiffMiss::Unaligned);
    }
    Ok(Aligned {
        shift,
        residual,
        match_share,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(centre_mm: [f64; 2]) -> Spot {
        Spot {
            centroid_px: [0.0, 0.0],
            centre_mm,
            area_mm2: 80.0,
            elongation: 1.02,
            clipped: false,
        }
    }

    fn change(old: &[bool], spots: &[(Spot, Holds)], new_marks: &[Spot]) -> Change {
        Change {
            shift_px: [0, 0],
            residual: 0.0,
            match_share: 0.5,
            old: old.iter().map(|&here| (spot([9.0, 9.0]), here)).collect(),
            spots: spots.to_vec(),
            new_marks: new_marks.to_vec(),
        }
    }

    #[test]
    fn a_label_whose_old_marks_are_all_gone_is_read_by_the_fresh_labels_rule() {
        let one = [(spot([1.0, 2.0]), Holds::New)];
        let fresh_one = Newest::Marks {
            spots: vec![spot([1.0, 2.0])],
            new_label: true,
        };
        assert_eq!(change(&[false, false], &one, &[]).newest(), fresh_one);
        // Two marks on a new label need a pick, as on any fresh label.
        let two = [
            (spot([1.0, 2.0]), Holds::New),
            (spot([-9.0, 2.0]), Holds::New),
        ];
        assert_eq!(change(&[false], &two, &[]).newest(), Newest::Pick);
    }

    #[test]
    fn a_strike_where_an_old_mark_stood_on_a_new_label_is_read_since_m47() {
        // M46 vetoed a new label with a spot within 4 mm of an old mark's place, against a false
        // shift. A golfer who strikes one place does it on every label, and M47's crops are cut
        // from the print.
        let near = [(spot([9.0 + 1.0, 9.0]), Holds::New)];
        assert!(matches!(
            change(&[false], &near, &[]).newest(),
            Newest::Marks {
                new_label: true,
                ..
            }
        ));
    }

    #[test]
    fn with_no_mark_before_the_new_ink_is_read_and_not_every_spot() {
        // A spot the previous photo did not count is not this photo's strike: only the new ink is.
        let uncounted = (spot([-31.0, -6.0]), Holds::Unclear);
        assert_eq!(change(&[], &[uncounted], &[]).newest(), Newest::Unmarked);
        let new = spot([1.0, 2.0]);
        assert_eq!(
            change(&[], &[uncounted, (new, Holds::New)], &[new]).newest(),
            Newest::Marks {
                spots: vec![new],
                new_label: false
            }
        );
    }

    #[test]
    fn on_the_same_label_one_or_two_new_inks_are_read_and_three_need_a_pick() {
        let old = (spot([9.0, 9.0]), Holds::Old);
        let (first, second, third) = (spot([1.0, 2.0]), spot([-12.0, 0.0]), spot([12.0, 0.0]));
        assert_eq!(
            change(&[true], &[old], &[first]).newest(),
            Newest::Marks {
                spots: vec![first],
                new_label: false
            }
        );
        assert_eq!(
            change(&[true], &[old], &[first, second]).newest(),
            Newest::Marks {
                spots: vec![first, second],
                new_label: false
            }
        );
        assert_eq!(change(&[true], &[old], &[]).newest(), Newest::Unmarked);
        assert_eq!(
            change(&[true], &[old], &[first, second, third]).newest(),
            Newest::Pick
        );
        // A new strike's ink run into an old mark is read from its ink, not sent to a pick.
        let both = (spot([5.0, 5.0]), Holds::Both);
        assert!(matches!(
            change(&[true], &[both], &[first]).newest(),
            Newest::Marks { .. }
        ));
    }

    #[test]
    fn a_new_ink_cut_by_the_edge_refuses_the_photo_and_a_long_one_needs_a_pick() {
        let old = (spot([9.0, 9.0]), Holds::Old);
        let clipped = Spot {
            clipped: true,
            ..spot([0.0, -13.0])
        };
        let long = Spot {
            elongation: MARK_MAX_ELONGATION + 0.5,
            ..spot([-10.0, 0.0])
        };
        assert_eq!(
            change(&[true], &[old], &[spot([1.0, 2.0]), clipped]).newest(),
            Newest::Clipped
        );
        assert_eq!(change(&[true], &[old], &[long]).newest(), Newest::Pick);
        // Alone, a clipped mark only a little over the one-mark cap is the strike (P6). A
        // shorter one is still the edge's question. A longer one is the outline and is left out,
        // including when a whole mark sits beside it.
        let gap = Spot {
            clipped: true,
            elongation: (MARK_MAX_ELONGATION + FRINGE_ELONGATION) / 2.0,
            area_mm2: EDGE_STRIKE_MIN_AREA_MM2,
            ..spot([4.0, -10.0])
        };
        let half_off = Spot {
            area_mm2: EDGE_STRIKE_MIN_AREA_MM2 - 1.0,
            ..gap
        };
        assert_eq!(
            change(&[true], &[old], &[half_off]).newest(),
            Newest::Unmarked
        );
        assert!(matches!(
            change(&[true], &[old], &[gap]).newest(),
            Newest::Marks {
                new_label: false,
                ..
            }
        ));
        assert_eq!(
            change(&[true], &[old], &[clipped]).newest(),
            Newest::Clipped
        );
        let streak = Spot {
            clipped: true,
            elongation: FRINGE_ELONGATION + 0.5,
            ..spot([0.0, -14.0])
        };
        let beside = spot([1.0, 2.0]);
        assert_eq!(
            change(&[true], &[old], &[streak]).newest(),
            Newest::Unmarked
        );
        assert_eq!(
            change(&[true], &[old], &[beside, streak]).newest(),
            Newest::Marks {
                spots: vec![beside],
                new_label: false
            }
        );
        assert_eq!(
            change(&[true], &[old], &[beside, gap]).newest(),
            Newest::Marks {
                spots: vec![beside],
                new_label: false
            }
        );
        // A ball the edge cuts, larger than the interior mark, is the strike (ba90-57, ba90-131).
        // One no larger than the mark already kept stays out, so a streak does not hide it.
        let cut = Spot {
            clipped: true,
            elongation: 3.20,
            area_mm2: 89.0,
            ..spot([5.9, -11.1])
        };
        let noise = Spot {
            area_mm2: 33.0,
            ..spot([-2.2, -5.3])
        };
        assert_eq!(
            change(&[true], &[old], &[noise, cut]).newest(),
            Newest::Marks {
                spots: vec![cut],
                new_label: false
            }
        );
        let bigger = Spot {
            area_mm2: 120.0,
            ..spot([1.0, 2.0])
        };
        assert_eq!(
            change(&[true], &[old], &[bigger, cut]).newest(),
            Newest::Marks {
                spots: vec![bigger],
                new_label: false
            }
        );
        let past = Spot {
            elongation: CUT_BALL_ELONGATION + 0.1,
            ..cut
        };
        assert_eq!(
            change(&[true], &[old], &[noise, past]).newest(),
            Newest::Marks {
                spots: vec![noise],
                new_label: false
            }
        );
        // A speck beside a much larger ball is not a second strike (ba90-96). Two balls are.
        let ball = Spot {
            area_mm2: 170.0,
            ..spot([-18.5, 1.9])
        };
        let speck = Spot {
            area_mm2: 34.0,
            ..spot([21.7, 8.8])
        };
        assert_eq!(
            change(&[true], &[old], &[ball, speck]).newest(),
            Newest::Marks {
                spots: vec![ball],
                new_label: false
            }
        );
    }

    fn level(width: usize, height: usize, f: impl Fn(i64, i64) -> f64) -> Level {
        let value = (0..width * height)
            .map(|at| f((at % width) as i64, (at / width) as i64))
            .collect();
        Level {
            width,
            height,
            value,
        }
    }

    #[test]
    fn the_alignment_finds_a_whole_pixel_shift_and_refuses_one_it_cannot_reach() {
        // Thin strokes, 3 pixels wide, as the printing is at the crop's scale, over a broad bump
        // that slopes the cost toward the true shift from anywhere in reach. The rows are 61 apart,
        // so no shift in reach lines one up with the other: rows 28 apart, with the truth 24 beyond,
        // lined up at a shift of 4 instead, with a share of 0.48 (the module doc's limits).
        let printing = |x: i64, y: i64| {
            let column = [13, 41, 77, 102, 151].iter().any(|c| (x - c).abs() <= 1);
            let row = [9, 70].iter().any(|r| (y - r).abs() <= 1);
            let (bx, by) = ((x - 90) as f64, (y - 45) as f64);
            let bump = 0.3 * (-(bx * bx + by * by) / (2.0 * 30.0 * 30.0)).exp();
            if column || row {
                0.8
            } else {
                bump
            }
        };
        let (width, height) = (180, 90);
        let current = || level(width, height, printing);
        for truth in [[0, 0], [7, -3], [-19, 12], [4, 19]] {
            let previous = level(width, height, |x, y| printing(x - truth[0], y - truth[1]));
            let aligned = align(current(), previous, 20).expect("aligned");
            assert_eq!(aligned.shift, truth);
            assert!(aligned.residual < 1e-12, "{aligned:?}");
            // The top's blocks straddle a shift that is not a whole number of them.
            assert!(aligned.match_share < 0.5, "{aligned:?}");
        }
        // On the edge, and beyond it, the slope may run on: refused.
        for beyond in [[20, 0], [0, -24]] {
            let previous = level(width, height, |x, y| printing(x - beyond[0], y - beyond[1]));
            assert_eq!(
                align(current(), previous, 20),
                Err(DiffMiss::Unaligned),
                "{beyond:?}"
            );
        }
        // A flat previous crop, no printing at all: no shift is picked out.
        let flat = level(width, height, |_, _| 0.1);
        assert_eq!(align(current(), flat, 20), Err(DiffMiss::Unaligned));
    }

    #[test]
    fn a_previous_crop_of_another_size_is_another_grid() {
        let grid = CropGrid::new(&super::super::STRIKEPRO_IRON, super::super::CROP_PX_PER_MM);
        let crop = Crop {
            grid,
            frame: Frame {
                width: grid.width,
                height: grid.height,
                rgb: vec![200; grid.width * grid.height * 3],
            },
            outside: vec![false; grid.width * grid.height],
        };
        let other = Frame {
            width: grid.width + 1,
            height: grid.height,
            rgb: vec![200; (grid.width + 1) * grid.height * 3],
        };
        assert_eq!(
            diff_marks(&crop, &other, &super::super::STRIKEPRO_IRON),
            Err(DiffMiss::OtherGrid)
        );
        let short = Frame {
            rgb: vec![200; 5],
            ..crop.frame.clone()
        };
        assert_eq!(
            diff_marks(&crop, &short, &super::super::STRIKEPRO_IRON),
            Err(DiffMiss::OtherGrid)
        );
    }
}
