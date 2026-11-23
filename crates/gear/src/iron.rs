//! Iron heads, drawn from the spec: blade, players cavity, cavity and game improvement, at the
//! club's loft, lie, offset and bounce. [M45 P14]
//!
//! # What is drawn
//!
//! A head is three groups in the address frame (`shaft.rs`'s doc: the ground is `y = 0`, the
//! shaft's axis rises from the origin at the lie toward `+x`, the face looks along `+z`, and the toe
//! is at `-x` for a right-handed club):
//!
//! - [`IronHead::FACE`]: the hitting face, one flat plane from the heel to the toe's tip;
//! - [`IronHead::BODY`]: the rest of the blade (the top line, the back, the sole and the toe's
//!   rounding) and the neck that carries the heel up into the hosel. The face and the body are one
//!   closed solid between them;
//! - [`IronHead::HOSEL`]: a tapered tube on the shaft's axis, closed at both ends, whose top is
//!   [`Hosel::IRON`]'s, where the ferrule's foot sits. It is a solid of its own and overlaps the
//!   neck, as P13's parts overlap, so its foot needs no blending into the heel.
//!
//! # The four numbers, and how each is read back off the mesh
//!
//! **The face is square**: its leading edge runs heel to toe along the ground (`x`), and the face is
//! tilted back about it. So the blade is a [`loft`] of sections in planes of constant `x`, heel to
//! toe, and every section's face is the same line in its plane, which makes the face one plane.
//!
//! - **Loft** is the face's angle to the shaft, in the plane square to the leading edge. With the
//!   sole at its lie, the shaft's axis seen along the leading edge stands upright, so the face is
//!   tilted back from upright by the loft and its normal is `(0, sin L, cos L)`. That is a loft and
//!   lie machine's reading: the face squared, the sole at its lie, the face's angle to the shaft read
//!   from the toe. The rejected reading tilted the face back in the shaft's own frame, which puts the
//!   leading edge square to the shaft rather than along the ground, a head sitting toe down.
//! - **Lie** is the shaft's angle to the sole line: the line along which the sole rests on the
//!   ground, which is straight heel to toe until the toe rounds up.
//! - **Offset** is how far the leading edge sits behind the hosel's most forward point, along the
//!   target line. The hosel's widest ring is [`HOSEL_BASE_DIAMETER_MM`] across, so the leading edge
//!   is drawn half that, less the offset, in front of the shaft's axis (the face progression).
//! - **Bounce** is the angle between the ground and the line from the leading edge to the sole's
//!   lowest point. The sole is two flats square to the leading edge: one from the leading edge down
//!   to the line it rests on at the bounce angle, and one rising behind it to the trailing edge
//!   ([`TRAIL_RELIEF_DEG`]).
//!
//! `tests/iron.rs` measures each of the four off the mesh, never from these numbers.
//!
//! # The shapes
//!
//! The four [`IronShape`]s differ in proportion: the face's length and height, the top line, the
//! sole's width and how the back runs from the top line down to the sole (a blade's muscle, a
//! cavity's flange). The figures are this phase's estimates of a typical 7 iron of each kind;
//! nothing published gives them, and a measured head or a finding's raw dimensions would revise
//! them. Every slot of a set is drawn at the same proportions and its own loft, lie, offset and
//! bounce. **No cavity is cut yet**: a cavity's recess and its badge are P15's, so P14's cavity
//! heads have a solid back of the cavity's outer shape.
//!
//! # Where a value is unknown
//!
//! Loft and lie are always known here: P20 fills an unknown one from C21's typical table and the
//! club view says so. An unknown **offset or bounce** is drawn at the shape's own typical figure
//! ([`IronShape::typical_offset_mm`], [`IronShape::typical_bounce_deg`]), as P13 draws an unknown
//! shaft material as a plain taper: C21's table holds only loft, lie and length, so there is no
//! club-view line for these two, and the drawer's row stays absent (rule 6).

use std::f64::consts::{FRAC_PI_2, PI};

use contracts::gear::HeadShape;
use serde::Serialize;

use crate::cache::{content_hash, ContentHash};
use crate::geom::{Transform, P2, V3};
use crate::mesh::{input, Mesh, MeshError};
use crate::shaft::{address_frame, Hosel};
use crate::surface::{lathe, loft, Outline, Surface};

const MM_PER_IN: f64 = 25.4;

/// The loft an iron head is drawn at, in degrees. Irons are made from about 16° (a 2 iron) to about
/// 50° (a gap wedge), and the margin allows a driving iron and a set's wedges. Past 65° a thin
/// blade's sole cannot reach behind its top line, so the section would turn inside out.
pub const LOFT_RANGE_DEG: (f64, f64) = (5.0, 65.0);

/// The lie an iron head is drawn at, in degrees: irons are made from about 56° to 66°, and this
/// refuses only a misread value. Below 40° the hosel's foot would reach under the ground.
pub const LIE_RANGE_DEG: (f64, f64) = (40.0, 80.0);

/// The offset an iron head is drawn at, in millimetres. Irons publish from 0 to about 7 mm, and a
/// negative offset (the leading edge ahead of the hosel) is onset. Past this a value is misread.
pub const OFFSET_RANGE_MM: (f64, f64) = (-10.0, 15.0);

/// The bounce an iron head is drawn at, in degrees: irons publish from about 1° to 8°, a set's
/// wedges to about 14°. A negative bounce would put the leading edge under the ground.
pub const BOUNCE_RANGE_DEG: (f64, f64) = (0.0, 20.0);

/// The hosel's widest ring, at its foot: 0.600 in across, a typical iron's hosel just above where
/// it meets the heel. **This is what offset is measured from**, so a change to it moves every
/// leading edge with it. Provisional, this phase's.
pub const HOSEL_BASE_DIAMETER_MM: f64 = 0.600 * MM_PER_IN;

/// How far up the shaft's axis the hosel's widest ring is. Below it the hosel closes in a cone
/// buried in the neck. Provisional, this phase's.
const HOSEL_BASE_MM: f64 = 18.0;

/// Turns about the axis for the hosel. Even, so that one turn faces straight along `+z` and the
/// hosel's most forward point is a vertex the offset pin can read.
const HOSEL_SEGMENTS: usize = 24;

/// The neck: how far up the shaft's axis it closes (inside the hosel, above its widest ring), and
/// its length heel to toe. The face's heel edge is that length toeward of where it closes, so a
/// flatter lie, whose axis leans further toward the heel, puts the face a little further from the
/// ground point. Provisional, this phase's.
const NECK_POLE_MM: f64 = 24.0;
const NECK_MM: f64 = 12.0;

/// The sole's lowest line is this share of its width back from the leading edge, so the front
/// flat (at the bounce) is the longer. The trailing flat rises from it at [`TRAIL_RELIEF_DEG`]
/// above the ground, so a sole rests on one line and never on its trailing edge. Both
/// provisional, this phase's.
const CONTACT_SHARE: f64 = 0.55;
pub const TRAIL_RELIEF_DEG: f64 = 10.0;

/// The toe's tip is on the face, this share of the toe's height up from the leading edge. The toe
/// rounds to it from below and above, over its own length ([`Proportions::toe_round_mm`]), so its
/// lower corner is the tighter, as a real toe's is.
const TOE_TIP_SHARE: f64 = 0.42;

/// How finely the blade is drawn: sections across the face's straight run, round the toe and along
/// the neck, and points down the back between the top line and the sole. The face is flat and the
/// sole straight, so the straight run needs few; the toe and the neck curve, so they take more.
const FLAT_SECTIONS: usize = 8;
const TOE_SECTIONS: usize = 16;
const NECK_SECTIONS: usize = 12;
const BACK_POINTS: usize = 14;

/// Which iron head is drawn (D2's four): a closed set beside [`HeadShape`], because only these four
/// are drawn by this module. Its wire names are `HeadShape`'s, which a test pins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IronShape {
    Blade,
    PlayersCavity,
    Cavity,
    GameImprovement,
}

/// How a shape's back runs from the top line down to the sole.
#[derive(Clone, Copy, Debug)]
enum Back {
    /// A blade's muscle: the plate thickens low on the back in an S, easing in and out.
    Muscle,
    /// A cavity's flange: the back steps out sharply below the plate and eases into the sole.
    Flange,
}

impl Back {
    /// How far the back has gone from the plate's depth to the sole's, at `phi` of the way from
    /// the top line (0) to the sole's trailing edge (1), for a shape whose plate runs `plate` of it.
    fn depth(self, phi: f64, plate: f64) -> f64 {
        let u = ((phi - plate) / (1.0 - plate)).clamp(0.0, 1.0);
        match self {
            Back::Muscle => (1.0 - (PI * u).cos()) / 2.0,
            Back::Flange => 1.0 - (1.0 - u).powi(3),
        }
    }
}

/// A shape's proportions, for a 7 iron (the module doc's *The shapes*). Lengths in millimetres.
#[derive(Clone, Copy, Debug)]
struct Proportions {
    /// The face's length heel to toe, from its heel edge to the toe's tip.
    face_length_mm: f64,
    /// How much of that the toe's rounding takes.
    toe_round_mm: f64,
    /// The face's height up its own slope, at its heel edge and where the toe starts to round.
    /// The top line rises between the two.
    heel_slant_mm: f64,
    toe_slant_mm: f64,
    /// The top line's thickness, square to the face.
    top_line_mm: f64,
    /// The sole's width along the ground, leading edge to trailing edge.
    sole_mm: f64,
    /// The share of the back, from the top line down, that is a plate as thick as the top line.
    plate_share: f64,
    back: Back,
    /// What an unknown offset and bounce are drawn at.
    offset_mm: f64,
    bounce_deg: f64,
}

const BLADE: Proportions = Proportions {
    face_length_mm: 70.0,
    toe_round_mm: 21.0,
    heel_slant_mm: 38.0,
    toe_slant_mm: 50.0,
    top_line_mm: 4.5,
    sole_mm: 17.0,
    plate_share: 0.5,
    back: Back::Muscle,
    offset_mm: 2.5,
    bounce_deg: 4.0,
};

const PLAYERS_CAVITY: Proportions = Proportions {
    face_length_mm: 72.0,
    toe_round_mm: 22.0,
    heel_slant_mm: 39.0,
    toe_slant_mm: 52.0,
    top_line_mm: 5.5,
    sole_mm: 19.0,
    plate_share: 0.45,
    back: Back::Flange,
    offset_mm: 3.0,
    bounce_deg: 4.0,
};

const CAVITY: Proportions = Proportions {
    face_length_mm: 75.0,
    toe_round_mm: 23.0,
    heel_slant_mm: 40.0,
    toe_slant_mm: 54.0,
    top_line_mm: 6.5,
    sole_mm: 22.0,
    plate_share: 0.4,
    back: Back::Flange,
    offset_mm: 4.0,
    bounce_deg: 5.0,
};

const GAME_IMPROVEMENT: Proportions = Proportions {
    face_length_mm: 79.0,
    toe_round_mm: 24.0,
    heel_slant_mm: 42.0,
    toe_slant_mm: 57.0,
    top_line_mm: 8.0,
    sole_mm: 26.0,
    plate_share: 0.35,
    back: Back::Flange,
    offset_mm: 5.5,
    bounce_deg: 6.0,
};

impl IronShape {
    /// Smallest to largest.
    pub const ALL: [IronShape; 4] = [
        IronShape::Blade,
        IronShape::PlayersCavity,
        IronShape::Cavity,
        IronShape::GameImprovement,
    ];

    /// The iron shape a finding's head shape names, or `None` for a head this module does not draw
    /// (a wood, a wedge, a putter: P16 and P17). Every variant is named, so a new head shape has to
    /// be placed here before this compiles.
    pub fn from_head_shape(shape: HeadShape) -> Option<IronShape> {
        match shape {
            HeadShape::Blade => Some(IronShape::Blade),
            HeadShape::PlayersCavity => Some(IronShape::PlayersCavity),
            HeadShape::Cavity => Some(IronShape::Cavity),
            HeadShape::GameImprovement => Some(IronShape::GameImprovement),
            HeadShape::Driver
            | HeadShape::Fairway
            | HeadShape::Hybrid
            | HeadShape::Wedge
            | HeadShape::BladePutter
            | HeadShape::MalletPutter => None,
        }
    }

    pub fn head_shape(self) -> HeadShape {
        match self {
            IronShape::Blade => HeadShape::Blade,
            IronShape::PlayersCavity => HeadShape::PlayersCavity,
            IronShape::Cavity => HeadShape::Cavity,
            IronShape::GameImprovement => HeadShape::GameImprovement,
        }
    }

    /// The offset drawn when the spec gives none: this phase's estimate of a 7 iron of the shape,
    /// more for a larger head, as makers set them.
    pub fn typical_offset_mm(self) -> f64 {
        self.proportions().offset_mm
    }

    /// The bounce drawn when the spec gives none, on the same terms.
    pub fn typical_bounce_deg(self) -> f64 {
        self.proportions().bounce_deg
    }

    fn proportions(self) -> &'static Proportions {
        match self {
            IronShape::Blade => &BLADE,
            IronShape::PlayersCavity => &PLAYERS_CAVITY,
            IronShape::Cavity => &CAVITY,
            IronShape::GameImprovement => &GAME_IMPROVEMENT,
        }
    }
}

/// An iron's head, from its shape and the spec's loft, lie, offset and bounce. One part
/// ([`IronHead::PART`]) and one mesh with the groups [`IronHead::FACE`], [`IronHead::BODY`] and
/// [`IronHead::HOSEL`] (the module doc).
///
/// It takes the shaft at [`Hosel::IRON`] ([`IronHead::hosel`]), so a [`ShaftAssembly`] at the same
/// lie with that hosel fits it with no transform: the hosel's top is the ferrule's foot and its
/// bore holds the shaft's tip.
///
/// The fields are what the mesh is built from, so they are what [`IronHead::content_hash`] hashes;
/// colours and the finish are materials, applied when it is drawn.
///
/// [`ShaftAssembly`]: crate::ShaftAssembly
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct IronHead {
    pub shape: IronShape,
    /// `ClubSpec.loft_deg`, or P20's typical value when that is unknown.
    pub loft_deg: f64,
    /// `ClubSpec.lie_deg`, on the same terms.
    pub lie_deg: f64,
    /// `ClubSpec.offset_mm`. `None` draws the shape's typical offset.
    pub offset_mm: Option<f64>,
    /// `ClubSpec.bounce_deg`. `None` draws the shape's typical bounce.
    pub bounce_deg: Option<f64>,
}

impl IronHead {
    /// The part's name in the cache key (`cache.rs`).
    pub const PART: &'static str = "iron-head";
    /// The face's group: one plane, drawn in [`IronHead::FACE_MATERIAL`].
    pub const FACE: &'static str = "face";
    /// The blade's other surfaces and the neck, drawn in [`IronHead::HEAD_MATERIAL`].
    pub const BODY: &'static str = "body";
    /// The hosel's group, drawn in [`IronHead::HEAD_MATERIAL`].
    pub const HOSEL: &'static str = "hosel";
    /// A face is often finished apart from the rest of the head (milled, blasted), so it has a
    /// material of its own for P29 to draw.
    pub const FACE_MATERIAL: &'static str = "face";
    /// The head's finish (`Appearance.finish`, `head_colours`).
    pub const HEAD_MATERIAL: &'static str = "head";

    /// The shaft's fit at this head: an iron's hosel, whose top and diameter this head draws.
    pub const fn hosel(&self) -> Hosel {
        Hosel::IRON
    }

    /// The offset drawn: the spec's, or the shape's typical one.
    pub fn drawn_offset_mm(&self) -> f64 {
        self.offset_mm
            .unwrap_or_else(|| self.shape.typical_offset_mm())
    }

    /// The bounce drawn: the spec's, or the shape's typical one.
    pub fn drawn_bounce_deg(&self) -> f64 {
        self.bounce_deg
            .unwrap_or_else(|| self.shape.typical_bounce_deg())
    }

    /// The cache key for this head's mesh.
    pub fn content_hash(&self) -> Result<ContentHash, serde_json::Error> {
        content_hash(Self::PART, self)
    }

    /// The mesh in the address frame (the module doc). Refused: a loft, lie, offset or bounce that
    /// is not finite or lies outside its range ([`LOFT_RANGE_DEG`], [`LIE_RANGE_DEG`],
    /// [`OFFSET_RANGE_MM`], [`BOUNCE_RANGE_DEG`]).
    pub fn mesh(&self) -> Result<Mesh, MeshError> {
        self.check()?;
        let blade = Blade::new(self)?;
        let planar = blade.planar();
        let face = loft(
            &placed(&planar, |s| Ok(Outline::smooth(vec![s[LE], s[TF]], false)))?,
            false,
        )?;
        // The rest of each section, from the face's top edge round the back to its leading edge:
        // the face's strip closes it, so the two meet on the face's edges with no shared normal.
        let body = loft(
            &placed(&planar, |s| {
                let mut rest = s[TF..].to_vec();
                rest.push(s[LE]);
                Outline::with_creases(rest, false, vec![TB - TF, TE - TF])
            })?,
            false,
        )?;
        let neck = loft(
            &placed(&blade.neck(), |s| {
                Outline::with_creases(s, true, vec![LE, TF, TB, TE])
            })?,
            false,
        )?;
        let mut mesh = Mesh::new();
        mesh.push(Self::FACE, Self::FACE_MATERIAL, &face)?;
        mesh.push(
            Self::BODY,
            Self::HEAD_MATERIAL,
            &Surface::join([body, neck]),
        )?;
        mesh.push(Self::HOSEL, Self::HEAD_MATERIAL, &self.hosel_tube()?)?;
        Ok(mesh)
    }

    fn check(&self) -> Result<(), MeshError> {
        let within = |v: f64, (lo, hi): (f64, f64)| v.is_finite() && (lo..=hi).contains(&v);
        let refuse = |what: &str, v: f64, (lo, hi): (f64, f64), unit: &str| {
            Err(input(format!(
                "{what} of {v}{unit}: an iron head is drawn from {lo}{unit} to {hi}{unit}"
            )))
        };
        if !within(self.loft_deg, LOFT_RANGE_DEG) {
            return refuse("a loft", self.loft_deg, LOFT_RANGE_DEG, "°");
        }
        if !within(self.lie_deg, LIE_RANGE_DEG) {
            return refuse("a lie", self.lie_deg, LIE_RANGE_DEG, "°");
        }
        if !within(self.drawn_offset_mm(), OFFSET_RANGE_MM) {
            return refuse("an offset", self.drawn_offset_mm(), OFFSET_RANGE_MM, " mm");
        }
        if !within(self.drawn_bounce_deg(), BOUNCE_RANGE_DEG) {
            return refuse("a bounce", self.drawn_bounce_deg(), BOUNCE_RANGE_DEG, "°");
        }
        Ok(())
    }

    /// The hosel: a cone buried in the neck, out to its widest ring, then a taper up the axis to
    /// [`Hosel::IRON`]'s top, closed flat under the ferrule's foot. Built up `+y` and placed by
    /// [`address_frame`], as the shaft is, with its lathe seam turned to the back.
    fn hosel_tube(&self) -> Result<Surface, MeshError> {
        let hosel = self.hosel();
        let base = HOSEL_BASE_DIAMETER_MM / 2.0;
        let profile = vec![
            P2::new(0.0, HOSEL_BASE_MM - base),
            P2::new(base, HOSEL_BASE_MM),
            P2::new(hosel.outer_diameter_mm / 2.0, hosel.top_mm),
            P2::new(0.0, hosel.top_mm),
        ];
        let tube = lathe(
            &Outline::with_creases(profile, false, vec![1, 2])?,
            HOSEL_SEGMENTS,
        )?;
        let seam_to_back = Transform::rotation(V3::Y, PI)
            .ok_or_else(|| input("a half turn about the hosel's axis"))?;
        let lean = address_frame(self.lie_deg)
            .ok_or_else(|| input(format!("a lie of {}°", self.lie_deg)))?;
        Ok(tube.transformed(&seam_to_back.then(lean)))
    }
}

/// A section's points by index, round it counter-clockwise in its plane: the leading edge, the
/// face's top edge, the top line's back edge, [`BACK_POINTS`] down the back, the sole's trailing
/// edge, and the line the sole rests on. The four named first and the trailing edge are creases;
/// the contact line is not, so the sole shades as one curve.
const LE: usize = 0;
const TF: usize = 1;
const TB: usize = 2;
const TE: usize = 3 + BACK_POINTS;

/// The blade worked out in a section's plane, `(s, h)`: `s` forward along the world's `z` and `h`
/// up its `y`. A section at `x` is placed there by [`placed`].
struct Blade {
    shape: &'static Proportions,
    /// The leading edge where the sole runs straight, and the directions up the face and out of it.
    leading: P2,
    up: P2,
    out: P2,
    /// The sole's trailing edge, and the line it rests on.
    trailing: P2,
    contact: P2,
    /// Where the face's heel edge is, where the toe starts to round, and where the neck closes.
    heel_x: f64,
    toe_x: f64,
    neck_x: f64,
    /// The points every toe section shrinks toward and every neck section blends toward.
    toe_tip: P2,
    neck_pole: P2,
}

impl Blade {
    fn new(head: &IronHead) -> Result<Blade, MeshError> {
        let shape = head.shape.proportions();
        let (sin_l, cos_l) = head.loft_deg.to_radians().sin_cos();
        let (sin_lie, cos_lie) = head.lie_deg.to_radians().sin_cos();
        let up = P2::new(-sin_l, cos_l);
        let out = P2::new(cos_l, sin_l);
        let front = HOSEL_BASE_DIAMETER_MM / 2.0 - head.drawn_offset_mm();
        let fore = CONTACT_SHARE * shape.sole_mm;
        let aft = shape.sole_mm - fore;
        let leading = P2::new(front, fore * head.drawn_bounce_deg().to_radians().tan());
        let neck_x = NECK_POLE_MM * cos_lie;
        let heel_x = neck_x - NECK_MM;
        let blade = Blade {
            shape,
            leading,
            up,
            out,
            trailing: P2::new(
                front - shape.sole_mm,
                aft * TRAIL_RELIEF_DEG.to_radians().tan(),
            ),
            contact: P2::new(front - fore, 0.0),
            heel_x,
            toe_x: heel_x - (shape.face_length_mm - shape.toe_round_mm),
            neck_x,
            toe_tip: leading + up * (TOE_TIP_SHARE * shape.toe_slant_mm),
            neck_pole: P2::new(0.0, NECK_POLE_MM * sin_lie),
        };
        // The back runs down from the top line to the trailing edge, so the trailing edge must sit
        // below the face's lowest top edge and further behind the face than the top line. The
        // ranges keep both; this says so where it matters, should a range be widened.
        let (q, d) = blade.face_coords(blade.trailing);
        if !(q < shape.heel_slant_mm && d > shape.top_line_mm) {
            return Err(input(format!(
                "a sole whose trailing edge sits {q:.1} mm up the face and {d:.1} mm behind it, \
                 which the back cannot reach from a {} mm top line",
                shape.top_line_mm
            )));
        }
        Ok(blade)
    }

    /// The point `q` up the face from the leading edge and `d` behind the face.
    fn at(&self, q: f64, d: f64) -> P2 {
        self.leading + self.up * q - self.out * d
    }

    /// `p`'s distance up the face from the leading edge, and behind the face.
    fn face_coords(&self, p: P2) -> (f64, f64) {
        let r = p - self.leading;
        (r.dot(self.up), -r.dot(self.out))
    }

    /// One section where the sole runs straight, with the face `slant` mm high up its slope.
    fn section(&self, slant: f64) -> Vec<P2> {
        let (q_trailing, d_trailing) = self.face_coords(self.trailing);
        let top = self.shape.top_line_mm;
        let mut points = vec![self.leading, self.at(slant, 0.0), self.at(slant, top)];
        for i in 1..=BACK_POINTS {
            let phi = i as f64 / (BACK_POINTS + 1) as f64;
            let q = slant - phi * (slant - q_trailing);
            let depth = self.shape.back.depth(phi, self.shape.plate_share);
            points.push(self.at(q, top + (d_trailing - top) * depth));
        }
        points.push(self.trailing);
        points.push(self.contact);
        points
    }

    /// The sections whose face is on the face's plane, heel to toe: the straight run, with the top
    /// line rising, then the toe, each section shrunk toward the toe's tip on the face, which keeps
    /// its face on the plane and lifts its sole, until it closes at the tip.
    fn planar(&self) -> Vec<(f64, Vec<P2>)> {
        let shape = self.shape;
        let mut sections: Vec<(f64, Vec<P2>)> = (0..=FLAT_SECTIONS)
            .map(|i| {
                let f = i as f64 / FLAT_SECTIONS as f64;
                (
                    self.heel_x + (self.toe_x - self.heel_x) * f,
                    self.section(
                        shape.heel_slant_mm + (shape.toe_slant_mm - shape.heel_slant_mm) * f,
                    ),
                )
            })
            .collect();
        let toe = self.section(shape.toe_slant_mm);
        for i in 1..TOE_SECTIONS {
            let (s, k) = (FRAC_PI_2 * i as f64 / TOE_SECTIONS as f64).sin_cos();
            sections.push((
                self.toe_x - shape.toe_round_mm * s,
                toe.iter()
                    .map(|&p| self.toe_tip + (p - self.toe_tip) * k)
                    .collect(),
            ));
        }
        sections.push((
            self.toe_x - shape.toe_round_mm,
            vec![self.toe_tip; toe.len()],
        ));
        sections
    }

    /// The neck, from where it closes inside the hosel to the face's heel edge: each section the
    /// heel's, blended toward the neck's pole on the shaft's axis. The blend eases in, so the sole
    /// leaves the ground with no corner and sweeps up into the hosel. Its last section is the
    /// straight run's first, so the two meet edge to edge.
    fn neck(&self) -> Vec<(f64, Vec<P2>)> {
        let heel = self.section(self.shape.heel_slant_mm);
        let mut sections = vec![(self.neck_x, vec![self.neck_pole; heel.len()])];
        for i in 1..NECK_SECTIONS {
            let tau = 1.0 - i as f64 / NECK_SECTIONS as f64;
            let e = 1.0 - (FRAC_PI_2 * tau).cos();
            sections.push((
                self.heel_x + NECK_MM * tau,
                heel.iter()
                    .map(|&p| p * (1.0 - e) + self.neck_pole * e)
                    .collect(),
            ));
        }
        sections.push((self.heel_x, heel));
        sections
    }
}

/// Each section as an outline placed at its `x`. A section's `(s, h)` are the world's `z` and `y`,
/// and the sections advance along the world's `-x`, heel to toe, which is [`loft`]'s rule for
/// facing out with a counter-clockwise outline.
fn placed(
    sections: &[(f64, Vec<P2>)],
    outline: impl Fn(Vec<P2>) -> Result<Outline, MeshError>,
) -> Result<Vec<(Outline, Transform)>, MeshError> {
    sections
        .iter()
        .map(|(x, points)| {
            let at = Transform::frame(V3::Z, V3::Y, -V3::X, V3::new(*x, 0.0, 0.0))
                .ok_or_else(|| input("a blade section's frame"))?;
            Ok((outline(points.clone())?, at))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_back_runs_from_the_plate_to_the_sole_and_never_back() {
        for back in [Back::Muscle, Back::Flange] {
            assert_eq!(back.depth(0.0, 0.4), 0.0);
            assert_eq!(back.depth(0.4, 0.4), 0.0);
            assert!((back.depth(1.0, 0.4) - 1.0).abs() < 1e-12);
            let mut last = 0.0;
            for i in 0..=100 {
                let depth = back.depth(i as f64 / 100.0, 0.4);
                assert!(depth >= last, "{back:?} turns back at {i}");
                last = depth;
            }
        }
    }

    #[test]
    fn the_shapes_grow_from_blade_to_game_improvement() {
        // The figures are estimates, but their order is the point of four shapes: each larger head
        // is longer, taller, thicker at the top line, wider soled and set with more offset.
        for pair in IronShape::ALL.windows(2) {
            let (a, b) = (pair[0].proportions(), pair[1].proportions());
            assert!(b.face_length_mm > a.face_length_mm, "{pair:?}");
            assert!(b.toe_slant_mm > a.toe_slant_mm, "{pair:?}");
            assert!(b.top_line_mm > a.top_line_mm, "{pair:?}");
            assert!(b.sole_mm > a.sole_mm, "{pair:?}");
            assert!(b.offset_mm > a.offset_mm, "{pair:?}");
        }
    }
}
