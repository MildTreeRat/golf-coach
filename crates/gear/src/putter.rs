//! Putters, drawn from the spec: a blade putter and a mallet, at the club's own loft, lie and
//! offset, with the neck that carries the shaft, a badge on the back and a sight line on top.
//! [M45 P16]
//!
//! # What is drawn
//!
//! A putter is drawn in the address frame (`shaft.rs`'s doc: the ground is `y = 0`, the shaft's
//! axis rises from the origin at the lie toward `+x`, the face looks along `+z`, and the toe is at
//! `-x` for a right-handed club), as these groups:
//!
//! - [`PutterHead::FACE`]: the hitting face, one flat rectangle from the heel's end to the toe's;
//! - [`PutterHead::BODY`]: the rest of the head, closed by a flat end at the heel and the toe. A
//!   **blade putter** is a thin face plate with a low flange behind it and a full-height bumper at
//!   each end, the cavity between them; a **mallet** is deep, with a crown falling from the top
//!   line to the back. Seen from above, the back's corners are rounded;
//! - [`PutterHead::HOSEL`]: the neck, a tube rising from inside the heel's top, jogging forward
//!   onto the shaft's axis above the head and running straight up it to [`Hosel::PUTTER`]'s top,
//!   where the shaft's tip sits. It is a solid of its own, sunk into the head as an iron's hosel is
//!   into its neck;
//! - [`PutterHead::BADGE`] and [`PutterHead::BADGE_LETTERING`]: a plate on a flat, upright part of
//!   the back (a blade's face plate behind its cavity, a mallet's back wall), for the badge's words
//!   ([`LetteringRole::Badge`]). A putter has no slot mark, so it has no second region;
//! - [`PutterHead::SIGHT_LINE`]: a thin plate on top, front to back at the face's centre (on a
//!   blade's flange, along a mallet's crown), for the golfer to aim by.
//!
//! [`PutterHead::drawn`] gives the face frame (C10) and the one lettering region (C4) with it.
//!
//! # The three numbers, read as an iron's are
//!
//! `iron.rs`'s doc defines them, and `tests/putter.rs` reads each back off the mesh as
//! `tests/iron.rs` does. **Loft** is the face's angle to the shaft in the plane square to the
//! leading edge, so the face's normal is `(0, sin L, cos L)`. **Lie** is the shaft's angle to the
//! sole line: the sole rests on one line heel to toe, [`CONTACT_MM`] behind the leading edge, and
//! rises in front of it and behind it, as a real putter's sole is cambered front to back. **Offset**
//! is how far the leading edge sits behind the neck's most forward point, which is on the shaft's
//! axis, so the leading edge is drawn the neck's radius, less the offset, ahead of the axis.
//!
//! **The neck is what lets a putter carry its offset with a straight shaft.** A real putter's
//! offset comes from a bent neck (a plumber's neck) or a bent shaft; the shaft here is straight
//! (P13), so the neck rises from behind the face, parallel to the axis, and jogs forward onto it
//! above the head on a cosine ease, gently enough that the tube never pinches ([`PutterHead`]'s
//! check refuses one that would). A putter has no bounce drawn: makers rarely publish one, and its
//! sole's front relief is this module's figure.
//!
//! # Where a value is unknown
//!
//! Loft and lie are P20's to fill from C21's table, as for every club. An unknown **offset** is
//! drawn at the shape's typical figure ([`PutterShape::typical_offset_mm`]) with no club-view line
//! and the drawer's row absent, as an iron's is.
//!
//! # What is not drawn
//!
//! The neck's jog is one smooth S, not a plumber's neck's two crisp bends, and a centre-shafted or
//! short-slant neck is drawn the same way. Every putter is heel-shafted. A mallet is one rounded
//! shape (no fang, wings or cut-outs), and a blade is an Anser-like shape, whatever the model.
//! A face insert, face milling and a sole's heel-to-toe camber are not drawn, and the grip is
//! P13's round one, though a putter's has a flat front (P13's finding 8).

use std::f64::consts::{FRAC_PI_2, PI};

use contracts::gear::HeadShape;
use serde::Serialize;

use crate::cache::{content_hash, ContentHash};
use crate::geom::{Transform, P2, V3};
use crate::head::{plate_solid, DrawnHead, FaceFrame, Lettering, LetteringRole, PLATE_SINK_MM};
use crate::iron::{
    lifted, placed, section_frame, IronHead, PLATE_LEAST_HEIGHT_MM, PLATE_MARGIN_MM,
};
use crate::mesh::{input, Mesh, MeshError};
use crate::shaft::Hosel;
use crate::surface::{cap, loft, sweep, Outline, Surface};

/// The loft a putter is drawn at, in degrees: the Rules of Golf hold a putter's to at most 10°,
/// and makers publish 1° to 5°. A negative loft is a misread value.
pub const PUTTER_LOFT_RANGE_DEG: (f64, f64) = (0.0, 10.0);

/// The lie a putter is drawn at, in degrees: the Rules hold a putter's shaft at least 10° from
/// upright, so 80° at most, and makers publish about 66° to 74°. Below 55° is a misread value.
pub const PUTTER_LIE_RANGE_DEG: (f64, f64) = (55.0, 80.0);

/// The offset a putter is drawn at, in millimetres: makers publish from onset (the face ahead of
/// the shaft) to about one and a half shafts' width. The neck's jog is sized for this range.
pub const PUTTER_OFFSET_RANGE_MM: (f64, f64) = (-6.0, 16.0);

/// The line the sole rests on, behind the leading edge, and the sole's rise from it to the leading
/// edge and to the back. A putter's sole is cambered front to back, so it rests on a line heel to
/// toe, which is what the lie is read off. Provisional, P16's.
pub const CONTACT_MM: f64 = 8.0;
const LEAD_RELIEF_DEG: f64 = 4.0;
const REAR_RELIEF_DEG: f64 = 2.0;

/// The neck: how far below the face's top edge its foot is sunk into the head, how far its foot
/// sits behind the face's top edge, how far the heel's end runs past it, how far its jog starts
/// above the face's top edge, and how far below the shaft's tip the jog ends. Provisional, P16's.
const NECK_SINK_MM: f64 = 6.0;
const NECK_GAP_MM: f64 = 2.0;
const NECK_HEEL_MM: f64 = 3.0;
const NECK_RISE_MM: f64 = 1.0;
const NECK_CLEAR_MM: f64 = 2.0;
/// Turns about the neck, a multiple of four so one point of every ring faces straight along `+z`
/// on the axis and the offset pin can read the neck's front off a vertex; and points along the jog.
const NECK_SEGMENTS: usize = 24;
const JOG_SAMPLES: usize = 16;

/// The plan's rounded corners are drawn in this many steps each, and the straight middle in this
/// many. A cavity's end wall drops from the bumper to the flange over [`WALL_MM`], a steep draft.
const CORNER_STEPS: usize = 8;
const MIDDLE_SECTIONS: usize = 8;
const WALL_MM: f64 = 1.0;
/// How near an evenly spaced section may come to a placed one before it is left out.
const STATION_GAP_MM: f64 = 1.0;

/// A blade's inner corner on its top, and a mallet's crown point, as a share of the way back
/// from the top line's back edge to the back. On a mallet it is a smooth point of a flat crown; on
/// a blade's bumper it becomes the cavity's inner corner.
const INNER_SHARE: f64 = 0.5;

/// The largest the badge is drawn (length, height) and how far it stands proud, and the sight
/// line's width, how far it stands proud, and a mallet's sight line's length along the crown.
/// Provisional, P16's.
const BADGE_MM: (f64, f64) = (30.0, 8.0);
const BADGE_RELIEF_MM: f64 = 0.3;
const SIGHT_LINE_WIDTH_MM: f64 = 1.2;
const SIGHT_LINE_RELIEF_MM: f64 = 0.1;
const MALLET_SIGHT_LINE_MM: f64 = 45.0;

/// Which putter head is drawn (D2's two): beside [`HeadShape`], with its wire names, which a test
/// pins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum PutterShape {
    #[serde(rename = "blade_putter")]
    Blade,
    #[serde(rename = "mallet_putter")]
    Mallet,
}

/// A putter's proportions (the module doc's *What is drawn*). Lengths in millimetres. P16's
/// estimates of an Anser-like blade and a mid-size mallet; nothing published gives them, and a
/// measured head or a finding's raw dimensions would revise them.
struct Proportions {
    /// Heel end to toe end.
    length_mm: f64,
    /// The face's height up its own slope.
    face_mm: f64,
    /// The top line's thickness, square to the face.
    top_line_mm: f64,
    /// Leading edge to the back, where the back is deepest, and the radius its two corners are
    /// rounded to, seen from above.
    depth_mm: f64,
    corner_mm: f64,
    /// A blade's flange height; a mallet's crown height at the back, where it is deepest.
    rear_mm: f64,
    /// A blade's full-height bumper at each end, with the cavity between; a mallet has none.
    bumper_mm: Option<f64>,
    /// What an unknown offset is drawn at.
    offset_mm: f64,
}

const BLADE: Proportions = Proportions {
    length_mm: 96.0,
    face_mm: 22.0,
    top_line_mm: 6.5,
    depth_mm: 28.0,
    corner_mm: 8.0,
    rear_mm: 9.0,
    bumper_mm: Some(20.0),
    offset_mm: 8.0,
};

const MALLET: Proportions = Proportions {
    length_mm: 104.0,
    face_mm: 22.0,
    top_line_mm: 6.0,
    depth_mm: 85.0,
    corner_mm: 35.0,
    rear_mm: 14.0,
    bumper_mm: None,
    offset_mm: 6.0,
};

// The two shapes keep their order and their parts their places, checked when the crate compiles,
// as `budget.rs` checks C19's figures: a mallet is deeper and longer than a blade, and only the
// blade has bumpers, whose length its rounded corners lie inside, so every corner section is
// full height. Each shape's back is lower than its face, and its shallowest section still runs
// behind the line its sole rests on.
const _: () = assert!(MALLET.depth_mm > 2.0 * BLADE.depth_mm);
const _: () = assert!(MALLET.length_mm > BLADE.length_mm);
const _: () = assert!(matches!(BLADE.bumper_mm, Some(bumper) if bumper > BLADE.corner_mm));
const _: () = assert!(MALLET.bumper_mm.is_none());
const _: () = assert!(BLADE.rear_mm < BLADE.face_mm && MALLET.rear_mm < MALLET.face_mm);
const _: () = assert!(BLADE.depth_mm - BLADE.corner_mm > CONTACT_MM);
const _: () = assert!(MALLET.depth_mm - MALLET.corner_mm > CONTACT_MM);

impl PutterShape {
    pub const ALL: [PutterShape; 2] = [PutterShape::Blade, PutterShape::Mallet];

    /// The putter shape a finding's head shape names, or `None` for a head this module does not
    /// draw. Every variant is named, so a new head shape has to be placed here before this
    /// compiles.
    pub fn from_head_shape(shape: HeadShape) -> Option<PutterShape> {
        match shape {
            HeadShape::BladePutter => Some(PutterShape::Blade),
            HeadShape::MalletPutter => Some(PutterShape::Mallet),
            HeadShape::Driver
            | HeadShape::Fairway
            | HeadShape::Hybrid
            | HeadShape::Blade
            | HeadShape::Cavity
            | HeadShape::PlayersCavity
            | HeadShape::GameImprovement
            | HeadShape::Wedge => None,
        }
    }

    pub fn head_shape(self) -> HeadShape {
        match self {
            PutterShape::Blade => HeadShape::BladePutter,
            PutterShape::Mallet => HeadShape::MalletPutter,
        }
    }

    /// The offset drawn when the spec gives none: P16's estimate of the shape's usual neck.
    pub fn typical_offset_mm(self) -> f64 {
        self.proportions().offset_mm
    }

    fn proportions(self) -> &'static Proportions {
        match self {
            PutterShape::Blade => &BLADE,
            PutterShape::Mallet => &MALLET,
        }
    }
}

/// A putter's head, from its shape and the spec's loft, lie and offset. One part
/// ([`PutterHead::PART`]) and one mesh with the groups the module doc lists. It takes the shaft at
/// [`Hosel::PUTTER`] ([`PutterHead::hosel`]).
///
/// The fields are what the mesh is built from, so they are what [`PutterHead::content_hash`]
/// hashes; colours, the finish and the badge's words are materials, applied when it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct PutterHead {
    pub shape: PutterShape,
    /// `ClubSpec.loft_deg`, or P20's typical value when that is unknown.
    pub loft_deg: f64,
    /// `ClubSpec.lie_deg`, on the same terms.
    pub lie_deg: f64,
    /// `ClubSpec.offset_mm`. `None` draws the shape's typical offset.
    pub offset_mm: Option<f64>,
}

impl PutterHead {
    /// The part's name in the cache key (`cache.rs`).
    pub const PART: &'static str = "putter-head";
    /// The face's group, drawn in [`IronHead::FACE_MATERIAL`]; every group name and material
    /// here is the iron's where the iron has one, so P29 draws both alike.
    pub const FACE: &'static str = IronHead::FACE;
    /// The rest of the head, drawn in [`IronHead::HEAD_MATERIAL`].
    pub const BODY: &'static str = IronHead::BODY;
    /// The neck, drawn in [`IronHead::HEAD_MATERIAL`].
    pub const HOSEL: &'static str = IronHead::HOSEL;
    /// The badge's rim, and its outer face, the lettering region ([`LetteringRole::Badge`]), both
    /// drawn in [`IronHead::BADGE_MATERIAL`].
    pub const BADGE: &'static str = IronHead::BADGE;
    pub const BADGE_LETTERING: &'static str = IronHead::BADGE_LETTERING;
    /// The sight line, drawn in [`PutterHead::SIGHT_LINE_MATERIAL`].
    pub const SIGHT_LINE: &'static str = "sight-line";
    /// A sight line is painted or inlaid in a colour of its own (white on a dark head, black on a
    /// bright one), so it has a material P29 can draw apart from the head.
    pub const SIGHT_LINE_MATERIAL: &'static str = "sight_line";

    /// The shaft's fit at this head: a putter's neck, whose top and diameter this head draws.
    pub const fn hosel(&self) -> Hosel {
        Hosel::PUTTER
    }

    /// The offset drawn: the spec's, or the shape's typical one.
    pub fn drawn_offset_mm(&self) -> f64 {
        self.offset_mm
            .unwrap_or_else(|| self.shape.typical_offset_mm())
    }

    /// The cache key for this head's mesh.
    pub fn content_hash(&self) -> Result<ContentHash, serde_json::Error> {
        content_hash(Self::PART, self)
    }

    /// The mesh in the address frame: [`PutterHead::drawn`]'s, with its face frame and lettering
    /// region left out.
    pub fn mesh(&self) -> Result<Mesh, MeshError> {
        Ok(self.drawn()?.mesh)
    }

    /// The mesh, its face frame and its lettering region, from one build. Refused: a loft, lie or
    /// offset that is not finite or lies outside its range ([`PUTTER_LOFT_RANGE_DEG`],
    /// [`PUTTER_LIE_RANGE_DEG`], [`PUTTER_OFFSET_RANGE_MM`]).
    pub fn drawn(&self) -> Result<DrawnHead, MeshError> {
        self.check()?;
        let head = Head::new(self)?;
        let sections = head.sections();
        let mut mesh = Mesh::new();
        mesh.push(Self::FACE, IronHead::FACE_MATERIAL, &head.face(&sections)?)?;
        mesh.push(Self::BODY, IronHead::HEAD_MATERIAL, &head.body(&sections)?)?;
        mesh.push(Self::HOSEL, IronHead::HEAD_MATERIAL, &head.neck()?)?;
        let mut lettering = Vec::new();
        if let Some((rim, face, region)) = head.badge()? {
            mesh.push(Self::BADGE, IronHead::BADGE_MATERIAL, &rim)?;
            mesh.push(Self::BADGE_LETTERING, IronHead::BADGE_MATERIAL, &face)?;
            lettering.push(region);
        }
        mesh.push(
            Self::SIGHT_LINE,
            Self::SIGHT_LINE_MATERIAL,
            &head.sight_line()?,
        )?;
        Ok(DrawnHead {
            mesh,
            face: head.face_frame()?,
            lettering,
        })
    }

    fn check(&self) -> Result<(), MeshError> {
        let within = |v: f64, (lo, hi): (f64, f64)| v.is_finite() && (lo..=hi).contains(&v);
        let refuse = |what: &str, v: f64, (lo, hi): (f64, f64), unit: &str| {
            Err(input(format!(
                "{what} of {v}{unit}: a putter is drawn from {lo}{unit} to {hi}{unit}"
            )))
        };
        if !within(self.loft_deg, PUTTER_LOFT_RANGE_DEG) {
            return refuse("a loft", self.loft_deg, PUTTER_LOFT_RANGE_DEG, "°");
        }
        if !within(self.lie_deg, PUTTER_LIE_RANGE_DEG) {
            return refuse("a lie", self.lie_deg, PUTTER_LIE_RANGE_DEG, "°");
        }
        if !within(self.drawn_offset_mm(), PUTTER_OFFSET_RANGE_MM) {
            return refuse(
                "an offset",
                self.drawn_offset_mm(),
                PUTTER_OFFSET_RANGE_MM,
                " mm",
            );
        }
        Ok(())
    }
}

/// The points of a section, by index: the leading edge, the face's top edge, the top line's back
/// edge, the inner point (a blade's cavity corner, a mallet's crown point), the back's top, the
/// sole's trailing edge and the line the sole rests on. Counter-clockwise in the section's
/// `(s, h)` plane, as `iron.rs`'s sections are.
const LE: usize = 0;
const TF: usize = 1;
const SECTION_POINTS: usize = 7;

/// The head worked out in a section's plane, `(s, h)`: `s` forward along the world's `z` and `h`
/// up its `y`, placed at its `x` by `iron.rs`'s `section_frame`, heel to toe.
struct Head {
    shape: &'static Proportions,
    lie_deg: f64,
    leading: P2,
    up: P2,
    out: P2,
    /// The face's top edge and the top line's back edge.
    top_front: P2,
    top_back: P2,
    contact: P2,
    /// The heel's end and the toe's, heel to toe along `-x`.
    heel_x: f64,
    toe_x: f64,
    /// The neck's foot sits this far along `z` from the shaft's axis: behind it, or on it.
    jog_mm: f64,
}

impl Head {
    fn new(head: &PutterHead) -> Result<Head, MeshError> {
        let shape = head.shape.proportions();
        let (sin_l, cos_l) = head.loft_deg.to_radians().sin_cos();
        let (sin_lie, cos_lie) = head.lie_deg.to_radians().sin_cos();
        let up = P2::new(-sin_l, cos_l);
        let out = P2::new(cos_l, sin_l);
        let radius = Hosel::PUTTER.outer_diameter_mm / 2.0;
        let front = radius - head.drawn_offset_mm();
        let leading = P2::new(front, CONTACT_MM * LEAD_RELIEF_DEG.to_radians().tan());
        let top_front = leading + up * shape.face_mm;
        let top_back = top_front - out * shape.top_line_mm;
        // The neck's foot is in the heel's top, a gap behind the face's top edge, and the heel's
        // end runs past the axis where it meets the top by the neck's radius and a margin. With
        // onset the face is ahead of the neck already, and the foot stays on the axis: a foot
        // jogged forward would put the neck's front ahead of the axis, where offset is read.
        let heel_x = top_front.y * cos_lie / sin_lie + radius + NECK_HEEL_MM;
        let built = Head {
            shape,
            lie_deg: head.lie_deg,
            leading,
            up,
            out,
            top_front,
            top_back,
            contact: P2::new(front - CONTACT_MM, 0.0),
            heel_x,
            toe_x: heel_x - shape.length_mm,
            jog_mm: (top_front.x - NECK_GAP_MM - radius).min(0.0),
        };
        // The jog eases on a half cosine, whose tightest bend is at its ends: a radius of
        // `2 L² / (π² |jog|)` over a jog `L` long. Under the neck's radius the tube would pinch.
        let length = built.jog_end() - built.jog_start();
        let bend = 2.0 * length * length / (PI * PI * built.jog_mm.abs().max(1e-9));
        if !(length > 0.0 && bend >= radius) {
            return Err(input(format!(
                "a neck that jogs {:.1} mm over {length:.1} mm, which bends tighter than its \
                 {radius} mm radius",
                built.jog_mm
            )));
        }
        // The foot must be inside the head: behind the face, in front of the back, and under the
        // top line's back edge, where a mallet's crown and a blade's bumper begin.
        let foot_back = built.jog_mm - radius;
        let rear = front - built.depth(built.heel_x - NECK_HEEL_MM);
        if foot_back <= rear || shape.rear_mm >= top_back.y {
            return Err(input(format!(
                "a neck's foot {:.1} mm behind the axis in a head whose back is {:.1} mm behind it",
                -foot_back, -rear
            )));
        }
        Ok(built)
    }

    /// How far the back is behind the leading edge at `x`: the full depth, less the rounding of
    /// the back's two corners seen from above.
    fn depth(&self, x: f64) -> f64 {
        let shape = self.shape;
        let from_end = (self.heel_x - x).min(x - self.toe_x).max(0.0);
        let rho = shape.corner_mm;
        if from_end >= rho {
            shape.depth_mm
        } else {
            let k = rho - from_end;
            shape.depth_mm - rho + (rho * rho - k * k).sqrt()
        }
    }

    /// Where a blade's cavity runs, heel to toe (its walls' cavity sides): `None` for a mallet.
    fn cavity(&self) -> Option<(f64, f64)> {
        let bumper = self.shape.bumper_mm?;
        Some((
            self.heel_x - bumper - WALL_MM,
            self.toe_x + bumper + WALL_MM,
        ))
    }

    /// A mallet's crown at `s`: a plane falling from the top line's back edge to the shape's rear
    /// height at the full depth.
    fn crown(&self, s: f64) -> f64 {
        let deepest = self.leading.x - self.shape.depth_mm;
        let fall = (self.top_back.y - self.shape.rear_mm) / (self.top_back.x - deepest);
        self.top_back.y - (self.top_back.x - s) * fall
    }

    /// The section at `x`, inside a blade's cavity when `cavity` (the [`LE`] doc lists its points).
    fn section(&self, x: f64, cavity: bool) -> Vec<P2> {
        let shape = self.shape;
        let rear = self.leading.x - self.depth(x);
        let inner_s = self.top_back.x + (rear - self.top_back.x) * INNER_SHARE;
        let (inner, back_top) = match shape.bumper_mm {
            Some(_) if cavity => (
                P2::new(self.top_back.x, shape.rear_mm),
                P2::new(rear, shape.rear_mm),
            ),
            Some(_) => (
                P2::new(inner_s, self.top_back.y),
                P2::new(rear, self.top_back.y),
            ),
            None => (
                P2::new(inner_s, self.crown(inner_s)),
                P2::new(rear, self.crown(rear)),
            ),
        };
        let trailing = P2::new(
            rear,
            (self.contact.x - rear) * REAR_RELIEF_DEG.to_radians().tan(),
        );
        let points: [P2; SECTION_POINTS] = [
            self.leading,
            self.top_front,
            self.top_back,
            inner,
            back_top,
            trailing,
            self.contact,
        ];
        points.to_vec()
    }

    /// Every section heel to toe, each with its `x`: the two ends, the rounded corners, a blade's
    /// cavity walls (the bumper's side, then the cavity's, [`WALL_MM`] apart), and the middle cut
    /// evenly, an even station nearer a placed one than [`STATION_GAP_MM`] left out.
    fn sections(&self) -> Vec<(f64, Vec<P2>)> {
        let rho = self.shape.corner_mm;
        let mut placed_x = vec![self.heel_x, self.toe_x];
        for i in 1..=CORNER_STEPS {
            let from_end = rho * (1.0 - (FRAC_PI_2 * i as f64 / CORNER_STEPS as f64).cos());
            placed_x.push(self.heel_x - from_end);
            placed_x.push(self.toe_x + from_end);
        }
        if let (Some(bumper), Some((heel_wall, toe_wall))) = (self.shape.bumper_mm, self.cavity()) {
            placed_x.extend([
                self.heel_x - bumper,
                heel_wall,
                toe_wall,
                self.toe_x + bumper,
            ]);
        }
        let mut stations = placed_x.clone();
        let (from, to) = (self.heel_x - rho, self.toe_x + rho);
        for i in 1..MIDDLE_SECTIONS {
            let x = from + (to - from) * i as f64 / MIDDLE_SECTIONS as f64;
            if placed_x.iter().all(|p| (p - x).abs() >= STATION_GAP_MM) {
                stations.push(x);
            }
        }
        stations.sort_by(|p, q| q.total_cmp(p));
        stations.dedup();
        let cavity = self.cavity();
        stations
            .into_iter()
            .map(|x| {
                let inside = cavity.is_some_and(|(heel, toe)| x <= heel && x >= toe);
                (x, self.section(x, inside))
            })
            .collect()
    }

    /// The face: each section's leading edge and top edge, joined section to section. Its UVs are
    /// the face frame's millimetres, scaled ([`FaceFrame`]'s doc): `u` toe to heel, `v` up.
    fn face(&self, sections: &[(f64, Vec<P2>)]) -> Result<Surface, MeshError> {
        let mut positions = Vec::with_capacity(2 * sections.len());
        let mut uvs = Vec::with_capacity(positions.capacity());
        for (x, points) in sections {
            let at = section_frame(*x)?;
            let u = (x - self.toe_x) / (self.heel_x - self.toe_x);
            for (k, v) in [(LE, 0.0), (TF, 1.0)] {
                positions.push(at.point(points[k].lifted()));
                uvs.push([u.clamp(0.0, 1.0), v]);
            }
        }
        let triangles = (0..sections.len() as u32 - 1)
            .flat_map(|row| {
                let a = 2 * row;
                [[a, a + 1, a + 3], [a, a + 3, a + 2]]
            })
            .collect();
        Surface::from_triangles(positions, uvs, triangles)
    }

    /// The body: every section's run from the face's top edge round the back and under the sole
    /// to the leading edge, lofted heel to toe, and a flat end at the heel and the toe.
    fn body(&self, sections: &[(f64, Vec<P2>)]) -> Result<Surface, MeshError> {
        // The run's corners: the top line's back edge, a blade's inner corner, the back's top and
        // the trailing edge. A mallet's crown point is smooth, and the contact line is not a
        // crease, so the sole shades as one curve.
        let creases = match self.shape.bumper_mm {
            Some(_) => vec![1, 2, 3, 4],
            None => vec![1, 3, 4],
        };
        let skin = loft(
            &placed(sections, |s| {
                let mut run = s[TF..].to_vec();
                run.push(s[LE]);
                Outline::with_creases(run, false, creases.clone())
            })?,
            false,
        )?;
        let (last, first) = (sections.len() - 1, 0);
        let mut parts = vec![skin];
        for (index, far) in [(first, false), (last, true)] {
            let (x, points) = &sections[index];
            parts.push(cap(
                &Outline::sharp(points.clone(), true),
                &section_frame(*x)?,
                far,
            )?);
        }
        Ok(Surface::join(parts))
    }

    /// The neck's path along the shaft's axis, by distance up it: where the jog starts, just above
    /// the face's top edge, and where it ends, [`NECK_CLEAR_MM`] below the shaft's tip.
    fn jog_start(&self) -> f64 {
        (self.top_front.y + NECK_RISE_MM) / self.lie_deg.to_radians().sin()
    }

    fn jog_end(&self) -> f64 {
        Hosel::PUTTER.top_mm - Hosel::PUTTER.bore_mm - NECK_CLEAR_MM
    }

    /// The neck: a round tube swept from its foot, sunk [`NECK_SINK_MM`] into the heel's top and
    /// [`Head::jog_mm`] off the axis, up parallel to the axis, across onto it on a half cosine,
    /// and straight up it to [`Hosel::PUTTER`]'s top, closed flat at both ends. A ring at the
    /// shaft's tip, above the jog, makes the top a true tube: a sweep turns each ring to the mean
    /// of the steps either side of it, so the jog's last ring leans, and this one does not.
    fn neck(&self) -> Result<Surface, MeshError> {
        let radius = Hosel::PUTTER.outer_diameter_mm / 2.0;
        let (sin_lie, cos_lie) = self.lie_deg.to_radians().sin_cos();
        let axis = V3::new(cos_lie, sin_lie, 0.0);
        let along = |a: f64, jog: f64| axis * a + V3::Z * jog;
        let (start, end) = (self.jog_start(), self.jog_end());
        let mut path = vec![
            along((self.top_front.y - NECK_SINK_MM) / sin_lie, self.jog_mm),
            along(start, self.jog_mm),
        ];
        for i in 1..=JOG_SAMPLES {
            let t = i as f64 / JOG_SAMPLES as f64;
            let jog = if i == JOG_SAMPLES {
                0.0
            } else {
                self.jog_mm * (1.0 + (PI * t).cos()) / 2.0
            };
            path.push(along(start + (end - start) * t, jog));
        }
        path.push(along(Hosel::PUTTER.top_mm - Hosel::PUTTER.bore_mm, 0.0));
        path.push(along(Hosel::PUTTER.top_mm, 0.0));
        let ring: Vec<P2> = (0..NECK_SEGMENTS)
            .map(|j| {
                let (s, c) = (std::f64::consts::TAU * j as f64 / NECK_SEGMENTS as f64).sin_cos();
                P2::new(radius * c, radius * s)
            })
            .collect();
        sweep(
            &Outline::smooth(ring, true),
            &path,
            &vec![1.0; path.len()],
            V3::Z,
            true,
        )
    }

    /// C10's face frame: centred heel to toe and halfway up the face, `x` toe to heel, `y` up the
    /// face and `z` out of it, with the face's UV box from the toe's end to the heel's and from the
    /// leading edge to the top edge.
    fn face_frame(&self) -> Result<FaceFrame, MeshError> {
        let x = (self.heel_x + self.toe_x) / 2.0;
        let q = self.shape.face_mm / 2.0;
        FaceFrame::new(
            section_frame(x)?.point((self.leading + self.up * q).lifted()),
            V3::X,
            lifted(self.up),
            lifted(self.out),
            [self.toe_x - x, -q],
            [self.heel_x - self.toe_x, self.shape.face_mm],
        )
        .ok_or_else(|| input("the face frame is not square"))
    }

    /// The badge: on a blade, the face plate's back above the flange, centred in the cavity; on a
    /// mallet, the back wall where the back is deepest, centred between the rounded corners. Each
    /// is upright and flat, and the badge reads heel to toe from behind, as an iron's does. As
    /// large as the flat allows inside a margin, up to [`BADGE_MM`], and left out with no room.
    fn badge(&self) -> Result<Option<(Surface, Surface, Lettering)>, MeshError> {
        let shape = self.shape;
        let deepest = self.leading.x - shape.depth_mm;
        let ((toe, heel), (low, high), wall_s) = match self.cavity() {
            Some(span) => (
                (span.1, span.0),
                (shape.rear_mm, self.top_back.y),
                self.top_back.x,
            ),
            None => (
                (self.toe_x + shape.corner_mm, self.heel_x - shape.corner_mm),
                (
                    (self.contact.x - deepest) * REAR_RELIEF_DEG.to_radians().tan(),
                    self.crown(deepest),
                ),
                deepest,
            ),
        };
        let length = BADGE_MM.0.min(heel - toe - 2.0 * PLATE_MARGIN_MM);
        let height = BADGE_MM.1.min(high - low - 2.0 * PLATE_MARGIN_MM);
        if height < PLATE_LEAST_HEIGHT_MM || length < height {
            return Ok(None);
        }
        let frame = Transform::frame(
            -V3::X,
            V3::Y,
            -V3::Z,
            V3::new(
                (toe + heel) / 2.0,
                (low + high) / 2.0,
                wall_s + PLATE_SINK_MM,
            ),
        )
        .ok_or_else(|| input("the badge's frame is not square"))?;
        let (rim, face) = plate_solid(length, height, PLATE_SINK_MM + BADGE_RELIEF_MM, &frame)?;
        Ok(Some((
            rim,
            face,
            Lettering {
                role: LetteringRole::Badge,
                group: PutterHead::BADGE_LETTERING,
                uv_min: [0.0, 0.0],
                uv_max: [1.0, 1.0],
                width_mm: length,
                height_mm: height,
            },
        )))
    }

    /// The sight line, at the face's centre heel to toe: on a blade, along the flange's top from
    /// the face plate to the back; on a mallet, back along the crown from behind the top line.
    fn sight_line(&self) -> Result<Surface, MeshError> {
        let shape = self.shape;
        let x = (self.heel_x + self.toe_x) / 2.0;
        let deepest = self.leading.x - shape.depth_mm;
        let (from, to) = match shape.bumper_mm {
            Some(_) => (
                P2::new(self.top_back.x, shape.rear_mm),
                P2::new(deepest, shape.rear_mm),
            ),
            None => {
                let start = self.top_back.x - PLATE_MARGIN_MM;
                let end = start - MALLET_SIGHT_LINE_MM;
                (
                    P2::new(start, self.crown(start)),
                    P2::new(end, self.crown(end)),
                )
            }
        };
        let back = lifted(to - from)
            .normalized()
            .ok_or_else(|| input("a sight line of no length"))?;
        let length = (to - from).dot(to - from).sqrt() - 2.0 * PLATE_MARGIN_MM;
        let middle = (from + to) * 0.5;
        // Along the line toward the back, across it toward the toe, and out of the surface it
        // sits on, which is up.
        let out = back.cross(-V3::X);
        let frame = Transform::frame(
            back,
            -V3::X,
            out,
            section_frame(x)?.point(middle.lifted()) - out * PLATE_SINK_MM,
        )
        .ok_or_else(|| input("the sight line's frame is not square"))?;
        let (rim, face) = plate_solid(
            length,
            SIGHT_LINE_WIDTH_MM,
            PLATE_SINK_MM + SIGHT_LINE_RELIEF_MM,
            &frame,
        )?;
        Ok(Surface::join([rim, face]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_is_counter_clockwise_and_rests_on_its_contact_point_alone() {
        for shape in PutterShape::ALL {
            let head = Head::new(&PutterHead {
                shape,
                loft_deg: 3.0,
                lie_deg: 70.0,
                offset_mm: None,
            })
            .unwrap();
            for (x, section) in head.sections() {
                assert_eq!(section.len(), SECTION_POINTS);
                let area: f64 = (0..SECTION_POINTS)
                    .map(|i| {
                        let (p, q) = (section[i], section[(i + 1) % SECTION_POINTS]);
                        p.x * q.y - q.x * p.y
                    })
                    .sum();
                assert!(area > 0.0, "{shape:?} at {x}");
                let resting: Vec<&P2> = section.iter().filter(|p| p.y <= 0.0).collect();
                assert_eq!(resting, [&head.contact], "{shape:?} at {x}");
            }
        }
    }
}
