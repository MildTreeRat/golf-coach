//! The target's side: which way across the line the target is, read off the photo (D21 step 2) or
//! given by the golfer when the photo cannot say (D21 step 3). [M44 P19]
//!
//! # The rule
//!
//! A divot starts about the line and runs forward, so on a line's first photo the side of the line
//! the divot extends further onto is the target's (D21 step 2). P20 finds the divot itself, on the
//! strip; the side has to be known before the strip can be cut, so P19 measures the divot here as
//! **the soil by the line**, in the photo's own axes and at the ball's scale:
//!
//! 1. **Soil.** The photo is cut into square blocks [`SOIL_BLOCK_IN`] on a side, at the ball's
//!    scale, so a block averages the same patch of grass whatever the phone's height. A block is
//!    soil when its mean luminance is at most [`SOIL_LUM_RATIO`] of the photo's bright grass, the
//!    block at [`SOIL_REF_PERCENTILE`] of all of them. Bare soil is dark brown, and grass, however
//!    dark its gaps, averages over a block to its blades' tan.
//! 2. **By the line.** The 4-connected runs of soil blocks of at least [`SOIL_MIN_AREA_SQ_IN`] that
//!    come within [`SIDE_NEAR_IN`] of the line's band, between its two ends. A divot crossing the
//!    line, one starting a little after it, and an old trough running up to it are all by it.
//! 3. **Each side's soil** ([`DivotReach`]): how far it reaches across the line, its area, and
//!    whether the photo's edge cut it off where it reaches furthest (`clipped`).
//! 4. **The side** ([`side_from_reach`]) is the one whose soil covers more and also reaches further,
//!    by an area at least [`SIDE_MARGIN`] times the other side's, with the other side not clipped
//!    (so its reach is known). Anything else is no side: no soil by the line, a divot centred on it,
//!    the two measures disagreeing, or the short side running out of the photo. The reader answers
//!    `no_direction` then, and the golfer is asked (D21 step 3, [`given_side`]).
//!
//! **Why both measures.** The user's rule is the reach ("see if the divot extends further"). A
//! reach alone is one block, so one finger of dark grass or a crack decides it; an area alone lets a
//! wide, fat start outweigh a long, narrow forward run. Asking both to agree, and the margin of the
//! steadier one, refuses where either is in doubt. At the settings below they agree on all 11 of
//! P16's photos with a line; where a setting swept made them disagree, the photo was `no_direction`
//! (IMG_2999 at [`SOIL_LUM_RATIO`] 0.7), never the other side.
//!
//! # What it reads on P16's photos, and what it does not see
//!
//! The 11 photos with a line all have a side: IMG_2999 toward the photo's right (with the golfer's
//! shoes at the top, a right-hander's target), IMG_3003 and IMG_3005 toward its left, and the
//! trough of IMG_3008 to IMG_3021 and the fresh patch of IMG_3023 toward its top. The trough is many
//! divots, and its photos read their side from the trough's bulk lying on one side of each line,
//! which is the forward side when each line is sprayed at the trough's back end and its balls are
//! hit fat into it (the plan's P19 findings give the evidence, and P23 confirms it by eye). The rule
//! cannot tell a trough ahead of a fresh line from one behind it, and that is why a line's later
//! photos take their side from the line's first (P21) rather than from their own soil.
//!
//! # The hand
//!
//! **Not used.** C8 took the side from the golfer's hand and D5's "phone top away"; D21 replaced
//! that, since P16's IMG_2999 is held the other way round and would read backwards with no sign of
//! it, and the hand is not trusted alone. Nothing here takes it: a side is read off the photo, or
//! given by the golfer as a direction in the photo ([`given_side`]).

use super::{FoundLine, ScaleBall, SideFrom, TargetSide};
use crate::component::components_with_pixels;
use crate::frame::{luminance, Frame, Rect};
use crate::mask::Mask;

/// A soil block's side, inches at the ball (step 1): long enough to average a patch of grass's
/// blades and gaps to its tan, short enough that a divot 3 in wide is several blocks across. On P16's
/// photos it is 34 photo pixels (IMG_2999, from furthest away) to 167 (IMG_3014). Bracket
/// `[0.3, 0.6]`, every side held: at 0.7 IMG_3019's trough no longer reaches its line.
pub const SOIL_BLOCK_IN: f64 = 0.4;

/// Which block's mean luminance is the photo's bright grass, as a share of the blocks darkest first.
/// Grass covers more than a tenth of every photo the drill takes, so the reference is grass however
/// much soil there is. Swept at 0.8 and 0.95, each of which loses one side to `no_direction`
/// (IMG_3014's at 0.8, IMG_2999's at 0.95) and turns none: bracket `(0.8, 0.95)`.
pub const SOIL_REF_PERCENTILE: f64 = 0.9;

/// A soil block's most mean luminance, as a share of the reference's. On P16's photos the median
/// block, grass, is 0.80 to 0.86 of the reference, and the darkest twentieth, soil where a photo
/// holds a divot, 0.48 to 0.61. **Tight**: bracket `[0.59, 0.61]`, every side held. Below it
/// IMG_3014's trough no longer reaches its line (from 0.58, and IMG_3021's at 0.55); above it
/// IMG_2999's dark grass joins its divot and the two measures part (from 0.62, and IMG_3023's at
/// 0.7). Each of those is `no_direction`: no setting from 0.55 to 0.7 turns a side.
pub const SOIL_LUM_RATIO: f64 = 0.6;

/// The least area of a run of soil blocks, square inches at the ball: a divot is larger, and a
/// shadow under a clump of blades is not. Bracket `[0.5, 1.5]`. **At 2 IMG_3021 turns to the wrong
/// side**: its trough above the line is light, loose soil in pieces under 2 sq in, 3.6 sq in in all,
/// which drop out, and the 2.2 sq in of fat start below the line is left alone. The one tunable swept that turns a
/// side rather than refusing it.
pub const SOIL_MIN_AREA_SQ_IN: f64 = 1.0;

/// How near the line's band a run of soil must come to be by the line, inches. P16's IMG_3023's
/// divot starts after its line, and the trough's lower end stops short of IMG_3014's fresh line.
/// Bracket `[2, 5]`: at 1.5 IMG_3021 is `no_direction` (and at 1 IMG_3014 too), and at 7 so is
/// IMG_2999, more of its dark grass being by the line.
pub const SIDE_NEAR_IN: f64 = 3.0;

/// The least ratio of the target's side's soil area to the other side's (step 4). P16's closest are
/// IMG_3021, 1.7, and IMG_2999, 1.9 (a fat divot, 5.4 in of it before the line and 6.5 after); every
/// other photo is 4 or more. Bracket `[1, 1.7]` from those ratios; at 2 those two are
/// `no_direction`. Provisional, the reader's own, and P23's by-eye check is what revises it.
pub const SIDE_MARGIN: f64 = 1.5;

/// The least cosine between a direction the golfer gave and the line's normal for it to say a side
/// ([`given_side`]): within 60° of straight across the line. A direction nearer the line's own says
/// nothing about which side the target is on. Not a tunable.
const GIVEN_MIN_COS: f64 = 0.5;

/// One side's soil by the line (step 3). [M44 P19]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoilSide {
    /// How far it reaches from the line's axis, inches at the ball. 0 with none on this side.
    pub reach_in: f64,
    /// Its area, square inches at the ball.
    pub area_sq_in: f64,
    /// Whether the photo's edge cuts it where it reaches furthest, so its true reach and area are
    /// at least what was measured.
    pub clipped: bool,
}

/// The soil by the line, measured on each side of it (step 3). [M44 P19]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DivotReach {
    /// A unit vector in the photo's pixels across the line: the right of the photo turned so the
    /// line runs up it ([`FoundLine::turn_deg`]), which is [`DivotReach::plus`]'s side.
    pub across: [f64; 2],
    /// The soil on the `across` side.
    pub plus: SoilSide,
    /// The soil on the other.
    pub minus: SoilSide,
}

/// The target's side from the soil by the line, or `None` when the photo does not show it (the
/// module doc's steps). [M44 P19]
pub fn find_side(photo: &Frame, line: &FoundLine, ball: &ScaleBall) -> Option<TargetSide> {
    side_from_reach(&divot_reach(photo, line, ball)?)
}

/// The soil by the line, side by side (steps 1 to 3), or `None` when there is none by it or the
/// photo is too small to hold a block. [M44 P19]
pub fn divot_reach(photo: &Frame, line: &FoundLine, ball: &ScaleBall) -> Option<DivotReach> {
    reach_of(&SoilBlocks::of(photo, ball)?, line, ball)
}

/// The most luminance a block of soil has in this photo, at the ball's scale (step 1): what the
/// side and the divot both call soil. `None` as [`divot_reach`] is. [M44 P20]
pub fn soil_floor(photo: &Frame, ball: &ScaleBall) -> Option<f64> {
    SoilBlocks::of(photo, ball).map(|blocks| blocks.floor)
}

/// The photo cut into soil blocks (step 1): each block's mean luminance, and the most a block of
/// soil may have. The divot on the strip (`divot.rs`) is soil by the same floor, so that one photo
/// has one idea of what soil is. [M44 P19; shared P20]
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SoilBlocks {
    /// A block's side, photo pixels.
    k: usize,
    /// Blocks across and down.
    width: usize,
    height: usize,
    means: Vec<f64>,
    /// [`SOIL_LUM_RATIO`] of the photo's bright grass: a block, or a strip pixel smoothed over as
    /// much, at most this luminance is soil.
    pub(crate) floor: f64,
}

impl SoilBlocks {
    /// The blocks at the ball's scale, or `None` when the scale is not one or the photo holds
    /// fewer than three blocks a side.
    pub(crate) fn of(photo: &Frame, ball: &ScaleBall) -> Option<SoilBlocks> {
        let ppi = ball.px_per_in();
        if !photo.is_well_formed() || !ppi.is_finite() || ppi <= 0.0 {
            return None;
        }
        let k = ((SOIL_BLOCK_IN * ppi).round() as usize).max(1);
        let (width, height) = (photo.width / k, photo.height / k);
        if width < 3 || height < 3 {
            return None;
        }
        let mut sums = vec![0f64; width * height];
        for y in 0..height * k {
            let row = (y / k) * width;
            for x in 0..width * k {
                sums[row + x / k] += luminance(photo.pixel(x, y));
            }
        }
        let block = (k * k) as f64;
        let means: Vec<f64> = sums.iter().map(|sum| sum / block).collect();
        let mut sorted = means.clone();
        sorted.sort_by(f64::total_cmp);
        let reference = sorted[((sorted.len() - 1) as f64 * SOIL_REF_PERCENTILE).round() as usize];
        Some(SoilBlocks {
            k,
            width,
            height,
            means,
            floor: SOIL_LUM_RATIO * reference,
        })
    }
}

/// Steps 2 and 3 over the photo's blocks.
pub(crate) fn reach_of(
    blocks: &SoilBlocks,
    line: &FoundLine,
    ball: &ScaleBall,
) -> Option<DivotReach> {
    let ppi = ball.px_per_in();
    let SoilBlocks {
        k, width, height, ..
    } = *blocks;
    let mask = Mask {
        rect: Rect {
            x0: 0,
            y0: 0,
            x1: width,
            y1: height,
        },
        bits: blocks
            .means
            .iter()
            .map(|&mean| mean <= blocks.floor)
            .collect(),
    };

    let up = line.up();
    let across = [-up[1], up[0]];
    let [a, b] = line.ends;
    let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let half_length = line.length_px() / 2.0;
    let near = SIDE_NEAR_IN * ppi + line.width_px / 2.0;
    let kf = k as f64;
    // A block's centre against the line: across it (`+` toward `across`) and along it, photo pixels.
    let place = |index: usize| {
        let d = [
            ((index % width) as f64 + 0.5) * kf - middle[0],
            ((index / width) as f64 + 0.5) * kf - middle[1],
        ];
        (
            d[0] * across[0] + d[1] * across[1],
            d[0] * up[0] + d[1] * up[1],
        )
    };
    let at_edge = |index: usize| {
        let (x, y) = (index % width, index / width);
        x == 0 || y == 0 || x + 1 == width || y + 1 == height
    };
    let block_sq_in = (kf / ppi).powi(2);
    let min_area = (SOIL_MIN_AREA_SQ_IN / block_sq_in).ceil().max(1.0) as usize;

    let mut kept: Vec<usize> = Vec::new();
    for (_, pixels) in components_with_pixels(&mask, min_area) {
        let by_line = pixels.iter().any(|&index| {
            let (s, t) = place(index);
            s.abs() <= near && t.abs() <= half_length
        });
        if by_line {
            kept.extend(pixels);
        }
    }
    if kept.is_empty() {
        return None;
    }
    let empty = SoilSide {
        reach_in: 0.0,
        area_sq_in: 0.0,
        clipped: false,
    };
    let (mut plus, mut minus) = (empty, empty);
    for &index in &kept {
        let (s, _) = place(index);
        let side = if s >= 0.0 { &mut plus } else { &mut minus };
        side.reach_in = side.reach_in.max(s.abs() / ppi);
        side.area_sq_in += block_sq_in;
    }
    // Clipped: an edge block within a block and a half of the side's furthest reach.
    for &index in kept.iter().filter(|&&index| at_edge(index)) {
        let (s, _) = place(index);
        let side = if s >= 0.0 { &mut plus } else { &mut minus };
        if s.abs() / ppi >= side.reach_in - 1.5 * SOIL_BLOCK_IN {
            side.clipped = true;
        }
    }
    Some(DivotReach {
        across,
        plus,
        minus,
    })
}

/// Step 4: the side whose soil covers more, by [`SIDE_MARGIN`], and reaches further, with the other
/// side's not cut off by the photo's edge; `None` otherwise. [M44 P19]
pub fn side_from_reach(reach: &DivotReach) -> Option<TargetSide> {
    let (long, short, sign) = if reach.plus.area_sq_in >= reach.minus.area_sq_in {
        (reach.plus, reach.minus, 1.0)
    } else {
        (reach.minus, reach.plus, -1.0)
    };
    let decided = long.area_sq_in > 0.0
        && long.area_sq_in >= SIDE_MARGIN * short.area_sq_in
        && long.reach_in > short.reach_in
        && !short.clipped;
    decided.then(|| TargetSide {
        toward: [sign * reach.across[0], sign * reach.across[1]],
        from: SideFrom::Divot,
    })
}

/// The side the golfer gave (D21 step 3): `toward` is a direction in the photo's pixels, which
/// need not be exactly across the line, and the side is the line's normal on its side. `None` when
/// it lies within 30° of the line itself, which says nothing about the side, or is no direction at
/// all. [M44 P19]
pub fn given_side(line: &FoundLine, toward: [f64; 2]) -> Option<TargetSide> {
    let length = toward[0].hypot(toward[1]);
    if !length.is_finite() || length <= 0.0 {
        return None;
    }
    let up = line.up();
    let across = [-up[1], up[0]];
    let cos = (toward[0] * across[0] + toward[1] * across[1]) / length;
    (cos.abs() >= GIVEN_MIN_COS).then(|| {
        let sign = cos.signum();
        TargetSide {
            toward: [sign * across[0], sign * across[1]],
            from: SideFrom::Given,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn soil(reach_in: f64, area_sq_in: f64, clipped: bool) -> SoilSide {
        SoilSide {
            reach_in,
            area_sq_in,
            clipped,
        }
    }

    fn reach(plus: SoilSide, minus: SoilSide) -> DivotReach {
        DivotReach {
            across: [0.0, 1.0],
            plus,
            minus,
        }
    }

    #[test]
    fn the_side_with_more_soil_that_also_reaches_further_is_the_targets() {
        let side = side_from_reach(&reach(soil(6.5, 27.0, false), soil(5.4, 14.1, false)));
        assert_eq!(
            side,
            Some(TargetSide {
                toward: [0.0, 1.0],
                from: SideFrom::Divot
            })
        );
        let side = side_from_reach(&reach(soil(1.0, 1.4, false), soil(12.6, 49.4, true)));
        assert_eq!(side.map(|side| side.toward), Some([-0.0, -1.0]));
    }

    #[test]
    fn a_centred_divot_a_disagreement_or_a_clipped_short_side_is_no_side() {
        // Within the margin.
        assert_eq!(
            side_from_reach(&reach(soil(6.0, 14.0, false), soil(5.0, 10.0, false))),
            None
        );
        // More area on one side, further reach on the other.
        assert_eq!(
            side_from_reach(&reach(soil(3.0, 20.0, false), soil(5.0, 5.0, false))),
            None
        );
        // The short side runs out of the photo, so how far it goes is not known.
        assert_eq!(
            side_from_reach(&reach(soil(8.0, 30.0, false), soil(2.0, 4.0, true))),
            None
        );
        assert_eq!(
            side_from_reach(&reach(soil(0.0, 0.0, false), soil(0.0, 0.0, false))),
            None
        );
    }

    #[test]
    fn a_given_direction_says_the_side_it_lies_nearer_and_none_along_the_line() {
        // A line up the photo: its turned right is the photo's right.
        let line = FoundLine {
            ends: [[50.0, 10.0], [50.0, 90.0]],
            width_px: 4.0,
        };
        let left = given_side(&line, [-1.0, 0.2]).unwrap();
        assert_eq!(left.toward, [-1.0, -0.0]);
        assert_eq!(left.from, SideFrom::Given);
        assert_eq!(given_side(&line, [1.0, -1.0]).unwrap().toward, [1.0, 0.0]);
        assert_eq!(given_side(&line, [0.0, -1.0]), None, "up the line");
        assert_eq!(given_side(&line, [0.4, -1.0]), None, "22° off it");
        assert_eq!(given_side(&line, [0.0, 0.0]), None);
    }
}
