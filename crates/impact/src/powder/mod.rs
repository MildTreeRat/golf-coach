//! Where the club met the ground, read off a photo of a foot-powder line on grass and the divots
//! across it: the low-point drill's reader, `contracts::low_point`'s `LowPointMethod::FootPowder`
//! (the M44 plan's C8, ADR-038). [M44 P17]
//!
//! **P17 lands what the reader answers and nothing that reads a photo**, as the tape's P8 did (the
//! M46 plan's P8 finding 2): [`PowderOutcome`] is C8's three, and [`read_powder`] is a stub that
//! finds no line in any photo, so that `golf-lab read-powder` is built over the shapes the stages
//! fill. Each stage replaces or extends the shape it answers, and the desk tool prints and draws
//! whatever they hold:
//!
//! - P18 finds the line ([`FoundLine`]);
//! - P19 the scale ball ([`ScaleBall`]) and the target's side ([`TargetSide`]);
//! - P20 cuts the strip ([`Strip`]) and finds the divot on a fresh line ([`Divot`]);
//! - P21 finds the newest divot against the line's last strip, and says when a line is new;
//! - P22 joins them into [`read_powder`] whole.
//!
//! # Coordinates
//!
//! **In the photo**, the crate's: continuous pixels, `x` right and `y` down, pixel `(i, j)` covering
//! `[i, i + 1) × [j, j + 1)` (the crate doc's *Coordinates*).
//!
//! **In the strip** (C10), its own pixels, in the same convention: `x` across the line, growing
//! toward the target, and `y` along it. The line runs down the strip at [`Strip::line_x_px`], so a
//! strip `x` less that is a distance from the line, `+` after it, which is the sign every inch here
//! takes (`contracts::powder`'s divot start and end). [`StripMap`] carries a strip pixel back into
//! the photo, which is how a review draws a divot on the photo it was read from.
//!
//! # No sentences, and the hand
//!
//! As the tape's: this crate cannot see `contracts`, so a refusal's sentence and its `retake_helps`
//! are `contracts::powder::PowderNotRead`'s, mapped across by [`PowderRefusal::as_str`], and every
//! reason is in [`PowderRefusal::ALL`] so that the mapping can be walked. The golfer's hand is the
//! tape's [`Handedness`], since one golfer has one hand in both drills; it says which side of the
//! line the target is on (D5): the photo's left for a right-hander and its right for a left-hander,
//! with the photo taken from address, the phone's top away from the golfer.

use crate::Frame;

pub use crate::tape::Handedness;

/// What [`read_powder`] answers for one photo: the M44 plan's C8. [M44 P17]
#[derive(Debug, Clone, PartialEq)]
pub enum PowderOutcome {
    /// The line, the ball and the side were found, the strip cut, and one or two new divots placed
    /// on it. Two means a photo was missed, and both count (C6).
    Read(PowderReading),
    /// The line, the ball and the side were found and the strip cut, but the new divot cannot be
    /// told apart. The golfer taps its start and its end on the strip (C11).
    NeedsPick(PowderPick),
    /// Nothing was placed, and why.
    ///
    /// Each stage's answer is here when the reader got past it, so a refusal's review shows what
    /// was found before it, which is how a refusal is tuned (the tape's reason, the M46 plan's P8
    /// finding 3): the line on `no_direction` and `no_scale`, and the whole scene with its strip on
    /// `no_new_divot` and `divot_clipped`, where the facade holds a `no_new_divot` strike pending
    /// with its strip (C15). Nothing on `no_line` or `decode_failed`.
    NotRead {
        reason: PowderRefusal,
        line: Option<FoundLine>,
        ball: Option<ScaleBall>,
        side: Option<TargetSide>,
        strip: Option<Strip>,
    },
}

impl PowderOutcome {
    /// A refusal that found nothing before it: `no_line`, `decode_failed`.
    pub fn refused(reason: PowderRefusal) -> PowderOutcome {
        PowderOutcome::NotRead {
            reason,
            line: None,
            ball: None,
            side: None,
            strip: None,
        }
    }

    /// The line, whatever the outcome, when it was found at all.
    pub fn line(&self) -> Option<&FoundLine> {
        match self {
            PowderOutcome::Read(reading) => Some(&reading.scene.line),
            PowderOutcome::NeedsPick(pick) => Some(&pick.scene.line),
            PowderOutcome::NotRead { line, .. } => line.as_ref(),
        }
    }

    /// The scale ball, when it was found.
    pub fn ball(&self) -> Option<&ScaleBall> {
        match self {
            PowderOutcome::Read(reading) => Some(&reading.scene.ball),
            PowderOutcome::NeedsPick(pick) => Some(&pick.scene.ball),
            PowderOutcome::NotRead { ball, .. } => ball.as_ref(),
        }
    }

    /// The target's side, when it was settled.
    pub fn side(&self) -> Option<&TargetSide> {
        match self {
            PowderOutcome::Read(reading) => Some(&reading.scene.side),
            PowderOutcome::NeedsPick(pick) => Some(&pick.scene.side),
            PowderOutcome::NotRead { side, .. } => side.as_ref(),
        }
    }

    /// The strip, when it was cut. A `Read` and a `NeedsPick` always have one.
    pub fn strip(&self) -> Option<&Strip> {
        match self {
            PowderOutcome::Read(reading) => Some(&reading.scene.strip),
            PowderOutcome::NeedsPick(pick) => Some(&pick.scene.strip),
            PowderOutcome::NotRead { strip, .. } => strip.as_ref(),
        }
    }
}

/// Everything a divot is placed against: the line, the ball that scales it, the side the target
/// is on, and the strip cut from the three. [M44 P17]
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub line: FoundLine,
    pub ball: ScaleBall,
    pub side: TargetSide,
    pub strip: Strip,
}

/// A photo read: its scene, and the new divots on it. [M44 P17]
#[derive(Debug, Clone, PartialEq)]
pub struct PowderReading {
    pub scene: Scene,
    /// The photo did not register with the line's last strip and shows one divot: a line freshly
    /// sprayed, so the drill opens its next line (C12). Never set when there was no last strip to
    /// register with.
    pub new_line: bool,
    /// One or two. Their order is the reader's and means nothing.
    pub divots: Vec<Divot>,
}

/// A photo whose new divot the golfer must tap, start then end, on the strip (C11). [M44 P17]
#[derive(Debug, Clone, PartialEq)]
pub struct PowderPick {
    pub scene: Scene,
}

/// The powder line in the photo: its two ends, in the photo's pixels. Their order is the finder's
/// and means nothing. [M44 P17]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoundLine {
    pub ends: [[f64; 2]; 2],
}

/// The next ball, set on the line before the photo (D4): the photo's only scale, a 1.68 in ball's
/// diameter in pixels at the ball (C10). [M44 P17]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaleBall {
    /// Its centre in the photo's pixels.
    pub centre_px: [f64; 2],
    /// Its radius in the photo's pixels.
    pub radius_px: f64,
}

/// Which side of the line the target is on, in the photo. [M44 P17]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetSide {
    /// A unit vector in the photo's pixels, across the line and toward the target: the photo's
    /// `+x` for a line running up it and a left-hander, `-x` for a right-hander (D5).
    pub toward: [f64; 2],
}

/// The strip (C10): a band of the photo along the line, turned so that the line runs down it with
/// the target to the right, resampled at a scale taken from the ball. Its pixels become the line's
/// last strip (`last/line.rgb`, C12) and the strike's crop. [M44 P17]
#[derive(Debug, Clone, PartialEq)]
pub struct Strip {
    /// The strip's pixels, RGB.
    pub frame: Frame,
    /// Where the line runs down the strip, pixels from its left edge.
    pub line_x_px: f64,
    /// The strip's pixels an inch, across it, along the target axis.
    pub px_per_in: f64,
    /// Where each of the strip's pixels came from in the photo.
    pub map: StripMap,
}

/// A strip pixel's place in the photo: `origin_px + x · across_px + y · along_px` for the strip's
/// `(x, y)`. An affine map, because the strip is the photo turned and resampled with no perspective
/// taken out (C10's guesstimate). [M44 P17]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripMap {
    /// The photo point at the strip's `(0, 0)`, its top-left corner.
    pub origin_px: [f64; 2],
    /// The photo's pixels moved for one strip pixel in `x`, across the line toward the target.
    pub across_px: [f64; 2],
    /// The photo's pixels moved for one strip pixel in `y`, along the line.
    pub along_px: [f64; 2],
}

impl StripMap {
    /// A point in the strip's pixels, in the photo's.
    pub fn to_photo_px(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [
            self.origin_px[0] + x * self.across_px[0] + y * self.along_px[0],
            self.origin_px[1] + x * self.across_px[1] + y * self.along_px[1],
        ]
    }
}

/// One new divot on the strip. [M44 P17]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Divot {
    /// Where it starts, in the strip's pixels: the point on its middle at its end away from the
    /// target, so never right of [`Divot::end_px`].
    pub start_px: [f64; 2],
    /// Where it ends, in the strip's pixels, toward the target.
    pub end_px: [f64; 2],
    /// Its start, inches from the line, `+` after it. Before the line is negative: a fat strike.
    pub start_in: f64,
    /// Its end, inches from the line, `+` after it. Never before its start.
    pub end_in: f64,
}

/// Why a photo placed nothing: C8's six, by the wire names `contracts::powder::PowderNotRead`
/// spells. The facade's `not_picked` is never the reader's. [M44 P17]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PowderRefusal {
    /// No powder line was found in the photo.
    NoLine,
    /// The line was found, but not near the photo's vertical, so which side the target is on
    /// cannot be said from the golfer's hand (C8, rule 6).
    NoDirection,
    /// No ball was found, so the photo has no scale (C10).
    NoScale,
    /// The scene was found, and nothing by the line is new since its last strip: D13's "No divot",
    /// and D20's miss.
    NoNewDivot,
    /// The new divot runs out of the photo, so one of its ends cannot be placed.
    DivotClipped,
    /// The photo is not pixels this reader can read: from [`read_powder`], a frame that is not well
    /// formed ([`Frame::is_well_formed`]); from a caller, a photo that would not decode.
    DecodeFailed,
}

impl PowderRefusal {
    /// Every reason, in C8's order.
    pub const ALL: [PowderRefusal; 6] = [
        PowderRefusal::NoLine,
        PowderRefusal::NoDirection,
        PowderRefusal::NoScale,
        PowderRefusal::NoNewDivot,
        PowderRefusal::DivotClipped,
        PowderRefusal::DecodeFailed,
    ];

    /// The reason's wire name, `contracts::powder::PowderNotRead`'s spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            PowderRefusal::NoLine => "no_line",
            PowderRefusal::NoDirection => "no_direction",
            PowderRefusal::NoScale => "no_scale",
            PowderRefusal::NoNewDivot => "no_new_divot",
            PowderRefusal::DivotClipped => "divot_clipped",
            PowderRefusal::DecodeFailed => "decode_failed",
        }
    }
}

/// Read one photo of the powder line: C8's reader. `previous` is the line's last strip (C12), and
/// `None` reads the photo as a fresh line's. `hand` is the golfer's, which says which side the
/// target is on (D5). [M44 P17]
///
/// **A stub until P18.** A photo that is not well formed ([`Frame::is_well_formed`]) is
/// `decode_failed`, and every other is `no_line`: no stage reads a photo yet, and a photo is never
/// answered with a line nobody found (ADR-010 §2).
pub fn read_powder(photo: &Frame, previous: Option<&Frame>, hand: Handedness) -> PowderOutcome {
    let _ = (previous, hand);
    if !photo.is_well_formed() {
        return PowderOutcome::refused(PowderRefusal::DecodeFailed);
    }
    PowderOutcome::refused(PowderRefusal::NoLine)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grey(width: usize, height: usize) -> Frame {
        Frame {
            width,
            height,
            rgb: vec![90; width * height * 3],
        }
    }

    #[test]
    fn the_stub_finds_no_line_in_any_well_formed_photo() {
        let photo = grey(8, 6);
        for (previous, hand) in [(None, Handedness::Right), (Some(&photo), Handedness::Left)] {
            assert_eq!(
                read_powder(&photo, previous, hand),
                PowderOutcome::refused(PowderRefusal::NoLine)
            );
        }
    }

    #[test]
    fn a_frame_that_is_not_its_size_is_decode_failed() {
        let mut photo = grey(8, 6);
        photo.rgb.pop();
        assert_eq!(
            read_powder(&photo, None, Handedness::Right),
            PowderOutcome::refused(PowderRefusal::DecodeFailed)
        );
    }

    #[test]
    fn every_reason_has_its_own_wire_name() {
        let names: std::collections::HashSet<&str> = PowderRefusal::ALL
            .iter()
            .map(|reason| reason.as_str())
            .collect();
        assert_eq!(names.len(), PowderRefusal::ALL.len());
    }

    #[test]
    fn a_strip_pixel_lands_in_the_photo_through_its_map() {
        // A strip turned a quarter: its x runs down the photo and its y to the photo's left, at
        // two photo pixels a strip pixel.
        let map = StripMap {
            origin_px: [100.0, 50.0],
            across_px: [0.0, 2.0],
            along_px: [-2.0, 0.0],
        };
        assert_eq!(map.to_photo_px([0.0, 0.0]), [100.0, 50.0]);
        assert_eq!(map.to_photo_px([10.0, 5.0]), [90.0, 70.0]);
    }

    #[test]
    fn a_refusal_past_the_line_keeps_what_it_found_and_a_reading_its_whole_scene() {
        let line = FoundLine {
            ends: [[10.0, 0.0], [10.0, 40.0]],
        };
        let refused = PowderOutcome::NotRead {
            reason: PowderRefusal::NoScale,
            line: Some(line),
            ball: None,
            side: None,
            strip: None,
        };
        assert_eq!(refused.line(), Some(&line));
        assert!(refused.ball().is_none() && refused.strip().is_none());

        let scene = Scene {
            line,
            ball: ScaleBall {
                centre_px: [12.0, 30.0],
                radius_px: 3.0,
            },
            side: TargetSide {
                toward: [-1.0, 0.0],
            },
            strip: Strip {
                frame: grey(4, 4),
                line_x_px: 2.0,
                px_per_in: 1.0,
                map: StripMap {
                    origin_px: [0.0, 0.0],
                    across_px: [1.0, 0.0],
                    along_px: [0.0, 1.0],
                },
            },
        };
        let pick = PowderOutcome::NeedsPick(PowderPick {
            scene: scene.clone(),
        });
        assert_eq!(pick.line(), Some(&scene.line));
        assert_eq!(pick.ball(), Some(&scene.ball));
        assert_eq!(pick.side(), Some(&scene.side));
        assert_eq!(pick.strip(), Some(&scene.strip));
    }
}
