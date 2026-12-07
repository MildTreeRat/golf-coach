//! What a head gives with its mesh: the face frame a strike is placed in (C10) and the regions its
//! lettering is drawn into (C4). Every head shape returns them, so P16's wedges and putters and
//! P17's woods give the same three things the irons do. And the plate every head's lettering
//! and markings are set on ([`plate_solid`], P16). [M45 P15, P16]
//!
//! **They are built with the mesh, never after it.** [`DrawnHead`] holds the mesh, its frame and its
//! regions from one build, so a frame cannot sit on a face the mesh no longer has and a region
//! cannot name a group the mesh lost. A head's `mesh()` is the same build with the other two
//! dropped.

use std::f64::consts::{FRAC_PI_2, PI};

use contracts::golfer::Handedness;

use crate::geom::{Transform, P2, V3};
use crate::mesh::{Mesh, MeshError};
use crate::surface::{extrude, triangulate, Outline, Surface};

/// A plate is sunk this far into the surface it sits on, so it meets that surface with nothing to
/// blend, as an iron's hosel meets its neck. Its corners are rounded to [`PLATE_CORNER_MM`], or a
/// third of its height, in [`PLATE_CORNER_POINTS`] steps each. Provisional, P15's, and shared with
/// the putters' badge and sight line since P16.
pub(crate) const PLATE_SINK_MM: f64 = 0.2;
const PLATE_CORNER_MM: f64 = 1.5;
const PLATE_CORNER_POINTS: usize = 6;

/// A head drawn: its mesh in the address frame, where on its face a strike lands, and where its
/// words go.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnHead {
    pub mesh: Mesh,
    pub face: FaceFrame,
    /// Each region a word is drawn into, in no particular order. A region with no room on a head
    /// is left out rather than drawn too small to read (the iron's badge on a very high loft).
    pub lettering: Vec<Lettering>,
}

/// C10's face frame: the face's centre, with axes along the face heel to toe, up it, and out of it,
/// in the mesh's millimetres.
///
/// **It is right-handed with its `x` running toe to heel**, the way round P13's finding 3 found it
/// must be: heel to toe, low to high and out of the face cannot all be positive axes of one
/// right-handed frame for a right-handed club. So a strike's `offset_h_mm`, which is + toward the
/// toe (`contracts::face_impact`), lands at local `x = -offset_h_mm`. [`FaceFrame::strike`] is the
/// one place that flip is written, and the face map (P27) and the painted face (P33) should place
/// a strike through it rather than spell the sign again.
///
/// **The face's UVs are this frame, scaled**: a face vertex at local `(x, y)` has UV
/// `((x - uv_origin.0) / uv_size.0, (y - uv_origin.1) / uv_size.1)`, so `u` runs toe to heel (left
/// to right, seen from in front of a right-handed club) and `v` up the face, and
/// [`FaceFrame::strike_uv`] is where a strike would be painted into a texture over the face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceFrame {
    /// Local to the address frame.
    placement: Transform,
    uv_origin_mm: [f64; 2],
    uv_size_mm: [f64; 2],
}

impl FaceFrame {
    /// `None` unless the axes are unit, square and right-handed (`toe_to_heel × low_to_high =
    /// out`), as [`Transform::frame`] holds them, and the UV box has a positive, finite size.
    pub(crate) fn new(
        centre: V3,
        toe_to_heel: V3,
        low_to_high: V3,
        out: V3,
        uv_origin_mm: [f64; 2],
        uv_size_mm: [f64; 2],
    ) -> Option<FaceFrame> {
        let placement = Transform::frame(toe_to_heel, low_to_high, out, centre)?;
        let sized = uv_size_mm.iter().all(|s| s.is_finite() && *s > 0.0)
            && uv_origin_mm.iter().all(|o| o.is_finite());
        sized.then_some(FaceFrame {
            placement,
            uv_origin_mm,
            uv_size_mm,
        })
    }

    /// From the frame's local millimetres (toe to heel, low to high, out) to the address frame.
    pub fn transform(&self) -> Transform {
        self.placement
    }

    /// The face's centre, on the face's plane.
    pub fn centre(&self) -> V3 {
        self.placement.point(V3::ZERO)
    }

    pub fn toe_to_heel(&self) -> V3 {
        self.placement.direction(V3::X)
    }

    pub fn low_to_high(&self) -> V3 {
        self.placement.direction(V3::Y)
    }

    /// The face's normal, out of the face toward the ball.
    pub fn out(&self) -> V3 {
        self.placement.direction(V3::Z)
    }

    /// Where a strike lands on the face's plane: `offset_h_mm` toward the toe and `offset_v_mm`
    /// high of the centre, in `FaceImpact`'s units and signs. A strike off the drawn face lands off
    /// it: nothing here clips.
    pub fn strike(&self, offset_h_mm: f64, offset_v_mm: f64) -> V3 {
        self.placement
            .point(V3::new(-offset_h_mm, offset_v_mm, 0.0))
    }

    /// The face a player of `hand` draws this club with. Right is this frame. Left is the frame of
    /// the mesh [`mirror_left_handed`](crate::mirror_left_handed) reflects through `z = 0`: the
    /// centre and the face's `x` and `y` are reflected, and `z` is their cross product, because a
    /// [`Transform`] cannot hold the reflection itself. A strike's `offset_h_mm` still lands toward
    /// the toe, at that reflection, and [`FaceFrame::strike_uv`] is unchanged because the UV box is.
    pub fn for_player(self, hand: Handedness) -> FaceFrame {
        match hand {
            Handedness::Right => self,
            Handedness::Left => self.mirrored_z(),
        }
    }

    /// The face plane reflected through `z = 0`, kept right-handed. `z` then points opposite the
    /// reflected geometric normal: that is the price of a frame [`Transform`] can store.
    fn mirrored_z(self) -> FaceFrame {
        let flip = |v: V3| V3::new(v.x, v.y, -v.z);
        let x = flip(self.toe_to_heel());
        let y = flip(self.low_to_high());
        FaceFrame::new(
            flip(self.centre()),
            x,
            y,
            x.cross(y),
            self.uv_origin_mm,
            self.uv_size_mm,
        )
        .expect("reflecting the face plane keeps a right-handed frame")
    }

    /// The face group's UV at that strike: outside `[0, 1]` when the strike is off the face's UV
    /// box.
    pub fn strike_uv(&self, offset_h_mm: f64, offset_v_mm: f64) -> [f64; 2] {
        [
            (-offset_h_mm - self.uv_origin_mm[0]) / self.uv_size_mm[0],
            (offset_v_mm - self.uv_origin_mm[1]) / self.uv_size_mm[1],
        ]
    }

    /// Where the face's UVs start, in this frame's local `x` and `y`.
    pub fn uv_origin_mm(&self) -> [f64; 2] {
        self.uv_origin_mm
    }

    /// How many millimetres one unit of the face's UV spans, along local `x` and `y`.
    pub fn uv_size_mm(&self) -> [f64; 2] {
        self.uv_size_mm
    }
}

/// What a lettering region carries. The head names the region and the scene (P20) the words, since
/// a head's mesh is built from its geometry alone and its cache key leaves every word out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LetteringRole {
    /// The finding's `Appearance.badge_text`, as the head prints it (`"T150"`).
    Badge,
    /// The club's own mark in its set: its number, or a wedge's letter.
    Slot,
    /// The finding's `make`, as words: the maker's name across a bag's collar (P18). A name, never
    /// a logo (rule 10).
    Maker,
    /// The finding's `Appearance.print_text`, as the ball prints it (`"Pro V1"`): across a ball's
    /// front, on the cover itself, dimples and all (P19).
    Print,
}

/// C4's lettering region: a named group of the mesh and the rectangle of its UVs that Swift draws
/// the words into with CoreText (P29). No font is in Rust, and no logo is drawn anywhere (rule 10).
///
/// **The text runs along `u` and stands up along `v`**: `u` increases the way the words read and
/// `v` from their foot to their head, so Swift lays a line of text across the rectangle with no
/// turn of its own. On an iron's back that is heel to toe and up the back, which reads left to
/// right with a right-handed club seen from behind. Whether the sampler takes `v` up (USD's `st`)
/// or down is P29's to see on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lettering {
    pub role: LetteringRole,
    /// The group's name in the mesh: one face of its own, flat on a head, and curved round a bag's
    /// collar (P18), where its UVs run by arc length, so the words lie on it unstretched.
    pub group: &'static str,
    pub uv_min: [f64; 2],
    pub uv_max: [f64; 2],
    /// The rectangle's size on the head, along `u` and along `v`, so the words keep their shape.
    pub width_mm: f64,
    pub height_mm: f64,
}

/// A plate: a rounded rectangle `length` along `frame`'s `x` and `height` along its `y`, centred on
/// its origin, extruded along its `z` from 0 to `thickness`. It is two surfaces, the rim (its
/// sides and the underside at `z = 0`) and the face at `thickness`, whose UVs run along and up the
/// rectangle from `[0, 0]` to `[1, 1]` ([`Lettering`]'s rule), and the two close each other. A
/// caller sets the origin [`PLATE_SINK_MM`] inside the surface the plate sits on, with `z` out of
/// it. Every plate a head carries is built here: an iron's badge and toe plate (P15), a putter's
/// badge and sight line (P16).
pub(crate) fn plate_solid(
    length: f64,
    height: f64,
    thickness: f64,
    frame: &Transform,
) -> Result<(Surface, Surface), MeshError> {
    let radius = PLATE_CORNER_MM.min(height / 3.0);
    let mut points = Vec::new();
    for (sx, sy, start) in [
        (1.0, -1.0, -FRAC_PI_2),
        (1.0, 1.0, 0.0),
        (-1.0, 1.0, FRAC_PI_2),
        (-1.0, -1.0, PI),
    ] {
        let corner = P2::new(sx * (length / 2.0 - radius), sy * (height / 2.0 - radius));
        for i in 0..=PLATE_CORNER_POINTS {
            let (s, c) = (start + FRAC_PI_2 * i as f64 / PLATE_CORNER_POINTS as f64).sin_cos();
            points.push(corner + P2::new(c, s) * radius);
        }
    }
    let triangles = triangulate(&points)?;
    let cap = |z: f64, outward: bool| {
        Surface::from_triangles(
            points.iter().map(|p| V3::new(p.x, p.y, z)).collect(),
            points
                .iter()
                .map(|p| {
                    [
                        ((p.x + length / 2.0) / length).clamp(0.0, 1.0),
                        ((p.y + height / 2.0) / height).clamp(0.0, 1.0),
                    ]
                })
                .collect(),
            triangles
                .iter()
                .map(|&[a, b, c]| {
                    let t = [a as u32, b as u32, c as u32];
                    if outward {
                        t
                    } else {
                        [t[0], t[2], t[1]]
                    }
                })
                .collect(),
        )
    };
    let sides = extrude(&Outline::smooth(points.clone(), true), thickness, false)?;
    Ok((
        Surface::join([sides, cap(0.0, false)?]).transformed(frame),
        cap(thickness, true)?.transformed(frame),
    ))
}
