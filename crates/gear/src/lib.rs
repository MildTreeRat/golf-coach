//! The golfer's gear drawn from its specification: the meshes of the clubs, the bag and the ball,
//! built here and written as `.gmesh` files that the phone's renderer only reads. [M45 P12]
//!
//! **Geometry is Rust's and Swift only draws** (the M45 plan's C2, the M38 plan's rule 8 at its
//! edge). A club's loft, lie, length and head shape are golf, so they become triangles here, where
//! the tests can measure them off the mesh (P13 to P19 pin each), and Swift reads a file into
//! RealityKit's `MeshDescriptor`s with nothing to decide. A file rather than arrays across the
//! bridge keeps one path for every mesh and pins its layout in a Rust test.
//!
//! **It has no Python twin and no vector family.** Nothing in Python ever drew a club (ADR-035
//! clause 1), so there is nothing to port and nothing recorded; the tests build shapes and measure
//! them. [`MESH_VERSION`] names the generator in the cache's path and is **not a sixth version key**
//! (C18): no stored fact carries it, so raising it rebuilds the cache and moves nothing else.
//!
//! # Coordinates and units
//!
//! **Millimetres, right-handed, `+y` up.** Millimetres because every number a shape is built from
//! (a spec's lengths, a fit's `translation_mm`, a strike's `offset_h_mm`) is in them, and because the
//! face frame C10 gives with a head is the frame of a scan's fit translation in millimetres
//! (`contracts::gear::Fit`, the plan's P3 finding 3): with the mesh in the same unit, the frame, the
//! fit and the strikes compose with no conversion anywhere. Right-handed with `+y` up because that
//! is RealityKit's and USD's convention, so Swift needs no axis swap, only a scale of 0.001 at the
//! root to reach RealityKit's metres. The file says its unit in its header ([`GMESH_UNIT`]), so that
//! scale is read and never assumed.
//!
//! **A club is built at address** (P13, `shaft.rs`'s doc): the ground is `y = 0`, the shaft's axis
//! rises at the lie from the ground point at the origin, leaning toward `+x`, and the face looks
//! along `+z`. For a right-handed club, `+x` runs toe to heel toward the golfer and `+z` is the
//! target. A left-handed player gets that same mesh reflected `z` to `-z`, winding reversed
//! ([`mirror_left_handed`]), not a second club: the hand is the player's. `x` and the UVs stay, so
//! a strike toward the toe still paints on the toe. A club's length runs from the origin up the
//! axis to the grip cap's top, and every head
//! is built in this frame so that it fits the shaft with no transform between them.
//!
//! **Triangles wind counter-clockwise seen from outside, and every normal points out.** That is
//! SceneKit's default front face, and the plan takes it to be RealityKit's; P28 is where it is first
//! seen on screen. The pins here hold every helper to it by [`Mesh::volume`], which is positive for
//! outward winding, and by each vertex normal agreeing with its triangles.
//!
//! # The `.gmesh` file
//!
//! All little-endian, in this order ([`write_gmesh`], [`read_gmesh`]):
//!
//! 1. a `u32`: the header's length in bytes;
//! 2. the header, UTF-8 JSON, `{"version", "unit", "vertex_count", "index_count", "groups"}` in that
//!    order, each group `{"name", "material", "first_index", "index_count"}`, then spaces to a 4-byte
//!    boundary so the arrays after it are aligned;
//! 3. `vertex_count × 3` `f32` positions, then as many normals, then `vertex_count × 2` `f32` UVs;
//! 4. `index_count` `u32` indices, three per triangle.
//!
//! The groups tile the indices in order, so every triangle has one material, and a group's `name` is
//! the submesh that lettering (C4) and picking address. Nothing follows the indices: a file with
//! bytes left over is refused, as is one short of its counts.
//!
//! # The cache key
//!
//! A built mesh is cached at `<data root>/.app/meshes/<MESH_VERSION>/<hash>.gmesh` (C18): the hash
//! ([`content_hash`]) is of what the mesh was built from, so the cache needs no index and no
//! invalidation, and [`cache_path`] is the one place the layout is spelled. `cache.rs` says why the
//! hash is FNV-1a, hand-rolled, where `crates/storage` took a crate for SHA-256.
//!
//! # The helpers every shape uses
//!
//! - [`Outline`]: a row of points in a plane, open or closed, naming the points where it turns
//!   sharply, so smooth and sharp are said before a mesh is built, never guessed after;
//! - [`lathe`] (about `y`: a shaft, a grip, a ferrule, a ball), [`sweep`] along a path with a taper
//!   (a hosel, a strap), [`extrude`] (a badge, a lettering plate) and [`loft`] between sections (a
//!   head heel to toe, a bag's body), each one grid in `surface.rs`;
//! - [`triangulate`], the ear clipping that caps them, for any simple polygon;
//! - [`Surface`], the `f64` triangles a helper returns, with its normals (angle-weighted, smoothed
//!   within a run and never across a crease), [`Surface::join`], [`Surface::transformed`] and
//!   [`Surface::reversed`]; [`Mesh::push`] narrows one to `f32` as a group;
//! - [`Mesh::weld`], which keeps each exactly repeated vertex once, and the two checks the shapes'
//!   pins read off a mesh: [`Mesh::is_closed`] and [`Mesh::volume`].
//!
//! # The shapes
//!
//! - [`ShaftAssembly`] (P13): the shaft, stepped for steel and a smooth taper otherwise, the
//!   ferrule and the crosshatched grip, from a length, a lie, a material and the head's [`Hosel`],
//!   inside [`SHAFT_ASSEMBLY_TRIANGLES`].
//! - [`IronHead`] (P14): blade, players cavity, cavity and game improvement ([`IronShape`]), its
//!   face one plane at the loft, its sole resting on one line at the lie, its leading edge the
//!   offset behind the hosel and its sole's front flat at the bounce, inside [`HEAD_TRIANGLES`].
//!   P15 cut its grooves into the face, a pocket into a cavity's back, and set a badge and a toe
//!   plate into the back; [`IronHead::drawn`] gives the mesh with its face frame and lettering
//!   regions.
//! - [`DrawnHead`], [`FaceFrame`] and [`Lettering`] (P15, `head.rs`): what every head gives with
//!   its mesh. The face frame is C10's, right-handed with `x` toe to heel, so a strike's
//!   `offset_h_mm` lands at local `-offset_h_mm` ([`FaceFrame::strike`] writes that flip once), and
//!   the face's UVs are that frame scaled. A lettering region is C4's: a group, its UV rectangle
//!   and its size, for the words the scene names.
//! - [`WedgeHead`] (P16, `wedge.rs`): an iron's blade at a wedge's proportions, drawn through the
//!   same code, so its groups, grooves, plates and face frame are an iron's. Its sole is the one
//!   its grind names ([`WedgeSole::for_grind`], from a maker's grind name), wider or narrower and
//!   relieved at the heel, the toe or both; an unknown grind draws the standard sole and nothing
//!   says so.
//! - [`PutterHead`] (P16, `putter.rs`): a blade putter (a face plate, a flange and two bumpers
//!   with a cavity between) or a mallet (a crown falling to a deep back), at its own loft, lie
//!   and offset, its sole resting on one line. Its neck rises from behind the face and jogs onto
//!   the shaft's axis above the head, which is how a straight shaft carries a putter's offset,
//!   and it takes [`Hosel::PUTTER`]. It has a badge on its back and a sight line on its top.
//! - [`WoodHead`] (P17, `wood.rs`): a driver, a fairway wood or a hybrid ([`WoodShape`]), lofted
//!   from its flat face back to a rounded point, its crown and sole two groups split at the skirt,
//!   at its loft and lie and scaled to the head's volume (which `ClubSpec` has no field for, so the
//!   caller reads it from the finding's raw folder, or the shape's typical one is drawn). It takes
//!   its shape's hosel ([`WoodShape::hosel`], a driver's is [`Hosel::WOOD`]), with a sleeve under
//!   the ferrule where the hosel is adjustable, and a badge and the club's mark on its sole. A
//!   high-lofted face is drawn in at the heel to stop at the hosel.
//! - [`GolfBag`] (P18, `bag.rs`): a stand, cart, carry or tour staff bag (`contracts::gear::BagType`,
//!   whose doc defines each), in its own frame with its axis up `+y` and its front along `+z`: a
//!   shell of four bands, a cuff round the mouth, the walls that cut the mouth into the spec's
//!   openings (each the same area), cushioned pockets, an open cup the ball is drawn in, one strap
//!   or two, a stand bag's legs, and stitches either side of each band's seam. [`DrawnBag`] gives
//!   it with how it rests (upright, or leant back onto its legs), the ball's place and a lettering
//!   region for the maker's name ([`LetteringRole::Maker`]), and [`GolfBag::mouth_slots`] where
//!   each club stands, head up, at the mouth.
//! - [`GolfBall`] (P19, `ball.rs`): a sphere of [`BALL_DIAMETER_MM`] centred on its origin, so it
//!   drops onto [`DrawnBag`]'s place for it, its cover cut by exactly the spec's count of round,
//!   shallow dimples on the golden-angle spiral, with land between every two, or by
//!   [`TYPICAL_DIMPLES`], which the ball view says ([`GolfBall::dimples_are_typical`]). The print
//!   ([`LetteringRole::Print`]) is a group of the cover's own triangles across its front, whose
//!   UVs are millimetres of arc ([`DrawnBall`]).
//!
//! C19's triangle budgets are `budget.rs`'s ([`CLUB_TRIANGLES`] and the rest), each pinned by the
//! tests of the shape it bounds.
//!
//! # The scene (P20)
//!
//! - [`ClubDrawing`] (`club.rs`): one club from its spec and its look, the one place a spec meets
//!   the shapes. Its head is the finding's shape or the slot's ([`typical_head_shape`]), its loft,
//!   lie and length are the spec's or the slot's row of C21's table, and its shaft takes the
//!   head's own hosel. [`ClubDrawing::typical`] names each number the table gave, which the club
//!   view says.
//! - [`typical_table`] (`typical.rs`): C21's table, `typical.json` beside the manifest, a loft, a
//!   lie and a length for every slot, each the median of the committed findings that published it
//!   (named in the row) or a recalled figure, said which.
//! - [`Scene`] (`scene.rs`): the bag, the ball in its pocket and each club's head and shaft as
//!   nodes, each with its cache key and `.gmesh` path, its materials' colours ([`Paint`]), its
//!   lettering's words ([`Words`]), and where it stands in the bag and fanned out in a row in
//!   front of it (driver to putter, laid out from the clubs' own meshes so none overlaps), with
//!   each club's face frame. A part the shapes refuse is named in [`Scene::undrawn`], never drawn
//!   as something else. [`Transform::matrix`] is how a placement crosses the bridge.
//!
//! # The shelf (P24)
//!
//! - [`Shelf`] (`shelf.rs`): the past-clubs shelf (D14), every club that has left the bag and
//!   every ball no longer in play, drawn as the scene draws them and stood in a row of their own
//!   on the shelf's own ground, laid out by the fan's rule, each named by the instant that names
//!   it ([`Shelf::head_node`]) so that no name is ever a scene's.
//!
//! The crate's edges are the plan's C20 and its manifest says why: `contracts`, `serde` and
//! `serde_json`, and `crates/ocr/tests/ort_reach.rs` guards it on the phone's path.

mod bag;
mod ball;
mod budget;
mod cache;
mod club;
mod fit;
mod geom;
mod gmesh;
mod head;
mod iron;
mod mesh;
mod putter;
mod scene;
mod shaft;
mod shelf;
mod surface;
mod typical;
mod wedge;
mod wood;

pub use bag::{
    DrawnBag, GolfBag, DIVIDER_RANGE, MOST_CLUBS, MOST_POCKETS_DRAWN, STAND_LEAN_DEG,
    TYPICAL_BAG_TYPE, WELL_MM,
};
pub use ball::{
    DrawnBall, GolfBall, BALL_DIAMETER_MM, DEPTH_SHARE, DIMPLE_RANGE, DIMPLE_SHARE, RIM_STEP_DEG,
    TYPICAL_DIMPLES,
};
pub use budget::{BAG_TRIANGLES, BALL_TRIANGLES, CLUB_TRIANGLES, HEAD_TRIANGLES, SCENE_TRIANGLES};
pub use cache::{cache_path, content_hash, ContentHash};
pub use club::{typical_head_shape, ClubDrawing, ClubHead, DrawnClub};
pub use fit::{automatic_fit, fit_matrix, nudged, Nudge, ScanBox};
pub use geom::{Transform, P2, V3};
pub use gmesh::{read_gmesh, write_gmesh, GmeshError, GMESH_FORMAT, GMESH_UNIT};
pub use head::{DrawnHead, FaceFrame, Lettering, LetteringRole};
pub use iron::{
    IronHead, IronShape, BOUNCE_RANGE_DEG, GROOVE_DEPTH_MM, GROOVE_HEEL_MM, GROOVE_PITCH_MM,
    GROOVE_WIDTH_MM, HOSEL_BASE_DIAMETER_MM, LIE_RANGE_DEG, LOFT_RANGE_DEG, OFFSET_RANGE_MM,
    TOE_PAD_MM, TRAIL_RELIEF_DEG,
};
pub use mesh::{Group, Mesh, MeshError, NORMAL_TOLERANCE};
pub use putter::{
    PutterHead, PutterShape, PUTTER_LIE_RANGE_DEG, PUTTER_LOFT_RANGE_DEG, PUTTER_OFFSET_RANGE_MM,
};
pub use scene::{
    BagInput, BallInput, ClubInput, Paint, Scene, SceneClub, SceneInput, SceneNode, Undrawn,
    UndrawnPart, Words, BALL_CLEARANCE_MM, BALL_PRINT_TILT_DEG, FAN_BUTT_Y_MM, FAN_CLEARANCE_MM,
    FAN_GAP_MM,
};
pub use shaft::{
    address_frame, mirror_left_handed, Hosel, ShaftAssembly, GRIP_CAP_MM, GRIP_LENGTH_MM,
    SHAFT_ASSEMBLY_TRIANGLES,
};
pub use shelf::{
    Shelf, ShelfBall, ShelfBallInput, ShelfClub, ShelfClubInput, ShelfInput, ShelfNode, ShelfPart,
    ShelfUndrawn,
};
pub use surface::{extrude, lathe, loft, sweep, triangulate, Outline, Surface};
pub use typical::{
    typical_for, typical_table, TypicalClub, TypicalField, TypicalSource, TypicalValue,
};
pub use wedge::{WedgeHead, WedgeSole, WEDGE_LOFT_RANGE_DEG};
pub use wood::{WoodHead, WoodShape, WOOD_LIE_RANGE_DEG};

/// The mesh generator's version: the directory a cached mesh sits in (C18). Raise it in the same
/// change as any edit that moves a vertex, a normal, a UV or a group of any shape, or the format
/// (`gmesh.rs`'s [`GMESH_FORMAT`]); the phone then rebuilds each mesh on first sight and the old
/// directory is never read again. Nothing else moves with it.
pub const MESH_VERSION: u32 = 1;
