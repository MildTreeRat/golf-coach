//! The scene: the golfer's bag with the clubs standing in it and the ball in its pocket, and the
//! same clubs fanned out in a row in front of it, as nodes Swift places and draws. [M45 P20]
//!
//! # What a node is
//!
//! **One mesh, where it stands in each of the two states, and what it is drawn in.** A node holds
//! its name (what a tap's hit-test answers, C3), its mesh's cache key and `.gmesh` path (C18), the
//! mesh itself (so the facade writes a missing file without building it twice, P24), the colour and
//! finish of each of its materials ([`Paint`]), the words for each of its lettering regions
//! ([`Words`], C4), and two placements: **in the bag** and **fanned out** (D7). The bag and the
//! ball stand still, so their two placements are one. A club is two nodes, its head and its shaft
//! assembly, which share their placements because both are built in the club's address frame.
//! Every placement is from the node's own frame to the ground's, `y = 0` the ground and the bag's
//! base at the origin, in millimetres, and [`Transform::matrix`] is how one crosses the bridge.
//!
//! # In the bag
//!
//! The bag is drawn through [`DrawnBag::rest`], so it stands on its base or leans back on its
//! legs, and the clubs and the ball are placed in the bag's frame and then through the same rest,
//! so they lean with it (P18's finding 3). **A club stands head up** (P18's finding 4): its shaft
//! vertical in the bag's frame through its slot at the mouth ([`GolfBag::mouth_slots`], in bag
//! order, so the driver is at the back), its grip's cap on the base's inside
//! ([`GolfBag::butt_rest_y_mm`]). **Its back faces the bag's front** (`+z`) and its face the bag's
//! back, so from in front a cavity's badge and an iron's number on the toe are what show, as on a
//! rack in a shop; the club's own lettering, upright at address, then reads upside down, as it
//! does on a real club in a bag. The heads above the mouth crowd each other as a real bag's do,
//! and nothing here keeps them apart.
//!
//! **The ball sits in its pocket**, turned about its own `x` by [`BALL_PRINT_TILT_DEG`] so its
//! print, which faces the bag's front on the equator, rises above the cup's rim (P19's finding 5).
//! A bag drawn with no pocket at all sets the ball down on the ground beside it, to its right,
//! [`BALL_CLEARANCE_MM`] clear.
//!
//! # Fanned out
//!
//! **The clubs stand in one row in front of the bag, head up as in the bag, driver to putter from
//! left to right** seen from the front, as on a fitting cart (D7): each upright with its grip's cap
//! on the ground ([`FAN_BUTT_Y_MM`]), its back toward the viewer. The row is laid out from the
//! clubs' own meshes: each club's reach to either side, measured off its head and shaft as they
//! stand, sets its neighbour [`FAN_GAP_MM`] clear of it, so a 460 cc driver takes more room than a
//! blade 9 iron and **no two clubs overlap**, whatever the set. The row is centred across the bag
//! and stands [`FAN_CLEARANCE_MM`] in front of everything the bag scene holds (the bag, its legs
//! and the ball). The plan's pin measures it off the meshes as placed.
//!
//! # What is drawn in place of a blank, and what is not drawn
//!
//! - **No bag chosen** draws a bag whose every field is unknown, the stand bag P18 draws for an
//!   unknown type ([`TYPICAL_BAG_TYPE`]), with no maker's name; **no ball chosen** draws
//!   [`GolfBall::typical`], which the ball view says (P19's finding 6). Each club's own blanks are
//!   [`ClubDrawing`]'s rules, and [`SceneClub::drawing`] says which numbers came from C21's table.
//! - **A part the shapes refuse is not drawn, and is named** in [`Scene::undrawn`] with the shape's
//!   own sentence: a loft outside a head's range, a ball of more dimples than it is drawn with, a
//!   bag top of more openings. That is ADR-010 §2 applied to a drawing, the plan's rule 6: a club
//!   is never drawn as another club, or at a clamped loft, to fill its place. The rest of the scene
//!   is drawn as if it were not there, and a bag that is not drawn holds no club, so every club
//!   then stands only in the row.
//! - **A bag holds at most fourteen clubs** ([`MOST_CLUBS`], the Rules' fourteen and C19's full
//!   scene). A bag of more puts its first fourteen in bag order into the bag, and the rest stand only
//!   in the row: their [`SceneNode::in_bag`] is `None`, which Swift reads as hidden in that state.
//!   The fan holds every club, so a tap still reaches each.

use std::collections::BTreeSet;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

use contracts::club::ClubId;
use contracts::club_spec::ClubSpec;
use contracts::gear::{Appearance, BagSpec, BallSpec, Colour, Finding, Finish};
use contracts::golfer::Handedness;

use crate::bag::{GolfBag, MOST_CLUBS, TYPICAL_BAG_TYPE};
use crate::ball::{GolfBall, BALL_DIAMETER_MM};
use crate::cache::{cache_path, ContentHash};
use crate::club::{ClubDrawing, ClubHead, DrawnClub};
use crate::geom::{Transform, V3};
use crate::head::{FaceFrame, Lettering, LetteringRole};
use crate::iron::IronHead;
use crate::mesh::{input, Mesh, MeshError};
use crate::shaft::{mirror_left_handed, ShaftAssembly};
use crate::wood::WoodHead;

/// The least room between two clubs side by side in the row, measured between their reaches:
/// about a finger's width, so the row reads as separate clubs and a tap lands on one. P20's.
pub const FAN_GAP_MM: f64 = 20.0;

/// How far in front of the bag (its pockets, its legs, the ball) the row stands, so a club's
/// head, turned toward the bag, never meets it. P20's.
pub const FAN_CLEARANCE_MM: f64 = 150.0;

/// The height of each fanned club's grip cap: on the ground, so the row stands on it.
pub const FAN_BUTT_Y_MM: f64 = 0.0;

/// How far the ball in its pocket is turned about its own `x`, lifting its print above the
/// equator: the cup's rim stands a millimetre over the ball's middle, so a print on the equator
/// (±4.5 mm, about ±12°) would sink half into the cup. P19's finding 5's figure, P20's to keep.
pub const BALL_PRINT_TILT_DEG: f64 = 25.0;

/// How far beside a bag with no pocket the ball is set down, clear of everything the bag draws.
/// P20's.
pub const BALL_CLEARANCE_MM: f64 = 60.0;

/// A club in the scene: its spec (a bag entry's, as `BagStore` holds it) and its look (the linked
/// finding's appearance for the variant chosen, or a blank one for a club typed by hand).
#[derive(Clone, Debug, PartialEq)]
pub struct ClubInput {
    pub spec: ClubSpec,
    pub appearance: Appearance,
}

/// The bag carried: its maker (the words across its collar), its spec and its colourway's look.
#[derive(Clone, Debug, PartialEq)]
pub struct BagInput {
    pub make: String,
    pub spec: BagSpec,
    pub appearance: Appearance,
}

impl BagInput {
    /// The bag a finding describes, in the variant chosen (`None` for the base look). `None` back
    /// for a finding that is not a bag's, or a variant it does not sell.
    pub fn from_finding(finding: &Finding, variant: Option<&str>) -> Option<BagInput> {
        Some(BagInput {
            make: finding.make.clone(),
            spec: finding.bag.clone()?,
            appearance: finding.appearance_for(variant)?,
        })
    }
}

/// The ball in play: its spec and its colour's look.
#[derive(Clone, Debug, PartialEq)]
pub struct BallInput {
    pub spec: BallSpec,
    pub appearance: Appearance,
}

impl BallInput {
    /// The ball a finding describes, on [`BagInput::from_finding`]'s terms.
    pub fn from_finding(finding: &Finding, variant: Option<&str>) -> Option<BallInput> {
        Some(BallInput {
            spec: finding.ball.clone()?,
            appearance: finding.appearance_for(variant)?,
        })
    }
}

/// What the scene is drawn from: the bag, the clubs it holds (in any order, one per slot) and the
/// ball. A `None` bag or ball is one not chosen (the module doc's *What is drawn in place of a
/// blank*).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneInput {
    pub bag: Option<BagInput>,
    pub clubs: Vec<ClubInput>,
    pub ball: Option<BallInput>,
}

/// One material of a node's mesh and what it is drawn in: the finding's colour and finish where
/// it gives them, and `None` where P29's default draws it. The materials each mesh names, and which
/// of the appearance's fields each takes, are the shapes' (each material constant's doc says).
#[derive(Clone, Debug, PartialEq)]
pub struct Paint {
    pub material: String,
    pub colour: Option<Colour>,
    pub finish: Option<Finish>,
}

/// The words for one lettering region of a node's mesh (C4): the region, the text, and its colour
/// where the finding gives one. A region with no words has no entry, and its plate is drawn plain.
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    pub region: Lettering,
    pub text: String,
    pub colour: Option<Colour>,
}

/// One drawn thing in the scene (the module doc's *What a node is*).
#[derive(Clone, Debug, PartialEq)]
pub struct SceneNode {
    /// Unique in the scene: [`Scene::BAG`], [`Scene::BALL`], or a club's [`Scene::head_node`] and
    /// [`Scene::shaft_node`].
    pub name: String,
    pub hash: ContentHash,
    /// [`cache_path`] of the data root and the hash: where the facade keeps the mesh (P24).
    pub gmesh: PathBuf,
    pub mesh: Mesh,
    /// One per material the mesh names, in the order its groups first name them.
    pub paints: Vec<Paint>,
    pub words: Vec<Words>,
    /// From the node's frame to the ground's with the clubs in the bag. `None` for a club the bag
    /// does not hold (a bag not drawn, or a fifteenth club): hidden in that state.
    pub in_bag: Option<Transform>,
    /// From the node's frame to the ground's with the clubs fanned out.
    pub fanned: Transform,
}

/// A club the scene draws: what it was drawn as, its nodes, and its face frame.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneClub {
    pub club: ClubId,
    /// The head and shaft it was drawn as, and [`ClubDrawing::typical`]: which of its loft, lie
    /// and length came from C21's table, the club view's line (P25).
    pub drawing: ClubDrawing,
    pub head_node: String,
    pub shaft_node: String,
    /// C10's face frame in the club's own frame, the address frame both its nodes are built in.
    /// In the scene it is `face.transform()` then the node's placement; the face map (P27) and
    /// the club view (P33), which draw the club alone, read it as it is.
    pub face: FaceFrame,
}

/// Which part was not drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UndrawnPart {
    Bag,
    Ball,
    Club(ClubId),
}

/// A part the shapes refused, and the shape's sentence saying why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Undrawn {
    pub part: UndrawnPart,
    pub why: String,
}

/// The scene (the module doc).
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// The bag, then the ball, then each club's head and shaft in bag order: those drawn.
    pub nodes: Vec<SceneNode>,
    /// The clubs drawn, in bag order.
    pub clubs: Vec<SceneClub>,
    /// The parts not drawn, the bag first, then the ball, then the clubs in bag order.
    pub undrawn: Vec<Undrawn>,
}

impl Scene {
    pub const BAG: &'static str = "bag";
    pub const BALL: &'static str = "ball";

    /// The name of a club's head node: `club.7i.head`.
    pub fn head_node(club: ClubId) -> String {
        format!("club.{club}.head")
    }

    /// The name of a club's shaft assembly's node: `club.7i.shaft`.
    pub fn shaft_node(club: ClubId) -> String {
        format!("club.{club}.shaft")
    }

    /// The node of this name.
    pub fn node(&self, name: &str) -> Option<&SceneNode> {
        self.nodes.iter().find(|node| node.name == name)
    }

    /// Every node's triangles: what C19's full-scene budget bounds.
    pub fn triangle_count(&self) -> usize {
        self.nodes
            .iter()
            .map(|node| node.mesh.triangle_count())
            .sum()
    }

    /// The scene `given` describes, drawn for a right-handed player. [`Scene::build_for`] is the
    /// same scene for either hand.
    pub fn build(given: &SceneInput, data_root: &Path) -> Result<Scene, MeshError> {
        Self::build_for(given, data_root, Handedness::Right)
    }

    /// The scene `given` describes, every mesh built and named by its cache path under
    /// `data_root` (nothing is written: the facade writes what its cache lacks, P24). Refused:
    /// two clubs in one slot, and a drawn bag whose mouth cannot seat its clubs, which
    /// [`GolfBag::mouth_slots`]'s pins hold never happens (P18). A part the shapes refuse is named
    /// in [`Scene::undrawn`] instead, and the scene is drawn without it.
    ///
    /// **A left-handed player gets each club mirrored** (`z` to `-z`, M45 P45b), head and shaft,
    /// and a cache key of its own so the file is never the right-handed mesh. The bag and the ball
    /// are not clubs and are drawn as they are. Right-handed is [`Scene::build`].
    pub fn build_for(
        given: &SceneInput,
        data_root: &Path,
        hand: Handedness,
    ) -> Result<Scene, MeshError> {
        let mut seen = BTreeSet::new();
        if let Some(twice) = given.clubs.iter().find(|c| !seen.insert(c.spec.club)) {
            return Err(input(format!(
                "two clubs in the {} slot: a bag holds one club in each",
                twice.spec.club
            )));
        }
        let mut undrawn = Vec::new();

        let golf_bag = given
            .bag
            .as_ref()
            .map_or(GolfBag::typical(TYPICAL_BAG_TYPE), |bag| {
                GolfBag::from_spec(&bag.spec)
            });
        let bag = match golf_bag.drawn() {
            Ok(drawn) => Some(drawn),
            Err(error) => {
                undrawn.push(Undrawn {
                    part: UndrawnPart::Bag,
                    why: error.to_string(),
                });
                None
            }
        };

        let golf_ball = given
            .ball
            .as_ref()
            .map_or(GolfBall::typical(), |ball| GolfBall::from_spec(&ball.spec));
        let ball = match golf_ball.drawn() {
            Ok(drawn) => Some(drawn),
            Err(error) => {
                undrawn.push(Undrawn {
                    part: UndrawnPart::Ball,
                    why: error.to_string(),
                });
                None
            }
        };

        let mut by_slot: Vec<&ClubInput> = given.clubs.iter().collect();
        by_slot.sort_by_key(|club| club.spec.club);
        let mut clubs = Vec::new();
        for club in by_slot {
            let drawing = ClubDrawing::new(&club.spec, &club.appearance);
            match drawing.drawn() {
                Ok(drawn) => clubs.push((club, drawing, hand_club(drawn, hand))),
                Err(error) => undrawn.push(Undrawn {
                    part: UndrawnPart::Club(club.spec.club),
                    why: error.to_string(),
                }),
            }
        }

        let mut nodes = Vec::new();
        // Everything the bag scene holds, as placed, for the ball beside a pocketless bag and
        // for the row in front of it all.
        let mut held = Bounds::EMPTY;
        if let Some(drawn) = &bag {
            held = held.union(Bounds::of(&drawn.mesh, &drawn.rest));
            let bag_input = given.bag.as_ref();
            let look = bag_input.map(|b| &b.appearance);
            let words = drawn
                .lettering
                .iter()
                .filter(|region| region.role == LetteringRole::Maker)
                .filter_map(|region| {
                    let make = bag_input.map_or("", |b| b.make.as_str());
                    words(region, make, None)
                })
                .collect();
            let hash = hashed(golf_bag.content_hash(), "the bag")?;
            nodes.push(SceneNode {
                name: Self::BAG.to_string(),
                hash,
                gmesh: cache_path(data_root, hash),
                paints: bag_paints(&drawn.mesh, look),
                mesh: drawn.mesh.clone(),
                words,
                in_bag: Some(drawn.rest),
                fanned: drawn.rest,
            });
        }
        if let Some(drawn) = &ball {
            let r = BALL_DIAMETER_MM / 2.0;
            let place = match bag.as_ref().and_then(|b| b.ball.map(|at| (at, b.rest))) {
                Some((at, rest)) => turn(V3::X, -BALL_PRINT_TILT_DEG.to_radians())?
                    .then(at)
                    .then(rest),
                None => Transform::translation(V3::new(
                    held.max.x.max(0.0) + BALL_CLEARANCE_MM + r,
                    r,
                    0.0,
                )),
            };
            held = held.union(Bounds::of(&drawn.mesh, &place));
            let look = given.ball.as_ref().map(|b| &b.appearance);
            let words = ball_words(&drawn.lettering, look);
            let hash = hashed(golf_ball.content_hash(), "the ball")?;
            nodes.push(SceneNode {
                name: Self::BALL.to_string(),
                hash,
                gmesh: cache_path(data_root, hash),
                paints: ball_paints(&drawn.mesh, look),
                mesh: drawn.mesh.clone(),
                words,
                in_bag: Some(place),
                fanned: place,
            });
        }

        let slots = match &bag {
            Some(_) => golf_bag.mouth_slots(clubs.len().min(MOST_CLUBS))?,
            None => Vec::new(),
        };
        let rest = bag.as_ref().map_or(Transform::IDENTITY, |b| b.rest);
        let mut upright = Vec::with_capacity(clubs.len());
        for (_, drawing, drawn) in &clubs {
            let turned = head_up(drawing.head.lie_deg())?;
            let reach =
                Bounds::of(&drawn.head.mesh, &turned).union(Bounds::of(&drawn.shaft, &turned));
            upright.push((turned, reach));
        }
        let row_z = held.max.z.max(0.0) + FAN_CLEARANCE_MM
            - upright
                .iter()
                .map(|(_, reach)| reach.min.z)
                .fold(f64::INFINITY, f64::min);
        let mut row_x = Vec::with_capacity(clubs.len());
        let mut right = 0.0;
        for (i, (_, reach)) in upright.iter().enumerate() {
            let x = if i == 0 {
                -reach.min.x
            } else {
                right + FAN_GAP_MM - reach.min.x
            };
            right = x + reach.max.x;
            row_x.push(x);
        }
        let centre = right / 2.0;

        let mut scene_clubs = Vec::with_capacity(clubs.len());
        for (i, (club, drawing, drawn)) in clubs.into_iter().enumerate() {
            let (turned, _) = upright[i];
            let length = drawing.shaft.length_mm();
            let fanned = turned.then(Transform::translation(V3::new(
                row_x[i] - centre,
                FAN_BUTT_Y_MM + length,
                row_z,
            )));
            let in_bag = slots.get(i).map(|slot| {
                turned
                    .then(Transform::translation(V3::new(
                        slot.x,
                        golf_bag.butt_rest_y_mm() + length,
                        slot.z,
                    )))
                    .then(rest)
            });
            let (head_node, shaft_node) = (
                Self::head_node(drawing.club),
                Self::shaft_node(drawing.club),
            );
            let look = &club.appearance;
            let head_words = head_words(&drawn.head.lettering, club, &drawing.head);
            let hash = key_for(hashed(drawing.head.content_hash(), "a head")?, hand)?;
            nodes.push(SceneNode {
                name: head_node.clone(),
                hash,
                gmesh: cache_path(data_root, hash),
                paints: head_paints(&drawn.head.mesh, look),
                mesh: drawn.head.mesh,
                words: head_words,
                in_bag,
                fanned,
            });
            let hash = key_for(hashed(drawing.shaft.content_hash(), "a shaft")?, hand)?;
            nodes.push(SceneNode {
                name: shaft_node.clone(),
                hash,
                gmesh: cache_path(data_root, hash),
                paints: shaft_paints(&drawn.shaft, look),
                mesh: drawn.shaft,
                words: Vec::new(),
                in_bag,
                fanned,
            });
            scene_clubs.push(SceneClub {
                club: drawing.club,
                drawing,
                head_node,
                shaft_node,
                face: drawn.head.face,
            });
        }
        Ok(Scene {
            nodes,
            clubs: scene_clubs,
            undrawn,
        })
    }
}

/// The turn from a club's address frame to the club standing head up with its back toward `+z`:
/// its shaft's lean taken out (about `+z`, the face's direction), then half a turn about `+x`,
/// which points the axis down from the head and the face toward `-z`. The ground point, where the
/// head is, stays at the origin and the grip's cap comes to `-length` straight below it.
pub(crate) fn head_up(lie_deg: f64) -> Result<Transform, MeshError> {
    Ok(turn(V3::Z, (90.0 - lie_deg).to_radians())?.then(turn(V3::X, PI)?))
}

pub(crate) fn turn(axis: V3, radians: f64) -> Result<Transform, MeshError> {
    Transform::rotation(axis, radians).ok_or_else(|| input(format!("a turn of {radians} rad")))
}

pub(crate) fn hashed(
    hash: Result<ContentHash, serde_json::Error>,
    what: &str,
) -> Result<ContentHash, MeshError> {
    hash.map_err(|error| input(format!("{what} cannot be hashed: {error}")))
}

/// A club as `hand` draws it. Right is the mesh the shapes built. Left is that mesh mirrored,
/// head and shaft and the face frame with them, so a strike toward the toe stays toward the toe
/// (M45 P45b).
pub(crate) fn hand_club(mut drawn: DrawnClub, hand: Handedness) -> DrawnClub {
    if hand == Handedness::Left {
        drawn.head.mesh = mirror_left_handed(&drawn.head.mesh);
        drawn.shaft = mirror_left_handed(&drawn.shaft);
        drawn.head.face = drawn.head.face.for_player(hand);
    }
    drawn
}

/// The cache key of a mesh drawn for `hand`. Right keeps the key the shape named, so a cache
/// written before the mirror is still that mesh. Left names a different file.
pub(crate) fn key_for(hash: ContentHash, hand: Handedness) -> Result<ContentHash, MeshError> {
    match hand {
        Handedness::Right => Ok(hash),
        Handedness::Left => hashed(hash.mirrored(), "a left-handed club"),
    }
}

/// A head's words: the badge's text and the slot's mark, each where the head has a region for it
/// and there are words to put there. The shelf's heads take the same (`shelf.rs`).
pub(crate) fn head_words(lettering: &[Lettering], club: &ClubInput, head: &ClubHead) -> Vec<Words> {
    let look = &club.appearance;
    lettering
        .iter()
        .filter_map(|region| match region.role {
            LetteringRole::Badge => words(region, &look.badge_text, None),
            LetteringRole::Slot => words(region, &slot_mark(&club.spec, head)?, None),
            LetteringRole::Maker | LetteringRole::Print => None,
        })
        .collect()
}

/// A ball's words: its print, in its first print colour, where its look gives any.
pub(crate) fn ball_words(lettering: &[Lettering], look: Option<&Appearance>) -> Vec<Words> {
    lettering
        .iter()
        .filter(|region| region.role == LetteringRole::Print)
        .filter_map(|region| {
            let look = look?;
            words(region, &look.print_text, look.print_colours.first())
        })
        .collect()
}

fn words(region: &Lettering, text: &str, colour: Option<&Colour>) -> Option<Words> {
    (!text.trim().is_empty()).then(|| Words {
        region: *region,
        text: text.to_string(),
        colour: colour.cloned(),
    })
}

/// The mark on a club's slot plate: an iron's or a numbered wood's number, a hybrid's with its
/// `H`, a set wedge's letter, a wedge's published loft (its letter when the loft is not known), and
/// a driver's published loft. `None` for a driver whose loft is not known, since a typical one
/// stamped on it would be a claim (C21), and for a putter, which has no slot plate. P20's marks,
/// the commonest of the makers' own.
fn slot_mark(spec: &ClubSpec, head: &ClubHead) -> Option<String> {
    let loft = spec.loft_deg;
    match (spec.club, head) {
        (_, ClubHead::Putter(_)) | (ClubId::Putter, _) => None,
        (ClubId::Driver, _) => loft.map(|loft| format!("{loft}°")),
        (club, ClubHead::Wedge(_)) => loft.map(|loft| format!("{loft}")).or(mark(club)),
        (club, _) => mark(club),
    }
}

fn mark(club: ClubId) -> Option<String> {
    let mark = match club {
        ClubId::Driver | ClubId::Putter => return None,
        ClubId::ThreeWood => "3",
        ClubId::FiveWood => "5",
        ClubId::SevenWood => "7",
        ClubId::TwoHybrid => "2H",
        ClubId::ThreeHybrid => "3H",
        ClubId::FourHybrid => "4H",
        ClubId::FiveHybrid => "5H",
        ClubId::OneIron => "1",
        ClubId::TwoIron => "2",
        ClubId::ThreeIron => "3",
        ClubId::FourIron => "4",
        ClubId::FiveIron => "5",
        ClubId::SixIron => "6",
        ClubId::SevenIron => "7",
        ClubId::EightIron => "8",
        ClubId::NineIron => "9",
        ClubId::PitchingWedge => "P",
        ClubId::GapWedge => "G",
        ClubId::SandWedge => "S",
        ClubId::LobWedge => "L",
    };
    Some(mark.to_string())
}

/// The distinct materials a mesh's groups name, in the order they first name them.
fn materials(mesh: &Mesh) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for group in &mesh.groups {
        if !out.contains(&group.material.as_str()) {
            out.push(&group.material);
        }
    }
    out
}

fn paints<'c>(
    mesh: &Mesh,
    paint: impl Fn(&str) -> (Option<&'c Colour>, Option<Finish>),
) -> Vec<Paint> {
    materials(mesh)
        .into_iter()
        .map(|material| {
            let (colour, finish) = paint(material);
            Paint {
                material: material.to_string(),
                colour: colour.cloned(),
                finish,
            }
        })
        .collect()
}

/// A head's materials: the face and the head in the first head colour and the finish; a wood's
/// crown in the second colour where there is one (P17's finding 6); the badge in the second colour
/// where there is one, and else as the head (P15's finding 7). The grooves, a sleeve and a sight
/// line are P29's, since no finding gives their colours.
pub(crate) fn head_paints(mesh: &Mesh, look: &Appearance) -> Vec<Paint> {
    let (first, second) = (look.head_colours.first(), look.head_colours.get(1));
    paints(mesh, |material| match material {
        IronHead::FACE_MATERIAL | IronHead::HEAD_MATERIAL => (first, look.finish),
        WoodHead::CROWN_MATERIAL => (second.or(first), None),
        IronHead::BADGE_MATERIAL => match second {
            Some(colour) => (Some(colour), None),
            None => (first, look.finish),
        },
        _ => (None, None),
    })
}

/// A shaft assembly's: the shaft in `shaft_colour` whatever its material, the ferrule in
/// `ferrule_colour` and the grip in its main colour (P13's finding 6).
pub(crate) fn shaft_paints(mesh: &Mesh, look: &Appearance) -> Vec<Paint> {
    paints(mesh, |material| match material {
        ShaftAssembly::FERRULE => (look.ferrule_colour.as_ref(), None),
        ShaftAssembly::GRIP => (look.grip_colours.first(), None),
        _ => (look.shaft_colour.as_ref(), None),
    })
}

/// A bag's: the colourway's colours through `panel`, `accent` and `trim`, the first, second and
/// third, repeating from the first when there are fewer (P18's finding 6, `bag.rs`'s rule). The
/// lining, stitches, legs and feet are P29's.
fn bag_paints(mesh: &Mesh, look: Option<&Appearance>) -> Vec<Paint> {
    let colours = look.map_or(&[][..], |look| &look.panel_colours[..]);
    let nth = |i: usize| (!colours.is_empty()).then(|| &colours[i % colours.len()]);
    paints(mesh, |material| match material {
        GolfBag::PANEL_MATERIAL => (nth(0), None),
        GolfBag::ACCENT_MATERIAL => (nth(1), None),
        GolfBag::TRIM_MATERIAL => (nth(2), None),
        _ => (None, None),
    })
}

/// A ball's: the cover in `cover_colour`, or P29's white (P19's finding 7).
pub(crate) fn ball_paints(mesh: &Mesh, look: Option<&Appearance>) -> Vec<Paint> {
    paints(mesh, |material| match material {
        GolfBall::COVER_MATERIAL => (look.and_then(|look| look.cover_colour.as_ref()), None),
        _ => (None, None),
    })
}

/// An axis-aligned box round a mesh as placed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bounds {
    pub(crate) min: V3,
    pub(crate) max: V3,
}

impl Bounds {
    pub(crate) const EMPTY: Bounds = Bounds {
        min: V3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
        max: V3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
    };

    pub(crate) fn of(mesh: &Mesh, place: &Transform) -> Bounds {
        mesh.positions.iter().fold(Bounds::EMPTY, |b, p| {
            let p = place.point(V3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2])));
            Bounds {
                min: V3::new(b.min.x.min(p.x), b.min.y.min(p.y), b.min.z.min(p.z)),
                max: V3::new(b.max.x.max(p.x), b.max.y.max(p.y), b.max.z.max(p.z)),
            }
        })
    }

    pub(crate) fn union(self, other: Bounds) -> Bounds {
        Bounds {
            min: V3::new(
                self.min.x.min(other.min.x),
                self.min.y.min(other.min.y),
                self.min.z.min(other.min.z),
            ),
            max: V3::new(
                self.max.x.max(other.max.x),
                self.max.y.max(other.max.y),
                self.max.z.max(other.max.z),
            ),
        }
    }
}
