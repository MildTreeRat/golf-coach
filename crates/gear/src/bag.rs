//! The golfer's bag, drawn from its spec: a stand bag, a cart bag, a carry bag or a tour staff bag
//! (`contracts::gear::BagType`'s doc defines each), with its top's dividers, its pockets, its
//! straps, a stand bag's legs, its stitched panels, the pocket the ball is drawn in, and where each
//! club stands at its mouth. [M45 P18]
//!
//! # What is drawn
//!
//! A bag is drawn in **its own frame**: its base's centre at the origin, its axis up `+y`, its front
//! (where the pockets are) along `+z`, and its back (the straps and a stand bag's legs) along `-z`,
//! in the crate's millimetres. Its groups, each one closed solid or several:
//!
//! - **the shell**, four groups that close one solid between them: [`GolfBag::BASE`], the bottom
//!   band, rounded at its foot and flat under it; [`GolfBag::BODY`]; [`GolfBag::COLLAR`], the top
//!   band; and [`GolfBag::LINING`], the collar's wall turned in at the rim and down to a floor
//!   [`WELL_MM`] below it, the dark inside seen through the openings;
//! - [`GolfBag::CUFF`]: the padded ring round the mouth, over the rim;
//! - [`GolfBag::DIVIDERS`]: the walls that cut the mouth into the spec's openings, standing on the
//!   floor with their ends under the cuff (absent from a top of one opening);
//! - [`GolfBag::BALL_POCKET`] and [`GolfBag::POCKETS`]: an open cup on the front that the ball is
//!   drawn in, half showing, and up to five cushioned pockets on the body, conforming to it;
//! - [`GolfBag::STRAPS`]: one or two padded straps arching off the back;
//! - [`GolfBag::LEGS`] and [`GolfBag::FEET`]: a stand bag's two legs, swung out behind it;
//! - [`GolfBag::STITCHING`]: a row of stitches either side of each seam between the bands;
//! - [`GolfBag::MAKER_PLATE`] and [`GolfBag::MAKER_LETTERING`]: a patch across the collar's front
//!   for the maker's name ([`LetteringRole::Maker`]).
//!
//! [`GolfBag::drawn`] gives the mesh with how it rests on the ground, where the ball sits, and the
//! lettering region; [`GolfBag::mouth_slots`] gives where each club stands at the mouth.
//!
//! # The top, and where each club stands
//!
//! **The mouth is cut into rows, back to front, and each row into openings, left to right**, from a
//! table by the spec's divider count ([`DIVIDER_RANGE`]): a 4-way top is one opening across the
//! back, two in the middle and one at the front, and a 14-way is rows of 3, 4, 4 and 3. The rows
//! and the openings in each are cut so that **every opening has the same area**, measured over the
//! mouth as seen past the cuff, because the openings of a real top are sized for the clubs, not for
//! the bag's outline. The plan's pin is that the openings counted off the mesh, looking down into
//! the mouth, are the spec's dividers.
//!
//! **A club stands in a bag head up**, its grip down the bag and its butt on the base's inside
//! ([`GolfBag::butt_rest_y_mm`]), so a slot is where its shaft passes the mouth's plane. The clubs
//! fill the openings in order, back to front (a driver at the back, a putter at the front): one to
//! an opening when there are as many openings as clubs, and otherwise spread as evenly as the
//! openings allow, each opening's share set out in rows across it, each club with the same area.
//!
//! # How it rests
//!
//! A bag with no legs stands upright on its base, so its rest is the identity. **A bag with legs
//! leans back on them** by [`STAND_LEAN_DEG`], resting on the back of its base and its two feet:
//! [`DrawnBag::rest`] takes the bag's frame to the ground's, and the legs are built in the ground's
//! frame so that each foot touches it. The scene (P20) places the clubs, the ball and the bag
//! through it, so they lean together.
//!
//! # Where a value is unknown
//!
//! Each shape has a typical divider count, pocket count and strap count, and only a stand bag has
//! legs, so a spec that leaves one out is drawn at its shape's typical figure, with no club-view
//! line, as an iron's unknown offset is (the drawer's row stays absent, rule 6). A bag whose type is
//! unknown is drawn as a stand bag ([`TYPICAL_BAG_TYPE`]).
//!
//! # What is not drawn
//!
//! **Pockets beyond six are not drawn**: a maker counts every pocket (PING counts 17 on the Hoofer
//! 14), and six places on the body read as a well-pocketed bag where seventeen would be clutter.
//! The pockets are cushions with no zip, and the ball pocket is an open cup, which is what lets the
//! ball show (D13). The base is a band with a flat foot, not a moulded base with a stand's
//! actuator. There is no carry handle, hip pad, rain hood, towel ring or umbrella sleeve, and the
//! straps are padded bands with no buckle. The legs are straight rods. The stitches are in rows
//! either side of the band seams only.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use contracts::gear::{BagSpec, BagType};
use serde::Serialize;

use crate::ball::BALL_DIAMETER_MM;
use crate::cache::{content_hash, ContentHash};
use crate::geom::{Transform, P2, V3};
use crate::head::{plate_solid, Lettering, LetteringRole};
use crate::mesh::{input, Mesh, MeshError};
use crate::surface::{cap, extrude, lathe, loft, sweep, Outline, Surface};

/// The openings a top is drawn with: one (a Sunday bag's single mouth) to fifteen, one past a full
/// cart bag's 14-way top. More is refused as a misread value. The upper figure is recalled, not
/// looked up (no web work ran in P18), and a finding with a larger top would raise it, with a row
/// in `ROWS`.
pub const DIVIDER_RANGE: (i64, i64) = (1, 15);

/// The most clubs given a place at the mouth: the Rules of Golf's fourteen, which is also C19's
/// full scene.
pub const MOST_CLUBS: usize = 14;

/// The most pockets drawn: the ball pocket and five places on the body (the module doc's *What is
/// not drawn*).
pub const MOST_POCKETS_DRAWN: i64 = 1 + POCKET_PLACES.len() as i64;

/// The shape an unknown bag type is drawn as: the stand bag. P18's call, unmeasured: it is the bag
/// a golfer who walks carries, and a market share would revise it.
pub const TYPICAL_BAG_TYPE: BagType = BagType::Stand;

/// How far a bag on its legs leans back from upright. Provisional, P18's: a stand bag's legs set it
/// at about this angle, and a measured bag would revise it.
pub const STAND_LEAN_DEG: f64 = 20.0;

/// How far below the rim the floor of the mouth is: the depth the openings are seen to have.
pub const WELL_MM: f64 = 40.0;

/// A ball's radius, for the pocket it is drawn in: half the diameter the ball is drawn at
/// (`ball.rs`, P19), the Rules' least.
const BALL_RADIUS_MM: f64 = BALL_DIAMETER_MM / 2.0;

/// A bag's proportions, in millimetres. P18's estimates from makers' published sizes (a 9 in top
/// on a stand bag, 10 in on a cart bag, 6.5 in on a carry bag, 10.5 in round on a tour bag) and
/// the bags' heights; a measured bag would revise them.
struct Proportions {
    /// The base to the rim, where the cuff sits.
    height_mm: f64,
    /// Half the width (`x`) and half the depth (`z`) at the ground and at the rim; the body tapers
    /// straight between them.
    base: (f64, f64),
    top: (f64, f64),
    /// The section's superellipse exponent: 2 is round or oval, more is squarer.
    exponent: f64,
    /// What an unknown spec field is drawn at.
    dividers: i64,
    pockets: i64,
    straps: i64,
    legs: bool,
}

const STAND: Proportions = Proportions {
    height_mm: 860.0,
    base: (100.0, 88.0),
    top: (116.0, 104.0),
    exponent: 2.4,
    dividers: 5,
    pockets: 7,
    straps: 2,
    legs: true,
};

const CART: Proportions = Proportions {
    height_mm: 900.0,
    base: (122.0, 112.0),
    top: (130.0, 120.0),
    exponent: 2.8,
    dividers: 14,
    pockets: 10,
    straps: 0,
    legs: false,
};

const CARRY: Proportions = Proportions {
    height_mm: 830.0,
    base: (70.0, 60.0),
    top: (84.0, 72.0),
    exponent: 2.2,
    dividers: 4,
    pockets: 4,
    straps: 1,
    legs: false,
};

const TOUR_STAFF: Proportions = Proportions {
    height_mm: 920.0,
    base: (130.0, 130.0),
    top: (136.0, 136.0),
    exponent: 2.0,
    dividers: 6,
    pockets: 8,
    straps: 1,
    legs: false,
};

/// Points round every horizontal section, and stations round the cuff: a multiple of four, so a
/// point sits on each axis.
const SECTION_POINTS: usize = 96;

/// The base: its foot rounded to this radius in this many rows, and its band this tall. The collar
/// is the top band. The body between them is drawn in `BODY_ROWS`.
const BASE_ROUND_MM: f64 = 14.0;
const BASE_ROUND_ROWS: usize = 6;
const BASE_BAND_MM: f64 = 95.0;
const BODY_ROWS: usize = 6;
const COLLAR_MM: f64 = 125.0;
const COLLAR_ROWS: usize = 4;

/// The collar's wall at the rim: the lining stands this far inside the outside.
const WALL_MM: f64 = 10.0;

/// The cuff: how far it reaches past the wall on each side, half its height, how far its middle is
/// above the rim, and the points round its section.
const CUFF_OVERHANG_MM: f64 = 6.0;
const CUFF_HALF_HEIGHT_MM: f64 = 12.0;
const CUFF_RISE_MM: f64 = 4.0;
const CUFF_PROFILE_POINTS: usize = 16;

/// A divider: its thickness, how far it is sunk into the floor, and how far its top stands above
/// the rim (under the cuff's top).
const DIVIDER_MM: f64 = 6.0;
const DIVIDER_SINK_MM: f64 = 1.0;
const DIVIDER_RISE_MM: f64 = 4.0;

/// Where an upturned club's butt rests: the base's inside, above the ground. Provisional, P18's.
const BUTT_REST_MM: f64 = 30.0;

/// The mouth is sampled this finely to find each opening's area and its clubs' places.
const CELL_SAMPLE_MM: f64 = 1.0;

/// Each top's rows, back to front, and the openings in each, by divider count (the module doc's
/// *The top*). Row `i` of the table is a top of `i + 1` openings, which the assertion below holds.
const ROWS: [&[usize]; 15] = [
    &[1],
    &[1, 1],
    &[1, 2],
    &[1, 2, 1],
    &[1, 2, 2],
    &[2, 2, 2],
    &[2, 3, 2],
    &[2, 3, 3],
    &[3, 3, 3],
    &[3, 4, 3],
    &[3, 4, 4],
    &[3, 3, 3, 3],
    &[3, 4, 3, 3],
    &[3, 4, 4, 3],
    &[3, 4, 4, 4],
];

const fn rows_add_up() -> bool {
    let mut i = 0;
    while i < ROWS.len() {
        let (row, mut sum, mut k) = (ROWS[i], 0, 0);
        while k < row.len() {
            sum += row[k];
            k += 1;
        }
        if sum != i + 1 {
            return false;
        }
        i += 1;
    }
    true
}

// Checked when the crate compiles, as `budget.rs` checks C19's figures.
const _: () = assert!(rows_add_up());
const _: () = assert!(ROWS.len() as i64 == DIVIDER_RANGE.1 - DIVIDER_RANGE.0 + 1);

/// One place a pocket is drawn: its run round the body (the section's parameter, `0` the front and
/// `π/2` the right side, `+x`), its foot and top as shares of the bag's height, and how far it
/// stands off the body at its fullest.
struct PocketPlace {
    psi: (f64, f64),
    y: (f64, f64),
    depth_mm: f64,
}

/// The five places on the body, in the order they are drawn after the ball pocket. Provisional,
/// P18's, from the usual layout: the long apparel pocket down the right side, the front pocket,
/// valuables high on the left, a bottle's pocket low on the left, and a small one high on the front.
const POCKET_PLACES: [PocketPlace; 5] = [
    PocketPlace {
        psi: (FRAC_PI_2 - 0.55, FRAC_PI_2 + 0.45),
        y: (0.16, 0.78),
        depth_mm: 20.0,
    },
    PocketPlace {
        psi: (-0.5, 0.5),
        y: (0.36, 0.66),
        depth_mm: 15.0,
    },
    PocketPlace {
        psi: (-FRAC_PI_2 - 0.4, -FRAC_PI_2 + 0.4),
        y: (0.6, 0.78),
        depth_mm: 12.0,
    },
    PocketPlace {
        psi: (-FRAC_PI_2 - 0.4, -FRAC_PI_2 + 0.4),
        y: (0.16, 0.5),
        depth_mm: 18.0,
    },
    PocketPlace {
        psi: (-0.35, 0.35),
        y: (0.69, 0.78),
        depth_mm: 10.0,
    },
];

/// A pocket stands this far off the body at its edge, is sunk this far into it, and is drawn in
/// these rows and points across.
const POCKET_EDGE_MM: f64 = 2.0;
const POCKET_SINK_MM: f64 = 4.0;
const POCKET_ROWS: usize = 12;
const POCKET_POINTS: usize = 16;

/// The ball pocket's cup: its height on the bag as a share of the bag's, how far its back is sunk
/// into the body, its wall, its floor and the chamfer under it. Its inside is a little wider than
/// the ball and its rim a little above the ball's middle, so the ball's top half shows. Its back is
/// sunk by less than its wall: sunk deeper (8 mm was tried first), the body stood inside the cup
/// and through the ball's back.
const BALL_POCKET_SHARE: f64 = 0.2;
const CUP_SINK_MM: f64 = 2.5;
const CUP_WALL_MM: f64 = 3.0;
const CUP_FLOOR_MM: f64 = 3.0;
const CUP_CHAMFER_MM: f64 = 2.0;
const CUP_INSIDE_MM: f64 = BALL_RADIUS_MM + 2.0;
const CUP_HEIGHT_MM: f64 = CUP_FLOOR_MM + BALL_RADIUS_MM + 1.0;
const CUP_SEGMENTS: usize = 32;

/// A strap: its ends as shares of the bag's height, how far they are sunk into the body (deep
/// enough that a strap leaving the body at an angle leaves no corner standing out), how far it
/// arches off the back, its thickness, its corners, and the steps along it. Provisional, P18's.
const STRAP_TOP_SHARE: f64 = 0.84;
const STRAP_BOTTOM_SHARE: f64 = 0.45;
const STRAP_SINK_MM: f64 = 12.0;
const STRAP_BULGE_MM: f64 = 55.0;
const STRAP_THICKNESS_MM: f64 = 9.0;
const STRAP_CORNER_MM: f64 = 3.5;
const STRAP_STEPS: usize = 24;
/// One strap of two (its run round the back from its top to its foot, and its width), or the one.
const STRAP_PAIR: ((f64, f64), f64) = ((0.24, 0.34), 46.0);
const STRAP_SINGLE: ((f64, f64), f64) = ((0.0, 0.0), 58.0);

/// A stand bag's legs: where they hinge (round the back, and up the bag as a share of its height),
/// how far they splay out and reach back per unit of the hinge's height on the ground, how far
/// their tops are sunk into the body, and the rod's and the foot's radii. Provisional, P18's.
const HINGE_PSI: f64 = 0.62;
const HINGE_SHARE: f64 = 0.74;
const LEG_SPLAY: f64 = 0.25;
const LEG_REACH: f64 = 0.45;
const LEG_SINK_MM: f64 = 5.0;
const LEG_RADIUS_MM: f64 = 6.5;
const FOOT_RADIUS_MM: f64 = 9.0;
const LEG_POINTS: usize = 16;

/// A stitch: its length along the seam, its height, how far it stands proud and is sunk, its
/// pitch, and how far each row is from its seam. Provisional, P18's.
const STITCH_MM: (f64, f64) = (3.2, 0.8);
const STITCH_DEPTH_MM: f64 = 0.6;
const STITCH_SINK_MM: f64 = 0.3;
const STITCH_PITCH_MM: f64 = 6.0;
const STITCH_OFFSET_MM: f64 = 4.0;

/// The maker's patch: at most this wide or this share of the way round the collar, this tall,
/// this far proud and sunk, and drawn in these rows and points across.
const MAKER_WIDTH_MM: f64 = 150.0;
const MAKER_SHARE: f64 = 0.22;
const MAKER_HEIGHT_MM: f64 = 40.0;
const MAKER_RELIEF_MM: f64 = 0.6;
const MAKER_SINK_MM: f64 = 0.5;
const MAKER_ROWS: usize = 6;
const MAKER_POINTS: usize = 33;

/// A bag, from its spec: the shape and the four counts it is built from. One part
/// ([`GolfBag::PART`]) and one mesh with the groups the module doc lists.
///
/// The fields are what the mesh is built from, so they are what [`GolfBag::content_hash`] hashes;
/// the colourway's colours and the maker's name are materials and words, applied when it is drawn.
/// Named `GolfBag` so that it is never read as `contracts::bag::Bag`, the clubs a golfer carries.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct GolfBag {
    pub bag_type: BagType,
    /// `BagSpec.dividers`. `None` draws the shape's typical top.
    pub dividers: Option<i64>,
    /// `BagSpec.pockets`. `None` draws the shape's typical count, and at most
    /// [`MOST_POCKETS_DRAWN`] are drawn.
    pub pockets: Option<i64>,
    /// `BagSpec.straps`. `None` draws the shape's typical straps.
    pub straps: Option<i64>,
    /// `BagSpec.stand_legs`. `None` draws legs on a stand bag and on nothing else.
    pub stand_legs: Option<bool>,
}

/// A bag drawn: its mesh in its own frame, how it rests on the ground, where the ball sits, and
/// where its words go.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnBag {
    pub mesh: Mesh,
    /// From the bag's frame to the ground's, where `y = 0` is the ground: the identity for a bag
    /// on its base, a lean back onto its feet for a bag with legs.
    pub rest: Transform,
    /// The ball's centre and axes in the bag's frame, in its pocket. `None` for a bag with no
    /// pocket at all (`pockets: Some(0)`), where the scene sets the ball down beside it.
    pub ball: Option<Transform>,
    /// The maker's patch ([`LetteringRole::Maker`]).
    pub lettering: Vec<Lettering>,
}

impl GolfBag {
    /// The part's name in the cache key (`cache.rs`).
    pub const PART: &'static str = "bag";
    /// The shell's four groups: the base, drawn in [`GolfBag::TRIM_MATERIAL`]; the body, in
    /// [`GolfBag::PANEL_MATERIAL`]; the collar, in [`GolfBag::ACCENT_MATERIAL`]; and the lining,
    /// in [`GolfBag::LINING_MATERIAL`].
    pub const BASE: &'static str = "base";
    pub const BODY: &'static str = "body";
    pub const COLLAR: &'static str = "collar";
    pub const LINING: &'static str = "lining";
    /// The cuff, the dividers and the straps, drawn in [`GolfBag::TRIM_MATERIAL`].
    pub const CUFF: &'static str = "cuff";
    pub const DIVIDERS: &'static str = "dividers";
    pub const STRAPS: &'static str = "straps";
    /// The pockets and the ball pocket, drawn in [`GolfBag::ACCENT_MATERIAL`].
    pub const POCKETS: &'static str = "pockets";
    pub const BALL_POCKET: &'static str = "ball-pocket";
    /// A stand bag's legs and their feet, in [`GolfBag::LEG_MATERIAL`] and
    /// [`GolfBag::FOOT_MATERIAL`].
    pub const LEGS: &'static str = "legs";
    pub const FEET: &'static str = "feet";
    /// The stitches, in [`GolfBag::STITCH_MATERIAL`].
    pub const STITCHING: &'static str = "stitching";
    /// The maker's patch's rim, and its outer face, the lettering region
    /// ([`LetteringRole::Maker`]), both in [`GolfBag::ACCENT_MATERIAL`].
    pub const MAKER_PLATE: &'static str = "maker-plate";
    pub const MAKER_LETTERING: &'static str = "maker-lettering";

    /// The finding's colourway (`Appearance.panel_colours`, the main one first) is drawn through
    /// three materials: **`panel` takes the first colour, `accent` the second, and `trim` the
    /// third**. A colourway of fewer colours repeats from its first (a one-colour bag is one colour
    /// all over), and with none, P29's defaults draw every one.
    pub const PANEL_MATERIAL: &'static str = "panel";
    pub const ACCENT_MATERIAL: &'static str = "accent";
    pub const TRIM_MATERIAL: &'static str = "trim";
    /// The bag's dark inside, the stitches' thread, the legs' tube and their rubber feet: no
    /// finding gives their colours, so each is P29's.
    pub const LINING_MATERIAL: &'static str = "lining";
    pub const STITCH_MATERIAL: &'static str = "stitch";
    pub const LEG_MATERIAL: &'static str = "leg";
    pub const FOOT_MATERIAL: &'static str = "foot";

    /// A bag of this type with every count at its shape's typical figure.
    pub const fn typical(bag_type: BagType) -> GolfBag {
        GolfBag {
            bag_type,
            dividers: None,
            pockets: None,
            straps: None,
            stand_legs: None,
        }
    }

    /// The bag a finding's spec describes: each field as published, and a type left out drawn as
    /// [`TYPICAL_BAG_TYPE`]. `BagSpec.weight_kg` draws nothing.
    pub fn from_spec(spec: &BagSpec) -> GolfBag {
        GolfBag {
            bag_type: spec.bag_type.unwrap_or(TYPICAL_BAG_TYPE),
            dividers: spec.dividers,
            pockets: spec.pockets,
            straps: spec.straps,
            stand_legs: spec.stand_legs,
        }
    }

    /// The openings drawn: the spec's, or the shape's typical top.
    pub fn drawn_dividers(&self) -> i64 {
        self.dividers.unwrap_or(self.proportions().dividers)
    }

    /// The pockets drawn: the spec's count, or the shape's typical one, up to
    /// [`MOST_POCKETS_DRAWN`].
    pub fn drawn_pockets(&self) -> i64 {
        self.pockets
            .unwrap_or(self.proportions().pockets)
            .min(MOST_POCKETS_DRAWN)
    }

    /// The straps drawn: the spec's, or the shape's typical straps.
    pub fn drawn_straps(&self) -> i64 {
        self.straps.unwrap_or(self.proportions().straps)
    }

    /// Whether legs are drawn: as the spec says, or on a stand bag alone.
    pub fn has_legs(&self) -> bool {
        self.stand_legs.unwrap_or(self.proportions().legs)
    }

    /// The rim's height in the bag's frame: the mouth's plane, where [`GolfBag::mouth_slots`] are.
    pub fn mouth_y_mm(&self) -> f64 {
        self.proportions().height_mm
    }

    /// Where an upturned club's butt rests in the bag's frame: on the base's inside.
    pub fn butt_rest_y_mm(&self) -> f64 {
        BUTT_REST_MM
    }

    /// The cache key for this bag's mesh.
    pub fn content_hash(&self) -> Result<ContentHash, serde_json::Error> {
        content_hash(Self::PART, self)
    }

    /// The mesh in the bag's frame: [`GolfBag::drawn`]'s, with the rest, the ball and the
    /// lettering left out.
    pub fn mesh(&self) -> Result<Mesh, MeshError> {
        Ok(self.drawn()?.mesh)
    }

    /// The mesh, its rest, the ball's place and the lettering region, from one build. Refused: a
    /// divider count outside [`DIVIDER_RANGE`], a negative pocket count, and straps other than 0, 1
    /// or 2.
    pub fn drawn(&self) -> Result<DrawnBag, MeshError> {
        self.check()?;
        let layout = self.layout();
        let mut parts: Vec<(&'static str, &'static str, Surface)> = Vec::new();
        let [base, body, collar, lining] = self.shell()?;
        parts.push((Self::BASE, Self::TRIM_MATERIAL, base));
        parts.push((Self::BODY, Self::PANEL_MATERIAL, body));
        parts.push((Self::COLLAR, Self::ACCENT_MATERIAL, collar));
        parts.push((Self::LINING, Self::LINING_MATERIAL, lining));
        parts.push((Self::CUFF, Self::TRIM_MATERIAL, self.cuff()?));
        if let Some(walls) = self.dividers_solid(&layout)? {
            parts.push((Self::DIVIDERS, Self::TRIM_MATERIAL, walls));
        }
        let pockets = self.drawn_pockets() as usize;
        let mut ball = None;
        if pockets >= 1 {
            let (cup, at) = self.ball_pocket()?;
            parts.push((Self::BALL_POCKET, Self::ACCENT_MATERIAL, cup));
            ball = Some(at);
        }
        let others = POCKET_PLACES
            .iter()
            .take(pockets.saturating_sub(1))
            .map(|place| self.pocket(place))
            .collect::<Result<Vec<_>, _>>()?;
        if !others.is_empty() {
            parts.push((Self::POCKETS, Self::ACCENT_MATERIAL, Surface::join(others)));
        }
        if let Some(straps) = self.straps_solid()? {
            parts.push((Self::STRAPS, Self::TRIM_MATERIAL, straps));
        }
        parts.push((Self::STITCHING, Self::STITCH_MATERIAL, self.stitching()?));
        let (plate, face, region) = self.maker()?;
        parts.push((Self::MAKER_PLATE, Self::ACCENT_MATERIAL, plate));
        parts.push((Self::MAKER_LETTERING, Self::ACCENT_MATERIAL, face));
        let rest = self.rest(parts.iter().map(|(_, _, s)| s))?;
        if self.has_legs() {
            let (legs, feet) = self.legs(&rest)?;
            parts.push((Self::LEGS, Self::LEG_MATERIAL, legs));
            parts.push((Self::FEET, Self::FOOT_MATERIAL, feet));
        }
        let mut mesh = Mesh::new();
        for (name, material, surface) in &parts {
            mesh.push(name, material, surface)?;
        }
        Ok(DrawnBag {
            mesh,
            rest,
            ball,
            lettering: vec![region],
        })
    }

    /// Where each of `clubs` clubs stands at the mouth, in the bag's frame on the rim's plane, in
    /// the order they fill the openings: back to front, and left to right in a row (the module
    /// doc's *The top*). Refused: a bag [`GolfBag::drawn`] refuses, and more than [`MOST_CLUBS`].
    pub fn mouth_slots(&self, clubs: usize) -> Result<Vec<V3>, MeshError> {
        self.check()?;
        if clubs > MOST_CLUBS {
            return Err(input(format!(
                "{clubs} clubs: a bag is drawn holding at most {MOST_CLUBS}"
            )));
        }
        let cells = self.layout().cells();
        let n = cells.len();
        let y = self.mouth_y_mm();
        let mut slots = Vec::with_capacity(clubs);
        for (i, cell) in cells.iter().enumerate() {
            let k = if clubs <= n {
                usize::from(i < clubs)
            } else {
                clubs / n + usize::from(i < clubs % n)
            };
            let places = spread(cell, k).ok_or_else(|| {
                input(format!("opening {i} of {n} is too small to hold {k} clubs"))
            })?;
            slots.extend(places.into_iter().map(|p| V3::new(p.x, y, p.y)));
        }
        Ok(slots)
    }

    fn proportions(&self) -> &'static Proportions {
        match self.bag_type {
            BagType::Stand => &STAND,
            BagType::Cart => &CART,
            BagType::Carry => &CARRY,
            BagType::TourStaff => &TOUR_STAFF,
        }
    }

    fn check(&self) -> Result<(), MeshError> {
        let (lo, hi) = DIVIDER_RANGE;
        let dividers = self.drawn_dividers();
        if !(lo..=hi).contains(&dividers) {
            return Err(input(format!(
                "a top of {dividers} openings: a bag is drawn with {lo} to {hi}"
            )));
        }
        if let Some(pockets) = self.pockets.filter(|&p| p < 0) {
            return Err(input(format!("{pockets} pockets")));
        }
        let straps = self.drawn_straps();
        if !(0..=2).contains(&straps) {
            return Err(input(format!(
                "{straps} straps: a bag is drawn with 0, 1 or 2"
            )));
        }
        Ok(())
    }

    /// The section at height `y`: the base's at the ground, the rim's at the top, straight between.
    fn loop_at(&self, y: f64) -> Loop {
        let p = self.proportions();
        let t = (y / p.height_mm).clamp(0.0, 1.0);
        Loop {
            a: p.base.0 + (p.top.0 - p.base.0) * t,
            b: p.base.1 + (p.top.1 - p.base.1) * t,
            n: p.exponent,
        }
    }

    /// The base, the body, the collar and the lining: one closed solid in four groups, which meet
    /// on rings computed alike, so they weld.
    fn shell(&self) -> Result<[Surface; 4], MeshError> {
        let height = self.proportions().height_mm;
        let mut foot = Vec::new();
        for k in 0..=BASE_ROUND_ROWS {
            let (s, c) = (FRAC_PI_2 * k as f64 / BASE_ROUND_ROWS as f64).sin_cos();
            let y = BASE_ROUND_MM * (1.0 - c);
            let inset = BASE_ROUND_MM * (1.0 - s);
            foot.push((ring(&self.loop_at(y).inset(inset)), level(y)?));
        }
        foot.push((ring(&self.loop_at(BASE_BAND_MM)), level(BASE_BAND_MM)?));
        let base = Surface::join([loft(&foot, false)?, cap(&foot[0].0, &foot[0].1, false)?]);
        let band = |from: f64, to: f64, rows: usize| -> Result<Surface, MeshError> {
            let sections = steps(from, to, rows)
                .into_iter()
                .map(|y| Ok((ring(&self.loop_at(y)), level(y)?)))
                .collect::<Result<Vec<_>, MeshError>>()?;
            loft(&sections, false)
        };
        let body = band(BASE_BAND_MM, height - COLLAR_MM, BODY_ROWS)?;
        let collar = band(height - COLLAR_MM, height, COLLAR_ROWS)?;
        let rim = self.loop_at(height);
        let inside = ring(&rim.inset(WALL_MM));
        let floor = height - WELL_MM;
        let lining = [
            (ring(&rim), level(height)?),
            (inside.clone(), level(height)?),
            (inside.clone(), level(height - WELL_MM / 2.0)?),
            (inside.clone(), level(floor)?),
        ];
        let lining = Surface::join([loft(&lining, false)?, cap(&inside, &level(floor)?, true)?]);
        Ok([base, body, collar, lining])
    }

    /// The cuff: an oval section swept round the middle of the collar's wall, closed both ways. Built
    /// as loose triangles whose seams repeat positions exactly, so it is smoothed all round.
    fn cuff(&self) -> Result<Surface, MeshError> {
        let height = self.proportions().height_mm;
        let middle = self.loop_at(height).inset(WALL_MM / 2.0);
        let half_width = WALL_MM / 2.0 + CUFF_OVERHANG_MM;
        let (m, q) = (SECTION_POINTS, CUFF_PROFILE_POINTS);
        let mut positions = Vec::with_capacity((m + 1) * (q + 1));
        let mut uvs = Vec::with_capacity((m + 1) * (q + 1));
        for i in 0..=m {
            let psi = TAU * (i % m) as f64 / m as f64;
            let (c, n) = (middle.point(psi), middle.normal(psi));
            for k in 0..=q {
                // Down the outside first, so (round the section) × (round the mouth) faces out.
                let (s, co) = (TAU * (k % q) as f64 / q as f64).sin_cos();
                positions.push(V3::new(
                    c.x + n.x * half_width * co,
                    height + CUFF_RISE_MM - CUFF_HALF_HEIGHT_MM * s,
                    c.y + n.y * half_width * co,
                ));
                uvs.push([k as f64 / q as f64, i as f64 / m as f64]);
            }
        }
        let stride = (q + 1) as u32;
        let mut triangles = Vec::with_capacity(2 * m * q);
        for i in 0..m as u32 {
            for k in 0..q as u32 {
                let a = i * stride + k;
                let (b, d) = (a + 1, a + stride);
                triangles.push([a, b, d + 1]);
                triangles.push([a, d + 1, d]);
            }
        }
        Surface::from_triangles(positions, uvs, triangles)
    }

    /// The top's layout: rows and their cuts, over the mouth as seen past the cuff.
    fn layout(&self) -> Layout {
        let rim = self.loop_at(self.proportions().height_mm);
        let open = rim.inset(WALL_MM + CUFF_OVERHANG_MM);
        let counts = ROWS[(self.drawn_dividers() - DIVIDER_RANGE.0) as usize];
        let total: usize = counts.iter().sum();
        let rows_z = open.equal_rows(counts, total);
        let rows: Vec<(f64, f64)> = rows_z.windows(2).map(|w| (w[0], w[1])).collect();
        let cuts = rows
            .iter()
            .zip(counts)
            .map(|(&row, &count)| {
                (1..count)
                    .map(|j| open.cut(row, j as f64 / count as f64))
                    .collect()
            })
            .collect();
        Layout {
            open,
            wall_end: rim.inset(WALL_MM / 2.0),
            rows,
            cuts,
        }
    }

    /// The dividers: a wall across the mouth between each two rows, and a wall between each two
    /// openings of a row, each standing on the floor and ending in the collar's wall, under the
    /// cuff, or a quarter of a row wall's thickness into the row wall from its own side. Not to its
    /// middle: two rows cut at one `x` (a 5-way top's two rows of two, both cut at the middle)
    /// would put two walls' ends on one plane, and the solid would not close. `None` for a top of
    /// one opening.
    fn dividers_solid(&self, layout: &Layout) -> Result<Option<Surface>, MeshError> {
        let height = self.proportions().height_mm;
        let (bottom, top) = (height - WELL_MM - DIVIDER_SINK_MM, height + DIVIDER_RISE_MM);
        let (tall, middle) = (top - bottom, (top + bottom) / 2.0);
        let mut parts = Vec::new();
        for &(z, _) in layout.rows.iter().skip(1) {
            let half = layout.wall_end.chord_x(z);
            let frame = Transform::frame(
                V3::X,
                V3::Y,
                V3::Z,
                V3::new(0.0, middle, z - DIVIDER_MM / 2.0),
            )
            .ok_or_else(|| input("a divider's frame is not square"))?;
            let (rim, face) = plate_solid(2.0 * half, tall, DIVIDER_MM, &frame)?;
            parts.extend([rim, face]);
        }
        let last = layout.rows.len() - 1;
        for (k, (&(back, front), cuts)) in layout.rows.iter().zip(&layout.cuts).enumerate() {
            for &x in cuts {
                let z0 = if k == 0 {
                    -layout.wall_end.chord_z(x)
                } else {
                    back + DIVIDER_MM / 4.0
                };
                let z1 = if k == last {
                    layout.wall_end.chord_z(x)
                } else {
                    front - DIVIDER_MM / 4.0
                };
                let frame = Transform::frame(
                    V3::Z,
                    V3::Y,
                    -V3::X,
                    V3::new(x + DIVIDER_MM / 2.0, middle, (z0 + z1) / 2.0),
                )
                .ok_or_else(|| input("a divider's frame is not square"))?;
                let (rim, face) = plate_solid(z1 - z0, tall, DIVIDER_MM, &frame)?;
                parts.extend([rim, face]);
            }
        }
        Ok((!parts.is_empty()).then(|| Surface::join(parts)))
    }

    /// The ball pocket: an open cup on the front, its back sunk into the body, and the ball's
    /// centre resting on its floor.
    fn ball_pocket(&self) -> Result<(Surface, Transform), MeshError> {
        let y = BALL_POCKET_SHARE * self.proportions().height_mm;
        let outside = CUP_INSIDE_MM + CUP_WALL_MM;
        let z = self.loop_at(y).point(0.0).y + outside - CUP_SINK_MM;
        // Up the outside and in across the rim, then down the inside to the floor: counter-clockwise
        // round the cup's half-section, so the lathe faces out (`surface.rs`).
        let profile = Outline::sharp(
            vec![
                P2::new(0.0, 0.0),
                P2::new(outside - CUP_CHAMFER_MM, 0.0),
                P2::new(outside, CUP_CHAMFER_MM),
                P2::new(outside, CUP_HEIGHT_MM),
                P2::new(CUP_INSIDE_MM, CUP_HEIGHT_MM),
                P2::new(CUP_INSIDE_MM, CUP_FLOOR_MM),
                P2::new(0.0, CUP_FLOOR_MM),
            ],
            false,
        );
        let at = Transform::translation(V3::new(0.0, y, z));
        let cup = lathe(&profile, CUP_SEGMENTS)?.transformed(&at);
        let ball = Transform::translation(V3::new(0.0, y + CUP_FLOOR_MM + BALL_RADIUS_MM, z));
        Ok((cup, ball))
    }

    /// One pocket: a cushion conforming to the body, its sections the body's own at each height,
    /// pushed out by a rounded bump and sunk into the body behind.
    fn pocket(&self, place: &PocketPlace) -> Result<Surface, MeshError> {
        let height = self.proportions().height_mm;
        let p = POCKET_POINTS;
        let mut sections = Vec::with_capacity(POCKET_ROWS);
        for k in 0..POCKET_ROWS {
            let v = eased(k, POCKET_ROWS);
            let y = height * (place.y.0 + (place.y.1 - place.y.0) * v);
            let body = self.loop_at(y);
            let psi = |j: usize| place.psi.0 + (place.psi.1 - place.psi.0) * eased(j, p);
            let mut points = Vec::with_capacity(2 * p);
            for j in 0..p {
                let rise = cushion(eased(j, p)) * cushion(v);
                let out = POCKET_EDGE_MM + (place.depth_mm - POCKET_EDGE_MM) * rise;
                points.push(body.local(psi(j), out));
            }
            for j in (0..p).rev() {
                points.push(body.local(psi(j), -POCKET_SINK_MM));
            }
            let outline = Outline::with_creases(points, true, vec![0, p - 1, p, 2 * p - 1])?;
            sections.push((outline, level(y)?));
        }
        loft(&sections, true)
    }

    /// The straps: two arching off the back side by side, or one up its middle, each a padded band
    /// swept from its top end to its foot, both sunk into the body. `None` for a bag with none.
    fn straps_solid(&self) -> Result<Option<Surface>, MeshError> {
        let runs: Vec<((f64, f64), f64)> = match self.drawn_straps() {
            0 => return Ok(None),
            1 => vec![STRAP_SINGLE],
            _ => {
                let ((top, foot), width) = STRAP_PAIR;
                vec![((-top, -foot), width), ((top, foot), width)]
            }
        };
        let height = self.proportions().height_mm;
        let mut parts = Vec::new();
        for ((top, foot), width) in runs {
            let end = |psi: f64, y: f64| {
                let body = self.loop_at(y);
                let n = body.normal(PI + psi);
                (
                    body.world(PI + psi, y, -STRAP_SINK_MM),
                    V3::new(n.x, 0.0, n.y),
                )
            };
            let (a, na) = end(top, STRAP_TOP_SHARE * height);
            let (b, nb) = end(foot, STRAP_BOTTOM_SHARE * height);
            let out = (na + nb)
                .normalized()
                .ok_or_else(|| input("a strap's ends face apart"))?;
            let path: Vec<V3> = (0..=STRAP_STEPS)
                .map(|k| {
                    let t = k as f64 / STRAP_STEPS as f64;
                    a + (b - a) * t + out * (STRAP_BULGE_MM * (PI * t).sin())
                })
                .collect();
            let section = Outline::smooth(
                rounded_rectangle(width, STRAP_THICKNESS_MM, STRAP_CORNER_MM),
                true,
            );
            parts.push(sweep(&section, &path, &vec![1.0; path.len()], out, true)?);
        }
        Ok(Some(Surface::join(parts)))
    }

    /// Two rows of stitches either side of each seam between the bands, each stitch a small block
    /// set into the surface along it.
    fn stitching(&self) -> Result<Surface, MeshError> {
        let height = self.proportions().height_mm;
        let (l, w) = STITCH_MM;
        let stitch = extrude(
            &Outline::sharp(
                vec![
                    P2::new(-l / 2.0, -w / 2.0),
                    P2::new(l / 2.0, -w / 2.0),
                    P2::new(l / 2.0, w / 2.0),
                    P2::new(-l / 2.0, w / 2.0),
                ],
                true,
            ),
            STITCH_DEPTH_MM,
            true,
        )?;
        let mut parts = Vec::new();
        for seam in [BASE_BAND_MM, height - COLLAR_MM] {
            for side in [-1.0, 1.0] {
                let y = seam + side * STITCH_OFFSET_MM;
                let body = self.loop_at(y);
                let along = body.arc_table(8 * SECTION_POINTS);
                let total = along.last().map_or(0.0, |&(_, s)| s);
                let count = (total / STITCH_PITCH_MM).round().max(1.0) as usize;
                for k in 0..count {
                    let psi = psi_at(&along, total * (k as f64 + 0.5) / count as f64);
                    let n = body.normal(psi);
                    let normal = V3::new(n.x, 0.0, n.y);
                    let origin = body.world(psi, y, -STITCH_SINK_MM);
                    let frame = Transform::frame(V3::Y.cross(normal), V3::Y, normal, origin)
                        .ok_or_else(|| input("a stitch's frame is not square"))?;
                    parts.push(stitch.transformed(&frame));
                }
            }
        }
        Ok(Surface::join(parts))
    }

    /// The maker's patch across the collar's front: its rim and inner face, and its outer face,
    /// whose UVs run along it left to right seen from the front and up it (the lettering region).
    fn maker(&self) -> Result<(Surface, Surface, Lettering), MeshError> {
        let height = self.proportions().height_mm;
        let middle = height - COLLAR_MM / 2.0;
        let (y0, y1) = (
            middle - MAKER_HEIGHT_MM / 2.0,
            middle + MAKER_HEIGHT_MM / 2.0,
        );
        let collar = self.loop_at(middle);
        let width = MAKER_WIDTH_MM.min(MAKER_SHARE * collar.perimeter());
        let half = collar.psi_for_arc(width / 2.0);
        let p = MAKER_POINTS;
        let psi = |j: usize| -half + 2.0 * half * j as f64 / (p - 1) as f64;
        let mut face = Vec::new();
        let mut rim = Vec::new();
        let mut closed = Vec::new();
        for y in steps(y0, y1, MAKER_ROWS) {
            let body = self.loop_at(y);
            let outer: Vec<P2> = (0..p)
                .map(|j| body.local(psi(j), MAKER_RELIEF_MM))
                .collect();
            let inner: Vec<P2> = (0..p)
                .rev()
                .map(|j| body.local(psi(j), -MAKER_SINK_MM))
                .collect();
            let at = level(y)?;
            face.push((Outline::smooth(outer.clone(), false), at));
            let mut around = vec![outer[p - 1]];
            around.extend(&inner);
            around.push(outer[0]);
            rim.push((Outline::with_creases(around, false, vec![1, p])?, at));
            let mut whole = outer;
            whole.extend(inner);
            closed.push((
                Outline::with_creases(whole, true, vec![0, p - 1, p, 2 * p - 1])?,
                at,
            ));
        }
        let (first, last) = (&closed[0], &closed[closed.len() - 1]);
        let plate = Surface::join([
            loft(&rim, false)?,
            cap(&first.0, &first.1, false)?,
            cap(&last.0, &last.1, true)?,
        ]);
        let region = Lettering {
            role: LetteringRole::Maker,
            group: Self::MAKER_LETTERING,
            uv_min: [0.0, 0.0],
            uv_max: [1.0, 1.0],
            width_mm: collar.offset_arc(-half, half, MAKER_RELIEF_MM),
            height_mm: y1 - y0,
        };
        Ok((plate, loft(&face, false)?, region))
    }

    /// How the bag rests: upright on its base, or, with legs, leant back by [`STAND_LEAN_DEG`] and
    /// lifted until its lowest point (the back of its base) is on the ground.
    fn rest<'a>(&self, parts: impl Iterator<Item = &'a Surface>) -> Result<Transform, MeshError> {
        if !self.has_legs() {
            return Ok(Transform::IDENTITY);
        }
        let lean = lean()?;
        let lowest = parts
            .flat_map(|s| s.positions())
            .map(|&p| lean.point(p).y)
            .fold(f64::INFINITY, f64::min);
        Ok(lean.then(Transform::translation(V3::new(0.0, -lowest, 0.0))))
    }

    /// The legs and their feet, built where they stand on the ground and carried into the bag's
    /// frame: each leg from its hinge on the back, out to its side and back, to a ball of a foot
    /// that touches the ground.
    fn legs(&self, rest: &Transform) -> Result<(Surface, Surface), MeshError> {
        let height = self.proportions().height_mm;
        let lift = rest.point(V3::ZERO).y;
        let back_to_bag =
            Transform::translation(V3::new(0.0, -lift, 0.0)).then(turned_back(&lean()?)?);
        let y = HINGE_SHARE * height;
        let body = self.loop_at(y);
        let rod = Outline::smooth(circle(LEG_RADIUS_MM, LEG_POINTS), true);
        let foot = sphere(FOOT_RADIUS_MM, LEG_POINTS)?;
        let (mut legs, mut feet) = (Vec::new(), Vec::new());
        for side in [-1.0, 1.0] {
            let hinge = rest.point(body.world(PI + side * HINGE_PSI, y, -LEG_SINK_MM));
            let splay = hinge.x.signum() * LEG_SPLAY * hinge.y;
            let centre = V3::new(
                hinge.x + splay,
                FOOT_RADIUS_MM,
                hinge.z - LEG_REACH * hinge.y,
            );
            let up = (centre - hinge)
                .cross(V3::Y)
                .normalized()
                .ok_or_else(|| input("a leg stands straight up"))?;
            let leg = sweep(&rod, &[hinge, centre], &[1.0, 1.0], up, true)?;
            legs.push(leg.transformed(&back_to_bag));
            feet.push(
                foot.transformed(&Transform::translation(centre))
                    .transformed(&back_to_bag),
            );
        }
        Ok((Surface::join(legs), Surface::join(feet)))
    }
}

/// The lean onto the legs: a turn about `x` taking the bag's top back, toward `-z`.
fn lean() -> Result<Transform, MeshError> {
    Transform::rotation(V3::X, -STAND_LEAN_DEG.to_radians())
        .ok_or_else(|| input("the lean is not a turn"))
}

/// A turn with no translation, turned back: its transpose.
fn turned_back(turn: &Transform) -> Result<Transform, MeshError> {
    let (x, y, z) = (
        turn.direction(V3::X),
        turn.direction(V3::Y),
        turn.direction(V3::Z),
    );
    Transform::frame(
        V3::new(x.x, y.x, z.x),
        V3::new(x.y, y.y, z.y),
        V3::new(x.z, y.z, z.z),
        V3::ZERO,
    )
    .ok_or_else(|| input("a turn that cannot be turned back"))
}

/// A bag's horizontal section: a superellipse, `|x/a|^n + |z/b|^n = 1`, met by its parameter `psi`
/// (`0` the front, `+z`, and `π/2` the right side, `+x`), which runs counter-clockwise in a
/// section's own plane ([`level`]). Points are the world's `(x, z)` as `P2 { x, y: z }`.
#[derive(Clone, Copy, Debug)]
struct Loop {
    a: f64,
    b: f64,
    n: f64,
}

impl Loop {
    fn point(&self, psi: f64) -> P2 {
        let (s, c) = psi.sin_cos();
        P2::new(self.a * shaped(s, self.n), self.b * shaped(c, self.n))
    }

    /// The outward normal at `psi`: the superellipse's gradient, made unit.
    fn normal(&self, psi: f64) -> P2 {
        let (s, c) = psi.sin_cos();
        let e = 2.0 * (self.n - 1.0) / self.n;
        let g = P2::new(
            s.signum() * s.abs().powf(e) / self.a,
            c.signum() * c.abs().powf(e) / self.b,
        );
        let length = g.dot(g).sqrt();
        P2::new(g.x / length, g.y / length)
    }

    /// The point at `psi`, `out` along the normal, at height `y`, in the world.
    fn world(&self, psi: f64, y: f64, out: f64) -> V3 {
        let (p, n) = (self.point(psi), self.normal(psi));
        V3::new(p.x + n.x * out, y, p.y + n.y * out)
    }

    /// The same point in a section's own plane ([`level`]): `(x, -z)`.
    fn local(&self, psi: f64, out: f64) -> P2 {
        let (p, n) = (self.point(psi), self.normal(psi));
        P2::new(p.x + n.x * out, -(p.y + n.y * out))
    }

    fn inset(&self, by: f64) -> Loop {
        Loop {
            a: self.a - by,
            b: self.b - by,
            n: self.n,
        }
    }

    /// Half the section's width at `z`, and half its depth at `x`.
    fn chord_x(&self, z: f64) -> f64 {
        self.a * (1.0 - (z / self.b).abs().min(1.0).powf(self.n)).powf(1.0 / self.n)
    }

    fn chord_z(&self, x: f64) -> f64 {
        self.b * (1.0 - (x / self.a).abs().min(1.0).powf(self.n)).powf(1.0 / self.n)
    }

    fn contains(&self, x: f64, z: f64) -> bool {
        (x / self.a).abs().powf(self.n) + (z / self.b).abs().powf(self.n) <= 1.0
    }

    /// Each `psi` of `samples` round the loop from the front, with the arc length to it.
    fn arc_table(&self, samples: usize) -> Vec<(f64, f64)> {
        let mut out = Vec::with_capacity(samples + 1);
        let mut total = 0.0;
        let mut last = self.point(0.0);
        for k in 0..=samples {
            let psi = TAU * k as f64 / samples as f64;
            let p = self.point(psi);
            total += (p - last).dot(p - last).sqrt();
            out.push((psi, total));
            last = p;
        }
        out
    }

    fn perimeter(&self) -> f64 {
        self.arc_table(8 * SECTION_POINTS)
            .last()
            .map_or(0.0, |&(_, s)| s)
    }

    /// The arc from `from` to `to`, `out` off the loop along its normal.
    fn offset_arc(&self, from: f64, to: f64, out: f64) -> f64 {
        let n = 256;
        let at = |k: usize| {
            let psi = from + (to - from) * k as f64 / n as f64;
            let (p, m) = (self.point(psi), self.normal(psi));
            P2::new(p.x + m.x * out, p.y + m.y * out)
        };
        (1..=n)
            .map(|k| {
                let d = at(k) - at(k - 1);
                d.dot(d).sqrt()
            })
            .sum()
    }

    /// The `psi` either side of the front at which the arc from the front reaches `arc`.
    fn psi_for_arc(&self, arc: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, FRAC_PI_2);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if self.offset_arc(0.0, mid, 0.0) < arc {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) / 2.0
    }

    /// The `z` of each row's edge, back to front, so that each row holds its openings' share of
    /// the loop's area.
    fn equal_rows(&self, counts: &[usize], total: usize) -> Vec<f64> {
        const STEPS: usize = 2048;
        let dz = 2.0 * self.b / STEPS as f64;
        let z = |i: usize| -self.b + dz * i as f64;
        let mut area = vec![0.0; STEPS + 1];
        for i in 1..=STEPS {
            area[i] = area[i - 1] + (self.chord_x(z(i - 1)) + self.chord_x(z(i))) * dz;
        }
        let mut edges = vec![-self.b];
        let mut before = 0;
        for &count in &counts[..counts.len() - 1] {
            before += count;
            let target = area[STEPS] * before as f64 / total as f64;
            let i = area.partition_point(|&a| a < target).clamp(1, STEPS);
            let share = (target - area[i - 1]) / (area[i] - area[i - 1]);
            edges.push(z(i - 1) + dz * share);
        }
        edges.push(self.b);
        edges
    }

    /// The `x` that leaves `share` of the row `z0..z1`'s area to its left.
    fn cut(&self, (z0, z1): (f64, f64), share: f64) -> f64 {
        const STEPS: usize = 128;
        let left = |x: f64| -> f64 {
            (0..STEPS)
                .map(|i| {
                    let half = self.chord_x(z0 + (z1 - z0) * (i as f64 + 0.5) / STEPS as f64);
                    (x + half).clamp(0.0, 2.0 * half)
                })
                .sum()
        };
        let target = share * left(self.a);
        let (mut lo, mut hi) = (-self.a, self.a);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if left(mid) < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) / 2.0
    }
}

/// `u`'s sign times its magnitude to the power `2/n`: the superellipse's parametric form.
fn shaped(u: f64, n: f64) -> f64 {
    u.signum() * u.abs().powf(2.0 / n)
}

/// The top's rows and cuts (the module doc's *The top*): `open` is the mouth as seen past the
/// cuff, which the openings share out, and `wall_end` the middle of the collar's wall, where a
/// divider's end stops, under the cuff.
struct Layout {
    open: Loop,
    wall_end: Loop,
    /// Each row's back and front edges along `z`, back (`-z`) first.
    rows: Vec<(f64, f64)>,
    /// Each row's cuts between its openings along `x`, left (`-x`) first.
    cuts: Vec<Vec<f64>>,
}

impl Layout {
    /// Each opening's open floor, sampled every [`CELL_SAMPLE_MM`] as `(x, z)`: inside the mouth
    /// past the cuff and clear of the walls on every side that has one, back to front and left to
    /// right.
    fn cells(&self) -> Vec<Vec<P2>> {
        let offsets: Vec<usize> = self
            .cuts
            .iter()
            .scan(0, |at, cuts| {
                let here = *at;
                *at += cuts.len() + 1;
                Some(here)
            })
            .collect();
        let count = self.cuts.iter().map(|c| c.len() + 1).sum();
        let mut cells = vec![Vec::new(); count];
        let half = DIVIDER_MM / 2.0;
        let last = self.rows.len() - 1;
        let steps = |extent: f64| (extent / CELL_SAMPLE_MM).ceil() as i64;
        for i in -steps(self.open.b)..=steps(self.open.b) {
            let z = i as f64 * CELL_SAMPLE_MM;
            let Some(row) = self.rows.iter().position(|&(_, front)| z < front) else {
                continue;
            };
            let (back, front) = self.rows[row];
            if (row > 0 && z < back + half) || (row < last && z > front - half) {
                continue;
            }
            let cuts = &self.cuts[row];
            for j in -steps(self.open.a)..=steps(self.open.a) {
                let x = j as f64 * CELL_SAMPLE_MM;
                if !self.open.contains(x, z) {
                    continue;
                }
                let column = cuts.partition_point(|&c| c < x);
                let clear_left = column == 0 || x >= cuts[column - 1] + half;
                let clear_right = column == cuts.len() || x <= cuts[column] - half;
                if clear_left && clear_right {
                    cells[offsets[row] + column].push(P2::new(x, z));
                }
            }
        }
        cells
    }
}

/// `k` places spread over an opening's sampled floor, each with the same share of it: in rows
/// across it, back to front, as many to a row as its shape suits and the rows as even as the count
/// allows, each place the middle of its share. Even rows, because a short last row (7 as 5 and 2)
/// left two clubs a strip along a wall 13 mm deep. `None` when the opening has fewer samples than
/// places.
fn spread(points: &[P2], k: usize) -> Option<Vec<P2>> {
    if k == 0 {
        return Some(Vec::new());
    }
    if points.len() < k {
        return None;
    }
    let (mut lo, mut hi) = (points[0], points[0]);
    for p in points {
        lo = P2::new(lo.x.min(p.x), lo.y.min(p.y));
        hi = P2::new(hi.x.max(p.x), hi.y.max(p.y));
    }
    let (width, depth) = ((hi.x - lo.x).max(1.0), (hi.y - lo.y).max(1.0));
    let across = ((k as f64 * width / depth).sqrt().ceil() as usize).clamp(1, k);
    let bands = k.div_ceil(across);
    let mut by_z = points.to_vec();
    by_z.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let mut places = Vec::with_capacity(k);
    let (mut start, mut placed) = (0, 0);
    for band in 0..bands {
        let here = k / bands + usize::from(band < k % bands);
        let end = by_z.len() * (placed + here) / k;
        let mut row = by_z[start..end].to_vec();
        row.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        for c in 0..here {
            let share = &row[row.len() * c / here..row.len() * (c + 1) / here];
            if share.is_empty() {
                return None;
            }
            let sum = share.iter().fold(P2::new(0.0, 0.0), |s, &p| s + p);
            places.push(sum * (1.0 / share.len() as f64));
        }
        (start, placed) = (end, placed + here);
    }
    Some(places)
}

/// The `psi` at arc length `s` round a loop, between the table's samples.
fn psi_at(table: &[(f64, f64)], s: f64) -> f64 {
    let i = table
        .partition_point(|&(_, a)| a < s)
        .clamp(1, table.len() - 1);
    let ((p0, a0), (p1, a1)) = (table[i - 1], table[i]);
    if a1 > a0 {
        p0 + (p1 - p0) * (s - a0) / (a1 - a0)
    } else {
        p0
    }
}

/// The frame a horizontal section at height `y` is drawn in: its `x` the world's and its `y` the
/// world's `-z`, so it advances up `+y` and a loop whose `psi` rises runs counter-clockwise in it,
/// which is the winding every helper takes as facing out (`surface.rs`).
fn level(y: f64) -> Result<Transform, MeshError> {
    Transform::frame(V3::X, -V3::Z, V3::Y, V3::new(0.0, y, 0.0))
        .ok_or_else(|| input(format!("a section at the height {y} is not square")))
}

/// A whole loop as a section's outline: smooth, closed, [`SECTION_POINTS`] round from the front.
fn ring(section: &Loop) -> Outline {
    Outline::smooth(
        (0..SECTION_POINTS)
            .map(|j| section.local(TAU * j as f64 / SECTION_POINTS as f64, 0.0))
            .collect(),
        true,
    )
}

/// `rows` + 1 heights from `from` to `to`, the ends exactly those, so that two bands meeting at
/// one height build one ring and weld.
fn steps(from: f64, to: f64, rows: usize) -> Vec<f64> {
    (0..=rows)
        .map(|k| match k {
            0 => from,
            k if k == rows => to,
            k => from + (to - from) * k as f64 / rows as f64,
        })
        .collect()
}

/// Point `k` of `n`'s share of a run, spaced closer at the ends, where a cushion turns.
fn eased(k: usize, n: usize) -> f64 {
    (1.0 - (PI * k as f64 / (n - 1) as f64).cos()) / 2.0
}

/// A cushion's rise across a share `s` of it: 0 at its edges, flat across its middle.
fn cushion(s: f64) -> f64 {
    (1.0 - (2.0 * s - 1.0).abs().powi(4)).max(0.0).powf(0.25)
}

/// A rectangle `length` by `height` centred on the origin, its corners rounded to `radius`,
/// counter-clockwise.
fn rounded_rectangle(length: f64, height: f64, radius: f64) -> Vec<P2> {
    const CORNER: usize = 4;
    let mut points = Vec::with_capacity(4 * (CORNER + 1));
    for (sx, sy, start) in [
        (1.0, -1.0, -FRAC_PI_2),
        (1.0, 1.0, 0.0),
        (-1.0, 1.0, FRAC_PI_2),
        (-1.0, -1.0, PI),
    ] {
        let corner = P2::new(sx * (length / 2.0 - radius), sy * (height / 2.0 - radius));
        for i in 0..=CORNER {
            let (s, c) = (start + FRAC_PI_2 * i as f64 / CORNER as f64).sin_cos();
            points.push(corner + P2::new(c, s) * radius);
        }
    }
    points
}

/// A circle of `points` round the origin, counter-clockwise.
fn circle(radius: f64, points: usize) -> Vec<P2> {
    (0..points)
        .map(|k| {
            let (s, c) = (TAU * k as f64 / points as f64).sin_cos();
            P2::new(radius * c, radius * s)
        })
        .collect()
}

/// A ball of `radius` round the origin, its poles on `y`, so its lowest point is exactly
/// `-radius` below its centre.
fn sphere(radius: f64, segments: usize) -> Result<Surface, MeshError> {
    let rows = segments / 2;
    let profile: Vec<P2> = (0..=rows)
        .map(|k| {
            let (s, c) = (PI * k as f64 / rows as f64).sin_cos();
            let x = if k == 0 || k == rows { 0.0 } else { radius * s };
            let y = match k {
                0 => -radius,
                k if k == rows => radius,
                _ => -radius * c,
            };
            P2::new(x, y)
        })
        .collect();
    lathe(&Outline::smooth(profile, false), segments)
}
