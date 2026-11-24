//! One club drawn from its spec and its look: which head its slot and its finding name, the
//! numbers it is drawn at, and its shaft fitted to that head. [M45 P20]
//!
//! This is where a club's spec meets the shapes. Every rule the head phases left to the scene is
//! here, once, so the bag (P20), the past-clubs shelf (P24) and the club view (P25, P33) draw a club
//! the same way:
//!
//! - **The head is the finding's shape where it names one** (`Appearance.head_shape`), and the
//!   slot's otherwise ([`typical_head_shape`]): a driver, a fairway wood in a numbered wood's slot,
//!   a hybrid in a hybrid's, a cavity back in an iron's and the pitching wedge's (P14's finding 7:
//!   the commonest iron), a wedge in the gap, sand and lob wedges', and a blade putter (P16's
//!   finding 9: the plain pick). Nothing says the slot chose it, as nothing says an unknown bag
//!   type was drawn as a stand bag (P18). A set's pitching wedge is drawn in the set's iron shape,
//!   since the finding's shape is per finding (P2's finding 8), and a `Wedge` finding's club
//!   lofted under [`WEDGE_LOFT_RANGE_DEG`] (no real one is) is drawn as a blade iron, the wedge's
//!   muscle back at an iron's proportions (P16's finding 9), rather than refused.
//! - **Loft, lie and length are the spec's, or the slot's row of C21's table**
//!   ([`crate::typical_for`]), and [`ClubDrawing::typical`] names each one the table gave, which
//!   is what the club view says. Offset, bounce, a wedge's grind and a wood's volume pass through
//!   as the spec gives them, and each head draws its own typical figure for a blank and says
//!   nothing (P14, P16, P17). **A wood is given no volume** (the user's decision of 2026-11-23,
//!   answering P17's finding 3), so every wood is drawn at its shape's typical size.
//! - **The shaft takes the head's own hosel** ([`ClubHead::hosel`]), never `Hosel::WOOD` for every
//!   wood (P17's finding 4), at the same lie, so the two fit with no transform between them.
//!
//! A head or shaft the shapes refuse (a loft outside the shape's range, a club too short for its
//! grip) is refused here too, by the same sentence, and the scene names it as not drawn rather
//! than drawing another club in its place ([`crate::Scene`]).

use contracts::club::ClubId;
use contracts::club_spec::ClubSpec;
use contracts::gear::{Appearance, HeadShape};

use crate::cache::ContentHash;
use crate::head::DrawnHead;
use crate::iron::{IronHead, IronShape};
use crate::mesh::{Mesh, MeshError};
use crate::putter::{PutterHead, PutterShape};
use crate::shaft::{Hosel, ShaftAssembly};
use crate::typical::{typical_for, TypicalField};
use crate::wedge::{WedgeHead, WedgeSole, WEDGE_LOFT_RANGE_DEG};
use crate::wood::{WoodHead, WoodShape};

/// A club's head, as one of the four head types draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClubHead {
    Iron(IronHead),
    Wedge(WedgeHead),
    Putter(PutterHead),
    Wood(WoodHead),
}

impl ClubHead {
    /// The head shape drawn: the finding's, the slot's, or a blade for a `Wedge` finding lofted
    /// like an iron.
    pub fn head_shape(&self) -> HeadShape {
        match self {
            ClubHead::Iron(head) => head.shape.head_shape(),
            ClubHead::Wedge(_) => WedgeHead::HEAD_SHAPE,
            ClubHead::Putter(head) => head.shape.head_shape(),
            ClubHead::Wood(head) => head.shape.head_shape(),
        }
    }

    /// Where the head takes the shaft.
    pub fn hosel(&self) -> Hosel {
        match self {
            ClubHead::Iron(head) => head.hosel(),
            ClubHead::Wedge(head) => head.hosel(),
            ClubHead::Putter(head) => head.hosel(),
            ClubHead::Wood(head) => head.hosel(),
        }
    }

    /// The loft and the lie the head is drawn at.
    pub fn loft_deg(&self) -> f64 {
        match self {
            ClubHead::Iron(head) => head.loft_deg,
            ClubHead::Wedge(head) => head.loft_deg,
            ClubHead::Putter(head) => head.loft_deg,
            ClubHead::Wood(head) => head.loft_deg,
        }
    }

    pub fn lie_deg(&self) -> f64 {
        match self {
            ClubHead::Iron(head) => head.lie_deg,
            ClubHead::Wedge(head) => head.lie_deg,
            ClubHead::Putter(head) => head.lie_deg,
            ClubHead::Wood(head) => head.lie_deg,
        }
    }

    /// The cache key for the head's mesh: the head type's own.
    pub fn content_hash(&self) -> Result<ContentHash, serde_json::Error> {
        match self {
            ClubHead::Iron(head) => head.content_hash(),
            ClubHead::Wedge(head) => head.content_hash(),
            ClubHead::Putter(head) => head.content_hash(),
            ClubHead::Wood(head) => head.content_hash(),
        }
    }

    /// The head's mesh, face frame and lettering regions, in the address frame.
    pub fn drawn(&self) -> Result<DrawnHead, MeshError> {
        match self {
            ClubHead::Iron(head) => head.drawn(),
            ClubHead::Wedge(head) => head.drawn(),
            ClubHead::Putter(head) => head.drawn(),
            ClubHead::Wood(head) => head.drawn(),
        }
    }
}

/// The head shape a slot is drawn with when its finding names none (the module doc).
pub fn typical_head_shape(club: ClubId) -> HeadShape {
    match club {
        ClubId::Driver => HeadShape::Driver,
        ClubId::ThreeWood | ClubId::FiveWood | ClubId::SevenWood => HeadShape::Fairway,
        ClubId::TwoHybrid | ClubId::ThreeHybrid | ClubId::FourHybrid | ClubId::FiveHybrid => {
            HeadShape::Hybrid
        }
        ClubId::OneIron
        | ClubId::TwoIron
        | ClubId::ThreeIron
        | ClubId::FourIron
        | ClubId::FiveIron
        | ClubId::SixIron
        | ClubId::SevenIron
        | ClubId::EightIron
        | ClubId::NineIron
        | ClubId::PitchingWedge => HeadShape::Cavity,
        ClubId::GapWedge | ClubId::SandWedge | ClubId::LobWedge => HeadShape::Wedge,
        ClubId::Putter => HeadShape::BladePutter,
    }
}

/// One club resolved to what is drawn: its head, its shaft, and which of its numbers C21's table
/// gave. Nothing is built yet, so the club view can read [`ClubDrawing::typical`] for its line
/// without drawing anything.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClubDrawing {
    pub club: ClubId,
    pub head: ClubHead,
    pub shaft: ShaftAssembly,
    typical: [bool; 3],
}

/// A club drawn: its head (with its face frame and lettering regions) and its shaft assembly,
/// both in the address frame, where they fit with no transform between them.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnClub {
    pub head: DrawnHead,
    pub shaft: Mesh,
}

impl ClubDrawing {
    /// The club `spec` describes, in the look `appearance` gives (the finding's, for the variant
    /// chosen; a blank one for a club typed by hand). The slot is `spec.club`.
    pub fn new(spec: &ClubSpec, appearance: &Appearance) -> ClubDrawing {
        let row = typical_for(spec.club);
        let loft_deg = spec.loft_deg.unwrap_or(row.loft_deg.value);
        let lie_deg = spec.lie_deg.unwrap_or(row.lie_deg.value);
        let length_in = spec.length_in.unwrap_or(row.length_in.value);
        let shape = appearance
            .head_shape
            .unwrap_or_else(|| typical_head_shape(spec.club));
        let head = head_for(shape, spec, loft_deg, lie_deg);
        ClubDrawing {
            club: spec.club,
            head,
            shaft: ShaftAssembly {
                length_in,
                lie_deg,
                material: spec.shaft_material,
                hosel: head.hosel(),
            },
            typical: [
                spec.loft_deg.is_none(),
                spec.lie_deg.is_none(),
                spec.length_in.is_none(),
            ],
        }
    }

    /// Which of the loft, the lie and the length were drawn from the slot's row of C21's table
    /// because the spec gives none, in that order: what the club view's line names (C21). Empty
    /// when the spec gives all three.
    pub fn typical(&self) -> Vec<TypicalField> {
        [TypicalField::Loft, TypicalField::Lie, TypicalField::Length]
            .into_iter()
            .zip(self.typical)
            .filter_map(|(field, used)| used.then_some(field))
            .collect()
    }

    /// The head and the shaft built, each refused as its shape refuses it.
    pub fn drawn(&self) -> Result<DrawnClub, MeshError> {
        Ok(DrawnClub {
            head: self.head.drawn()?,
            shaft: self.shaft.mesh()?,
        })
    }
}

fn head_for(shape: HeadShape, spec: &ClubSpec, loft_deg: f64, lie_deg: f64) -> ClubHead {
    let iron = |shape: IronShape| {
        ClubHead::Iron(IronHead {
            shape,
            loft_deg,
            lie_deg,
            offset_mm: spec.offset_mm,
            bounce_deg: spec.bounce_deg,
        })
    };
    let wood = |shape: WoodShape| {
        ClubHead::Wood(WoodHead {
            shape,
            loft_deg,
            lie_deg,
            volume_cc: None,
            adjustable_hosel: spec.adjustable_hosel == Some(true),
        })
    };
    let putter = |shape: PutterShape| {
        ClubHead::Putter(PutterHead {
            shape,
            loft_deg,
            lie_deg,
            offset_mm: spec.offset_mm,
        })
    };
    // Every shape is named, so a new one has to be placed here before this compiles, as each
    // head type's `from_head_shape` has to place it.
    match shape {
        HeadShape::Driver => wood(WoodShape::Driver),
        HeadShape::Fairway => wood(WoodShape::Fairway),
        HeadShape::Hybrid => wood(WoodShape::Hybrid),
        HeadShape::Blade => iron(IronShape::Blade),
        HeadShape::PlayersCavity => iron(IronShape::PlayersCavity),
        HeadShape::Cavity => iron(IronShape::Cavity),
        HeadShape::GameImprovement => iron(IronShape::GameImprovement),
        HeadShape::Wedge if loft_deg < WEDGE_LOFT_RANGE_DEG.0 => iron(IronShape::Blade),
        HeadShape::Wedge => ClubHead::Wedge(WedgeHead {
            loft_deg,
            lie_deg,
            offset_mm: spec.offset_mm,
            bounce_deg: spec.bounce_deg,
            sole: WedgeSole::for_grind(&spec.make, &spec.grind),
        }),
        HeadShape::BladePutter => putter(PutterShape::Blade),
        HeadShape::MalletPutter => putter(PutterShape::Mallet),
    }
}
