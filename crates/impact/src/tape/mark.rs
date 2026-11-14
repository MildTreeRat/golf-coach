//! The marks on a label: each dark spot on the squared crop large enough to be a strike's, where
//! its middle lies, and whether the label's edge cuts it. [M46 P11]
//!
//! **Since M47 a mark is ink and turf, smoothed** ([`darkening`]'s doc, [`MARK_SMOOTH_MM`],
//! [`INK_GAIN`]). The user's range session (M46 P29) showed what a strike is: blue ink with the
//! ball's dimples left white in it, and on an iron off grass a streak of ink with turf over it. So
//! the field below is how much a pixel is ink or turf rather than how dark it is, smoothed over
//! about a dimple; the opening's disc is wider ([`MARK_OPEN_RADIUS_MM`]); a spot's middle is its
//! shape's, every pixel alike; a streak may be twice as long as it is wide
//! ([`MARK_MAX_ELONGATION`]); and a spot is clipped when much of it hugs the edge, not when any
//! of it touches. The steps below are M46's, with those changes, and each says where it moved.
//!
//! # How a mark is found
//!
//! 1. **The label's interior.** The crop is the label's box, so its corners hold the club face or
//!    whatever is beside the label. A pixel is the label's when its centre lies inside the type's
//!    outline ([`LabelType::outline_mm`]) and the photo held it. The interior is the label less a
//!    rim [`MARK_EDGE_MARGIN_MM`] wide, where the outline's measurement, the finder's fit and the
//!    edge's blend leave the face showing. A dark face would be a mark there.
//! 2. **The label's own white**, from a band [`WHITE_BAND_MM`] wide just inside that rim, as the
//!    plan's P11 asks. It is a plane over the crop, `a + b·column + c·row`, fitted robustly. The
//!    band's median starts it, and each round keeps the samples within a few spreads of the last
//!    plane. That drops the printing the band crosses (the logo's swoosh and letters, the dashed
//!    rings) and any glare. A plane rather than one level because light falls across a label
//!    unevenly, and a gradient would otherwise darken one end into a mark.
//! 3. **Dark.** Each interior pixel's darkening is `(white − luminance) / white`, 0 on clean
//!    label and 1 on black, and a pixel is dark at [`MARK_MIN_CONTRAST`] or more.
//! 4. **Wide.** A disc [`MARK_OPEN_RADIUS_MM`] in radius is rolled through the dark (a
//!    morphological opening, `orient.rs`'s), and what it cannot reach is dropped. That strips the
//!    printing, every part of which is a thin stroke, and keeps a mark whole however much printing
//!    it covers or touches.
//! 5. **Spots.** Each 4-connected run of what is left, of at least [`MARK_MIN_AREA_MM2`], is a
//!    [`Spot`]. Its middle is its pixels' centroid weighted by their darkening, the plan's call.
//! 6. **Clipped.** A spot that reaches the interior's rim is cut by the label's edge, so its
//!    centroid is not its mark's middle.
//!
//! On a fresh label ([`on_a_fresh_label`]) one spot is the strike, one clipped spot is
//! `mark_clipped`, none is `no_new_mark`, and two or more need the golfer's pick. So does one spot
//! longer than [`MARK_MAX_ELONGATION`], which is taken for two marks run together.
//!
//! # Why the printing is told apart by its shape
//!
//! The printing is dark too: the navy logo, the red cross and ring, and the black dashes and text
//! (P3 finding 4). A strike is "a darker mark" (P3 finding 8), and nothing more is known of it
//! before P29. Three ways to tell them apart were open:
//! - **By colour.** The navy and the red are saturated, but the mark's colour is unknown, and a
//!   mark over the printing may keep the printing's. A rule on colour would rest on a guess.
//! - **By where the printing is.** It is the same on every label of a type, but its layout is not
//!   in [`LabelType`] (P4 finding 9) and was measured to ±1 mm (P3 finding 4). A mask of it would
//!   also cut a hole wherever a mark covers the printing, and move that mark's centroid.
//! - **By shape**, which is what is done. Every stroke of the printing is thin, from the 0.45 mm
//!   dashes to the logo's letters, about 1 mm across and 3 mm tall (P9 finding 4). A ball leaves a
//!   mark many millimetres across. The opening tells them apart by width alone and needs neither
//!   the mark's colour nor the printing's place.
//!
//! # Why the reading is not anchored on the printed cross
//!
//! P9 finding 10 left it to this phase. On P3's flat photo the fitted centre lay up to 0.9 mm from
//! the printed cross, and every crop holds the cross, so measuring each mark from the cross found
//! in the crop would take the fit's translation out of every reading. It is not done, for two
//! reasons. The cross is what a centred strike covers, so the anchor would fail on the strikes the
//! drill is for, and a reading measured from the cross on some photos and from the fit on others
//! would mix two frames in one pattern. And on P3's photo the label lay on white paper, where its
//! edge is faint. On a club face the edge is strong, and the synthetic finder lands within 0.25 mm.
//! P29's real photos are the first that can say whether the 0.9 mm was the paper's.
//!
//! # What it approximates
//!
//! A shadow across the label, darker than [`MARK_MIN_CONTRAST`] and wider than the opening's disc,
//! is a mark here, since a plane cannot follow a shadow's edge. A mark speckled by the ball's
//! dimples may break into pieces narrower than the disc. Both are for P29's photos to show. Every
//! tunable is a starting value set on synthetic photos only (P3 finding 10), and each doc names the
//! bracket P29 may move it within.

use super::orient::{opening, squared_distance};
use super::{Crop, CropGrid, LabelType, Orientation, TapeMark};
use crate::component::components_with_pixels;
use crate::frame::{luminance, Rect};
use crate::mask::Mask;

// --- The tunables. -------------------------------------------------------------------------------
//
// Set at M46 P11 on synthetic photos only, since no label is hit before P29 (P3 finding 10). Each
// names what it was set from and the bracket P29 may move it within, as the finder's block does.

/// The least darkening a mark's pixel has, `(white − luminance) / white`.
///
/// The renderer's guessed mark is 0.5 (`tape_scene::MARK`), its navy 0.8, red 0.63 and black 0.87.
/// The label's noise and the light's gradient left over by the white's plane are about 0.01. A
/// real mark's darkening is unknown, and a shadow lower than this is not a mark. P29 brackets it
/// at `[0.1, 0.35]`.
pub const MARK_MIN_CONTRAST: f64 = 0.2;

/// The radius of the disc the dark is opened by, millimetres: a dark run narrower than twice this
/// is printing, not a mark.
///
/// The printing's widest strokes are the logo's letters, about 1 mm across and 3 mm tall (P9
/// finding 4), and the logo's red target, a ring about 4.7 mm across round a dot. A 4 mm disc fits
/// in none of them, even where a soft photo runs a letter's strokes together. A ball's mark is
/// many millimetres across.
///
/// **3 mm since M47.** Smoothed ([`MARK_SMOOTH_MM`]), the logo's letters and swoosh run into one
/// band about 5 mm tall along the top edge, which a 4 mm disc fits in. A 6 mm disc does not, and
/// every strike of the range session is 15 mm across or more (the M47 plan's P4 findings).
pub const MARK_OPEN_RADIUS_MM: f64 = 3.0;

/// The least area of a mark, square millimetres.
///
/// Above the opening's own disc (12.6 mm²) and the logo's target run solid by a soft photo (about
/// 17 mm²), and far below the contact patch a ball leaves, which no photo here has measured: a mark
/// 6.2 mm across is 30 mm². A spot smaller than this is a speck. P29 brackets it at `[15, 100]`.
pub const MARK_MIN_AREA_MM2: f64 = 30.0;

/// How far in from the label's outline a mark's pixel must lie, millimetres.
///
/// The outline is measured to ±0.5 mm (P3 finding 4), the finder lands within 0.25 mm on
/// synthetic photos (P9), and the edge blends over about a photo pixel. Within this rim the club
/// face may show, and a dark driver face would be a mark. P29 brackets it at `[0.5, 2.0]`.
pub const MARK_EDGE_MARGIN_MM: f64 = 1.0;

/// The most a lone spot may be longer than it is wide, `√(λ₁ / λ₂)` of its second moments, before
/// it is taken for two marks run together and handed to the golfer to pick.
///
/// A round mark is 1, and an ellipse is its axes' ratio. Two marks `r` in radius with their
/// centres `d` apart come to about `√(1 + d² / r²)`, so the gate passes a pair closer than about
/// `0.8 r`, read as one mark between them, at most `0.42 r` from each. A pair further apart is
/// refused rather than read halfway. A real mark's own shape is unknown: a ball rolling up a
/// lofted face may smear it.
///
/// **2.0 since M47**, from the range session's photos (the M47 plan's P4 findings). An iron's strike
/// off grass is a streak of ink and turf drawn up the face, longer than it is wide, and at 1.3 every
/// one of them went to the golfer's pick. Two marks run together are what a skipped photo leaves,
/// which the diff now sees as two new marks before this gate ever does.
pub const MARK_MAX_ELONGATION: f64 = 2.0;

/// How far the darkening is smoothed before a mark is looked for, millimetres: the half-width of a
/// box run twice along each axis, about a Gaussian of this σ. [M47 P4]
///
/// **A real strike is speckled.** A driver's is blue ink with the ball's dimples left white in it,
/// about 2 mm across and 3.5 mm apart, so the ink between them is narrower than the opening's disc
/// ([`MARK_OPEN_RADIUS_MM`]) and the opening erased the whole strike: the one label M46 found on
/// the range read `no_new_mark`. Smoothed over about a dimple, the speckle is a solid patch about
/// half as dark, well over [`MARK_MIN_CONTRAST`], and a stroke of the printing, a millimetre wide at
/// most, is spread to under a third of its darkness and falls under it.
pub const MARK_SMOOTH_MM: f64 = 1.2;

/// How much a pixel's blue beyond the white counts toward its strike: a strike's ink, about 0.45 of
/// the white bluer than it on the range session's labels, comes to about 0.7, and the navy logo,
/// about 0.2, to 0.3, which smoothing over its letters' gaps takes under [`MARK_MIN_CONTRAST`].
/// [M47 P4]
pub const INK_GAIN: f64 = 1.5;

/// The most blue, over the white, that a pixel may have and still be turf. [M47 P4]
pub const TURF_MAX_BLUE: f64 = 0.08;

/// The most red a pixel may have, `(r − max(g, b)) / r`, and still be turf: the red circle and
/// cross are about 0.75, and brown soil about 0.2. [M47 P4]
pub const TURF_MAX_RED: f64 = 0.35;

/// The width of the band the label's white is estimated from, millimetres in from the interior's
/// rim. Wide enough to hold thousands of clean samples on every type, and narrow enough to stay
/// near the edge, which is where the plan's P11 puts it and where a centred mark is not.
pub const WHITE_BAND_MM: f64 = 3.0;

/// How close to the interior's rim a spot's pixel must lie to count toward [`CLIP_MAX_SHARE`],
/// millimetres. [M47 P4]
const CLIP_BAND_MM: f64 = 3.0;

/// The most of a spot's pixels that may lie within [`CLIP_BAND_MM`] of the rim before the spot is
/// cut by the label's edge. [M47 P4]
///
/// M46 called a spot clipped when any of it reached the rim. On the range session an iron's strike
/// drew a streak of ink and turf from the ball's contact to the label's bottom edge, the leading
/// edge's turf, so nearly every one touched the rim while its middle lay well inside the label. A
/// spot is cut when much of it hugs the edge, which is a mark centred on the edge.
const CLIP_MAX_SHARE: f64 = 0.35;

/// The fewest band samples a white is fitted from. Every type's band holds tens of thousands at
/// [`super::CROP_PX_PER_MM`].
const WHITE_MIN_SAMPLES: usize = 200;

/// Rounds of the white's robust fit. The plane settles in two or three.
const WHITE_ROUNDS: usize = 5;

/// A sample is kept for the next round within this many spreads of the plane. The spread is the
/// residuals' median absolute deviation, scaled to a normal's standard deviation.
const WHITE_KEEP_SPREADS: f64 = 3.0;

/// The least spread, luminance levels, so a flat white with no noise still keeps its samples.
const WHITE_MIN_SPREAD: f64 = 1.0;

/// The largest share of the band that may lie well above the fitted white. Glare takes a little,
/// and a white fitted to the band's darker part leaves the real white above it.
const WHITE_MAX_BRIGHTER_SHARE: f64 = 0.25;

/// The least white anywhere in the crop, luminance levels. A plane below it is no white a mark
/// could be seen against, and is refused rather than divided by.
const WHITE_MIN_LEVEL: f64 = 32.0;

/// One dark spot on a label's crop, large enough to be a strike's mark, in the printed frame. It
/// says nothing of whether the mark is new: that is the label's history (P12). [M46 P11]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Its centroid in the crop's pixels, weighted by darkening, in [`CropGrid`]'s continuous
    /// coordinates.
    pub centroid_px: [f64; 2],
    /// The same point in the printed frame's millimetres.
    pub centre_mm: [f64; 2],
    pub area_mm2: f64,
    /// `√(λ₁ / λ₂)` of its pixels' second moments: 1 for a disc ([`MARK_MAX_ELONGATION`]).
    pub elongation: f64,
    /// Much of it hugs the interior's rim ([`CLIP_MAX_SHARE`]), so the label's edge cuts it.
    pub clipped: bool,
}

impl Spot {
    /// The spot as a reading, in C4's frame, which `orientation` turns the printed frame into.
    pub fn reading(&self, orientation: Orientation) -> TapeMark {
        let [offset_h_mm, offset_v_mm] = orientation.to_reading_mm(self.centre_mm);
        TapeMark {
            centroid_px: self.centroid_px,
            offset_h_mm,
            offset_v_mm,
            area_mm2: self.area_mm2,
        }
    }
}

/// Why a crop's marks could not be looked for. [M46 P11]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkMiss {
    /// The band held too few samples, or too few that agree, or a white too dark to see a mark
    /// against. The tape reader hands such a label to the golfer to pick.
    NoWhite,
}

/// Every spot on the label in `crop`, in the order a row-major scan meets them, or why none could
/// be looked for. The module doc gives the steps. [M46 P11]
pub fn find_marks(crop: &Crop, label: &LabelType) -> Result<Vec<Spot>, MarkMiss> {
    let interior = Interior::of(crop, label);
    let white = White::fit(crop, &interior).ok_or(MarkMiss::NoWhite)?;
    Ok(spots(
        &darkening(crop, &interior, &white),
        &interior,
        crop.grid,
    ))
}

/// What one photo of a fresh label holds: the plan's C5, the single-mark rule P12 reuses when the
/// previous crop's marks are gone. [M46 P11]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Fresh {
    /// One spot, whole and round enough to be one mark.
    Mark(Spot),
    /// One spot, cut by the label's edge.
    Clipped,
    Unmarked,
    /// Two or more spots, or one too long to be one mark: which is new is the golfer's to say.
    Pick,
}

pub(super) fn on_a_fresh_label(spots: &[Spot]) -> Fresh {
    match spots {
        [] => Fresh::Unmarked,
        [one] if one.clipped => Fresh::Clipped,
        [one] if one.elongation > MARK_MAX_ELONGATION => Fresh::Pick,
        [one] => Fresh::Mark(*one),
        _ => Fresh::Pick,
    }
}

/// How far each crop pixel lies inside the label, millimetres, and so which pixels are its
/// interior (the module doc's step 1).
pub(super) struct Interior {
    /// From each pixel's centre to the nearest pixel centre that is not the label's: outside the
    /// outline, outside the photo, or on the crop's border. 0 on those.
    pub(super) inner_mm: Vec<f64>,
}

impl Interior {
    pub(super) fn of(crop: &Crop, label: &LabelType) -> Interior {
        let grid = crop.grid;
        let (width, height) = (grid.width, grid.height);
        let mut off_label = vec![true; width * height];
        let outline = label.outline_mm;
        let mut crossings = Vec::new();
        // Each row's pixel centres between pairs of the outline's crossings are inside it, the
        // crossing count's rule run along a scanline.
        for row in 0..height {
            let y = grid.to_label_mm([0.0, row as f64 + 0.5])[1];
            crossings.clear();
            for (i, &[x0, y0]) in outline.iter().enumerate() {
                let [x1, y1] = outline[(i + 1) % outline.len()];
                if (y0 > y) != (y1 > y) {
                    crossings.push(x0 + (y - y0) * (x1 - x0) / (y1 - y0));
                }
            }
            crossings.sort_by(f64::total_cmp);
            for pair in crossings.chunks_exact(2) {
                // Column `c`'s centre is at `c + 0.5`, so it lies strictly between the two when
                // `from < c < to`.
                let [from, to] = [pair[0], pair[1]].map(|x| grid.to_crop_px([x, y])[0] - 0.5);
                let first = (from.floor() + 1.0).clamp(0.0, width as f64) as usize;
                let end = (to.ceil().clamp(0.0, width as f64) as usize).max(first);
                off_label[row * width + first..row * width + end].fill(false);
            }
        }
        for (at, off) in off_label.iter_mut().enumerate() {
            let (column, row) = (at % width, at / width);
            let border = column == 0 || row == 0 || column + 1 == width || row + 1 == height;
            *off |= crop.outside[at] || border;
        }
        let to_off = squared_distance(&off_label, width, height);
        Interior {
            inner_mm: to_off.iter().map(|&d| d.sqrt() / grid.px_per_mm).collect(),
        }
    }

    pub(super) fn holds(&self, at: usize) -> bool {
        self.inner_mm[at] >= MARK_EDGE_MARGIN_MM
    }
}

/// The label's clean white over the crop, a plane in its pixels (the module doc's step 2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct White {
    /// `[level, per column, per row]`, about `centre`.
    plane: [f64; 3],
    centre: [f64; 2],
    /// The white's own blue, `b − max(r, g)`, the median over the band's kept samples: sky light
    /// gives a label's white a blue cast that is not ink. [M47 P4]
    pub(super) blue: f64,
}

impl White {
    /// The white at a point in the crop's continuous pixel coordinates.
    pub(super) fn at(&self, [x, y]: [f64; 2]) -> f64 {
        let [level, per_column, per_row] = self.plane;
        level + per_column * (x - self.centre[0]) + per_row * (y - self.centre[1])
    }

    pub(super) fn fit(crop: &Crop, interior: &Interior) -> Option<White> {
        let grid = crop.grid;
        let centre = [grid.width as f64 / 2.0, grid.height as f64 / 2.0];
        let band = MARK_EDGE_MARGIN_MM..=MARK_EDGE_MARGIN_MM + WHITE_BAND_MM;
        let samples: Vec<[f64; 3]> = (0..grid.width * grid.height)
            .filter(|&at| band.contains(&interior.inner_mm[at]))
            .map(|at| {
                let [x, y] = pixel_centre(at, grid.width);
                [x - centre[0], y - centre[1], value(crop, at)]
            })
            .collect();
        if samples.len() < WHITE_MIN_SAMPLES {
            return None;
        }
        let mut plane = [
            crate::median(samples.iter().map(|s| s[2]).collect())?,
            0.0,
            0.0,
        ];
        for _ in 0..WHITE_ROUNDS {
            let residual = |s: &[f64; 3]| s[2] - (plane[0] + plane[1] * s[0] + plane[2] * s[1]);
            // The spread over every sample: the median ignores the printing's share of them.
            let spread = (1.4826
                * crate::median(samples.iter().map(|s| residual(s).abs()).collect())?)
            .max(WHITE_MIN_SPREAD);
            let kept: Vec<[f64; 3]> = samples
                .iter()
                .filter(|s| residual(s).abs() <= WHITE_KEEP_SPREADS * spread)
                .copied()
                .collect();
            // The white must be most of its own band, or the band is not the label's white.
            if kept.len() * 2 < samples.len() {
                return None;
            }
            plane = least_squares_plane(&kept)?;
        }
        // The white is the band's brightest class. A plane with many samples well above it was
        // fitted to something darker, a band mostly in shadow or printing, and is no white.
        let residual = |s: &[f64; 3]| s[2] - (plane[0] + plane[1] * s[0] + plane[2] * s[1]);
        let spread = (1.4826 * crate::median(samples.iter().map(|s| residual(s).abs()).collect())?)
            .max(WHITE_MIN_SPREAD);
        let brighter = samples
            .iter()
            .filter(|s| residual(s) > WHITE_KEEP_SPREADS * spread)
            .count();
        if brighter as f64 > WHITE_MAX_BRIGHTER_SHARE * samples.len() as f64 {
            return None;
        }
        let blue = crate::median(
            (0..grid.width * grid.height)
                .filter(|&at| band.contains(&interior.inner_mm[at]))
                .map(|at| {
                    let rgb = &crop.frame.rgb[at * 3..at * 3 + 3];
                    f64::from(rgb[2]) - f64::from(rgb[0].max(rgb[1]))
                })
                .collect(),
        )?;
        let white = White {
            plane,
            centre,
            blue,
        };
        let (w, h) = (grid.width as f64, grid.height as f64);
        let darkest = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]]
            .map(|corner| white.at(corner))
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        (darkest >= WHITE_MIN_LEVEL).then_some(white)
    }
}

/// Each pixel's strike, 0 on clean label and about 1 on a ball's ink, on the interior, and 0 off it
/// (the module doc's step 3), **smoothed** ([`MARK_SMOOTH_MM`]). Every stage after it, the spots and
/// the diff alike, reads this field. [M46 P11; M47 P4]
///
/// **Since M47 it is ink and turf, not darkness.** M46 took any darkening for a mark, and the
/// printing is dark too, which only the opening's shape told apart. Smoothed to see through a
/// strike's dimples, the logo's letters ran into a band the opening kept. So a pixel's strike is the
/// larger of two things a real strike leaves (the range session's photos, the M47 plan's P4
/// findings), neither of which the printing is:
/// - **Blue ink**: how far the pixel's blue stands above its red and green, beyond the label's own
///   white's ([`White::blue`]), over the white, times [`INK_GAIN`]. The strike's ink is about twice
///   as blue as the navy logo, and the black dashes and the red print have none.
/// - **Turf**: the pixel's darkening ([`MARK_MIN_CONTRAST`]'s measure), where it is neither blue
///   ([`TURF_MAX_BLUE`]) nor red ([`TURF_MAX_RED`]): the grey-brown soil an iron's strike leaves
///   over its ink. The black printing is turf by this, and thin, so smoothing leaves little of it
///   and the opening takes the rest.
pub(super) fn darkening(crop: &Crop, interior: &Interior, white: &White) -> Vec<f64> {
    let width = crop.grid.width;
    let raw: Vec<f64> = (0..crop.grid.width * crop.grid.height)
        .map(|at| {
            if !interior.holds(at) {
                return 0.0;
            }
            let level = white.at(pixel_centre(at, width));
            let rgb = &crop.frame.rgb[at * 3..at * 3 + 3];
            let [r, g, b] = [rgb[0], rgb[1], rgb[2]].map(f64::from);
            let blue = (b - r.max(g)) - white.blue;
            let ink = (INK_GAIN * blue / level).max(0.0);
            let red = (r - g.max(b)) / r.max(1.0);
            let dark = (level - luminance([rgb[0], rgb[1], rgb[2]])) / level;
            let turf = if blue / level <= TURF_MAX_BLUE && red <= TURF_MAX_RED {
                dark.max(0.0)
            } else {
                0.0
            };
            ink.max(turf).min(1.0)
        })
        .collect();
    let radius = (MARK_SMOOTH_MM * crop.grid.px_per_mm).round() as usize;
    smoothed(&raw, interior, crop.grid, radius)
}

/// `field` averaged over the interior by a box `2 radius + 1` wide, run twice along each axis, and
/// 0 off the interior. Each average is over the interior's pixels in the box alone, so the rim is
/// the mean of the label beside it and not pulled toward the 0 off it. [M47 P4]
fn smoothed(field: &[f64], interior: &Interior, grid: CropGrid, radius: usize) -> Vec<f64> {
    if radius == 0 {
        return field.to_vec();
    }
    let (width, height) = (grid.width, grid.height);
    let inside: Vec<f64> = (0..width * height)
        .map(|at| if interior.holds(at) { 1.0 } else { 0.0 })
        .collect();
    let mut value: Vec<f64> = field.iter().zip(&inside).map(|(v, w)| v * w).collect();
    let mut weight = inside.clone();
    for _ in 0..2 {
        for buffer in [&mut value, &mut weight] {
            *buffer = box_rows(buffer, width, height, radius);
            *buffer = box_columns(buffer, width, height, radius);
        }
    }
    (0..width * height)
        .map(|at| {
            if inside[at] > 0.0 && weight[at] > 0.0 {
                value[at] / weight[at]
            } else {
                0.0
            }
        })
        .collect()
}

/// The sum over a run `2 radius + 1` long along each row, by a running sum.
fn box_rows(values: &[f64], width: usize, height: usize, radius: usize) -> Vec<f64> {
    let mut out = vec![0.0; values.len()];
    for row in 0..height {
        let line = &values[row * width..(row + 1) * width];
        let mut sum: f64 = line[..radius.min(width)].iter().sum();
        for x in 0..width {
            if x + radius < width {
                sum += line[x + radius];
            }
            if x > radius {
                sum -= line[x - radius - 1];
            }
            out[row * width + x] = sum;
        }
    }
    out
}

/// [`box_rows`] down each column.
fn box_columns(values: &[f64], width: usize, height: usize, radius: usize) -> Vec<f64> {
    let mut out = vec![0.0; values.len()];
    for column in 0..width {
        let at = |y: usize| values[y * width + column];
        let mut sum: f64 = (0..radius.min(height)).map(at).sum();
        for y in 0..height {
            if y + radius < height {
                sum += at(y + radius);
            }
            if y > radius {
                sum -= at(y - radius - 1);
            }
            out[y * width + column] = sum;
        }
    }
    out
}

/// The spots of a darkening over a crop's grid (the module doc's steps 3 to 6). Every pixel in a
/// spot is at least [`MARK_MIN_CONTRAST`] dark, so each spot's weights are positive.
pub(super) fn spots(field: &[f64], interior: &Interior, grid: CropGrid) -> Vec<Spot> {
    let wide = wide_dark(field, interior, grid);
    spot_pixels(field, &wide, interior, grid)
        .into_iter()
        .map(|(spot, _)| spot)
        .collect()
}

/// The interior's pixels at least [`MARK_MIN_CONTRAST`] dark, opened by the disc
/// [`MARK_OPEN_RADIUS_MM`] in radius: every wide dark run of any area, the printing stripped (the
/// module doc's steps 3 and 4). Split out of [`spots`] at P12, whose diff aligns two crops on what
/// this leaves out. [M46 P11, P12]
pub(super) fn wide_dark(field: &[f64], interior: &Interior, grid: CropGrid) -> Vec<bool> {
    let (width, height) = (grid.width, grid.height);
    let dark: Vec<bool> = (0..width * height)
        .map(|at| interior.holds(at) && field[at] >= MARK_MIN_CONTRAST)
        .collect();
    opening(&dark, width, height, MARK_OPEN_RADIUS_MM * grid.px_per_mm)
}

/// The spots of an opened darkening, each with its pixels, row-major over the grid (the module
/// doc's steps 5 and 6). The diff (P12) asks of each pixel whether it was dark before. [M46 P11,
/// P12]
pub(super) fn spot_pixels(
    field: &[f64],
    wide: &[bool],
    interior: &Interior,
    grid: CropGrid,
) -> Vec<(Spot, Vec<usize>)> {
    let (width, height) = (grid.width, grid.height);
    let px = grid.px_per_mm;
    let mask = Mask {
        rect: Rect {
            x0: 0,
            y0: 0,
            x1: width,
            y1: height,
        },
        bits: wide.to_vec(),
    };
    let min_area = (MARK_MIN_AREA_MM2 * px * px).ceil() as usize;
    components_with_pixels(&mask, min_area)
        .into_iter()
        .map(|(_, pixels)| {
            // The spot's own middle, every pixel alike. M46 weighted each by its darkening, but a
            // real strike's ink lets the printing show through it darker, and turf on an iron's
            // strike is darker than its ink, so a weighted middle was pulled toward whichever lay
            // under one side of it. [M47 P4]
            let _ = field;
            let (mut total, mut sum) = (0.0, [0.0; 2]);
            let mut on_rim = 0usize;
            for &at in &pixels {
                let [x, y] = pixel_centre(at, width);
                total += 1.0;
                sum[0] += x;
                sum[1] += y;
                on_rim += usize::from(interior.inner_mm[at] < MARK_EDGE_MARGIN_MM + CLIP_BAND_MM);
            }
            let centroid_px = [sum[0] / total, sum[1] / total];
            let spot = Spot {
                centroid_px,
                centre_mm: grid.to_label_mm(centroid_px),
                area_mm2: pixels.len() as f64 / (px * px),
                elongation: elongation(&pixels, width),
                clipped: on_rim as f64 > CLIP_MAX_SHARE * pixels.len() as f64,
            };
            (spot, pixels)
        })
        .collect()
}

/// `√(λ₁ / λ₂)` of the pixels' second central moments, unweighted: the shape of the spot, not of
/// its darkness. Moments rather than the extents `component` measures, so a stray pixel on the
/// rim does not lengthen it.
fn elongation(pixels: &[usize], width: usize) -> f64 {
    let n = pixels.len() as f64;
    let centres: Vec<[f64; 2]> = pixels.iter().map(|&at| pixel_centre(at, width)).collect();
    let mean = centres
        .iter()
        .fold([0.0; 2], |s, c| [s[0] + c[0] / n, s[1] + c[1] / n]);
    let [mut xx, mut xy, mut yy] = [0.0; 3];
    for [x, y] in &centres {
        let (dx, dy) = (x - mean[0], y - mean[1]);
        xx += dx * dx;
        xy += dx * dy;
        yy += dy * dy;
    }
    let half_trace = (xx + yy) / 2.0;
    let root = (((xx - yy) / 2.0).powi(2) + xy * xy).sqrt();
    let (major, minor) = (half_trace + root, half_trace - root);
    if minor > 0.0 {
        (major / minor).sqrt()
    } else {
        f64::INFINITY
    }
}

/// The least-squares plane `level + per_column·x + per_row·y` through `[x, y, value]` samples, by
/// its 3 × 3 normal equations and Cramer's rule, or `None` when they are singular: samples on one
/// line, which a band round a label never is.
fn least_squares_plane(samples: &[[f64; 3]]) -> Option<[f64; 3]> {
    let mut a = [[0.0; 3]; 3];
    let mut b = [0.0; 3];
    for &[x, y, v] in samples {
        let row = [1.0, x, y];
        for i in 0..3 {
            for j in 0..3 {
                a[i][j] += row[i] * row[j];
            }
            b[i] += row[i] * v;
        }
    }
    let det = |m: &[[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let whole = det(&a);
    if !whole.is_finite() || whole.abs() <= f64::EPSILON * a[0][0].powi(3) {
        return None;
    }
    Some(std::array::from_fn(|k| {
        let mut replaced = a;
        for (row, value) in replaced.iter_mut().zip(b) {
            row[k] = value;
        }
        det(&replaced) / whole
    }))
}

/// Pixel `at`'s centre, row-major over a grid `width` across.
fn pixel_centre(at: usize, width: usize) -> [f64; 2] {
    [(at % width) as f64 + 0.5, (at / width) as f64 + 0.5]
}

/// Pixel `at`'s luminance in the crop.
fn value(crop: &Crop, at: usize) -> f64 {
    let rgb = &crop.frame.rgb[at * 3..at * 3 + 3];
    luminance([rgb[0], rgb[1], rgb[2]])
}

#[cfg(test)]
mod tests {
    use super::super::{rectify, Homography, CROP_PX_PER_MM, STRIKEPRO_HYBRID, STRIKEPRO_IRON};
    use super::*;
    use crate::frame::Frame;

    /// A label's crop, each pixel `colour` at its centre's printed-frame millimetres, cut
    /// one-to-one from a photo that is the crop itself, so the crop holds those colours exactly.
    fn crop_of(label: &LabelType, colour: impl Fn([f64; 2]) -> [u8; 3]) -> Crop {
        let grid = CropGrid::new(label, CROP_PX_PER_MM);
        let mut rgb = Vec::with_capacity(grid.width * grid.height * 3);
        for at in 0..grid.width * grid.height {
            rgb.extend(colour(grid.to_label_mm(pixel_centre(at, grid.width))));
        }
        let photo = Frame {
            width: grid.width,
            height: grid.height,
            rgb,
        };
        let [w, h] = [grid.width as f64, grid.height as f64];
        let map = Homography::from_corners(
            [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]],
            label.box_corners_mm(),
        )
        .unwrap();
        rectify(&photo, &map, label, CROP_PX_PER_MM)
    }

    #[test]
    fn the_interior_is_the_outline_less_its_rim() {
        let crop = crop_of(&STRIKEPRO_IRON, |_| [200; 3]);
        let interior = Interior::of(&crop, &STRIKEPRO_IRON);
        let grid = crop.grid;
        let at = |mm: [f64; 2]| {
            let [x, y] = grid.to_crop_px(mm);
            y as usize * grid.width + x as usize
        };
        // The cross is 14.6 mm above the bottom edge, the nearest (P3 finding 4).
        assert!((interior.inner_mm[at([0.0, 0.0])] - 14.55).abs() < 0.2);
        assert!(interior.holds(at([0.0, -13.0])));
        assert!(!interior.holds(at([0.0, -14.0])));
        // The top-left corner of the box is off the shouldered outline.
        assert_eq!(interior.inner_mm[at([-35.0, 23.0])], 0.0);
    }

    #[test]
    fn the_white_is_a_plane_fitted_through_the_printing_it_crosses() {
        // A gradient, rising 0.4 levels a millimetre across and falling 0.3 a millimetre up,
        // crossed by dark stripes 1 mm wide every 6 mm, a sixth of the band, as printing crosses it.
        let label = &STRIKEPRO_HYBRID;
        let clean = |[x, y]: [f64; 2]| 200.0 + 0.4 * x - 0.3 * y;
        let crop = crop_of(label, |[x, y]| {
            let level = if x.rem_euclid(6.0) < 1.0 {
                60.0
            } else {
                clean([x, y])
            };
            [level.round() as u8; 3]
        });
        let interior = Interior::of(&crop, label);
        let white = White::fit(&crop, &interior).expect("a white");
        for mm in [[0.0, 0.0], [-30.0, 10.0], [30.0, -10.0]] {
            let px = crop.grid.to_crop_px(mm);
            assert!((white.at(px) - clean(mm)).abs() < 0.6, "{mm:?}");
        }
    }

    #[test]
    fn a_band_that_is_mostly_dark_has_no_white() {
        let crop = crop_of(&STRIKEPRO_IRON, |[x, _]| {
            if x.rem_euclid(2.0) < 1.2 {
                [40; 3]
            } else {
                [220; 3]
            }
        });
        let interior = Interior::of(&crop, &STRIKEPRO_IRON);
        assert_eq!(White::fit(&crop, &interior), None);
    }

    #[test]
    fn a_disc_is_round_and_two_run_together_are_long() {
        let width = 200;
        let disc = |centres: &[[f64; 2]]| -> Vec<usize> {
            (0..width * width)
                .filter(|&at| {
                    let [x, y] = pixel_centre(at, width);
                    centres.iter().any(|c| (x - c[0]).hypot(y - c[1]) <= 30.0)
                })
                .collect()
        };
        assert!((elongation(&disc(&[[100.0, 100.0]]), width) - 1.0).abs() < 0.01);
        // Centres 40 apart, two thirds of a diameter: about √(1 + (40/30)²) ≈ 1.67 apart from the
        // overlap.
        let pair = elongation(&disc(&[[80.0, 100.0], [120.0, 100.0]]), width);
        assert!(pair > 1.4 && pair < 1.9, "{pair}");
    }

    #[test]
    fn the_fresh_label_rule_reads_one_whole_round_spot_and_nothing_else() {
        let spot = Spot {
            centroid_px: [10.0, 10.0],
            centre_mm: [1.0, 2.0],
            area_mm2: 100.0,
            elongation: 1.05,
            clipped: false,
        };
        let clipped = Spot {
            clipped: true,
            ..spot
        };
        let long = Spot {
            elongation: MARK_MAX_ELONGATION + 0.5,
            ..spot
        };
        assert_eq!(on_a_fresh_label(&[]), Fresh::Unmarked);
        assert_eq!(on_a_fresh_label(&[spot]), Fresh::Mark(spot));
        assert_eq!(on_a_fresh_label(&[clipped]), Fresh::Clipped);
        assert_eq!(on_a_fresh_label(&[long]), Fresh::Pick);
        assert_eq!(on_a_fresh_label(&[spot, spot]), Fresh::Pick);
        assert_eq!(on_a_fresh_label(&[spot, clipped]), Fresh::Pick);
        let right_handed = Orientation {
            toe_printed_right: false,
            top_line_printed_top: true,
        };
        let mark = spot.reading(right_handed);
        assert_eq!([mark.offset_h_mm, mark.offset_v_mm], [-1.0, 2.0]);
        assert_eq!(mark.area_mm2, 100.0);
    }
}
