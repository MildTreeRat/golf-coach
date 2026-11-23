//! What a head gives with its mesh: the face frame a strike is placed in (C10) and the regions its
//! lettering is drawn into (C4). Every head shape returns them, so P16's wedges and putters and
//! P17's woods give the same three things the irons do. [M45 P15]
//!
//! **They are built with the mesh, never after it.** [`DrawnHead`] holds the mesh, its frame and its
//! regions from one build, so a frame cannot sit on a face the mesh no longer has and a region
//! cannot name a group the mesh lost. A head's `mesh()` is the same build with the other two
//! dropped.

use crate::geom::{Transform, V3};
use crate::mesh::Mesh;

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
    /// The group's name in the mesh: one flat face of its own.
    pub group: &'static str,
    pub uv_min: [f64; 2],
    pub uv_max: [f64; 2],
    /// The rectangle's size on the head, along `u` and along `v`, so the words keep their shape.
    pub width_mm: f64,
    pub height_mm: f64,
}
