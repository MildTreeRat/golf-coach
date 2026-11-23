//! Iron heads, drawn from the spec: blade, players cavity, cavity and game improvement, at the
//! club's loft, lie, offset and bounce (P14), with their grooves, cavity, badge, lettering regions
//! and face frame (P15). [M45 P14, P15]
//!
//! # What is drawn
//!
//! A head is drawn in the address frame (`shaft.rs`'s doc: the ground is `y = 0`, the shaft's axis
//! rises from the origin at the lie toward `+x`, the face looks along `+z`, and the toe is at `-x`
//! for a right-handed club), as these groups:
//!
//! - [`IronHead::FACE`]: the hitting face, one flat plane from the heel to the toe's tip, with a
//!   slot cut for each groove;
//! - [`IronHead::BODY`]: the rest of the blade (the top line, the back with its cavity, the sole
//!   and the toe's rounding) and the neck that carries the heel up into the hosel;
//! - [`IronHead::HOSEL`]: a tapered tube on the shaft's axis, closed at both ends, whose top is
//!   [`Hosel::IRON`]'s, where the ferrule's foot sits. It is a solid of its own and overlaps the
//!   neck, as P13's parts overlap, so its foot needs no blending into the heel;
//! - [`IronHead::GROOVES`]: each groove's walls and floor, square channels cut into the face. The
//!   face, the grooves and the body are one closed solid between them;
//! - [`IronHead::BADGE`] and [`IronHead::BADGE_LETTERING`]: a plate set into the middle of the
//!   back, its rim and its outer face, which is the lettering region for the badge's words;
//! - [`IronHead::TOE_PLATE`] and [`IronHead::TOE_LETTERING`]: a smaller plate on the back of the
//!   toe, for the slot's mark. Each plate is a solid of its own, sunk into the back as the hosel is
//!   into the neck.
//!
//! With the mesh, [`IronHead::drawn`] gives the face frame (C10) and the two lettering regions
//! (C4), `head.rs`'s shapes.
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
//! sole's width, how the back runs from the top line down to the sole (a blade's muscle, a
//! cavity's flange), and whether a pocket is cut into the back. The figures are estimates of a
//! typical 7 iron of each kind; nothing published gives them, and a measured head or a finding's
//! raw dimensions would revise them. Every slot of a set is drawn at the same proportions and its
//! own loft, lie, offset and bounce.
//!
//! **A wedge is drawn here too** (P16, `wedge.rs`): its own [`Proportions`], checked against its
//! own ranges, through [`draw_blade`], with a sole ([`Sole`]) its grind widens, narrows and
//! relieves toward the heel and the toe. An iron's sole is its shape's width with no relief, so
//! every iron section's trailing edge is one point, as P14 drew it, and P16 moved no iron's
//! vertex.
//!
//! # The detail (P15)
//!
//! - **Grooves** run parallel to the leading edge, from [`GROOVE_HEEL_MM`] in from the face's heel
//!   edge to where the toe starts to round, [`GROOVE_PITCH_MM`] apart, each [`GROOVE_WIDTH_MM`]
//!   wide and [`GROOVE_DEPTH_MM`] deep. Their count is however many fit below the face's top edge
//!   where the grooves start, which is where the face is lowest, so it depends on the shape alone
//!   and every slot of a set has the same. Every section carries the grooves' edges as points on
//!   its face line, so the slots fall on the loft's own rows and columns and nothing meets a
//!   neighbour mid-edge. The face's toe rounds toward a tip, and a groove of fixed height cannot
//!   follow it there, so the grooves stop where it starts.
//! - **The cavity** is a pocket cut into the back of the three cavity shapes: below a lip under the
//!   top line, down past the plate onto the flange's ledge, between a heel pad and a toe pad
//!   ([`TOE_PAD_MM`]), to a floor that leaves the face plate thinner than the top line. A section
//!   inside the pocket has its back cut to the floor, one outside it does not, and the loft between
//!   the two is the pocket's wall. The pocket's corners are creases, and the pads either side are
//!   smooth.
//! - **The badge and the toe's plate** are rounded rectangles set into flat parts of the back: the
//!   badge in the middle of the pocket's floor (or a blade's flat upper back), turned to run along
//!   the flat it sits on, which rises toward the toe as the top line does; the toe's plate on the
//!   toe pad. Each is as large as its flat allows, inside a margin, up to its own size, and one with
//!   too little room is not drawn.
//! - **The face frame** (C10) is centred heel to toe between the grooves' ends and halfway up the
//!   face there, which is where a strike label's printed centre is put.
//!
//! # Where a value is unknown
//!
//! Loft and lie are always known here: P20 fills an unknown one from C21's typical table and the
//! club view says so. An unknown **offset or bounce** is drawn at the shape's own typical figure
//! ([`IronShape::typical_offset_mm`], [`IronShape::typical_bounce_deg`]), as P13 draws an unknown
//! shaft material as a plain taper: C21's table holds only loft, lie and length, so there is no
//! club-view line for these two, and the drawer's row stays absent (rule 6). No finding carries a
//! groove's size or count (`ClubSpec` has no field for either), so every groove is drawn at this
//! module's figures and nothing about them is shown.

use std::f64::consts::{FRAC_PI_2, PI};

use contracts::gear::HeadShape;
use serde::Serialize;

use crate::cache::{content_hash, ContentHash};
use crate::geom::{Transform, P2, V3};
use crate::head::{plate_solid, DrawnHead, FaceFrame, Lettering, LetteringRole, PLATE_SINK_MM};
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
/// leading edge with it. Provisional, P14's.
pub const HOSEL_BASE_DIAMETER_MM: f64 = 0.600 * MM_PER_IN;

/// A groove's width up the face, its depth into it, and the pitch from one groove's lower edge to
/// the next's. The Rules of Golf hold an iron's grooves to at most 0.035 in (0.889 mm) wide and
/// 0.020 in (0.508 mm) deep, with neighbouring edges at least three widths and at least 0.075 in
/// (1.905 mm) apart: figures P15 recalled and did not check against the rule's text, and the
/// constants are held inside them when the crate compiles. Within them, the figures are P15's estimates of a typical
/// iron. A finding that publishes a groove's size, or a measured face, would revise them.
pub const GROOVE_WIDTH_MM: f64 = 0.8;
pub const GROOVE_DEPTH_MM: f64 = 0.4;
pub const GROOVE_PITCH_MM: f64 = 3.5;

// The limits the grooves' doc recalls, checked when the crate compiles, as `budget.rs` checks
// C19's figures, so no change to a groove's figures can step outside them.
const _: () = assert!(GROOVE_WIDTH_MM <= 0.035 * MM_PER_IN);
const _: () = assert!(GROOVE_DEPTH_MM <= 0.020 * MM_PER_IN);
const _: () = assert!(GROOVE_PITCH_MM - GROOVE_WIDTH_MM >= 3.0 * GROOVE_WIDTH_MM);
const _: () = assert!(GROOVE_PITCH_MM - GROOVE_WIDTH_MM >= 0.075 * MM_PER_IN);

/// From the face's heel edge to the grooves' heel end. Provisional, P15's.
pub const GROOVE_HEEL_MM: f64 = 6.0;

/// The lowest groove's lower edge, up the face from the leading edge, and the least room between
/// the highest groove's upper edge and the face's top edge where the grooves start. Provisional,
/// P15's.
const FIRST_GROOVE_MM: f64 = 3.0;
const GROOVE_TOP_MARGIN_MM: f64 = 3.0;

/// The toe pad: from the pocket's toe wall to where the toe starts to round, behind the grooves'
/// toe end. The toe's plate sits on it. A blade has no pocket, and its toe's plate is placed as if it
/// had. Provisional, P15's.
pub const TOE_PAD_MM: f64 = 12.0;

/// The heel pad: from the face's heel edge to the pocket's heel wall. Provisional, P15's.
const HEEL_PAD_MM: f64 = 4.0;

/// How far each of the pocket's walls runs across the back while it drops to the floor, so a wall
/// stands at a steep draft rather than square, as a cast cavity's does. Provisional, P15's.
const POCKET_WALL_MM: f64 = 1.0;

/// A plate is kept this far inside the flat it sits on, and not drawn with less than this height.
/// How far it is sunk and how its corners round are `head.rs`'s ([`PLATE_SINK_MM`], shared with
/// the putters' plates). Provisional, P15's.
pub(crate) const PLATE_MARGIN_MM: f64 = 1.0;
pub(crate) const PLATE_LEAST_HEIGHT_MM: f64 = 2.0;

/// The largest each plate is drawn, length then height, and how far the toe's stands proud: a
/// badge across most of a cavity, and a mark big enough for a number. Provisional, P15's.
const BADGE_MM: (f64, f64) = (30.0, 9.0);
const TOE_PLATE_MM: (f64, f64) = (8.0, 6.0);
const TOE_PLATE_RELIEF_MM: f64 = 0.3;

/// How near an evenly spaced section may come to a placed one (a groove's end, a pocket's wall)
/// before it is left out, so no row of the loft is a sliver.
const STATION_GAP_MM: f64 = 1.0;

/// How far up the shaft's axis the hosel's widest ring is. Below it the hosel closes in a cone
/// buried in the neck. Provisional, P14's.
const HOSEL_BASE_MM: f64 = 18.0;

/// Turns about the axis for the hosel. Even, so that one turn faces straight along `+z` and the
/// hosel's most forward point is a vertex the offset pin can read.
const HOSEL_SEGMENTS: usize = 24;

/// The neck: how far up the shaft's axis it closes (inside the hosel, above its widest ring), and
/// its length heel to toe. The face's heel edge is that length toeward of where it closes, so a
/// flatter lie, whose axis leans further toward the heel, puts the face a little further from the
/// ground point. Provisional, P14's.
const NECK_POLE_MM: f64 = 24.0;
const NECK_MM: f64 = 12.0;

/// The sole's lowest line is this share of its width back from the leading edge, so the front
/// flat (at the bounce) is the longer. The trailing flat rises from it at [`TRAIL_RELIEF_DEG`]
/// above the ground, so a sole rests on one line and never on its trailing edge. Both
/// provisional, P14's.
const CONTACT_SHARE: f64 = 0.55;
pub const TRAIL_RELIEF_DEG: f64 = 10.0;

/// The toe's tip is on the face, this share of the toe's height up from the leading edge. The toe
/// rounds to it from below and above, over its own length ([`Proportions::toe_round_mm`]), so its
/// lower corner is the tighter, as a real toe's is.
const TOE_TIP_SHARE: f64 = 0.42;

/// How finely the blade is drawn: sections across the face's straight run (before the placed ones
/// join them), round the toe and along the neck, and points down a back with no pocket between the
/// top line and the sole. The face is flat and the sole straight, so the straight run needs few;
/// the toe and the neck curve, so they take more.
const FLAT_SECTIONS: usize = 8;
const TOE_SECTIONS: usize = 16;
const NECK_SECTIONS: usize = 12;
const BACK_POINTS: usize = 14;

/// How a back with a pocket is drawn: points on the plate between the pocket's top wall and where
/// the plate ends, on the ledge between there and the pocket's bottom wall, and down the flange to
/// the trailing edge. Fixed counts, because a loft joins point `k` of one section to point `k` of
/// the next.
const PLATE_POINTS: usize = 4;
const LEDGE_POINTS: usize = 2;
const FLANGE_POINTS: usize = 8;

/// The pocket's corners in a back run (`[TB, back…, TE]`): the top wall's head and foot, then the
/// bottom wall's foot and head.
const POCKET_CREASES: [usize; 4] = [
    1,
    2,
    4 + PLATE_POINTS + LEDGE_POINTS,
    5 + PLATE_POINTS + LEDGE_POINTS,
];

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
pub(crate) enum Back {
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

/// A cavity's pocket: the back cut down to a floor `floor_mm` behind the face, below a lip running
/// `lip_mm` down the back from the top line, to a ledge `bottom_share` of the way down the back
/// (past the plate, onto the flange). Lengths in millimetres.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pocket {
    floor_mm: f64,
    lip_mm: f64,
    bottom_share: f64,
}

/// A shape's proportions, for a 7 iron (the module doc's *The shapes*), or for a wedge
/// (`wedge.rs`, which draws its blade through this module). Lengths in millimetres.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Proportions {
    /// The face's length heel to toe, from its heel edge to the toe's tip.
    pub(crate) face_length_mm: f64,
    /// How much of that the toe's rounding takes.
    pub(crate) toe_round_mm: f64,
    /// The face's height up its own slope, at its heel edge and where the toe starts to round.
    /// The top line rises between the two.
    pub(crate) heel_slant_mm: f64,
    pub(crate) toe_slant_mm: f64,
    /// The top line's thickness, square to the face.
    pub(crate) top_line_mm: f64,
    /// The sole's width along the ground, leading edge to trailing edge, before a wedge's grind
    /// widens or narrows it ([`Sole::width_mm`]).
    pub(crate) sole_mm: f64,
    /// The share of the back, from the top line down, that is a plate as thick as the top line.
    pub(crate) plate_share: f64,
    pub(crate) back: Back,
    /// What an unknown offset and bounce are drawn at.
    pub(crate) offset_mm: f64,
    pub(crate) bounce_deg: f64,
    /// The pocket cut into the back, which a blade has none of.
    pub(crate) pocket: Option<Pocket>,
    /// How far the badge stands proud of the back: a blade's is a stamped panel, a cavity's a
    /// medallion.
    pub(crate) badge_relief_mm: f64,
}

/// The sole behind the line it rests on: its width, and how its trailing flat rises. An iron's
/// is its shape's width at [`TRAIL_RELIEF_DEG`], the same from heel to toe ([`Sole::iron`]). A
/// wedge's grind (`wedge.rs`'s `WedgeSole`) widens or narrows it, steepens the trailing flat, and
/// lifts it further toward the heel, the toe or both: the relief a grind takes off a real sole.
///
/// **A grind never moves the line the sole rests on, nor the front flat**: the leading edge, the
/// bounce and the lie are read off those (the module doc's *The four numbers*), and a maker
/// publishes a grind's bounce with the grind, so the spec's bounce is already the grind's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sole {
    /// Leading edge to trailing edge, along the ground.
    pub(crate) width_mm: f64,
    /// The trailing flat's rise above the ground, where nothing lifts it further.
    pub(crate) trail_relief_deg: f64,
    /// How much steeper the trailing flat rises at the heel's end of the straight run, and at
    /// the toe's, each eased in over [`RELIEF_MM`].
    pub(crate) heel_relief_deg: f64,
    pub(crate) toe_relief_deg: f64,
}

impl Sole {
    /// An iron's sole: its shape's width, a trailing flat at [`TRAIL_RELIEF_DEG`], and no relief.
    fn iron(shape: &Proportions) -> Sole {
        Sole {
            width_mm: shape.sole_mm,
            trail_relief_deg: TRAIL_RELIEF_DEG,
            heel_relief_deg: 0.0,
            toe_relief_deg: 0.0,
        }
    }

    fn is_relieved(&self) -> bool {
        self.heel_relief_deg != 0.0 || self.toe_relief_deg != 0.0
    }
}

/// How far into the straight run, from the face's heel edge and from where the toe starts to
/// round, a sole's heel and toe relief ([`Sole`]) eases in over. A grind's relief is under the
/// heel and the toe, and this leaves the middle of a wedge's straight run (about 14 mm) resting on
/// its full sole. Provisional, P16's.
pub(crate) const RELIEF_MM: f64 = 18.0;

/// What a blade is drawn from: a shape's proportions, the four numbers as drawn (an unknown offset
/// or bounce already given its typical figure), and the sole. An iron ([`IronHead::drawn`]) and a
/// wedge (`wedge.rs`) are each checked against their own ranges and drawn through
/// [`draw_blade`].
pub(crate) struct BladeSpec {
    pub(crate) shape: &'static Proportions,
    pub(crate) loft_deg: f64,
    pub(crate) lie_deg: f64,
    pub(crate) offset_mm: f64,
    pub(crate) bounce_deg: f64,
    pub(crate) sole: Sole,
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
    pocket: None,
    badge_relief_mm: 0.3,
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
    pocket: Some(Pocket {
        floor_mm: 3.5,
        lip_mm: 2.0,
        bottom_share: 0.6,
    }),
    badge_relief_mm: 0.8,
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
    pocket: Some(Pocket {
        floor_mm: 3.0,
        lip_mm: 2.5,
        bottom_share: 0.65,
    }),
    badge_relief_mm: 1.0,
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
    pocket: Some(Pocket {
        floor_mm: 2.8,
        lip_mm: 3.0,
        bottom_share: 0.7,
    }),
    badge_relief_mm: 1.2,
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

    /// The offset drawn when the spec gives none: P14's estimate of a 7 iron of the shape, more
    /// for a larger head, as makers set them.
    pub fn typical_offset_mm(self) -> f64 {
        self.proportions().offset_mm
    }

    /// The bounce drawn when the spec gives none, on the same terms.
    pub fn typical_bounce_deg(self) -> f64 {
        self.proportions().bounce_deg
    }

    /// Whether the shape's back has a pocket cut into it: every shape but the blade.
    pub fn has_cavity(self) -> bool {
        self.proportions().pocket.is_some()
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
/// ([`IronHead::PART`]) and one mesh with the groups the module doc lists.
///
/// It takes the shaft at [`Hosel::IRON`] ([`IronHead::hosel`]), so a [`ShaftAssembly`] at the same
/// lie with that hosel fits it with no transform: the hosel's top is the ferrule's foot and its
/// bore holds the shaft's tip.
///
/// The fields are what the mesh is built from, so they are what [`IronHead::content_hash`] hashes;
/// colours, the finish and the lettering's words are materials, applied when it is drawn.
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
    /// The face's group: one plane with the grooves' slots cut in it, drawn in
    /// [`IronHead::FACE_MATERIAL`].
    pub const FACE: &'static str = "face";
    /// The blade's other surfaces and the neck, drawn in [`IronHead::HEAD_MATERIAL`].
    pub const BODY: &'static str = "body";
    /// The hosel's group, drawn in [`IronHead::HEAD_MATERIAL`].
    pub const HOSEL: &'static str = "hosel";
    /// The grooves' walls and floors, drawn in [`IronHead::GROOVE_MATERIAL`].
    pub const GROOVES: &'static str = "grooves";
    /// The badge's rim and its sunk underside, and its outer face: the lettering region for the
    /// badge's words ([`LetteringRole::Badge`]). Both drawn in [`IronHead::BADGE_MATERIAL`].
    pub const BADGE: &'static str = "badge";
    pub const BADGE_LETTERING: &'static str = "badge-lettering";
    /// The toe's plate and its outer face: the lettering region for the slot's mark
    /// ([`LetteringRole::Slot`]). Both drawn in [`IronHead::HEAD_MATERIAL`], since the mark is
    /// stamped into the head's own metal.
    pub const TOE_PLATE: &'static str = "toe-plate";
    pub const TOE_LETTERING: &'static str = "toe-lettering";
    /// A face is often finished apart from the rest of the head (milled, blasted), so it has a
    /// material of its own for P29 to draw.
    pub const FACE_MATERIAL: &'static str = "face";
    /// The head's finish (`Appearance.finish`, `head_colours`).
    pub const HEAD_MATERIAL: &'static str = "head";
    /// The face's metal, cut: a material of its own so P29 can draw a groove darker than the face
    /// around it, which is how a groove reads on a real face at any distance.
    pub const GROOVE_MATERIAL: &'static str = "groove";
    /// The badge, often a coloured insert rather than the head's own metal.
    pub const BADGE_MATERIAL: &'static str = "badge";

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

    /// The mesh in the address frame (the module doc): [`IronHead::drawn`]'s, with its face frame
    /// and lettering regions left out.
    pub fn mesh(&self) -> Result<Mesh, MeshError> {
        Ok(self.drawn()?.mesh)
    }

    /// The mesh, its face frame and its lettering regions, from one build. Refused: a loft, lie,
    /// offset or bounce that is not finite or lies outside its range ([`LOFT_RANGE_DEG`],
    /// [`LIE_RANGE_DEG`], [`OFFSET_RANGE_MM`], [`BOUNCE_RANGE_DEG`]).
    pub fn drawn(&self) -> Result<DrawnHead, MeshError> {
        self.check()?;
        let shape = self.shape.proportions();
        draw_blade(&BladeSpec {
            shape,
            loft_deg: self.loft_deg,
            lie_deg: self.lie_deg,
            offset_mm: self.drawn_offset_mm(),
            bounce_deg: self.drawn_bounce_deg(),
            sole: Sole::iron(shape),
        })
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
}

/// A blade drawn: the groups the module doc lists, its face frame and its lettering regions, from
/// one build. The spec's numbers have been checked against the caller's ranges.
pub(crate) fn draw_blade(spec: &BladeSpec) -> Result<DrawnHead, MeshError> {
    let blade = Blade::new(spec)?;
    let planar = blade.planar()?;
    let mut mesh = Mesh::new();
    mesh.push(
        IronHead::FACE,
        IronHead::FACE_MATERIAL,
        &blade.face(&planar)?,
    )?;
    mesh.push(
        IronHead::BODY,
        IronHead::HEAD_MATERIAL,
        &blade.body(&planar)?,
    )?;
    mesh.push(
        IronHead::HOSEL,
        IronHead::HEAD_MATERIAL,
        &hosel_tube(spec.lie_deg)?,
    )?;
    mesh.push(
        IronHead::GROOVES,
        IronHead::GROOVE_MATERIAL,
        &blade.grooves(&planar)?,
    )?;
    let mut lettering = Vec::new();
    for plate in [blade.badge()?, blade.toe_plate()?].into_iter().flatten() {
        mesh.push(plate.rim_group, plate.material, &plate.rim)?;
        mesh.push(plate.lettering.group, plate.material, &plate.face)?;
        lettering.push(plate.lettering);
    }
    Ok(DrawnHead {
        mesh,
        face: blade.face_frame()?,
        lettering,
    })
}

/// The hosel: a cone buried in the neck, out to its widest ring, then a taper up the axis to
/// [`Hosel::IRON`]'s top, closed flat under the ferrule's foot. Built up `+y` and placed by
/// [`address_frame`], as the shaft is, with its lathe seam turned to the back.
fn hosel_tube(lie_deg: f64) -> Result<Surface, MeshError> {
    let hosel = Hosel::IRON;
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
    let lean = address_frame(lie_deg).ok_or_else(|| input(format!("a lie of {lie_deg}°")))?;
    Ok(tube.transformed(&seam_to_back.then(lean)))
}

/// The leading edge's index in a section. The rest are [`Blade`]'s, since the grooves' count moves
/// them: `1..=2n` the grooves' lower and upper edges on the face, then `tf` the face's top edge,
/// `tb` the top line's back edge, the back's points, `te` the sole's trailing edge, and last the
/// line the sole rests on. The leading edge, both top-line points and the trailing edge are
/// creases; the contact line is not, so the sole shades as one curve.
const LE: usize = 0;

/// A line up the back, as a function of the face's height at its section: `q = of_slant × slant +
/// plus`. Every line a plate is fitted between is one, because every point of a straight-run
/// section moves with the face's height (the top line rising toward the toe) and with nothing else.
#[derive(Clone, Copy, Debug)]
struct Line {
    of_slant: f64,
    plus: f64,
}

/// The blade worked out in a section's plane, `(s, h)`: `s` forward along the world's `z` and `h`
/// up its `y`. A section at `x` is placed there by [`placed`].
struct Blade {
    shape: &'static Proportions,
    /// The leading edge where the sole runs straight, and the directions up the face and out of it.
    leading: P2,
    up: P2,
    out: P2,
    /// The sole's trailing edge where nothing lifts it further ([`Blade::trailing_at`] gives it at
    /// each section), and the line the sole rests on.
    trailing: P2,
    contact: P2,
    /// The sole, and the length of its trailing flat behind the contact line.
    sole: Sole,
    aft: f64,
    /// Where the face's heel edge is, where the toe starts to round, and where the neck closes.
    heel_x: f64,
    toe_x: f64,
    neck_x: f64,
    /// The points every toe section shrinks toward and every neck section blends toward.
    toe_tip: P2,
    neck_pole: P2,
    /// Each groove's lower and upper edge, up the face from the leading edge, lowest first.
    grooves: Vec<(f64, f64)>,
    /// Where the grooves start at the heel; they end at `toe_x`.
    groove_x: f64,
    /// The pocket's walls heel to toe: the heel wall's head and foot, then the toe wall's foot and
    /// head. Placed for every shape, because the badge and the toe's plate are placed by them; only
    /// a shape with a pocket cuts it.
    walls: [f64; 4],
    /// The section's indices that move with the grooves' count (the [`LE`] doc).
    tf: usize,
    tb: usize,
    te: usize,
}

impl Blade {
    fn new(spec: &BladeSpec) -> Result<Blade, MeshError> {
        let shape = spec.shape;
        let sole = spec.sole;
        let (sin_l, cos_l) = spec.loft_deg.to_radians().sin_cos();
        let (sin_lie, cos_lie) = spec.lie_deg.to_radians().sin_cos();
        let up = P2::new(-sin_l, cos_l);
        let out = P2::new(cos_l, sin_l);
        let front = HOSEL_BASE_DIAMETER_MM / 2.0 - spec.offset_mm;
        let fore = CONTACT_SHARE * sole.width_mm;
        let aft = sole.width_mm - fore;
        let leading = P2::new(front, fore * spec.bounce_deg.to_radians().tan());
        let neck_x = NECK_POLE_MM * cos_lie;
        let heel_x = neck_x - NECK_MM;
        let toe_x = heel_x - (shape.face_length_mm - shape.toe_round_mm);
        let groove_x = heel_x - GROOVE_HEEL_MM;

        // As many grooves as fit below the face's top edge where they start, which is where the
        // face is lowest, since its top edge rises toward the toe.
        let room = shape.heel_slant_mm
            + (shape.toe_slant_mm - shape.heel_slant_mm) * GROOVE_HEEL_MM / (heel_x - toe_x)
            - GROOVE_TOP_MARGIN_MM
            - FIRST_GROOVE_MM
            - GROOVE_WIDTH_MM;
        let count = (room / GROOVE_PITCH_MM).floor() as usize + 1;
        let grooves: Vec<(f64, f64)> = (0..count)
            .map(|k| {
                let low = FIRST_GROOVE_MM + GROOVE_PITCH_MM * k as f64;
                (low, low + GROOVE_WIDTH_MM)
            })
            .collect();
        let back_points = match shape.pocket {
            None => BACK_POINTS,
            Some(_) => 5 + PLATE_POINTS + LEDGE_POINTS + FLANGE_POINTS,
        };
        let tf = 1 + 2 * count;
        let blade = Blade {
            shape,
            leading,
            up,
            out,
            trailing: P2::new(
                front - sole.width_mm,
                aft * sole.trail_relief_deg.to_radians().tan(),
            ),
            contact: P2::new(front - fore, 0.0),
            sole,
            aft,
            heel_x,
            toe_x,
            neck_x,
            toe_tip: leading + up * (TOE_TIP_SHARE * shape.toe_slant_mm),
            neck_pole: P2::new(0.0, NECK_POLE_MM * sin_lie),
            grooves,
            groove_x,
            walls: [
                heel_x - HEEL_PAD_MM,
                heel_x - HEEL_PAD_MM - POCKET_WALL_MM,
                toe_x + TOE_PAD_MM + POCKET_WALL_MM,
                toe_x + TOE_PAD_MM,
            ],
            tf,
            tb: tf + 1,
            te: tf + 2 + back_points,
        };
        // The back runs down from the top line to the trailing edge, so the trailing edge must sit
        // below the face's lowest top edge and further behind the face than the top line. The
        // ranges keep both; this says so where it matters, should a range be widened. A relieved
        // sole's trailing edge is highest at the straight run's two ends, so those are checked.
        for trailing in [
            blade.trailing,
            blade.trailing_at(blade.heel_x),
            blade.trailing_at(blade.toe_x),
        ] {
            let (q, d) = blade.face_coords(trailing);
            if !(q < shape.heel_slant_mm && d > shape.top_line_mm) {
                return Err(input(format!(
                    "a sole whose trailing edge sits {q:.1} mm up the face and {d:.1} mm behind \
                     it, which the back cannot reach from a {} mm top line",
                    shape.top_line_mm
                )));
            }
        }
        // A pocket's walls are placed down a back that ends at one trailing edge, so a relieved
        // sole under a pocket is not drawn. No shape has both: only a wedge's grind relieves.
        if shape.pocket.is_some() && sole.is_relieved() {
            return Err(input("a pocket cut into a back above a relieved sole"));
        }
        // The grooves sit between the leading edge and the face's lowest top edge, and the placed
        // stations run heel to toe with room between them. The figures keep both for every shape.
        let highest = blade.grooves.last().map_or(0.0, |g| g.1);
        if room < 0.0 || highest >= shape.heel_slant_mm {
            return Err(input(format!(
                "grooves up to {highest:.1} mm on a face {} mm high at its heel",
                shape.heel_slant_mm
            )));
        }
        let marks = blade.marks();
        if marks.windows(2).any(|w| w[0] - w[1] < 0.5) {
            return Err(input(format!(
                "the grooves' end and the pocket's walls at {marks:?} do not run heel to toe"
            )));
        }
        // A pocket's walls come in order down every section's back: its top wall above the
        // plate's end, its bottom wall below it.
        if let Some(pocket) = shape.pocket {
            for slant in [shape.heel_slant_mm, shape.toe_slant_mm] {
                let phis = blade.pocket_phis(&pocket, slant);
                let ordered = 0.0 < phis[0]
                    && phis[1] < shape.plate_share
                    && shape.plate_share < phis[2]
                    && phis[3] < 1.0;
                if !ordered {
                    return Err(input(format!(
                        "a pocket whose walls fall at {phis:?} of a back whose plate ends at {}",
                        shape.plate_share
                    )));
                }
            }
        }
        Ok(blade)
    }

    /// The sole's trailing edge in the section at `x`: [`Blade::trailing`], lifted toward the
    /// heel and the toe by the sole's relief ([`Sole`]), each eased in over [`RELIEF_MM`] from the
    /// end of the straight run and full beyond it (in the neck and round the toe). A sole with no
    /// relief returns `trailing` itself, so an iron's every section holds the same point.
    fn trailing_at(&self, x: f64) -> P2 {
        let sole = self.sole;
        if !sole.is_relieved() {
            return self.trailing;
        }
        let ease = |t: f64| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let heel = ease((x - (self.heel_x - RELIEF_MM)) / RELIEF_MM);
        let toe = ease((self.toe_x + RELIEF_MM - x) / RELIEF_MM);
        let rise = sole.trail_relief_deg + sole.heel_relief_deg * heel + sole.toe_relief_deg * toe;
        P2::new(self.trailing.x, self.aft * rise.to_radians().tan())
    }

    /// The highest any section's trailing edge sits up the face: at the straight run's heel or
    /// toe end, where a relieved sole lifts it most, or [`Blade::trailing`]'s for a sole with
    /// none. A plate on a flat back is fitted above where the flat ends at this height, so it
    /// stays on the flat over every section it spans.
    fn trailing_q_most(&self) -> f64 {
        [self.heel_x, self.toe_x]
            .iter()
            .map(|&x| self.face_coords(self.trailing_at(x)).0)
            .fold(self.face_coords(self.trailing).0, f64::max)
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

    /// The face's height up its slope at `x` in the straight run: the top line rises from the heel
    /// to where the toe starts to round.
    fn slant(&self, x: f64) -> f64 {
        let shape = self.shape;
        shape.heel_slant_mm
            + (shape.toe_slant_mm - shape.heel_slant_mm) * (self.heel_x - x)
                / (self.heel_x - self.toe_x)
    }

    fn line_q(&self, line: Line, x: f64) -> f64 {
        line.of_slant * self.slant(x) + line.plus
    }

    /// The stations every straight run is cut at besides the evenly spaced ones, heel to toe: the
    /// face's heel edge, the grooves' heel end, the pocket's four walls and where the toe rounds.
    fn marks(&self) -> [f64; 7] {
        let [a, b, c, d] = self.walls;
        let mut marks = [self.heel_x, self.groove_x, a, b, c, d, self.toe_x];
        marks.sort_by(|p, q| q.total_cmp(p));
        marks
    }

    /// The pocket's top wall's head and foot and its bottom wall's foot and head, as shares of the
    /// back from the top line (0) to the trailing edge (1), in a section whose face is `slant`
    /// high. The lip and the walls are millimetres, so they run parallel to the top line; the
    /// ledge is a share, so it follows the back's own lines as the muscle and the flange do.
    fn pocket_phis(&self, pocket: &Pocket, slant: f64) -> [f64; 4] {
        let length = slant - self.face_coords(self.trailing).0;
        [
            pocket.lip_mm / length,
            (pocket.lip_mm + POCKET_WALL_MM) / length,
            pocket.bottom_share - POCKET_WALL_MM / length,
            pocket.bottom_share,
        ]
    }

    /// The back's points between the top line's back edge and the trailing edge, as shares of the
    /// way down and depths behind the face, for a section whose face is `slant` high and whose
    /// trailing edge is `trailing`, cut to the pocket's floor by the share `cut` (1 inside the
    /// pocket, 0 outside it).
    fn back(&self, slant: f64, cut: f64, trailing: P2) -> Vec<(f64, f64)> {
        let shape = self.shape;
        let (_, d_trailing) = self.face_coords(trailing);
        let top = shape.top_line_mm;
        let base = |phi: f64| top + (d_trailing - top) * shape.back.depth(phi, shape.plate_share);
        let Some(pocket) = shape.pocket else {
            return (1..=BACK_POINTS)
                .map(|i| {
                    let phi = i as f64 / (BACK_POINTS + 1) as f64;
                    (phi, base(phi))
                })
                .collect();
        };
        let floor = |phi: f64| {
            let full = base(phi);
            (phi, full - cut * (full - pocket.floor_mm))
        };
        let between = |from: f64, to: f64, n: usize| {
            (1..=n).map(move |i| from + (to - from) * i as f64 / (n + 1) as f64)
        };
        let [a, b, c, d] = self.pocket_phis(&pocket, slant);
        let plate = shape.plate_share;
        // The plate's end is a point of its own, so a pad's flat back ends exactly where its plate
        // does and a plate set on the pad sits on a flat.
        let mut points = vec![(a, base(a)), floor(b)];
        points.extend(between(b, plate, PLATE_POINTS).map(&floor));
        points.push(floor(plate));
        points.extend(between(plate, c, LEDGE_POINTS).map(&floor));
        points.push(floor(c));
        points.push((d, base(d)));
        points.extend(between(d, 1.0, FLANGE_POINTS).map(|phi| (phi, base(phi))));
        points
    }

    /// One section where the sole runs straight, at `x` with the face `slant` mm high up its slope,
    /// cut to the pocket's floor by `cut` (the [`LE`] doc lists its points). Its trailing edge is
    /// [`Blade::trailing_at`] `x`.
    fn section(&self, x: f64, slant: f64, cut: f64) -> Vec<P2> {
        let trailing = self.trailing_at(x);
        let (q_trailing, _) = self.face_coords(trailing);
        let top = self.shape.top_line_mm;
        let mut points = vec![self.leading];
        for &(low, high) in &self.grooves {
            points.push(self.at(low, 0.0));
            points.push(self.at(high, 0.0));
        }
        points.push(self.at(slant, 0.0));
        points.push(self.at(slant, top));
        for (phi, depth) in self.back(slant, cut, trailing) {
            points.push(self.at(slant - phi * (slant - q_trailing), depth));
        }
        points.push(trailing);
        points.push(self.contact);
        points
    }

    /// The sections whose face is on the face's plane, heel to toe: the straight run, with the top
    /// line rising, then the toe, each section shrunk toward the toe's tip on the face, which keeps
    /// its face on the plane and lifts its sole, until it closes at the tip.
    ///
    /// The straight run is cut evenly and at every mark ([`Blade::marks`]), and an even station
    /// nearer a mark than [`STATION_GAP_MM`] is left out. Inside the pocket's walls the back is cut
    /// to the floor.
    fn planar(&self) -> Result<Planar, MeshError> {
        let shape = self.shape;
        let marks = self.marks();
        let mut stations = marks.to_vec();
        for i in 1..FLAT_SECTIONS {
            let x = self.heel_x + (self.toe_x - self.heel_x) * i as f64 / FLAT_SECTIONS as f64;
            if marks.iter().all(|m| (m - x).abs() >= STATION_GAP_MM) {
                stations.push(x);
            }
        }
        stations.sort_by(|p, q| q.total_cmp(p));
        let find = |x: f64| {
            stations
                .iter()
                .position(|&s| s == x)
                .ok_or_else(|| input(format!("no station at {x} mm")))
        };
        let [a, b, c, d] = self.walls;
        let walls = [find(a)?, find(b)?, find(c)?, find(d)?];
        let inside = |x: f64| shape.pocket.is_some() && x <= b && x >= c;
        let mut sections: Vec<(f64, Vec<P2>)> = stations
            .iter()
            .map(|&x| {
                let cut = if inside(x) { 1.0 } else { 0.0 };
                (x, self.section(x, self.slant(x), cut))
            })
            .collect();
        let toe = self.section(self.toe_x, shape.toe_slant_mm, 0.0);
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
        Ok(Planar {
            sections,
            grooves: (find(self.groove_x)?, find(self.toe_x)?),
            walls,
        })
    }

    /// The neck, from where it closes inside the hosel to the face's heel edge: each section the
    /// heel's, blended toward the neck's pole on the shaft's axis. The blend eases in, so the sole
    /// leaves the ground with no corner and sweeps up into the hosel. Its last section is the
    /// straight run's first, so the two meet edge to edge.
    fn neck(&self) -> Vec<(f64, Vec<P2>)> {
        let heel = self.section(self.heel_x, self.shape.heel_slant_mm, 0.0);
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

    /// The face: each section's face line, from the leading edge through the grooves' edges to the
    /// top edge, joined section to section as a loft's grid would be, with the quad between a
    /// groove's edges left out wherever the groove runs. Built from its triangles rather than by
    /// [`loft`] because a loft has no holes. Its UVs are the face frame's millimetres, scaled
    /// ([`FaceFrame`]'s doc).
    fn face(&self, planar: &Planar) -> Result<Surface, MeshError> {
        let columns = self.tf + 1;
        let tip_x = self.toe_x - self.shape.toe_round_mm;
        let mut positions = Vec::with_capacity(planar.sections.len() * columns);
        let mut uvs = Vec::with_capacity(positions.capacity());
        for (x, points) in &planar.sections {
            let at = section_frame(*x)?;
            for &p in &points[..columns] {
                positions.push(at.point(p.lifted()));
                let (q, _) = self.face_coords(p);
                uvs.push([
                    ((x - tip_x) / (self.heel_x - tip_x)).clamp(0.0, 1.0),
                    (q / self.shape.toe_slant_mm).clamp(0.0, 1.0),
                ]);
            }
        }
        let (from, to) = planar.grooves;
        let mut triangles = Vec::new();
        for row in 0..planar.sections.len() - 1 {
            let grooved = row >= from && row < to;
            for column in 0..columns - 1 {
                // A groove's slot is the quad from its lower edge (an odd column) to its upper.
                if grooved && column % 2 == 1 {
                    continue;
                }
                let a = (row * columns + column) as u32;
                let (b, d) = (a + 1, a + columns as u32);
                triangles.push([a, b, d + 1]);
                triangles.push([a, d + 1, d]);
            }
        }
        Surface::from_triangles(positions, uvs, triangles)
    }

    /// The body: the top line, the back and the sole, each a loft over every section, and the
    /// neck. The back is cut where the pocket's walls are, so its corners are creases and the pads
    /// either side stay smooth.
    fn body(&self, planar: &Planar) -> Result<Surface, MeshError> {
        let (tf, tb, te) = (self.tf, self.tb, self.te);
        let all = planar.sections.as_slice();
        let top = loft(
            &placed(all, |s| Ok(Outline::smooth(s[tf..=tb].to_vec(), false)))?,
            false,
        )?;
        let sole = loft(
            &placed(all, |s| {
                let mut run = s[te..].to_vec();
                run.push(s[LE]);
                Ok(Outline::smooth(run, false))
            })?,
            false,
        )?;
        let back = |sections: &[(f64, Vec<P2>)], creased: bool| {
            loft(
                &placed(sections, |s| {
                    let run = s[tb..=te].to_vec();
                    if creased {
                        Outline::with_creases(run, false, POCKET_CREASES.to_vec())
                    } else {
                        Ok(Outline::smooth(run, false))
                    }
                })?,
                false,
            )
        };
        let mut parts = vec![top, sole];
        if self.shape.pocket.is_some() {
            let [a, b, c, d] = planar.walls;
            parts.push(back(&all[..=a], false)?);
            for (from, to) in [(a, b), (b, c), (c, d)] {
                parts.push(back(&all[from..=to], true)?);
            }
            parts.push(back(&all[d..], false)?);
        } else {
            parts.push(back(all, false)?);
        }
        parts.push(loft(
            &placed(&self.neck(), |s| {
                Outline::with_creases(s, true, vec![LE, tf, tb, te])
            })?,
            false,
        )?);
        Ok(Surface::join(parts))
    }

    /// Each groove: a square channel lofted along its run from its lower edge down to its floor
    /// and up to its upper edge, and closed by a flat wall at each end. Its edges on the face are
    /// the face's own points, so the channel meets the slot it was cut through.
    fn grooves(&self, planar: &Planar) -> Result<Surface, MeshError> {
        let (from, to) = planar.grooves;
        let run = &planar.sections[from..=to];
        let sunk = self.out * GROOVE_DEPTH_MM;
        let mut parts = Vec::new();
        for k in 0..self.grooves.len() {
            let channel = |s: &[P2]| {
                let (low, high) = (s[1 + 2 * k], s[2 + 2 * k]);
                [low, low - sunk, high - sunk, high]
            };
            parts.push(loft(
                &placed(run, |s| {
                    Outline::with_creases(channel(&s).to_vec(), false, vec![1, 2])
                })?,
                false,
            )?);
            for ((x, s), facing) in [(&run[0], -V3::X), (&run[run.len() - 1], V3::X)] {
                let at = section_frame(*x)?;
                parts.push(flat(channel(s).map(|p| at.point(p.lifted())), facing)?);
            }
        }
        Ok(Surface::join(parts))
    }

    /// C10's face frame: centred heel to toe between the grooves' ends and halfway up the face
    /// there, `x` toe to heel, `y` up the face and `z` out of it ([`FaceFrame`]'s doc), with the
    /// face's UV box from the toe's tip to the heel edge and from the leading edge to the face's
    /// highest point, where the toe starts to round.
    fn face_frame(&self) -> Result<FaceFrame, MeshError> {
        let x = (self.groove_x + self.toe_x) / 2.0;
        let q = self.slant(x) / 2.0;
        let tip_x = self.toe_x - self.shape.toe_round_mm;
        FaceFrame::new(
            section_frame(x)?.point(self.at(q, 0.0).lifted()),
            V3::X,
            lifted(self.up),
            lifted(self.out),
            [tip_x - x, -q],
            [self.heel_x - tip_x, self.shape.toe_slant_mm],
        )
        .ok_or_else(|| input("the face frame is not square"))
    }

    /// The badge: centred in the pocket's floor heel to toe, between its top and bottom walls, or
    /// on a blade's flat upper back between the same stations.
    fn badge(&self) -> Result<Option<Plate>, MeshError> {
        let shape = self.shape;
        let (q_trailing, _) = self.face_coords(self.trailing);
        let (depth, top, bottom) = match shape.pocket {
            Some(pocket) => (
                pocket.floor_mm,
                Line {
                    of_slant: 1.0,
                    plus: -(pocket.lip_mm + POCKET_WALL_MM),
                },
                Line {
                    of_slant: 1.0 - pocket.bottom_share,
                    plus: pocket.bottom_share * q_trailing + POCKET_WALL_MM,
                },
            ),
            None => (shape.top_line_mm, self.top_line(), self.plate_end()),
        };
        let span = (self.walls[2], self.walls[1]);
        let Some(rect) = self.fit((span.0 + span.1) / 2.0, span, top, bottom, BADGE_MM) else {
            return Ok(None);
        };
        self.plate(
            &rect,
            depth,
            shape.badge_relief_mm,
            (IronHead::BADGE, IronHead::BADGE_LETTERING),
            IronHead::BADGE_MATERIAL,
            LetteringRole::Badge,
        )
        .map(Some)
    }

    /// The toe's plate: centred on the toe pad, on its flat upper back.
    fn toe_plate(&self) -> Result<Option<Plate>, MeshError> {
        let span = (self.toe_x, self.walls[3]);
        let Some(rect) = self.fit(
            (span.0 + span.1) / 2.0,
            span,
            self.top_line(),
            self.plate_end(),
            TOE_PLATE_MM,
        ) else {
            return Ok(None);
        };
        self.plate(
            &rect,
            self.shape.top_line_mm,
            TOE_PLATE_RELIEF_MM,
            (IronHead::TOE_PLATE, IronHead::TOE_LETTERING),
            IronHead::HEAD_MATERIAL,
            LetteringRole::Slot,
        )
        .map(Some)
    }

    /// The top line's back edge, the head of the back's flat plate.
    fn top_line(&self) -> Line {
        Line {
            of_slant: 1.0,
            plus: 0.0,
        }
    }

    /// Where the back's flat plate ends, at its share of the back, in the section whose trailing
    /// edge sits highest ([`Blade::trailing_q_most`]): where a relieved sole lifts the trailing
    /// edge, the flat ends higher, and this is the line it ends at in every section.
    fn plate_end(&self) -> Line {
        let q_trailing = self.trailing_q_most();
        let share = self.shape.plate_share;
        Line {
            of_slant: 1.0 - share,
            plus: share * q_trailing,
        }
    }

    /// The largest rectangle up to `(length, height)` centred at `x` heel to toe and midway between
    /// `top` and `bottom`, turned to run along the line midway between them (rising toward the toe
    /// as they do), with every corner [`PLATE_MARGIN_MM`] inside both lines and inside `span`.
    /// `None` when it would be less than [`PLATE_LEAST_HEIGHT_MM`] high or shorter than it is high.
    ///
    /// Worked in the back's plane, `(x, q)`: heel to toe and up the face, both in millimetres, so
    /// a rectangle there is a rectangle on the head.
    fn fit(
        &self,
        x: f64,
        span: (f64, f64),
        top: Line,
        bottom: Line,
        (length, height): (f64, f64),
    ) -> Option<Rect> {
        let q = |line: Line, x: f64| self.line_q(line, x);
        let (s_top, s_bottom) = (
            q(top, x + 1.0) - q(top, x),
            q(bottom, x + 1.0) - q(bottom, x),
        );
        let m = (s_top + s_bottom) / 2.0;
        let norm = (1.0 + m * m).sqrt();
        // Along: toeward, rising with the middle line. Across: up, square to it.
        let along = P2::new(-1.0 / norm, -m / norm);
        let across = P2::new(-m / norm, 1.0 / norm);
        let centre = P2::new(x, (q(top, x) + q(bottom, x)) / 2.0);
        let room = (x - span.0).min(span.1 - x) - PLATE_MARGIN_MM - height / 2.0 * across.x.abs();
        let length = length.min(2.0 * room / along.x.abs());
        let half_top = (q(top, x)
            - centre.y
            - (length / 2.0 * (s_top * along.x - along.y)).abs()
            - PLATE_MARGIN_MM)
            / (across.y - s_top * across.x);
        let half_bottom = (centre.y
            - q(bottom, x)
            - (length / 2.0 * (along.y - s_bottom * along.x)).abs()
            - PLATE_MARGIN_MM)
            / (across.y - s_bottom * across.x);
        let height = height.min(2.0 * half_top.min(half_bottom));
        (height >= PLATE_LEAST_HEIGHT_MM && length >= height).then_some(Rect {
            centre,
            along,
            across,
            length,
            height,
        })
    }

    /// A plate on `rect`, on the back `depth` behind the face: a rounded rectangle extruded from
    /// [`PLATE_SINK_MM`] inside the back to `relief` proud of it. Its rim (the sides and the sunk
    /// underside) and its outer face are two groups, the face the lettering region, with UVs
    /// running along and up the rectangle (`head.rs`'s [`Lettering`]).
    fn plate(
        &self,
        rect: &Rect,
        depth: f64,
        relief: f64,
        (rim_group, face_group): (&'static str, &'static str),
        material: &'static str,
        role: LetteringRole,
    ) -> Result<Plate, MeshError> {
        let (length, height) = (rect.length, rect.height);
        let thickness = PLATE_SINK_MM + relief;
        let in_plane = |p: P2| V3::X * p.x + lifted(self.up) * p.y;
        let origin = section_frame(rect.centre.x)?
            .point(self.at(rect.centre.y, depth - PLATE_SINK_MM).lifted());
        let frame = Transform::frame(
            in_plane(rect.along),
            in_plane(rect.across),
            -lifted(self.out),
            origin,
        )
        .ok_or_else(|| input("a plate's frame is not square"))?;
        let (rim, face) = plate_solid(length, height, thickness, &frame)?;
        Ok(Plate {
            rim_group,
            material,
            rim,
            face,
            lettering: Lettering {
                role,
                group: face_group,
                uv_min: [0.0, 0.0],
                uv_max: [1.0, 1.0],
                width_mm: length,
                height_mm: height,
            },
        })
    }
}

/// The planar sections with the stations the detail is placed at: the grooves' heel and toe ends,
/// and the pocket's four walls, each an index into `sections`.
struct Planar {
    sections: Vec<(f64, Vec<P2>)>,
    grooves: (usize, usize),
    walls: [usize; 4],
}

/// A rectangle in the back's plane, `(x, q)` ([`Blade::fit`]).
struct Rect {
    centre: P2,
    along: P2,
    across: P2,
    length: f64,
    height: f64,
}

/// A plate's two surfaces and the lettering region its face is.
struct Plate {
    rim_group: &'static str,
    material: &'static str,
    rim: Surface,
    face: Surface,
    lettering: Lettering,
}

/// A section's direction in the world: its `s` is the world's `z` and its `h` the world's `y`.
pub(crate) fn lifted(p: P2) -> V3 {
    V3::new(0.0, p.y, p.x)
}

/// Where a section at `x` sits: its `(s, h)` plane on the world's `z` and `y`, advancing along
/// `-x`, heel to toe, which is [`loft`]'s rule for facing out with a counter-clockwise outline.
/// Every point of a section is placed through it, so a point two surfaces share is the same bits.
pub(crate) fn section_frame(x: f64) -> Result<Transform, MeshError> {
    Transform::frame(V3::Z, V3::Y, -V3::X, V3::new(x, 0.0, 0.0))
        .ok_or_else(|| input("a blade section's frame"))
}

/// Each section as an outline placed at its `x` ([`section_frame`]).
pub(crate) fn placed(
    sections: &[(f64, Vec<P2>)],
    outline: impl Fn(Vec<P2>) -> Result<Outline, MeshError>,
) -> Result<Vec<(Outline, Transform)>, MeshError> {
    sections
        .iter()
        .map(|(x, points)| Ok((outline(points.clone())?, section_frame(*x)?)))
        .collect()
}

/// A flat quad, wound to face `facing`: a groove's end wall.
fn flat(corners: [V3; 4], facing: V3) -> Result<Surface, MeshError> {
    let [a, b, c, _] = corners;
    let triangles = if (b - a).cross(c - a).dot(facing) > 0.0 {
        vec![[0, 1, 2], [0, 2, 3]]
    } else {
        vec![[0, 2, 1], [0, 3, 2]]
    };
    Surface::from_triangles(
        corners.to_vec(),
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        triangles,
    )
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

    #[test]
    fn a_cavitys_floor_is_thinner_than_its_top_line_and_its_ledge_is_past_its_plate() {
        for shape in IronShape::ALL {
            let p = shape.proportions();
            assert_eq!(shape.has_cavity(), shape != IronShape::Blade);
            if let Some(pocket) = p.pocket {
                assert!(pocket.floor_mm < p.top_line_mm, "{shape:?}");
                assert!(pocket.floor_mm > GROOVE_DEPTH_MM + 2.0, "{shape:?}");
                assert!(pocket.bottom_share > p.plate_share, "{shape:?}");
            }
        }
    }
}
