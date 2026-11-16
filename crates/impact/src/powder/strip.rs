//! The strip (C10): a band of the photo along the line, turned so the line runs down it with the
//! target to the right, and resampled at a fixed scale taken from the ball. [M44 P20]
//!
//! # A fixed size for the crop, and a fixed width for the reference
//!
//! The strip is always the same size: [`STRIP_WIDTH_PX`] × [`STRIP_HEIGHT_PX`], at
//! [`STRIP_PX_PER_IN`], from [`STRIP_BEFORE_IN`] before the line to [`STRIP_AFTER_IN`] after it and
//! [`STRIP_ALONG_IN`] along it, with the line down column [`STRIP_LINE_X_PX`]. It is the strike's
//! crop, and what the golfer picks on (C11).
//!
//! **The line's reference is not the strip** (since P23b). The photo a reading or a pick was made on
//! leaves the line's last strip, `last/line.rgb` (C12), stored as raw RGB with no header and no size
//! (the plan's P7 finding 4), and the next photo's diff reads it back. Until P23b that was the strip
//! itself, 24 in of the line centred on its newest divot, so a later photo framed wider showed older
//! divots the reference had never seen, and was the golfer's pick however plainly its new divot read
//! (the plan's P22 finding 3). It is now the **whole search strip** the photo saw
//! ([`SearchStrip::reference`]): the strip's width and geometry across the line, and as long as the
//! line ran in the photo. Its width is [`STRIP_WIDTH_PX`] and its height is whatever its photo gave,
//! so a caller holding the bytes rebuilds the frame from the width and the byte count, and a count
//! that is not a whole number of rows is not a reference (P7 finding 4's "bytes of the wrong
//! length", which P21 refuses into a pick).
//!
//! # Where it lies along the line
//!
//! Across the line the strip is fixed: the line at [`STRIP_LINE_X_PX`], the target to the right
//! (`+x` along [`TargetSide::toward`], never by the turn's own sense, the plan's P18 finding 3).
//! **Along the line it is placed where the divot is**, so the card and the pick show it whole. The
//! reader first cuts a [`SearchStrip`], the same geometry run along the line's whole length and a
//! half strip past each end and past the ball, looks for divots on it (`divot.rs`), and then takes
//! the strip as a window of the search strip's rows ([`SearchStrip::window`]), centred on the divot,
//! or on the ball's foot on the line when there is none. A window of whole rows keeps the strip's
//! pixels exactly the search strip's, so a divot found on one is at a known place on the other.
//!
//! The ball's foot is not the strip's centre whatever the photo: the golfer sets the next ball "a
//! few inches along" the line (the run sheet), and on P16's IMG_2999 it is about 10 in from the
//! divot, at the line's far end, where a strip centred on it would cut the divot's side off.
//!
//! # What it approximates
//!
//! The scale is the ball's ([`ScaleBall::px_per_in`]) at the ball, taken to hold over the whole
//! strip: no perspective is taken out (C10's guesstimate, named rather than corrected), so a divot
//! a foot nearer the camera than the ball reads a little long. The strip's map is a similarity
//! ([`StripMap`]), a turn and a scale, never a mirror.

use super::line::resample;
use super::{FoundLine, ScaleBall, Strip, StripMap, TargetSide};
use crate::Frame;

/// The strip's pixels an inch, across it and along it. **Provisional, P20's.** A divot's edge is
/// ragged over a quarter inch or so, which 20 px an inch resolves five times over, and P16's
/// furthest photo (IMG_2999) is 84 photo pixels an inch, so every strip is the photo shrunk, never
/// enlarged into detail it does not hold. Swept at 15 and 30, both readings held (at 15 IMG_3017
/// is a pick, not `divot_clipped`): bracket `[15, 30]`. Above it the stored reference
/// (`last/line.rgb`) grows as its square. Moving it moves the stored strip's size, so after P22 it
/// moves `POWDER_READER_VERSION` with it (rule 4).
pub const STRIP_PX_PER_IN: f64 = 20.0;

/// How far before the line the strip reaches, inches. P16's fattest start is IMG_2999's, the soil
/// reaching 5.4 in before its line (the plan's P19 finding 5), and a start further back than this
/// runs out of the strip and is clipped. Bracket `(6, 10]`: at 6 IMG_2999's start, 5.9 in before
/// its line, touches the strip's edge and is `divot_clipped`. Provisional, P20's; P29's real session
/// revises it.
pub const STRIP_BEFORE_IN: f64 = 8.0;

/// How far after the line the strip reaches, inches. A full iron divot is about 4 to 8 in long and
/// starts up to a few inches after the line; IMG_2999's ends 7.2 in after it. Soil that runs past
/// this, as P16's troughs do, is clipped rather than measured short. Swept at 10 and 18, every
/// answer held. Provisional, P20's.
pub const STRIP_AFTER_IN: f64 = 14.0;

/// How long a stretch of the line the strip shows, inches, centred on the divot. A divot is 1 to 3
/// in wide, so this holds it with the next ball beside it in most photos. Swept at 16 and 32, every
/// answer held. Provisional, P20's. **Since P23b it is the crop's length alone**: the diff registers
/// against the last photo's whole search strip ([`SearchStrip::reference`]), not against 24 in of
/// it.
pub const STRIP_ALONG_IN: f64 = 24.0;

/// The strip's width, pixels: [`STRIP_BEFORE_IN`] and [`STRIP_AFTER_IN`] at [`STRIP_PX_PER_IN`].
pub const STRIP_WIDTH_PX: usize = ((STRIP_BEFORE_IN + STRIP_AFTER_IN) * STRIP_PX_PER_IN) as usize;

/// The strip's height, pixels: [`STRIP_ALONG_IN`] at [`STRIP_PX_PER_IN`].
pub const STRIP_HEIGHT_PX: usize = (STRIP_ALONG_IN * STRIP_PX_PER_IN) as usize;

/// Where the line runs down the strip, pixels from its left edge: [`STRIP_BEFORE_IN`] in.
pub const STRIP_LINE_X_PX: f64 = STRIP_BEFORE_IN * STRIP_PX_PER_IN;

/// The strip's geometry run along the line's whole length, for the divot to be looked for on before
/// the strip is placed (the module doc). Never stored. [M44 P20]
#[derive(Debug, Clone, PartialEq)]
pub struct SearchStrip {
    /// Its pixels, [`STRIP_WIDTH_PX`] wide and as tall as the line's reach needs.
    pub frame: Frame,
    /// Whether each pixel's centre lies on the photo, row-major. A pixel off it is black in
    /// `frame`, and soil that reaches one is cut by the photo's edge.
    pub on_photo: Vec<bool>,
    /// Where each pixel came from in the photo.
    pub map: StripMap,
    /// The rows the line itself spans, between its two found ends: a divot is looked for beside
    /// them.
    pub line_rows: [f64; 2],
    /// The row through the ball's foot on the line.
    pub ball_row: f64,
}

impl SearchStrip {
    /// The search strip of a photo's line, ball and side (the module doc), or `None` when the ball
    /// gives no scale.
    pub fn cut(
        photo: &Frame,
        line: &FoundLine,
        ball: &ScaleBall,
        side: &TargetSide,
    ) -> Option<SearchStrip> {
        let ppi = ball.px_per_in();
        if !ppi.is_finite() || ppi <= 0.0 || !photo.is_well_formed() {
            return None;
        }
        let toward = side.toward;
        // A quarter turn clockwise from `toward`, in the photo's axes (y down): the strip's `+y`.
        // With the target to the right, that runs down the strip, so the map turns and never
        // mirrors.
        let along = [-toward[1], toward[0]];
        let scale = ppi / STRIP_PX_PER_IN;
        // The ball's foot on the line's axis: where the strip's rows are counted from.
        let [a, b] = line.ends;
        let axis = {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length = dx.hypot(dy);
            if length > 0.0 {
                [dx / length, dy / length]
            } else {
                along
            }
        };
        let to_ball = [ball.centre_px[0] - a[0], ball.centre_px[1] - a[1]];
        let t = to_ball[0] * axis[0] + to_ball[1] * axis[1];
        let foot = [a[0] + t * axis[0], a[1] + t * axis[1]];
        // Rows, in strip pixels from the foot, of each end of the line.
        let row_of = |point: [f64; 2]| {
            ((point[0] - foot[0]) * along[0] + (point[1] - foot[1]) * along[1]) / scale
        };
        let ends = [row_of(a), row_of(b)];
        let lowest = ends[0].min(ends[1]).min(0.0);
        let highest = ends[0].max(ends[1]).max(0.0);
        let half = STRIP_HEIGHT_PX as f64 / 2.0;
        let top = (lowest - half).floor();
        let height = ((highest + half).ceil() - top) as usize;
        let across_px = [scale * toward[0], scale * toward[1]];
        let along_px = [scale * along[0], scale * along[1]];
        let map = StripMap {
            origin_px: [
                foot[0] - STRIP_LINE_X_PX * across_px[0] + top * along_px[0],
                foot[1] - STRIP_LINE_X_PX * across_px[1] + top * along_px[1],
            ],
            across_px,
            along_px,
        };
        let frame = resample(photo, &map, STRIP_WIDTH_PX, height);
        let (width_px, height_px) = (photo.width as f64, photo.height as f64);
        let mut on_photo = Vec::with_capacity(STRIP_WIDTH_PX * height);
        for y in 0..height {
            for x in 0..STRIP_WIDTH_PX {
                let [px, py] = map.to_photo_px([x as f64 + 0.5, y as f64 + 0.5]);
                on_photo.push(px >= 0.0 && py >= 0.0 && px < width_px && py < height_px);
            }
        }
        Some(SearchStrip {
            frame,
            on_photo,
            map,
            line_rows: [ends[0].min(ends[1]) - top, ends[0].max(ends[1]) - top],
            ball_row: -top,
        })
    }

    /// The line's reference this photo leaves (C12, since P23b): every row of this search strip
    /// that holds a pixel on the photo, whole, so [`STRIP_WIDTH_PX`] wide and as tall as the line
    /// ran in the photo, with the half strip past each end the photo saw. The rows wholly off the
    /// photo are left out, being black and unseen, which keeps `last/line.rgb` to what the photo
    /// showed. Pixels off the photo in a row it saw stay black, as the strip's are, which is how the
    /// diff tells them unseen (`diff.rs`'s step 1). [M44 P23b]
    pub fn reference(&self) -> Frame {
        let width = self.frame.width;
        let seen = |y: &usize| self.on_photo[y * width..(y + 1) * width].contains(&true);
        let rows = 0..self.frame.height;
        let (first, last) = match (rows.clone().find(seen), rows.rev().find(seen)) {
            (Some(first), Some(last)) => (first, last + 1),
            _ => (0, 0),
        };
        let row_bytes = width * 3;
        Frame {
            width,
            height: last - first,
            rgb: self.frame.rgb[first * row_bytes..last * row_bytes].to_vec(),
        }
    }

    /// The strip: [`STRIP_HEIGHT_PX`] of this one's rows centred on `row` as nearly as whole rows
    /// allow, and the first of them, so that a point on this strip is `y − first` on the strip.
    /// Rows outside this one, which a centre within the line's or the ball's reach never asks for,
    /// are black. It carries the whole search strip's [`SearchStrip::reference`] beside it.
    pub fn window(&self, row: f64) -> (Strip, usize) {
        let height = self.frame.height;
        let first = (row - STRIP_HEIGHT_PX as f64 / 2.0).round().max(0.0) as usize;
        let first = first.min(height.saturating_sub(STRIP_HEIGHT_PX));
        let mut rgb = vec![0u8; STRIP_WIDTH_PX * STRIP_HEIGHT_PX * 3];
        let row_bytes = STRIP_WIDTH_PX * 3;
        for y in 0..STRIP_HEIGHT_PX.min(height - first) {
            let from = (first + y) * row_bytes;
            rgb[y * row_bytes..(y + 1) * row_bytes]
                .copy_from_slice(&self.frame.rgb[from..from + row_bytes]);
        }
        let shift = first as f64;
        let map = StripMap {
            origin_px: [
                self.map.origin_px[0] + shift * self.map.along_px[0],
                self.map.origin_px[1] + shift * self.map.along_px[1],
            ],
            ..self.map
        };
        (
            Strip {
                frame: Frame {
                    width: STRIP_WIDTH_PX,
                    height: STRIP_HEIGHT_PX,
                    rgb,
                },
                reference: self.reference(),
                line_x_px: STRIP_LINE_X_PX,
                px_per_in: STRIP_PX_PER_IN,
                map,
            },
            first,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::powder::SideFrom;

    fn photo(width: usize, height: usize) -> Frame {
        let mut rgb = Vec::with_capacity(width * height * 3);
        for y in 0..height {
            for x in 0..width {
                rgb.extend([(x % 256) as u8, (y % 256) as u8, 7]);
            }
        }
        Frame { width, height, rgb }
    }

    #[test]
    fn the_strips_size_is_its_constants_and_the_line_runs_down_its_column() {
        assert_eq!(STRIP_WIDTH_PX, 440);
        assert_eq!(STRIP_HEIGHT_PX, 480);
        assert_eq!(STRIP_LINE_X_PX, 160.0);
    }

    #[test]
    fn the_search_strip_puts_the_target_right_and_its_window_is_a_strip_of_its_rows() {
        // A line up a 1000 × 2000 photo at x = 200, the ball 2 in below its lower end, 20 px an
        // inch at the ball (radius 16.8), and the target to the photo's left.
        let line = FoundLine {
            ends: [[200.0, 400.0], [200.0, 1400.0]],
            width_px: 10.0,
        };
        let ball = ScaleBall {
            centre_px: [200.0, 1440.0],
            radius_px: 16.8,
        };
        let side = TargetSide {
            toward: [-1.0, 0.0],
            from: SideFrom::Given,
        };
        let photo = photo(1000, 2000);
        let search = SearchStrip::cut(&photo, &line, &ball, &side).unwrap();
        assert_eq!(search.frame.width, STRIP_WIDTH_PX);
        // The strip's x runs left in the photo, and its y up it: a half turn.
        let close =
            |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9;
        assert!(close(search.map.across_px, [-1.0, 0.0]), "{:?}", search.map);
        assert!(close(search.map.along_px, [0.0, -1.0]), "{:?}", search.map);
        // The line's axis is the strip's line column at every row.
        for row in [0.0, 300.0, search.frame.height as f64] {
            let at = search.map.to_photo_px([STRIP_LINE_X_PX, row]);
            assert!((at[0] - 200.0).abs() < 1e-9, "{at:?}");
        }
        // The ball's foot and the line's ends land on the rows the search strip says, and a half
        // strip runs past each.
        let foot = search.map.to_photo_px([STRIP_LINE_X_PX, search.ball_row]);
        assert!(close(foot, [200.0, 1440.0]), "{foot:?}");
        assert_eq!(search.ball_row, 240.0);
        assert_eq!(search.line_rows, [280.0, 1280.0]);
        assert_eq!(search.frame.height, 1280 + 240);
        // Its window is its rows, at the strip's size, and maps where they did.
        let (strip, first) = search.window(search.ball_row);
        assert_eq!(first, 0);
        assert_eq!(
            (strip.frame.width, strip.frame.height),
            (STRIP_WIDTH_PX, STRIP_HEIGHT_PX)
        );
        assert!(strip.frame.is_well_formed());
        let (strip, first) = search.window(700.0);
        assert_eq!(first, 460);
        let row = STRIP_WIDTH_PX * 3;
        assert_eq!(
            strip.frame.rgb[..row],
            search.frame.rgb[first * row..(first + 1) * row]
        );
        let point = [37.0, 55.0];
        let on_search = search.map.to_photo_px([point[0], point[1] + first as f64]);
        assert!(close(on_search, strip.map.to_photo_px(point)));
        // The strip's left edge is 8 in right of the line, on the photo, and from 10 in left of
        // it, the photo's left edge, it is off it.
        let first_row = &search.on_photo[..STRIP_WIDTH_PX];
        assert!(first_row[..360].iter().all(|&on| on));
        assert!(first_row[360..].iter().all(|&on| !on));
        // Every row of this search strip lies on the photo, so the reference is the whole of it,
        // and the strip carries it, whichever window it is.
        assert_eq!(search.reference(), search.frame);
        assert_eq!(strip.reference, search.frame);
    }

    #[test]
    fn the_reference_is_the_search_strips_rows_the_photo_saw() {
        // A line up the middle of a 300 × 400 photo, 10 photo pixels an inch at the ball, so the
        // search strip runs a half strip, 12 in or 120 photo pixels, past each end of the line, and
        // the ends lie 40 photo pixels from the photo's edges: 80 photo pixels a side of the search
        // strip, 160 of its rows, lie off the photo.
        let line = FoundLine {
            ends: [[150.0, 40.0], [150.0, 360.0]],
            width_px: 6.0,
        };
        let ball = ScaleBall {
            centre_px: [150.0, 200.0],
            radius_px: 8.4,
        };
        let side = TargetSide {
            toward: [1.0, 0.0],
            from: SideFrom::Given,
        };
        let photo = photo(300, 400);
        let search = SearchStrip::cut(&photo, &line, &ball, &side).unwrap();
        assert_eq!(search.frame.height, 640 + 2 * 240);
        let reference = search.reference();
        assert_eq!(reference.width, STRIP_WIDTH_PX);
        assert!(reference.is_well_formed());
        // The photo's 400 rows are 800 of the search strip's, each row seen by its pixel centres.
        assert_eq!(reference.height, 800, "{}", reference.height);
        let row = STRIP_WIDTH_PX * 3;
        let first = (0..search.frame.height)
            .find(|&y| {
                search.on_photo[y * STRIP_WIDTH_PX..(y + 1) * STRIP_WIDTH_PX].contains(&true)
            })
            .unwrap();
        assert_eq!(first, 160);
        assert_eq!(
            reference.rgb[..],
            search.frame.rgb[first * row..(first + 800) * row]
        );
        // The strip is still its fixed size, centred where it is asked, and holds the reference.
        let (strip, _) = search.window(search.ball_row);
        assert_eq!(
            (strip.frame.width, strip.frame.height),
            (STRIP_WIDTH_PX, STRIP_HEIGHT_PX)
        );
        assert_eq!(strip.reference, reference);
    }
}
