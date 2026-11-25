//! The club view's face map: the golfer's strikes with one physical club, placed on its drawn face
//! and painted into images over the face's UVs, for D10's toggle. [M45 P27]
//!
//! Outside `api` because the codegen binds what is `pub` there (rule 7). It adds no rule about which
//! strikes count or when the map exists. The strikes are the right drawer's impact section's,
//! `drill::stint_placed`, cut to the stint and numbered as `drill::stint_progress` numbers its
//! dots. The map is offered exactly when that section is drawn, `club_stats::impact_of` (C10 and C9,
//! the plan's P26 finding 8), so the face and the drawer never disagree on whether the club has
//! impact data. The club is the one the key names, resolved as both drawers resolve it
//! (`bag_scene::stint_named`). What this holds is where each strike lands on the face and how the
//! two images are painted.
//!
//! # Where a strike lands
//!
//! A tape strike's offsets are from its label's printed centre, + toward the toe and + toward the top
//! line, which are `FaceImpact`'s units and signs. The label is stuck with that centre on the face's
//! centre, the point C10's face frame stands on (P15's finding 4), so a strike lands at
//! `FaceFrame::strike` of its two offsets, and at `FaceFrame::strike_uv` in the face group's UVs.
//! Those two are the one place the toe's sign is flipped (P13's finding 3, P15's finding 5), and
//! nothing here spells it again. The frame is the drawn head's, from the spec and the look the bag
//! screen draws the club in (`bag_scene::entry_named`, `look_of`), so a dot is on the face of the
//! head node that screen hands out, in that node's own frame, the club's address frame.
//!
//! **A strike off the face's UV box is not painted**, and the view says how many in one line. The
//! box is the face's bounding box in its own frame, so a corner of it (beside a toe's rounding) is
//! not face, and a dot there is painted where no triangle shows it. The golfer's hand changes
//! nothing: an offset is toward the toe or the heel whichever the hand, and every club is drawn
//! right-handed (P13's finding 3), so a left-handed golfer's strikes land on the drawn toe and heel.
//!
//! **A shot's impact location is not painted.** `ShotData`'s `impact_offset_h` and `impact_offset_v`
//! are a strike location too, but Full Swing's replay gives the first alone, and C10 leaves a
//! strike missing either axis off the face. No device the phone reads prints both
//! (`crates/contracts/devices.json`, whose `synthetic` entry is for hand-worked vectors), and the
//! map is offered on the impact drill's pattern, so a shot's dot would sit on a face whose drawer
//! section says nothing of it. A device that prints both is the first reason to revisit this.
//!
//! # The images
//!
//! Two layers of one size, the dots and the heat map, for the screen to lay over the face's own
//! material, one or the other. Each spans the face's UV box at [`FACE_MAP_PX_PER_MM`] and is RGBA, 8
//! bits a channel, **straight alpha**, transparent wherever nothing is painted. **Row 0 is the face's
//! top edge**, `v = 1`, each row running from the toe, `u = 0`, to the heel, so the image looks as
//! the face does from in front of a right-handed club. That is an image's usual place over USD's and
//! RealityKit's UVs, whose `v` runs up the image, and P33 is where it is first seen on a face.
//!
//! - **The dots** are discs of [`FACE_DOT_RADIUS_MM`] with an edge of [`FACE_DOT_EDGE_MM`], in the
//!   drill tab's dot colours, painted in number order so the latest strike is on top. Each disc's
//!   rim and the edge's inner line are blended over a pixel, so a dot has no jagged rim at any size.
//! - **The heat map** is the drill tab's (the M46 plan's C21): a Gaussian of
//!   [`drill::HEAT_SIGMA_MM`] about every strike that heat map draws, summed at each pixel's centre,
//!   through the drill tab's colour ramp, which is transparent at nothing. It is painted exactly
//!   when the impact section's heat map is shown, and otherwise the section's own sentence says
//!   what it needs. **It is scaled by the pattern's own peak, not the face's**: the densest of every
//!   pixel and every strike's own centre is 1. So a pattern whose densest point is off the face
//!   shows on it as the faint tail it is, rather than the face's edge stretched to full colour.
//!
//! The colours are the drill tab's, copied: `label_painter.dart`'s `dotColour` and
//! `dotEdgeColour`, and `heat_painter.dart`'s `ramp`. A unit test reads both Dart files and holds
//! these to them, so a strike is one colour on the label and on the face.

use std::path::Path;

use ::gear::{ClubDrawing, FaceFrame, IronHead};
use contracts::gear::EntryKey;

use crate::api::gear::{FaceDotView, FaceImageView, FaceMapView};
use crate::bag_scene::{entry_named, look_of, matrix, stint_named};
use crate::club_stats::impact_of;
use crate::drill::{self, Placed, HEAT_SIGMA_MM};
use crate::gear::{database, stores};
use crate::record::one_writer;
use crate::{club_id, parse_now};

/// Pixels per millimetre of face in either image. **Provisional, this phase's**: a driver's face of
/// about 100 by 55 mm is then 400 by 220 pixels, 352 KB a layer, and a dot is 20 pixels across. What
/// revises it is P33's first look at a painted face on the Simulator, at the size the club view
/// draws it.
pub(crate) const FACE_MAP_PX_PER_MM: f64 = 4.0;

/// A dot's radius on the face, millimetres. **Provisional, this phase's**: about the size of the
/// drill tab's dot on a label the width of the screen, and small enough that two strikes 5 mm
/// apart, the ladder's tightest steps, are two dots. P33's first look revises it.
pub(crate) const FACE_DOT_RADIUS_MM: f64 = 2.5;

/// The width of a dot's dark edge inside its radius, millimetres. Provisional with the radius.
pub(crate) const FACE_DOT_EDGE_MM: f64 = 0.5;

/// `label_painter.dart`'s `dotColour`, RGBA.
const DOT: [u8; 4] = [0xEF, 0x6C, 0x00, 0xFF];

/// `label_painter.dart`'s `dotEdgeColour`, RGBA.
const DOT_EDGE: [u8; 4] = [0x21, 0x21, 0x21, 0xFF];

/// `heat_painter.dart`'s `ramp`, lowest first, each stop's value and RGBA: ColorBrewer's YlOrRd,
/// transparent at 0 so the density's faint tail fades into the face rather than tinting all of it.
const RAMP: [(f64, [u8; 4]); 5] = [
    (0.0, [0xFF, 0xFF, 0xB2, 0x00]),
    (0.2, [0xFE, 0xCC, 0x5C, 0xFF]),
    (0.5, [0xFD, 0x8D, 0x3C, 0xFF]),
    (0.8, [0xF0, 0x3B, 0x20, 0xFF]),
    (1.0, [0xBD, 0x00, 0x26, 0xFF]),
];

/// `face_map`'s body: the key resolved and the club's strikes read in one moment, as the right
/// drawer reads them, then the face drawn and painted with no lock held.
pub(crate) fn view(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
) -> Result<Option<FaceMapView>, String> {
    let asked = EntryKey {
        club: club_id(club)?,
        recorded_at: parse_now(recorded_at)?,
    };
    let held_nowhere = || {
        format!(
            "{player_id:?}'s bag holds no {} declared at {}",
            asked.club, asked.recorded_at
        )
    };
    let database = database(root)?.database;
    let (stint, spec, gear, tape) = {
        let _one_moment = one_writer();
        let (bags, gears) = stores(root);
        let bag = bags.get(player_id).ok_or_else(held_nowhere)?;
        let gear = gears.get(player_id);
        let stint = stint_named(&bag, gear.as_ref(), asked).ok_or_else(held_nowhere)?;
        let spec = entry_named(&bag, stint.key())
            .ok_or_else(held_nowhere)?
            .spec
            .clone();
        // A club no label fits has no impact section, and its record is not read (as the drawer).
        if !drill::fits(stint.club()) {
            return Ok(None);
        }
        let tape = drill::Record::read(Path::new(root), player_id)?;
        (stint, spec, gear, tape)
    };

    let Some(impact) = impact_of(&tape, &stint) else {
        return Ok(None);
    };
    let key = stint.key();
    // A club the shapes refuse has no face to paint, and the left drawer already says why.
    let Ok(drawn) = ClubDrawing::new(&spec, &look_of(&database, gear.as_ref(), key)).drawn() else {
        return Ok(None);
    };
    let face = drawn.head.face;
    let canvas = Canvas::of(&face);

    let mut placed = drill::stint_placed(&tape, &stint);
    placed.sort_by_key(|strike| strike.number);
    let dots: Vec<FaceDotView> = placed
        .iter()
        .map(|strike| {
            let uv = face.strike_uv(strike.offset_h_mm, strike.offset_v_mm);
            let at = face.strike(strike.offset_h_mm, strike.offset_v_mm);
            FaceDotView {
                number: strike.number,
                uv: uv.to_vec(),
                at_mm: vec![at.x, at.y, at.z],
                on_face: uv.iter().all(|share| (0.0..=1.0).contains(share)),
            }
        })
        .collect();
    let heated: Vec<[f64; 2]> = placed
        .iter()
        .filter(|strike| strike.in_heat_map)
        .map(|strike| canvas.mm_of(&face, strike))
        .collect();
    let off = dots.iter().filter(|dot| !dot.on_face).count();
    let size = face.uv_size_mm();
    Ok(Some(FaceMapView {
        club: key.club.as_str().to_string(),
        recorded_at: key.recorded_at.to_string(),
        group: IronHead::FACE.to_string(),
        width_mm: size[0],
        height_mm: size[1],
        frame: matrix(&face.transform()),
        dots_image: canvas.image(&canvas.dots(&face, &placed)),
        heat_image: impact
            .heat_map
            .as_ref()
            .and_then(|_| canvas.heat(&heated))
            .map(|layer| canvas.image(&layer)),
        heat_map_needs: impact.heat_map_needs.clone(),
        off_face: off_face_line(off),
        dots,
    }))
}

/// One line when strikes landed off the drawn face, so that a dot missing from it is never read
/// as a strike missing from the record.
fn off_face_line(off: usize) -> Option<String> {
    match off {
        0 => None,
        1 => Some("1 strike landed off the drawn face, so it is not painted on it".to_string()),
        n => Some(format!(
            "{n} strikes landed off the drawn face, so they are not painted on it"
        )),
    }
}

/// The face's UV box as pixels: the module doc's *The images*.
struct Canvas {
    width: usize,
    height: usize,
    origin_mm: [f64; 2],
    size_mm: [f64; 2],
}

/// One pixel's colour as painted, each channel 0 to 1, straight alpha.
type Pixel = [f64; 4];

impl Canvas {
    fn of(face: &FaceFrame) -> Canvas {
        let size_mm = face.uv_size_mm();
        let pixels = |mm: f64| ((mm * FACE_MAP_PX_PER_MM).ceil() as usize).max(1);
        Canvas {
            width: pixels(size_mm[0]),
            height: pixels(size_mm[1]),
            origin_mm: face.uv_origin_mm(),
            size_mm,
        }
    }

    /// Where a strike lands in the face frame's own millimetres, through its UV so the toe's flip
    /// stays `FaceFrame`'s.
    fn mm_of(&self, face: &FaceFrame, strike: &Placed) -> [f64; 2] {
        let uv = face.strike_uv(strike.offset_h_mm, strike.offset_v_mm);
        [
            self.origin_mm[0] + uv[0] * self.size_mm[0],
            self.origin_mm[1] + uv[1] * self.size_mm[1],
        ]
    }

    /// The centre of pixel (`column`, `row`) in the face frame's millimetres, row 0 at the top.
    fn centre_mm(&self, column: usize, row: usize) -> [f64; 2] {
        [
            self.origin_mm[0] + (column as f64 + 0.5) / self.width as f64 * self.size_mm[0],
            self.origin_mm[1] + (1.0 - (row as f64 + 0.5) / self.height as f64) * self.size_mm[1],
        ]
    }

    /// How far a pixel spans, millimetres: the wider of its two sides, for blending a rim over it.
    fn pixel_mm(&self) -> f64 {
        (self.size_mm[0] / self.width as f64).max(self.size_mm[1] / self.height as f64)
    }

    /// The columns and rows whose pixels lie within `reach` of `at`, clamped to the image.
    fn near(&self, at: [f64; 2], reach: f64) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let column = |x: f64| (x - self.origin_mm[0]) / self.size_mm[0] * self.width as f64;
        let row = |y: f64| (1.0 - (y - self.origin_mm[1]) / self.size_mm[1]) * self.height as f64;
        let span = |a: f64, b: f64, most: usize| {
            let low = a.min(b).floor().clamp(0.0, most as f64) as usize;
            let high = a.max(b).ceil().clamp(0.0, most as f64) as usize;
            low..high
        };
        (
            span(column(at[0] - reach), column(at[0] + reach), self.width),
            span(row(at[1] - reach), row(at[1] + reach), self.height),
        )
    }

    /// The dots layer: each strike's disc, in `placed`'s order, each over the ones before it.
    fn dots(&self, face: &FaceFrame, placed: &[Placed]) -> Vec<Pixel> {
        let mut layer = vec![[0.0; 4]; self.width * self.height];
        let pixel = self.pixel_mm();
        let (fill, edge) = (unit(DOT), unit(DOT_EDGE));
        for strike in placed {
            let at = self.mm_of(face, strike);
            let (columns, rows) = self.near(at, FACE_DOT_RADIUS_MM + pixel);
            for row in rows {
                for column in columns.clone() {
                    let d = distance(self.centre_mm(column, row), at);
                    let cover = blend_share(FACE_DOT_RADIUS_MM - d, pixel);
                    if cover <= 0.0 {
                        continue;
                    }
                    let inner = blend_share(FACE_DOT_RADIUS_MM - FACE_DOT_EDGE_MM - d, pixel);
                    let colour = std::array::from_fn(|c| fill[c] * inner + edge[c] * (1.0 - inner));
                    let at_pixel = &mut layer[row * self.width + column];
                    *at_pixel = over(*at_pixel, colour, cover);
                }
            }
        }
        layer
    }

    /// The heat layer over `strikes`, in the face frame's millimetres, scaled by the pattern's own
    /// peak (the module doc). `None` with no strike, which has no peak.
    fn heat(&self, strikes: &[[f64; 2]]) -> Option<Vec<Pixel>> {
        let spread = 2.0 * HEAT_SIGMA_MM * HEAT_SIGMA_MM;
        let density = |at: [f64; 2]| -> f64 {
            strikes
                .iter()
                .map(|&strike| (-distance(at, strike).powi(2) / spread).exp())
                .sum()
        };
        let values: Vec<f64> = (0..self.height)
            .flat_map(|row| (0..self.width).map(move |column| (column, row)))
            .map(|(column, row)| density(self.centre_mm(column, row)))
            .collect();
        let peak = values
            .iter()
            .copied()
            .chain(strikes.iter().map(|&strike| density(strike)))
            .fold(0.0, f64::max);
        if !(peak.is_finite() && peak > 0.0) {
            return None;
        }
        Some(values.into_iter().map(|value| ramp(value / peak)).collect())
    }

    fn image(&self, layer: &[Pixel]) -> FaceImageView {
        FaceImageView {
            width: self.width as i64,
            height: self.height as i64,
            rgba: layer
                .iter()
                .flat_map(|pixel| {
                    pixel.map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8)
                })
                .collect(),
        }
    }
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// How much of a pixel lies inside an edge `inside` millimetres away, blended over one pixel's
/// width: 1 well inside, 0 well outside, and a half on the edge.
fn blend_share(inside: f64, pixel: f64) -> f64 {
    (inside / pixel + 0.5).clamp(0.0, 1.0)
}

fn unit(rgba: [u8; 4]) -> Pixel {
    rgba.map(|channel| f64::from(channel) / 255.0)
}

/// `colour` at `alpha` laid over `under`, both straight alpha (Porter and Duff's "over").
fn over(under: Pixel, colour: Pixel, alpha: f64) -> Pixel {
    let a = alpha + under[3] * (1.0 - alpha);
    if a <= 0.0 {
        return [0.0; 4];
    }
    let mix = |c: usize| (colour[c] * alpha + under[c] * under[3] * (1.0 - alpha)) / a;
    [mix(0), mix(1), mix(2), a]
}

/// A value from 0 to 1 along [`RAMP`], each channel interpolated between the stops either side, as
/// `HeatPainter.colourOf` does. A value outside takes the nearer end.
fn ramp(value: f64) -> Pixel {
    let value = if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    };
    for pair in RAMP.windows(2) {
        let ((low, from), (high, to)) = (pair[0], pair[1]);
        if value <= high {
            let t = (value - low) / (high - low);
            let (from, to) = (unit(from), unit(to));
            return std::array::from_fn(|c| from[c] + (to[c] - from[c]) * t);
        }
    }
    unit(RAMP[RAMP.len() - 1].1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use contracts::club::ClubId;
    use contracts::club_spec::ClubSpec;
    use contracts::gear::Appearance;

    /// The `Color(0xAARRGGBB)`s that follow `after` in a Dart file of the app, as RGBA.
    fn dart_colours(file: &str, after: &str, count: usize) -> Vec<[u8; 4]> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../app/lib/src/widgets")
            .join(file);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{}", path.display()));
        let from = text
            .find(after)
            .unwrap_or_else(|| panic!("{after} in {file}"));
        text[from..]
            .split("Color(0x")
            .skip(1)
            .take(count)
            .map(|hex| {
                let argb = u32::from_str_radix(&hex[..8], 16).expect("eight hex digits");
                let [a, r, g, b] = argb.to_be_bytes();
                [r, g, b, a]
            })
            .collect()
    }

    /// The face's colours are the drill tab's, read from the Dart that paints the label, so a strike
    /// is one colour on the label and on the face, and a change to one fails here until the other
    /// follows.
    #[test]
    fn the_face_maps_colours_are_the_drill_tabs() {
        assert_eq!(
            dart_colours("label_painter.dart", "static const dotColour", 1),
            [DOT]
        );
        assert_eq!(
            dart_colours("label_painter.dart", "static const dotEdgeColour", 1),
            [DOT_EDGE]
        );
        assert_eq!(
            dart_colours("heat_painter.dart", "static const ramp", RAMP.len()),
            RAMP.map(|(_, rgba)| rgba)
        );
        let text = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../app/lib/src/widgets/heat_painter.dart"),
        )
        .unwrap();
        for (value, _) in RAMP {
            assert!(
                text.contains(&format!("({value:.1}, Color(0x")),
                "the stop at {value}"
            );
        }
    }

    #[test]
    fn the_ramp_is_transparent_at_nothing_and_the_last_stop_at_the_peak() {
        assert_eq!(ramp(0.0)[3], 0.0);
        assert_eq!(ramp(1.0), unit(RAMP[4].1));
        assert_eq!(ramp(0.5), unit(RAMP[2].1));
        assert_eq!(ramp(2.0), ramp(1.0));
        assert_eq!(ramp(f64::NAN), ramp(0.0));
    }

    /// Straight alpha: a colour over nothing keeps its colour at its own alpha, and an opaque one
    /// over anything is itself.
    #[test]
    fn a_colour_over_another_is_porter_and_duffs_over_in_straight_alpha() {
        let red = [1.0, 0.0, 0.0, 1.0];
        assert_eq!(over([0.0; 4], red, 0.25), [1.0, 0.0, 0.0, 0.25]);
        assert_eq!(over([0.0, 0.0, 1.0, 1.0], red, 1.0), red);
        let half = over([0.0, 0.0, 1.0, 1.0], red, 0.5);
        assert_eq!(half, [0.5, 0.0, 0.5, 1.0]);
    }

    fn seven_iron() -> FaceFrame {
        let spec = ClubSpec {
            loft_deg: Some(34.0),
            ..ClubSpec::blank(ClubId::SevenIron)
        };
        ClubDrawing::new(&spec, &Appearance::default())
            .drawn()
            .expect("a 7 iron")
            .head
            .face
    }

    fn strike(number: i64, h: f64, v: f64) -> Placed {
        Placed {
            number,
            offset_h_mm: h,
            offset_v_mm: v,
            in_heat_map: true,
        }
    }

    /// Row 0 is the face's top: a strike high on the face paints the top half of the image and
    /// none of the bottom, and one toward the toe paints its left, where `u` is 0.
    #[test]
    fn row_0_is_the_faces_top_and_the_toe_is_on_the_left() {
        let face = seven_iron();
        let canvas = Canvas::of(&face);
        let painted =
            |layer: &[Pixel], rows: std::ops::Range<usize>, columns: std::ops::Range<usize>| {
                rows.flat_map(|row| columns.clone().map(move |column| (row, column)))
                    .any(|(row, column)| layer[row * canvas.width + column][3] > 0.0)
            };
        let (w, h) = (canvas.width, canvas.height);
        let high = canvas.dots(&face, &[strike(1, 0.0, 12.0)]);
        assert!(painted(&high, 0..h / 2, 0..w));
        assert!(!painted(&high, h / 2..h, 0..w));
        let toe = canvas.dots(&face, &[strike(1, 15.0, 0.0)]);
        assert!(painted(&toe, 0..h, 0..w / 2));
        assert!(!painted(&toe, 0..h, w / 2..w));
    }

    /// The image is the face's UV box at the pixel density, and a dot is opaque at its centre in
    /// the dot's colour, with its edge colour at its rim and nothing outside it.
    #[test]
    fn a_dot_is_the_drill_tabs_dot_at_its_centre_and_nothing_past_its_rim() {
        let face = seven_iron();
        let canvas = Canvas::of(&face);
        let size = face.uv_size_mm();
        assert_eq!(
            (canvas.width, canvas.height),
            (
                (size[0] * FACE_MAP_PX_PER_MM).ceil() as usize,
                (size[1] * FACE_MAP_PX_PER_MM).ceil() as usize
            )
        );
        let layer = canvas.dots(&face, &[strike(1, 0.0, 0.0)]);
        let centre = canvas.mm_of(&face, &strike(1, 0.0, 0.0));
        let nearest = |at: [f64; 2]| {
            (0..canvas.height)
                .flat_map(|row| (0..canvas.width).map(move |column| (column, row)))
                .min_by(|a, b| {
                    distance(canvas.centre_mm(a.0, a.1), at)
                        .total_cmp(&distance(canvas.centre_mm(b.0, b.1), at))
                })
                .unwrap()
        };
        let (column, row) = nearest(centre);
        assert_eq!(layer[row * canvas.width + column], unit(DOT));
        let rim = [
            centre[0] + FACE_DOT_RADIUS_MM - FACE_DOT_EDGE_MM / 2.0,
            centre[1],
        ];
        let (column, row) = nearest(rim);
        let at_rim = layer[row * canvas.width + column];
        assert!(
            distance(
                [at_rim[0], at_rim[1]],
                [unit(DOT_EDGE)[0], unit(DOT_EDGE)[1]]
            ) < 0.2
        );
        for (row, pixels) in layer.chunks(canvas.width).enumerate() {
            for (column, pixel) in pixels.iter().enumerate() {
                let d = distance(canvas.centre_mm(column, row), centre);
                if d > FACE_DOT_RADIUS_MM + canvas.pixel_mm() {
                    assert_eq!(pixel[3], 0.0, "({column}, {row}) at {d} mm");
                }
            }
        }
    }

    /// The heat map is scaled by the pattern's own peak: ten strikes 30 mm past the toe leave the
    /// face faint, where the same ten on the face reach the ramp's last stop.
    #[test]
    fn a_pattern_off_the_face_shows_as_its_faint_tail() {
        let face = seven_iron();
        let canvas = Canvas::of(&face);
        let strongest = |h: f64| {
            let strikes: Vec<[f64; 2]> = (0..10)
                .map(|n| canvas.mm_of(&face, &strike(n, h, 0.0)))
                .collect();
            canvas
                .heat(&strikes)
                .expect("a peak")
                .iter()
                .map(|pixel| pixel[3])
                .fold(0.0, f64::max)
        };
        assert_eq!(strongest(0.0), 1.0);
        let edge = face.uv_origin_mm()[0];
        assert!(strongest(-edge + 30.0) < 0.1);
        assert_eq!(canvas.heat(&[]), None);
    }

    #[test]
    fn the_strikes_off_the_face_are_counted_in_words() {
        assert_eq!(off_face_line(0), None);
        assert_eq!(
            off_face_line(1).as_deref(),
            Some("1 strike landed off the drawn face, so it is not painted on it")
        );
        assert_eq!(
            off_face_line(3).as_deref(),
            Some("3 strikes landed off the drawn face, so they are not painted on it")
        );
    }
}
