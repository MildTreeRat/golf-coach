//! Woods, drawn from the spec: a driver, a fairway wood and a hybrid, at the club's own loft and
//! lie and the head's volume, with the hosel that carries the shaft, an adjustable hosel's sleeve
//! where the spec has one, and a badge and the club's mark on the sole. [M45 P17]
//!
//! # What is drawn
//!
//! A wood is drawn in the address frame (`shaft.rs`'s doc: the ground is `y = 0`, the shaft's axis
//! rises from the origin at the lie toward `+x`, the face looks along `+z`, and the toe is at `-x`
//! for a right-handed club), as these groups:
//!
//! - [`WoodHead::FACE`]: the hitting face, one flat plane, its outline straight along the leading
//!   edge and arched over the top, rounded at the heel and the toe;
//! - [`WoodHead::CROWN`] and [`WoodHead::SOLE`]: the rest of the head, split where a real head's
//!   crown meets its skirt, at [`EQUATOR_SHARE`] of its height, so the crown can be drawn in a
//!   colour of its own ([`WoodHead::CROWN_MATERIAL`]). Face, crown and sole close one solid;
//! - [`WoodHead::HOSEL`]: a tapered tube on the shaft's axis, its foot buried in the heel and its
//!   top under the ferrule, or under the sleeve;
//! - [`WoodHead::SLEEVE`], only for an adjustable hosel (`ClubSpec.adjustable_hosel` is
//!   `Some(true)`): the adapter between the hosel and the ferrule, a little proud of the hosel with
//!   a ring cut round it, in a material of its own ([`WoodHead::SLEEVE_MATERIAL`]);
//! - [`WoodHead::BADGE`] and [`WoodHead::BADGE_LETTERING`], and [`WoodHead::SLOT_PLATE`] and
//!   [`WoodHead::SLOT_LETTERING`]: two plates side by side on the sole's flat, behind the line it
//!   rests on, for the badge's words and the club's mark (a `3`, a `4H`): a wood carries both on
//!   its sole, where an iron carries them on its back.
//!
//! [`WoodHead::drawn`] gives the face frame (C10) and the lettering regions (C4) with them.
//!
//! # How the head is built
//!
//! **A loft of closed sections from the face back**, where an iron's and a putter's are lofted heel
//! to toe. A wood's face is a flat insert in a rounded shell, so the face is the near cap of the
//! loft: one plane with any outline. Each section is a loop round the head (the crown's arch over
//! the top, then the skirt, the sole's flat and the skirt again), and the loops shrink to a point
//! at the back, which rounds the back with no cap. Seen from the side, the crown rises a little
//! behind the face and falls to the back; the sole falls from the leading edge to the line it rests
//! on and rises to the back. Seen from above, the head widens behind the face and closes round the
//! back. Each of the three is a sine ease into a superellipse's quadrant, so every profile is
//! smooth and ends square at the back.
//!
//! **The first section is the face's plane and the last is upright**, and the planes between turn
//! from one to the other about a line across the face's middle. Planes all at the loft would lean a
//! high-lofted hybrid's back as far as its face. Turning planes could cross, but two of them meet
//! no nearer the turning line than the head's depth over 1.5 times the loft's tangent, which is
//! above the crown and below the ground for every loft a wood is drawn at.
//!
//! **The volume is drawn as asked.** The head is built at its proportions and measured, and then
//! built again scaled about the ground point by the cube root of the volume asked over the volume
//! measured. Every point of the crown and the sole is a sum of the proportions' lengths, so the
//! scaled build would be exactly the first times the scale, and its volume times the scale's
//! cube, but for the face's heel (below), which clears a hosel that keeps its size. So the scale
//! is found three times, each from the head the last one drew, which leaves the volume within a
//! hundredth of a percent. Scaling about the ground point keeps the sole on the ground, the face
//! at its loft, the sole line at its lie and the shaft's axis where it was. The hosel, the sleeve
//! and the plates are real parts' sizes and are not scaled.
//!
//! **The face stops at the hosel.** A driver's face stands ahead of its hosel, but a high-lofted
//! hybrid's leans back behind it, and a face drawn across the hosel's tube would show the tube
//! standing out of it. So the face's heel half is drawn in toward its middle until every point
//! of its outline is clear of the tube ([`Head::face_squeeze`]), and the sections behind ease back
//! out to the head's width over [`CLEAR_FADE_SHARE`] of the depth. Drawing in the half keeps
//! every section convex; a cut along the hosel was tried first, and its notch folded the sole
//! between the face and the next section. A driver's face is not drawn in at all, and a 36°
//! hybrid's at the flattest lie to about half.
//!
//! # The two numbers, read as an iron's are
//!
//! `iron.rs`'s doc defines them, and `tests/wood.rs` reads each back off the mesh as
//! `tests/iron.rs` does. **Loft** is the face's angle to the shaft in the plane square to the
//! leading edge, so the face's normal is `(0, sin L, cos L)`. **Lie** is the shaft's angle to the
//! sole line: the section at [`CONTACT_SHARE`] of the depth has its flat on the ground, and every
//! other section's is above it, so the sole rests on one line heel to toe. The head's **volume**
//! is the solid the face, the crown and the sole close, in cubic centimetres. The hosel above it
//! is left out of the measure, and its part outside the head is a few cubic centimetres.
//!
//! # Where a value is unknown
//!
//! Loft and lie are P20's to fill from C21's table, as for every club. **`ClubSpec` has no field
//! for the head's volume**: a finding keeps a volume its pages print in its raw folder only (the
//! TaylorMade R9 460's `"(not used) head volume": "460cc"`), so `volume_cc` is whatever the caller
//! read there, and an unknown one is drawn at the shape's typical volume
//! ([`WoodShape::typical_volume_cc`]) with no club-view line and no drawer row, as an iron's
//! unknown offset is. An unknown `adjustable_hosel` draws a fixed hosel, because a sleeve would
//! claim an adjustability nobody published, as steps would claim a steel shaft (P13).
//!
//! # What is not drawn
//!
//! The face is flat: a real wood's face is curved heel to toe (bulge) and low to high (roll), by
//! about a millimetre over its height. The face is square, so `ClubSpec.face_angle_deg` is not
//! drawn, and a hybrid's offset is not either: its leading edge stands its shape's progression
//! ahead of the shaft. The sole is flat heel to toe across its middle, as an iron's is. There are
//! no movable weights, sole rails or crown alignment marks, and the hosel is a plain taper where a
//! real one blends into the crown. Every head of a shape has the same proportions at a given
//! volume, so a 5 wood is a smaller 3 wood.

use std::f64::consts::{FRAC_PI_2, PI};

use contracts::gear::HeadShape;
use serde::Serialize;

use crate::cache::{content_hash, ContentHash};
use crate::geom::{Transform, P2, V3};
use crate::head::{plate_solid, DrawnHead, FaceFrame, Lettering, LetteringRole, PLATE_SINK_MM};
use crate::iron::{IronHead, PLATE_LEAST_HEIGHT_MM, PLATE_MARGIN_MM};
use crate::mesh::{input, Mesh, MeshError};
use crate::shaft::{address_frame, Hosel};
use crate::surface::{lathe, loft, triangulate, Outline, Surface};

/// The lie a wood is drawn at, in degrees: makers publish about 55° to 62° for drivers, fairways
/// and hybrids. Outside this is a misread value.
pub const WOOD_LIE_RANGE_DEG: (f64, f64) = (50.0, 66.0);

/// The shares of the head's depth, face to back, where its profiles turn: the crown's highest
/// point, the line the sole rests on, and the head's widest section. Provisional, P17's estimates
/// of a modern head seen from the side and from above.
const APEX_SHARE: f64 = 0.2;
const CONTACT_SHARE: f64 = 0.22;
const WIDEST_SHARE: f64 = 0.32;

/// Where the crown meets the skirt, as a share of each section's height up from the sole. A real
/// head's crown is often a different material and colour (carbon, a matte paint), so this is where
/// the crown's group ends.
const EQUATOR_SHARE: f64 = 0.4;

/// The share of each section's width that is flat across the bottom: the leading edge's straight
/// run on the face, and the sole's flat behind it, which rests on the ground at
/// [`CONTACT_SHARE`].
const FLAT_SHARE: f64 = 0.4;

/// The superellipse exponents of the profiles past their turn: the crown's fall to the back, the
/// sole's rise to it, and the plan's close round it; and of each section's loop, over the crown and
/// under the sole. 2 is an ellipse and a larger one is squarer, so the sole's corners are the
/// squarer, as a real skirt is. Provisional, P17's.
const CROWN_EXP: f64 = 3.2;
const SOLE_EXP: f64 = 2.0;
const PLAN_EXP: f64 = 2.2;
const LOOP_TOP_EXP: f64 = 2.3;
const LOOP_BOTTOM_EXP: f64 = 3.0;

/// How much higher the crown's arch stands toward the toe than toward the heel, as a share of its
/// height above the equator: a real face's top edge rises toward the toe, and so does the crown
/// behind it. Nothing at the middle moves. Provisional, P17's.
const TOE_RISE: f64 = 0.12;

/// How finely the head is drawn: sections face to back (spaced closer at the face and at the
/// back, where the shell turns fastest), and points over the crown, round each of the sole's two
/// corners, and across its flat.
const SECTIONS: usize = 48;
const CROWN_POINTS: usize = 40;
const CORNER_POINTS: usize = 14;
const FLAT_POINTS: usize = 10;

/// The hosel: its radius at the foot, which tapers to [`Hosel::WOOD`]'s top, and the lathe's
/// turns, a multiple of four so one point faces straight along `+z`. Provisional, P17's.
const HOSEL_FOOT_RADIUS_MM: f64 = 7.5;
const HOSEL_SEGMENTS: usize = 24;

/// How far short of the hosel the face stops, where a high loft leans it back behind the hosel
/// ([`Head::hosel_clear`]), and how fast that limit releases where the face's plane passes in
/// front of the hosel: millimetres heelward per millimetre ahead.
const FACE_CLEAR_MM: f64 = 1.0;
const FACE_CLEAR_RELEASE: f64 = 4.0;

/// The share of the depth behind the face over which a face drawn in to clear the hosel eases
/// back out to the head's width. Short of the line the sole rests on ([`CONTACT_SHARE`]), so the
/// sole's flat there is never moved.
const CLEAR_FADE_SHARE: f64 = 0.15;

/// The least a face's heel half is drawn in to: a narrower one would leave the hosel standing on a
/// sliver. No loft, lie and volume in range comes near it.
const LEAST_SQUEEZE: f64 = 0.3;

/// How many times the scale is found ([`WoodHead::drawn`]): the second pass corrects for the
/// face's heel, and the third leaves the volume well inside the pins' tolerance.
const SCALE_PASSES: usize = 3;

/// The adjustable hosel's sleeve: its length under the ferrule, how far its foot sinks into the
/// hosel, how far it stands proud of the hosel's top, the chamfer at its top, and the ring cut
/// round it (where, as a share of its length up from the foot, how wide and how deep).
/// Provisional, P17's estimates of the adapters makers fit.
const SLEEVE_MM: f64 = 22.0;
const SLEEVE_SINK_MM: f64 = 1.0;
const SLEEVE_PROUD_MM: f64 = 0.35;
const SLEEVE_CHAMFER_MM: f64 = 0.8;
const SLEEVE_RING_SHARE: f64 = 0.35;
const SLEEVE_RING_MM: f64 = 1.0;
const SLEEVE_RING_DEPTH_MM: f64 = 0.3;

/// The sole's plates: how far back, as a share of the depth, their middle sits, the largest each is
/// drawn (length heel to toe, height front to back), the gap between them, and how far each
/// stands proud. Behind the line the sole rests on, where the sole has risen clear of the ground.
/// Provisional, P17's.
const PLATE_SHARE: f64 = 0.66;
const BADGE_MM: (f64, f64) = (30.0, 9.0);
const SLOT_MM: (f64, f64) = (8.0, 6.0);
const PLATE_GAP_MM: f64 = 2.0;
const PLATE_RELIEF_MM: f64 = 0.3;

/// Which wood head is drawn (D2's three): beside [`HeadShape`], with its wire names, which a test
/// pins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WoodShape {
    Driver,
    Fairway,
    Hybrid,
}

/// A shape's proportions, at the size they are drawn before the volume scales them (the module
/// doc's *How the head is built*). Lengths in millimetres. P17's estimates of a 460 cc driver, a 3
/// wood and a 3 hybrid seen from the front, the side and above; nothing published gives them, and
/// a measured head would revise them. Only their ratios survive the volume's scale.
struct Proportions {
    /// What an unknown volume is drawn at, and the volumes a head is drawn at, in cubic
    /// centimetres.
    typical_volume_cc: f64,
    volume_range_cc: (f64, f64),
    /// The lofts a head of this shape is drawn at, in degrees.
    loft_range_deg: (f64, f64),
    /// The face: its width heel to toe, its height up its own slope at its middle, and the leading
    /// edge's height above the ground.
    face_width_mm: f64,
    face_height_mm: f64,
    lead_mm: f64,
    /// The head at its widest, heel to toe, and its depth from the face's middle to the back.
    width_mm: f64,
    depth_mm: f64,
    /// How far the crown rises above the face's top edge, and the back's height, where the crown
    /// and the sole meet behind the head.
    crown_rise_mm: f64,
    rear_mm: f64,
    /// How far the leading edge stands ahead of the shaft's axis (the face progression), how far
    /// toeward of the ground point the face's middle is, and how far further toeward the head's
    /// middle moves behind the face, where the toe bulges past the heel.
    progression_mm: f64,
    face_x_mm: f64,
    toe_shift_mm: f64,
    /// Up the shaft's axis from the ground point to the hosel's foot, which is buried in the heel,
    /// and to its top, where the ferrule sits. A driver's crown stands higher at the heel than a
    /// fairway's or a hybrid's, so its hosel's top is higher, and every shape shows a hosel of
    /// about the same length above the head. The foot scales with the head and the top does not.
    hosel_foot_mm: f64,
    hosel_top_mm: f64,
}

const DRIVER: Proportions = Proportions {
    typical_volume_cc: 460.0,
    volume_range_cc: (250.0, 470.0),
    loft_range_deg: (5.0, 16.0),
    face_width_mm: 94.0,
    face_height_mm: 56.0,
    lead_mm: 5.0,
    width_mm: 124.0,
    depth_mm: 110.0,
    crown_rise_mm: 3.0,
    rear_mm: 28.0,
    progression_mm: 18.0,
    face_x_mm: -20.0,
    toe_shift_mm: 6.0,
    hosel_foot_mm: 18.0,
    hosel_top_mm: 80.0,
};

const FAIRWAY: Proportions = Proportions {
    typical_volume_cc: 180.0,
    volume_range_cc: (110.0, 320.0),
    loft_range_deg: (11.0, 30.0),
    face_width_mm: 80.0,
    face_height_mm: 36.0,
    lead_mm: 3.0,
    width_mm: 106.0,
    depth_mm: 84.0,
    crown_rise_mm: 2.0,
    rear_mm: 18.0,
    progression_mm: 15.0,
    face_x_mm: -20.0,
    toe_shift_mm: 4.0,
    hosel_foot_mm: 14.0,
    hosel_top_mm: 70.0,
};

const HYBRID: Proportions = Proportions {
    typical_volume_cc: 115.0,
    volume_range_cc: (70.0, 170.0),
    loft_range_deg: (14.0, 36.0),
    face_width_mm: 74.0,
    face_height_mm: 34.0,
    lead_mm: 3.0,
    width_mm: 96.0,
    depth_mm: 64.0,
    crown_rise_mm: 1.5,
    rear_mm: 16.0,
    progression_mm: 9.0,
    face_x_mm: -22.0,
    toe_shift_mm: 3.0,
    hosel_foot_mm: 13.0,
    hosel_top_mm: 66.0,
};

// The three shapes keep their order and their parts their places, checked when the crate compiles,
// as `budget.rs` checks C19's figures: each is bigger than the next, each is wider heel to toe
// than deep, as the Rules hold a wood's head, and each has a face narrower than the head and
// taller than the leading edge's lift.
const _: () = assert!(DRIVER.typical_volume_cc > FAIRWAY.typical_volume_cc);
const _: () = assert!(FAIRWAY.typical_volume_cc > HYBRID.typical_volume_cc);
const _: () = assert!(DRIVER.width_mm > DRIVER.depth_mm);
const _: () = assert!(FAIRWAY.width_mm > FAIRWAY.depth_mm);
const _: () = assert!(HYBRID.width_mm > HYBRID.depth_mm);
const _: () = assert!(DRIVER.face_width_mm < DRIVER.width_mm);
const _: () = assert!(FAIRWAY.face_width_mm < FAIRWAY.width_mm);
const _: () = assert!(HYBRID.face_width_mm < HYBRID.width_mm);
const _: () = assert!(APEX_SHARE < WIDEST_SHARE && CONTACT_SHARE < PLATE_SHARE);
const _: () = assert!(CLEAR_FADE_SHARE < CONTACT_SHARE);
const _: () = assert!(SLEEVE_RING_SHARE * SLEEVE_MM > SLEEVE_SINK_MM);
const _: () =
    assert!(SLEEVE_RING_SHARE * SLEEVE_MM + SLEEVE_RING_MM < SLEEVE_MM - SLEEVE_CHAMFER_MM);
const _: () = assert!(SLEEVE_RING_MM > 2.0 * SLEEVE_RING_DEPTH_MM);

impl WoodShape {
    pub const ALL: [WoodShape; 3] = [WoodShape::Driver, WoodShape::Fairway, WoodShape::Hybrid];

    /// The wood shape a finding's head shape names, or `None` for a head this module does not
    /// draw. Every variant is named, so a new head shape has to be placed here before this
    /// compiles.
    pub fn from_head_shape(shape: HeadShape) -> Option<WoodShape> {
        match shape {
            HeadShape::Driver => Some(WoodShape::Driver),
            HeadShape::Fairway => Some(WoodShape::Fairway),
            HeadShape::Hybrid => Some(WoodShape::Hybrid),
            HeadShape::Blade
            | HeadShape::Cavity
            | HeadShape::PlayersCavity
            | HeadShape::GameImprovement
            | HeadShape::Wedge
            | HeadShape::BladePutter
            | HeadShape::MalletPutter => None,
        }
    }

    pub fn head_shape(self) -> HeadShape {
        match self {
            WoodShape::Driver => HeadShape::Driver,
            WoodShape::Fairway => HeadShape::Fairway,
            WoodShape::Hybrid => HeadShape::Hybrid,
        }
    }

    /// The volume drawn when the spec's pages give none: P17's estimate of the shape's usual head
    /// (a driver at the Rules' 460 cc, a 3 wood, a 3 hybrid). A set's 5 wood is drawn at its 3
    /// wood's volume unless a page gives its own.
    pub fn typical_volume_cc(self) -> f64 {
        self.proportions().typical_volume_cc
    }

    /// The volumes a head of this shape is drawn at, in cubic centimetres: a driver up to the
    /// Rules' 460 cc and its 10 cc tolerance, from a small old head; a fairway from a 9 wood's to a
    /// mini driver's; a hybrid from a 7 hybrid's to a large rescue's. Outside is a misread value.
    pub fn volume_range_cc(self) -> (f64, f64) {
        self.proportions().volume_range_cc
    }

    /// The lofts a head of this shape is drawn at, in degrees: a driver's 5° to 16°, a fairway's 3
    /// wood to 11 wood, a hybrid's 2 to 7. Outside is a misread value or another club.
    pub fn loft_range_deg(self) -> (f64, f64) {
        self.proportions().loft_range_deg
    }

    /// The shaft's fit at a head of this shape: [`Hosel::WOOD`]'s bore, diameters and ferrule,
    /// with the shape's own top (`Proportions::hosel_top_mm`). A driver's is `Hosel::WOOD` itself.
    pub fn hosel(self) -> Hosel {
        Hosel {
            top_mm: self.proportions().hosel_top_mm,
            ..Hosel::WOOD
        }
    }

    fn proportions(self) -> &'static Proportions {
        match self {
            WoodShape::Driver => &DRIVER,
            WoodShape::Fairway => &FAIRWAY,
            WoodShape::Hybrid => &HYBRID,
        }
    }
}

/// A wood's head, from its shape, the spec's loft and lie, the head's volume and whether its hosel
/// is adjustable. One part ([`WoodHead::PART`]) and one mesh with the groups the module doc lists.
/// It takes the shaft at its shape's hosel ([`WoodHead::hosel`]).
///
/// The fields are what the mesh is built from, so they are what [`WoodHead::content_hash`] hashes;
/// colours, the finish and the lettering's words are materials, applied when it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct WoodHead {
    pub shape: WoodShape,
    /// `ClubSpec.loft_deg`, or P20's typical value when that is unknown.
    pub loft_deg: f64,
    /// `ClubSpec.lie_deg`, on the same terms.
    pub lie_deg: f64,
    /// The head's volume in cubic centimetres, as the finding's raw folder gives it (`ClubSpec`
    /// has no field for it; the module doc's *Where a value is unknown*). `None` draws the shape's
    /// typical volume.
    pub volume_cc: Option<f64>,
    /// `ClubSpec.adjustable_hosel == Some(true)`: whether a sleeve is drawn. Unknown is `false`.
    pub adjustable_hosel: bool,
}

impl WoodHead {
    /// The part's name in the cache key (`cache.rs`).
    pub const PART: &'static str = "wood-head";
    /// The face's group, drawn in [`IronHead::FACE_MATERIAL`]; every group and material name here
    /// is the iron's where the iron has one, so P29 draws both alike.
    pub const FACE: &'static str = IronHead::FACE;
    /// The crown, from the face's top edge over to the skirt, drawn in
    /// [`WoodHead::CROWN_MATERIAL`].
    pub const CROWN: &'static str = "crown";
    /// The skirt and the sole, from the crown's edge under to the leading edge, drawn in
    /// [`IronHead::HEAD_MATERIAL`].
    pub const SOLE: &'static str = "sole";
    /// The hosel, drawn in [`IronHead::HEAD_MATERIAL`].
    pub const HOSEL: &'static str = IronHead::HOSEL;
    /// The adjustable hosel's sleeve, drawn in [`WoodHead::SLEEVE_MATERIAL`]; absent from a fixed
    /// hosel.
    pub const SLEEVE: &'static str = "sleeve";
    /// The badge's rim and its outer face, the lettering region for the badge's words
    /// ([`LetteringRole::Badge`]), both drawn in [`IronHead::BADGE_MATERIAL`].
    pub const BADGE: &'static str = IronHead::BADGE;
    pub const BADGE_LETTERING: &'static str = IronHead::BADGE_LETTERING;
    /// The club's mark's plate and its outer face, the lettering region for the mark
    /// ([`LetteringRole::Slot`]), both drawn in [`IronHead::HEAD_MATERIAL`], since the mark is
    /// cast into the sole. On a wood it sits on the sole, so it is not the iron's toe plate.
    pub const SLOT_PLATE: &'static str = "slot-plate";
    pub const SLOT_LETTERING: &'static str = "slot-lettering";
    /// A crown is often carbon or painted apart from the sole, so it has a material of its own.
    pub const CROWN_MATERIAL: &'static str = "crown";
    /// An adjustable hosel's sleeve is an aluminium or composite adapter, often a colour of its
    /// own, so it has a material P29 can draw apart from the head.
    pub const SLEEVE_MATERIAL: &'static str = "sleeve";

    /// The shaft's fit at this head: its shape's hosel ([`WoodShape::hosel`]), whose top and
    /// diameter this head (or its sleeve) draws.
    pub fn hosel(&self) -> Hosel {
        self.shape.hosel()
    }

    /// The volume drawn: the one asked, or the shape's typical one.
    pub fn drawn_volume_cc(&self) -> f64 {
        self.volume_cc
            .unwrap_or_else(|| self.shape.typical_volume_cc())
    }

    /// The cache key for this head's mesh.
    pub fn content_hash(&self) -> Result<ContentHash, serde_json::Error> {
        content_hash(Self::PART, self)
    }

    /// The mesh in the address frame: [`WoodHead::drawn`]'s, with its face frame and lettering
    /// regions left out.
    pub fn mesh(&self) -> Result<Mesh, MeshError> {
        Ok(self.drawn()?.mesh)
    }

    /// The mesh, its face frame and its lettering regions, from one build. Refused: a loft, lie or
    /// volume that is not finite or lies outside its range ([`WoodShape::loft_range_deg`],
    /// [`WOOD_LIE_RANGE_DEG`], [`WoodShape::volume_range_cc`]).
    pub fn drawn(&self) -> Result<DrawnHead, MeshError> {
        self.check()?;
        // The cube root of the volume asked over the volume measured is the scale exactly, but
        // for the face's heel, which clears a hosel that keeps its size: so the scale is found
        // three times, each from the head the last one drew.
        let target = self.drawn_volume_cc() * 1000.0;
        let mut scale = 1.0;
        for _ in 0..SCALE_PASSES {
            let measured = enclosed_volume(&Head::new(self, scale)?.shell()?);
            if !(measured.is_finite() && measured > 0.0) {
                return Err(input(format!("a head whose shell encloses {measured} mm³")));
            }
            scale *= (target / measured).cbrt();
        }
        let head = Head::new(self, scale)?;
        let [face, crown, sole] = head.shell()?;
        let mut mesh = Mesh::new();
        mesh.push(Self::FACE, IronHead::FACE_MATERIAL, &face)?;
        mesh.push(Self::CROWN, Self::CROWN_MATERIAL, &crown)?;
        mesh.push(Self::SOLE, IronHead::HEAD_MATERIAL, &sole)?;
        let (hosel, sleeve) = head.hosel(self.adjustable_hosel)?;
        mesh.push(Self::HOSEL, IronHead::HEAD_MATERIAL, &hosel)?;
        if let Some(sleeve) = sleeve {
            mesh.push(Self::SLEEVE, Self::SLEEVE_MATERIAL, &sleeve)?;
        }
        let mut lettering = Vec::new();
        for plate in head.plates()? {
            mesh.push(plate.rim_group, plate.material, &plate.rim)?;
            mesh.push(plate.lettering.group, plate.material, &plate.face)?;
            lettering.push(plate.lettering);
        }
        Ok(DrawnHead {
            mesh,
            face: head.face_frame()?,
            lettering,
        })
    }

    fn check(&self) -> Result<(), MeshError> {
        let within = |v: f64, (lo, hi): (f64, f64)| v.is_finite() && (lo..=hi).contains(&v);
        let shape = self.shape;
        let refuse = |what: &str, v: f64, (lo, hi): (f64, f64), unit: &str| {
            Err(input(format!(
                "{what} of {v}{unit}: a {shape:?} head is drawn from {lo}{unit} to {hi}{unit}"
            )))
        };
        if !within(self.loft_deg, shape.loft_range_deg()) {
            return refuse("a loft", self.loft_deg, shape.loft_range_deg(), "°");
        }
        if !within(self.lie_deg, WOOD_LIE_RANGE_DEG) {
            return refuse("a lie", self.lie_deg, WOOD_LIE_RANGE_DEG, "°");
        }
        if !within(self.drawn_volume_cc(), shape.volume_range_cc()) {
            return refuse(
                "a volume",
                self.drawn_volume_cc(),
                shape.volume_range_cc(),
                " cc",
            );
        }
        Ok(())
    }
}

/// `s` along a superellipse's quadrant, from its top (`s = 0`, height 1, level) to its end (`s =
/// 1`, height 0, falling straight down).
fn quadrant(s: f64, exponent: f64) -> f64 {
    (1.0 - s.clamp(0.0, 1.0).powf(exponent))
        .max(0.0)
        .powf(1.0 / exponent)
}

/// `v`'s sign times its size to the power `e`: a superellipse's coordinate from a circle's.
fn signed_pow(v: f64, e: f64) -> f64 {
    v.signum() * v.abs().powf(e)
}

/// The head worked out at one scale (the module doc's *How the head is built*). Every length is
/// the proportions' times `scale`, and every point is built from them, so the head at one scale is
/// the head at another scaled about the ground point.
struct Head {
    shape: &'static Proportions,
    scale: f64,
    loft: f64,
    lie_deg: f64,
    /// The leading edge's height and its distance ahead of the shaft's axis, the face's top edge's
    /// height at its middle, and the height of the line the section planes turn about.
    lead: f64,
    progression: f64,
    face_top: f64,
    turn_height: f64,
    /// How far the face's heel half is drawn in toward its middle to clear the hosel: 1 where it
    /// need not be ([`Head::face_squeeze`]).
    squeeze: f64,
}

impl Head {
    /// Refused: a face that would have to be drawn in past [`LEAST_SQUEEZE`] to clear the hosel,
    /// which no loft, lie and volume in range asks for.
    fn new(head: &WoodHead, scale: f64) -> Result<Head, MeshError> {
        let shape = head.shape.proportions();
        let loft = head.loft_deg.to_radians();
        let lead = shape.lead_mm * scale;
        let face_top = lead + shape.face_height_mm * scale * loft.cos();
        let mut built = Head {
            shape,
            scale,
            loft,
            lie_deg: head.lie_deg,
            lead,
            progression: shape.progression_mm * scale,
            face_top,
            turn_height: (lead + face_top) / 2.0,
            squeeze: 1.0,
        };
        built.squeeze = built.face_squeeze();
        if built.squeeze < LEAST_SQUEEZE {
            return Err(input(format!(
                "a face that clears its hosel only drawn in to {:.2} of its heel's width",
                built.squeeze
            )));
        }
        Ok(built)
    }

    fn mm(&self, proportion: f64) -> f64 {
        proportion * self.scale
    }

    /// The section plane's lean back from upright at `tau`: the loft at the face, easing to none
    /// at the back (smoothstep), so neighbouring planes turn slowly.
    fn tilt(&self, tau: f64) -> f64 {
        self.loft * (1.0 - tau * tau * (3.0 - 2.0 * tau))
    }

    /// Where the section plane at `tau` crosses the turning line, along `z`: the face's plane
    /// there, moved back by `tau` of the depth.
    fn turn_z(&self, tau: f64) -> f64 {
        self.progression
            - (self.turn_height - self.lead) * self.loft.tan()
            - tau * self.mm(self.shape.depth_mm)
    }

    /// The section plane at `tau`: local `x` toward the toe, local `y` up the plane, and local `z`
    /// back into the head, so a loop running counter-clockwise in it faces out as the sections
    /// advance (`loft`'s rule). The first is the face's plane, whose local `y` runs up the face.
    fn frame(&self, tau: f64) -> Result<Transform, MeshError> {
        let (sin_a, cos_a) = self.tilt(tau).sin_cos();
        Transform::frame(
            -V3::X,
            V3::new(0.0, cos_a, -sin_a),
            V3::new(0.0, -sin_a, -cos_a),
            V3::new(0.0, self.turn_height, self.turn_z(tau)),
        )
        .ok_or_else(|| input("a wood section's frame is not square"))
    }

    /// A world point `(x, y)` in the section plane at `tau`, in that plane's own coordinates.
    fn local(&self, x: f64, y: f64, tau: f64) -> P2 {
        P2::new(-x, (y - self.turn_height) / self.tilt(tau).cos())
    }

    /// The crown's height at `tau`: from the face's top edge up to its highest at [`APEX_SHARE`],
    /// then down to the back's height.
    fn top(&self, tau: f64) -> f64 {
        let crest = self.face_top + self.mm(self.shape.crown_rise_mm);
        if tau <= APEX_SHARE {
            self.face_top + self.mm(self.shape.crown_rise_mm) * (FRAC_PI_2 * tau / APEX_SHARE).sin()
        } else {
            let rear = self.mm(self.shape.rear_mm);
            rear + (crest - rear) * quadrant((tau - APEX_SHARE) / (1.0 - APEX_SHARE), CROWN_EXP)
        }
    }

    /// The sole's flat's height at `tau`: from the leading edge down to the ground at
    /// [`CONTACT_SHARE`], then up to the back's height. Above the ground everywhere else.
    fn bottom(&self, tau: f64) -> f64 {
        if tau <= CONTACT_SHARE {
            self.lead * (1.0 - (FRAC_PI_2 * tau / CONTACT_SHARE).sin())
        } else {
            self.mm(self.shape.rear_mm)
                * (1.0 - quadrant((tau - CONTACT_SHARE) / (1.0 - CONTACT_SHARE), SOLE_EXP))
        }
    }

    /// The head's width heel to toe at `tau`: the face's, widening to the head's at
    /// [`WIDEST_SHARE`], then closing round the back.
    fn width(&self, tau: f64) -> f64 {
        let (face, widest) = (
            self.mm(self.shape.face_width_mm),
            self.mm(self.shape.width_mm),
        );
        if tau <= WIDEST_SHARE {
            face + (widest - face) * (FRAC_PI_2 * tau / WIDEST_SHARE).sin()
        } else {
            widest * quadrant((tau - WIDEST_SHARE) / (1.0 - WIDEST_SHARE), PLAN_EXP)
        }
    }

    /// The head's middle heel to toe at `tau`: the face's, moving toeward behind it.
    fn centre(&self, tau: f64) -> f64 {
        let ease = (FRAC_PI_2 * tau.min(WIDEST_SHARE) / WIDEST_SHARE).sin();
        self.mm(self.shape.face_x_mm) - self.mm(self.shape.toe_shift_mm) * ease
    }

    /// The section's loop at `tau`, in world `(x, y)`, counter-clockwise seen from in front
    /// (toward the toe is the plane's `+x`): from the toe's side at the equator over the crown to
    /// the heel's side, then down round the sole's heel corner, across its flat and up round its
    /// toe corner. The crown's run is the first [`CROWN_POINTS`]` + 1` points and the sole's the
    /// rest with the first point again ([`Head::runs`]).
    fn loop_points(&self, tau: f64) -> Vec<(f64, f64)> {
        let mut points = self.raw_loop(tau);
        if tau < CLEAR_FADE_SHARE && self.squeeze < 1.0 {
            // The face's heel half drawn in, eased back out over the sections behind it, so the
            // heel unfolds behind the hosel. A loop drawn in on one side of its middle is still
            // convex, so no section folds.
            let t = tau / CLEAR_FADE_SHARE;
            let squeeze = self.squeeze + (1.0 - self.squeeze) * t * t * (3.0 - 2.0 * t);
            let middle = self.centre(tau);
            for point in &mut points {
                if point.0 > middle {
                    point.0 = middle + (point.0 - middle) * squeeze;
                }
            }
        }
        points
    }

    /// [`Head::loop_points`] before the face's heel is drawn in.
    fn raw_loop(&self, tau: f64) -> Vec<(f64, f64)> {
        let (top, bottom, width, middle) = (
            self.top(tau),
            self.bottom(tau),
            self.width(tau),
            self.centre(tau),
        );
        let equator = bottom + EQUATOR_SHARE * (top - bottom);
        let (above, below) = (top - equator, equator - bottom);
        let flat = FLAT_SHARE * width;
        let corner = (width - flat) / 2.0;
        let mut points = Vec::with_capacity(CROWN_POINTS + 2 * CORNER_POINTS + FLAT_POINTS);
        for j in 0..=CROWN_POINTS {
            let theta = PI * j as f64 / CROWN_POINTS as f64;
            let (s, c) = theta.sin_cos();
            let across = signed_pow(c, 2.0 / LOOP_TOP_EXP);
            points.push((
                middle - width / 2.0 * across,
                equator + above * signed_pow(s, 2.0 / LOOP_TOP_EXP) * (1.0 + TOE_RISE * across),
            ));
        }
        let quarter = |j: usize| FRAC_PI_2 * j as f64 / CORNER_POINTS as f64;
        let low = |theta: f64| {
            let (s, c) = theta.sin_cos();
            (
                corner * signed_pow(c, 2.0 / LOOP_BOTTOM_EXP).abs(),
                equator - below * s.abs().powf(2.0 / LOOP_BOTTOM_EXP),
            )
        };
        // The heel's corner, from its side at the equator down to the flat's heel end, which is
        // set on the flat's line exactly so the contact section's flat is on the ground.
        for j in 1..CORNER_POINTS {
            let (dx, y) = low(PI + quarter(j));
            points.push((middle + flat / 2.0 + dx, y));
        }
        for j in 0..=FLAT_POINTS {
            points.push((
                middle + flat / 2.0 - flat * j as f64 / FLAT_POINTS as f64,
                bottom,
            ));
        }
        for j in 1..CORNER_POINTS {
            let (dx, y) = low(1.5 * PI + quarter(j));
            points.push((middle - flat / 2.0 - dx, y));
        }
        points
    }

    /// How far the face's heel half must be drawn in toward its middle for every point of its
    /// outline to clear the hosel ([`Head::hosel_clear`]): 1 when it already does, as a driver's
    /// face, standing ahead of its hosel, does. Drawing in the whole half rather than cutting the
    /// face along the hosel keeps every section convex. A cut was tried first, and the notch it
    /// made folded the sole between the face and the sections behind it.
    fn face_squeeze(&self) -> f64 {
        let middle = self.centre(0.0);
        self.raw_loop(0.0)
            .into_iter()
            .filter(|p| p.0 > middle)
            .map(|(x, y)| (self.hosel_clear(y) - middle) / (x - middle))
            .fold(1.0, f64::min)
    }

    /// How far heelward the face may reach at height `y` and stay clear of the hosel, which a
    /// high-lofted face leans back behind: the hosel's tube, [`HOSEL_FOOT_RADIUS_MM`] round the
    /// shaft's axis at its widest, cut by the face's plane. Where the plane passes in front of the
    /// tube the face may reach past it, and the limit releases quickly; where it passes through
    /// the tube, the face stops [`FACE_CLEAR_MM`] short of the cut; where it passes behind, the
    /// face may reach the axis, hidden behind the tube. So a hybrid's face ends at its hosel, as a
    /// real one's does, and a driver's, whose face stands ahead of its hosel, is not drawn in.
    fn hosel_clear(&self, y: f64) -> f64 {
        let (sin_lie, cos_lie) = self.lie_deg.to_radians().sin_cos();
        let reach = HOSEL_FOOT_RADIUS_MM + FACE_CLEAR_MM;
        let z = self.progression - (y - self.lead) * self.loft.tan();
        let axis = y * cos_lie / sin_lie;
        if z >= reach {
            axis + FACE_CLEAR_RELEASE * (z - reach)
        } else if z > -reach {
            axis - (reach * reach - z * z).sqrt() / sin_lie
        } else {
            axis
        }
    }

    /// The crown's run and the sole's, in the plane's coordinates: the loop split at the equator,
    /// the two sharing its points there.
    fn runs(&self, tau: f64) -> (Vec<P2>, Vec<P2>) {
        let points: Vec<P2> = self
            .loop_points(tau)
            .into_iter()
            .map(|(x, y)| self.local(x, y, tau))
            .collect();
        let crown = points[..=CROWN_POINTS].to_vec();
        let mut sole = points[CROWN_POINTS..].to_vec();
        sole.push(points[0]);
        (crown, sole)
    }

    /// Every section's `tau`, face to back: spaced by a cosine so they gather at the face, where
    /// the shell flares, and at the back, where it closes; with the line the sole rests on put in
    /// exactly, replacing the station nearest it.
    fn stations(&self) -> Vec<f64> {
        let mut stations: Vec<f64> = (0..=SECTIONS)
            .map(|i| (1.0 - (PI * i as f64 / SECTIONS as f64).cos()) / 2.0)
            .collect();
        let nearest = (1..SECTIONS)
            .min_by(|&a, &b| {
                (stations[a] - CONTACT_SHARE)
                    .abs()
                    .total_cmp(&(stations[b] - CONTACT_SHARE).abs())
            })
            .unwrap_or(1);
        stations[nearest] = CONTACT_SHARE;
        stations[0] = 0.0;
        stations[SECTIONS] = 1.0;
        stations
    }

    /// The face, the crown and the sole, which close the head between them.
    fn shell(&self) -> Result<[Surface; 3], MeshError> {
        let stations = self.stations();
        let mut crown = Vec::with_capacity(stations.len());
        let mut sole = Vec::with_capacity(stations.len());
        for &tau in &stations {
            let at = self.frame(tau)?;
            let (top, bottom) = self.runs(tau);
            crown.push((Outline::smooth(top, false), at));
            sole.push((Outline::smooth(bottom, false), at));
        }
        Ok([self.face()?, loft(&crown, false)?, loft(&sole, false)?])
    }

    /// The face's outline in its plane's coordinates, and the middle of its box.
    fn face_outline(&self) -> (Vec<P2>, P2, P2) {
        let points: Vec<P2> = self
            .loop_points(0.0)
            .into_iter()
            .map(|(x, y)| self.local(x, y, 0.0))
            .collect();
        let (mut lo, mut hi) = (points[0], points[0]);
        for p in &points {
            lo = P2::new(lo.x.min(p.x), lo.y.min(p.y));
            hi = P2::new(hi.x.max(p.x), hi.y.max(p.y));
        }
        (points, lo, hi)
    }

    /// The face: its outline filled by ear clipping, since a hosel's cut can bite into it
    /// ([`Head::hosel_clear`]). Its UVs are the face frame's millimetres, scaled ([`FaceFrame`]'s
    /// doc): `u` toe to heel, `v` up.
    fn face(&self) -> Result<Surface, MeshError> {
        let at = self.frame(0.0)?;
        let (points, lo, hi) = self.face_outline();
        let uv = |p: &P2| [(hi.x - p.x) / (hi.x - lo.x), (p.y - lo.y) / (hi.y - lo.y)];
        // Counter-clockwise in the plane faces its `+z`, into the head, so each is wound the
        // other way round to face out of the face.
        let triangles = triangulate(&points)?
            .into_iter()
            .map(|[a, b, c]| [a as u32, c as u32, b as u32])
            .collect();
        Surface::from_triangles(
            points.iter().map(|p| at.point(p.lifted())).collect(),
            points.iter().map(uv).collect(),
            triangles,
        )
    }

    /// C10's face frame: at the middle of the face's box, `x` toe to heel, `y` up the face and `z`
    /// out of it, with the face's UV box the outline's.
    fn face_frame(&self) -> Result<FaceFrame, MeshError> {
        let at = self.frame(0.0)?;
        let (_, lo, hi) = self.face_outline();
        let (half_w, half_h) = ((hi.x - lo.x) / 2.0, (hi.y - lo.y) / 2.0);
        let (sin_l, cos_l) = self.loft.sin_cos();
        FaceFrame::new(
            at.point(((lo + hi) * 0.5).lifted()),
            V3::X,
            V3::new(0.0, cos_l, -sin_l),
            V3::new(0.0, sin_l, cos_l),
            [-half_w, -half_h],
            [2.0 * half_w, 2.0 * half_h],
        )
        .ok_or_else(|| input("the face frame is not square"))
    }

    /// The hosel, and an adjustable hosel's sleeve: lathes up the shaft's axis, built up `+y` and
    /// placed by [`address_frame`] as the shaft is, with their seams turned to the back. The hosel
    /// runs from a cone buried in the heel, out to its foot's radius, tapering to the shape's
    /// hosel's top ([`WoodShape::hosel`]), or to the sleeve's foot, where the sleeve, a little proud of it,
    /// carries on to the top with a ring cut round it.
    fn hosel(&self, adjustable: bool) -> Result<(Surface, Option<Surface>), MeshError> {
        let fit = Hosel {
            top_mm: self.shape.hosel_top_mm,
            ..Hosel::WOOD
        };
        let (foot, top) = (self.mm(self.shape.hosel_foot_mm), fit.top_mm);
        let top_radius = fit.outer_diameter_mm / 2.0;
        let radius_at = |a: f64| {
            HOSEL_FOOT_RADIUS_MM + (top_radius - HOSEL_FOOT_RADIUS_MM) * (a - foot) / (top - foot)
        };
        let tube_top = if adjustable { top - SLEEVE_MM } else { top };
        if foot + HOSEL_FOOT_RADIUS_MM >= tube_top {
            return Err(input(format!(
                "a hosel whose foot, {foot:.1} mm up the shaft's axis, is above its top"
            )));
        }
        let tube = lathe(
            &Outline::with_creases(
                vec![
                    P2::new(0.0, foot - HOSEL_FOOT_RADIUS_MM),
                    P2::new(HOSEL_FOOT_RADIUS_MM, foot),
                    P2::new(radius_at(tube_top), tube_top),
                    P2::new(0.0, tube_top),
                ],
                false,
                vec![1, 2],
            )?,
            HOSEL_SEGMENTS,
        )?;
        let sleeve = if adjustable {
            let (base, r) = (
                tube_top - SLEEVE_SINK_MM,
                radius_at(tube_top) + SLEEVE_PROUD_MM,
            );
            let ring = tube_top + SLEEVE_RING_SHARE * SLEEVE_MM;
            let inner = r - SLEEVE_RING_DEPTH_MM;
            let profile = vec![
                P2::new(0.0, base),
                P2::new(r, base),
                P2::new(r, ring),
                P2::new(inner, ring + SLEEVE_RING_DEPTH_MM),
                P2::new(inner, ring + SLEEVE_RING_MM - SLEEVE_RING_DEPTH_MM),
                P2::new(r, ring + SLEEVE_RING_MM),
                P2::new(r, top - SLEEVE_CHAMFER_MM),
                P2::new(top_radius, top),
                P2::new(0.0, top),
            ];
            Some(lathe(
                &Outline::with_creases(profile, false, (1..=7).collect())?,
                HOSEL_SEGMENTS,
            )?)
        } else {
            None
        };
        let seam_to_back = Transform::rotation(V3::Y, PI)
            .ok_or_else(|| input("a half turn about the hosel's axis"))?;
        let lean = address_frame(self.lie_deg)
            .ok_or_else(|| input(format!("a lie of {}°", self.lie_deg)))?;
        let place = seam_to_back.then(lean);
        Ok((
            tube.transformed(&place),
            sleeve.map(|s| s.transformed(&place)),
        ))
    }

    /// The sole's flat seen from the heel, as `(z, y)` at `tau`: every point of the flat at one
    /// `tau` is on one line heel to toe, so the flat is this curve swept along `x`.
    fn sole_profile(&self, tau: f64) -> P2 {
        let y = self.bottom(tau);
        P2::new(
            self.turn_z(tau) - (y - self.turn_height) * self.tilt(tau).tan(),
            y,
        )
    }

    /// The badge and the club's mark: two plates side by side heel to toe on the sole's flat,
    /// centred [`PLATE_SHARE`] of the depth back, the mark toward the toe, each set on the flat's
    /// tangent there and sunk far enough that its corners stay buried where the sole curves away
    /// from them. Each reads heel to toe with its foot toward the back, so with the club turned
    /// over and its face away the words read left to right. One with too little room is left out.
    fn plates(&self) -> Result<Vec<Plate>, MeshError> {
        let tau = PLATE_SHARE;
        let at = self.sole_profile(tau);
        let step = 1e-4;
        let forward = (self.sole_profile(tau - step) - self.sole_profile(tau + step)) * 0.5;
        let length = forward.dot(forward).sqrt();
        if length.is_nan() || length <= 0.0 {
            return Err(input("a sole with no slope at the plates"));
        }
        let forward = forward * (1.0 / length);
        // Out of the sole: down and back, square to the flat seen from the heel, and `X × forward`
        // so the plate's frame is right-handed.
        let out = P2::new(forward.y, -forward.x);
        // The flat as drawn, a polyline through the sections, and how far it lies inside the
        // tangent at a distance `d` along it: a convex sole curves away from a plate on both sides.
        let drawn: Vec<P2> = self
            .stations()
            .into_iter()
            .map(|t| self.sole_profile(t))
            .collect();
        let gap = |d: f64| {
            drawn
                .windows(2)
                .find_map(|w| {
                    let (a, b) = ((w[0] - at).dot(forward), (w[1] - at).dot(forward));
                    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                    (lo <= d && d <= hi && hi > lo).then(|| {
                        let t = (d - a) / (b - a);
                        let p = w[0] + (w[1] - w[0]) * t;
                        -(p - at).dot(out)
                    })
                })
                .unwrap_or(0.0)
                .max(0.0)
        };
        // The flat's width where it is narrowest under the plates: the first section wholly behind
        // their back edge, since the head narrows behind its widest section and the flat between
        // two sections is never narrower than the one behind.
        let height = BADGE_MM.1.max(SLOT_MM.1);
        let behind = self
            .stations()
            .into_iter()
            .filter(|&t| {
                t > tau
                    && (self.sole_profile(t) - at).dot(forward) <= -(height / 2.0 + PLATE_MARGIN_MM)
            })
            .fold(1.0, f64::min);
        let flat = FLAT_SHARE * self.width(behind);
        let (toe_end, heel_end) = (
            self.centre(tau) - flat / 2.0 + PLATE_MARGIN_MM,
            self.centre(tau) + flat / 2.0 - PLATE_MARGIN_MM,
        );
        let mut plates = Vec::new();
        let mut from = toe_end;
        // Each plate's groups and material ride beside its role, and the badge's plate shortens
        // to the room the flat leaves while the club's mark keeps its size or is left out. Said
        // here rather than by a match on the role, since a role a sole never carries (a bag's
        // `Maker`, P18) has no answer on a wood.
        for (size, role, shortens, (rim_group, group, material)) in [
            (
                SLOT_MM,
                LetteringRole::Slot,
                false,
                (
                    WoodHead::SLOT_PLATE,
                    WoodHead::SLOT_LETTERING,
                    IronHead::HEAD_MATERIAL,
                ),
            ),
            (
                BADGE_MM,
                LetteringRole::Badge,
                true,
                (
                    WoodHead::BADGE,
                    WoodHead::BADGE_LETTERING,
                    IronHead::BADGE_MATERIAL,
                ),
            ),
        ] {
            let room = heel_end - from;
            let length = if shortens { size.0.min(room) } else { size.0 };
            if length > room || length < size.1 || size.1 < PLATE_LEAST_HEIGHT_MM {
                continue;
            }
            let half = size.1 / 2.0;
            let sink = PLATE_SINK_MM + gap(-half).max(gap(half));
            let origin = at - out * sink;
            let frame = Transform::frame(
                V3::X,
                V3::new(0.0, forward.y, forward.x),
                V3::new(0.0, out.y, out.x),
                V3::new(from + length / 2.0, origin.y, origin.x),
            )
            .ok_or_else(|| input("a sole plate's frame is not square"))?;
            let (rim, face) = plate_solid(length, size.1, sink + PLATE_RELIEF_MM, &frame)?;
            plates.push(Plate {
                rim_group,
                material,
                rim,
                face,
                lettering: Lettering {
                    role,
                    group,
                    uv_min: [0.0, 0.0],
                    uv_max: [1.0, 1.0],
                    width_mm: length,
                    height_mm: size.1,
                },
            });
            from += length + PLATE_GAP_MM;
        }
        Ok(plates)
    }
}

/// A plate's two surfaces and the lettering region its face is.
struct Plate {
    rim_group: &'static str,
    material: &'static str,
    rim: Surface,
    face: Surface,
    lettering: Lettering,
}

/// The volume the surfaces close together, in cubic millimetres: the signed tetrahedra from the
/// origin, as [`Mesh::volume`] sums them, in `f64` before any point is narrowed.
fn enclosed_volume(parts: &[Surface]) -> f64 {
    parts
        .iter()
        .flat_map(|part| {
            let p = part.positions();
            part.triangles().iter().map(move |&[a, b, c]| {
                let (a, b, c) = (p[a as usize], p[b as usize], p[c as usize]);
                a.dot(b.cross(c)) / 6.0
            })
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_loop_is_convex_and_only_the_contact_section_touches_the_ground() {
        for shape in WoodShape::ALL {
            let (least, most) = shape.loft_range_deg();
            for (loft_deg, lie_deg) in [(least, 66.0), (most, 50.0), (most, 66.0)] {
                let head = Head::new(
                    &WoodHead {
                        shape,
                        loft_deg,
                        lie_deg,
                        volume_cc: None,
                        adjustable_hosel: false,
                    },
                    1.0,
                )
                .unwrap();
                let name = format!("{shape:?} at {loft_deg}° and {lie_deg}°");
                for tau in head.stations() {
                    let points = head.loop_points(tau);
                    let lowest = points.iter().map(|p| p.1).fold(f64::MAX, f64::min);
                    if tau == CONTACT_SHARE {
                        assert_eq!(lowest, 0.0, "{name}");
                        let resting = points.iter().filter(|p| p.1 == 0.0).count();
                        assert_eq!(resting, FLAT_POINTS + 1, "{name}");
                    } else {
                        // Clear of the ground by more than the pins' 1e-3 mm, so only the contact
                        // section's flat is read as resting on it.
                        assert!(lowest > 2e-3, "{name} at {tau}: {lowest}");
                    }
                    if tau == 1.0 {
                        assert!(points.iter().all(|p| *p == points[0]), "{name}");
                        continue;
                    }
                    // Seen from in front the toe is to the left, so a loop running from the toe
                    // over the top to the heel turns clockwise in the world's `x` and `y`, at
                    // every point or along a straight run, and never back.
                    let n = points.len();
                    for i in 0..n {
                        let (a, b, c) = (points[i], points[(i + 1) % n], points[(i + 2) % n]);
                        let turn = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
                        assert!(turn <= 1e-9, "{name} at {tau}, point {i}: {turn}");
                    }
                }
            }
        }
    }
}
