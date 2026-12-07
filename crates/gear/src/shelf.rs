//! The past-clubs shelf: every club that has left the bag and every ball no longer in play, each
//! drawn as the bag scene draws it, standing in a row of its own. [M45 P24]
//!
//! D14 puts them "on a past-clubs shelf below the bag, each opening its own view with only its own
//! numbers". The scene (P20) leaves the shelf out on purpose (its finding 6): a shelf club needs a
//! name the bag's club of the same slot does not hold, and a place of its own.
//!
//! # Its own frame
//!
//! **The shelf is laid out on its own ground, not in the bag scene's**, because "below the bag" is
//! the screen's layout and not a place in the bag's world: under the ground there is nothing to
//! stand on, and in front of the bag is where the fan stands. So a shelf node has one placement,
//! [`ShelfNode::shelved`], from its own frame to the shelf's, `y = 0` the shelf's ground and the row
//! centred on `x = 0` with every club's shaft on `z = 0`, in millimetres. Whether P31 draws the
//! shelf in a second view under the bag's or beside the bag in one is P31's, and either needs
//! nothing more from here.
//!
//! # The row
//!
//! **A club stands as it does fanned out** (`scene.rs`'s `head_up`): head up on its grip's cap
//! ([`FAN_BUTT_Y_MM`]), back to the viewer, so the shelf reads as the fan does and a club looks the
//! same in both. **A ball sits on the ground** after the last club, its print toward the viewer on
//! the equator, since nothing here rises round it as the bag's cup does. Every item is laid out from
//! its own meshes as placed, [`FAN_GAP_MM`] clear of its neighbour, exactly as the fan's row is, so
//! no two overlap whatever is on the shelf. They run in the order given, left to right: the facade
//! gives `analysis::gear::past_clubs`' order (bag order, oldest first within a slot), then the balls
//! oldest first.
//!
//! # Names
//!
//! **A shelf item is named by the instant that names it**: a club by its slot and the
//! `recorded_at` of the bag entry that stands for it (`shelf.7i.2026-11-04T20:42:00-05:00.head`),
//! a ball by when it went into play (`shelf.ball.…`). So a name means the same club from one call to
//! the next, two retired 7 irons never share one, and none is ever a bag scene's (`bag`, `ball`,
//! `club.<slot>.*`), so one view can hold both without a tap landing on the wrong club. Two items
//! of one name are refused, as the scene refuses two clubs in one slot: a shelf `past_clubs` gave
//! never holds them.
//!
//! # What is not drawn
//!
//! As in the scene: **a part the shapes refuse is named** in [`Shelf::undrawn`] with the shape's
//! own sentence and left out of the row, never drawn clamped or as something else (ADR-010 §2, the
//! plan's rule 6), and a ball with no look (its finding not in the database read) is drawn as
//! [`GolfBall::typical`] is. **The shelf has no triangle budget**: C19 bounds the bag scene, and a
//! shelf grows by a club each time one leaves, so its size is the golfer's history.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use contracts::club::ClubId;
use contracts::golfer::Handedness;
use contracts::Timestamp;

use crate::ball::{GolfBall, BALL_DIAMETER_MM};
use crate::cache::{cache_path, ContentHash};
use crate::club::ClubDrawing;
use crate::geom::{Transform, V3};
use crate::head::FaceFrame;
use crate::mesh::{input, Mesh, MeshError};
use crate::scene::{
    ball_paints, ball_words, hand_club, hashed, head_paints, head_up, head_words, key_for,
    shaft_paints, BallInput, Bounds, ClubInput, Paint, Words, FAN_BUTT_Y_MM, FAN_GAP_MM,
};

/// A club on the shelf: the `recorded_at` of the bag entry that stands for it, which with its
/// slot (`club.spec.club`) names it, and what it is drawn from, as the scene's clubs are.
#[derive(Clone, Debug, PartialEq)]
pub struct ShelfClubInput {
    pub recorded_at: Timestamp,
    pub club: ClubInput,
}

/// A ball no longer in play: when it went into play, which names it, and its look. `None` draws
/// [`GolfBall::typical`], as the scene's ball not chosen is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct ShelfBallInput {
    pub from: Timestamp,
    pub ball: Option<BallInput>,
}

/// What the shelf is drawn from, each list in the order the row takes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShelfInput {
    pub clubs: Vec<ShelfClubInput>,
    pub balls: Vec<ShelfBallInput>,
}

/// One drawn thing on the shelf: a [`crate::SceneNode`] with one placement, the shelf's.
#[derive(Clone, Debug, PartialEq)]
pub struct ShelfNode {
    /// Unique on the shelf and never a scene's: [`Shelf::head_node`], [`Shelf::shaft_node`] or
    /// [`Shelf::ball_node`].
    pub name: String,
    pub hash: ContentHash,
    /// [`cache_path`] of the data root and the hash, as a scene node's.
    pub gmesh: PathBuf,
    pub mesh: Mesh,
    pub paints: Vec<Paint>,
    pub words: Vec<Words>,
    /// From the node's frame to the shelf's (the module doc's *Its own frame*).
    pub shelved: Transform,
}

/// A club the shelf draws: the entry that names it, what it was drawn as, its nodes and its face
/// frame (in the club's own address frame, as [`crate::SceneClub::face`] is).
#[derive(Clone, Debug, PartialEq)]
pub struct ShelfClub {
    pub club: ClubId,
    pub recorded_at: Timestamp,
    pub drawing: ClubDrawing,
    pub head_node: String,
    pub shaft_node: String,
    pub face: FaceFrame,
}

/// A ball the shelf draws, by when it went into play, and its node.
#[derive(Clone, Debug, PartialEq)]
pub struct ShelfBall {
    pub from: Timestamp,
    pub node: String,
}

/// Which shelf item was not drawn: a club by its slot and entry, a ball by when it went into play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShelfPart {
    Club(ClubId, Timestamp),
    Ball(Timestamp),
}

/// A shelf item the shapes refused, and the shape's sentence saying why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShelfUndrawn {
    pub part: ShelfPart,
    pub why: String,
}

/// The shelf (the module doc).
#[derive(Clone, Debug, PartialEq)]
pub struct Shelf {
    /// Each club's head and shaft, then each ball, in the row's order: those drawn.
    pub nodes: Vec<ShelfNode>,
    /// The clubs drawn, in the order given.
    pub clubs: Vec<ShelfClub>,
    /// The balls drawn, in the order given.
    pub balls: Vec<ShelfBall>,
    /// The items not drawn, the clubs first, each list in the order given.
    pub undrawn: Vec<ShelfUndrawn>,
}

impl Shelf {
    /// `shelf.7i.<recorded_at>.head`.
    pub fn head_node(club: ClubId, recorded_at: Timestamp) -> String {
        format!("shelf.{club}.{recorded_at}.head")
    }

    /// `shelf.7i.<recorded_at>.shaft`.
    pub fn shaft_node(club: ClubId, recorded_at: Timestamp) -> String {
        format!("shelf.{club}.{recorded_at}.shaft")
    }

    /// `shelf.ball.<from>`.
    pub fn ball_node(from: Timestamp) -> String {
        format!("shelf.ball.{from}")
    }

    /// The node of this name.
    pub fn node(&self, name: &str) -> Option<&ShelfNode> {
        self.nodes.iter().find(|node| node.name == name)
    }

    /// Every node's triangles. No budget bounds it (the module doc's last section).
    pub fn triangle_count(&self) -> usize {
        self.nodes
            .iter()
            .map(|node| node.mesh.triangle_count())
            .sum()
    }

    /// The shelf `given` describes, drawn for a right-handed player. [`Shelf::build_for`] is the
    /// same shelf for either hand.
    pub fn build(given: &ShelfInput, data_root: &Path) -> Result<Shelf, MeshError> {
        Self::build_for(given, data_root, Handedness::Right)
    }

    /// The shelf `given` describes, every mesh built and named by its cache path under
    /// `data_root`, with nothing written, as [`crate::Scene::build_for`]. Refused: two clubs of one
    /// slot and one `recorded_at`, or two balls of one `from`. A part the shapes refuse is named in
    /// [`Shelf::undrawn`] instead. A left-handed player gets each club mirrored, as the scene does,
    /// and a ball is not a club (M45 P45b).
    pub fn build_for(
        given: &ShelfInput,
        data_root: &Path,
        hand: Handedness,
    ) -> Result<Shelf, MeshError> {
        let mut seen = BTreeSet::new();
        if let Some(twice) = given
            .clubs
            .iter()
            .find(|c| !seen.insert((c.club.spec.club, c.recorded_at)))
        {
            return Err(input(format!(
                "the shelf holds the {} declared at {} twice",
                twice.club.spec.club, twice.recorded_at
            )));
        }
        let mut seen = BTreeSet::new();
        if let Some(twice) = given.balls.iter().find(|b| !seen.insert(b.from)) {
            return Err(input(format!(
                "the shelf holds the ball put in play at {} twice",
                twice.from
            )));
        }

        // Each item drawn, as its nodes stand before the row places them, with its reach. The
        // clubs and balls drawn are listed as they are met, which is the row's order.
        let mut items: Vec<(Vec<Body>, Transform, Bounds)> = Vec::new();
        let (mut clubs, mut balls, mut undrawn) = (Vec::new(), Vec::new(), Vec::new());
        for shelved in &given.clubs {
            let (club, at) = (shelved.club.spec.club, shelved.recorded_at);
            let drawing = ClubDrawing::new(&shelved.club.spec, &shelved.club.appearance);
            match drawing.drawn() {
                Ok(drawn) => {
                    let drawn = hand_club(drawn, hand);
                    let turned = head_up(drawing.head.lie_deg())?;
                    let reach = Bounds::of(&drawn.head.mesh, &turned)
                        .union(Bounds::of(&drawn.shaft, &turned));
                    let stood = turned.then(Transform::translation(V3::new(
                        0.0,
                        FAN_BUTT_Y_MM + drawing.shaft.length_mm(),
                        0.0,
                    )));
                    let head_hash = key_for(hashed(drawing.head.content_hash(), "a head")?, hand)?;
                    let shaft_hash =
                        key_for(hashed(drawing.shaft.content_hash(), "a shaft")?, hand)?;
                    let club_nodes = vec![
                        Body {
                            name: Self::head_node(club, at),
                            hash: head_hash,
                            paints: head_paints(&drawn.head.mesh, &shelved.club.appearance),
                            words: head_words(&drawn.head.lettering, &shelved.club, &drawing.head),
                            mesh: drawn.head.mesh,
                        },
                        Body {
                            name: Self::shaft_node(club, at),
                            hash: shaft_hash,
                            paints: shaft_paints(&drawn.shaft, &shelved.club.appearance),
                            words: Vec::new(),
                            mesh: drawn.shaft,
                        },
                    ];
                    clubs.push(ShelfClub {
                        club,
                        recorded_at: at,
                        drawing,
                        head_node: Self::head_node(club, at),
                        shaft_node: Self::shaft_node(club, at),
                        face: drawn.head.face,
                    });
                    items.push((club_nodes, stood, reach));
                }
                Err(error) => undrawn.push(ShelfUndrawn {
                    part: ShelfPart::Club(club, at),
                    why: error.to_string(),
                }),
            }
        }
        for shelved in &given.balls {
            let golf_ball = shelved
                .ball
                .as_ref()
                .map_or(GolfBall::typical(), |ball| GolfBall::from_spec(&ball.spec));
            match golf_ball.drawn() {
                Ok(drawn) => {
                    let look = shelved.ball.as_ref().map(|b| &b.appearance);
                    let stood = Transform::translation(V3::new(0.0, BALL_DIAMETER_MM / 2.0, 0.0));
                    let reach = Bounds::of(&drawn.mesh, &Transform::IDENTITY);
                    let body = Body {
                        name: Self::ball_node(shelved.from),
                        hash: hashed(golf_ball.content_hash(), "the ball")?,
                        paints: ball_paints(&drawn.mesh, look),
                        words: ball_words(&drawn.lettering, look),
                        mesh: drawn.mesh,
                    };
                    balls.push(ShelfBall {
                        from: shelved.from,
                        node: Self::ball_node(shelved.from),
                    });
                    items.push((vec![body], stood, reach));
                }
                Err(error) => undrawn.push(ShelfUndrawn {
                    part: ShelfPart::Ball(shelved.from),
                    why: error.to_string(),
                }),
            }
        }

        // The fan's row rule (`Scene::build`): each item's left reach set FAN_GAP_MM clear of its
        // neighbour's right, the whole row then centred.
        let mut row_x = Vec::with_capacity(items.len());
        let mut right = 0.0;
        for (i, (_, _, reach)) in items.iter().enumerate() {
            let x = if i == 0 {
                -reach.min.x
            } else {
                right + FAN_GAP_MM - reach.min.x
            };
            right = x + reach.max.x;
            row_x.push(x);
        }
        let centre = right / 2.0;

        let mut nodes = Vec::new();
        for ((bodies, stood, _), x) in items.into_iter().zip(row_x) {
            let shelved = stood.then(Transform::translation(V3::new(x - centre, 0.0, 0.0)));
            for body in bodies {
                nodes.push(ShelfNode {
                    gmesh: cache_path(data_root, body.hash),
                    name: body.name,
                    hash: body.hash,
                    mesh: body.mesh,
                    paints: body.paints,
                    words: body.words,
                    shelved,
                });
            }
        }
        Ok(Shelf {
            nodes,
            clubs,
            balls,
            undrawn,
        })
    }
}

/// A node before it is placed.
struct Body {
    name: String,
    hash: ContentHash,
    mesh: Mesh,
    paints: Vec<Paint>,
    words: Vec<Words>,
}
