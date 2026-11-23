//! C19's triangle budgets: the most triangles each drawn thing may use. [M45 P14]
//!
//! **They are the plan's call (C19), not a measurement.** A phone draws a few hundred thousand
//! triangles at the club view's frame rate with room to spare, so the figures leave the shapes free
//! to be detailed (D2's "Detailed" level) and still bound a full scene. P28 measures the frame rate
//! on the Simulator, as an indication only, and a figure here moves only if that measurement says
//! it must, in the same change as the pins that hold each shape to it.
//!
//! Each shape's tests pin it to its figure, measured off the mesh it builds: a club from P14 (a
//! head and its shaft assembly together), the bag from P18, the ball from P19 and the scene from
//! P20. A club's figure is split between its two meshes, so neither can spend the other's share.

use crate::shaft::SHAFT_ASSEMBLY_TRIANGLES;

/// A club: its head and its shaft assembly together.
pub const CLUB_TRIANGLES: usize = 40_000;

/// The bag, with its dividers, stand, pockets, strap and panels (P18).
pub const BAG_TRIANGLES: usize = 60_000;

/// The ball, with its dimples (P19).
pub const BALL_TRIANGLES: usize = 20_000;

/// A full scene: fourteen clubs, a bag and a ball (P20).
pub const SCENE_TRIANGLES: usize = 700_000;

/// A head's share of [`CLUB_TRIANGLES`]: what the shaft assembly's share leaves. Every head shape
/// (P14 to P17) is held to it, so any head fits on any shaft inside a club's figure.
pub const HEAD_TRIANGLES: usize = CLUB_TRIANGLES - SHAFT_ASSEMBLY_TRIANGLES;

// C19's figures agree with each other: fourteen clubs, the bag and the ball, each at its most,
// still fit a scene, or a scene's pin could fail with every shape inside its own. Checked when the
// crate compiles, so no figure can be moved past the others.
const _: () = assert!(14 * CLUB_TRIANGLES + BAG_TRIANGLES + BALL_TRIANGLES <= SCENE_TRIANGLES);
const _: () = assert!(HEAD_TRIANGLES > SHAFT_ASSEMBLY_TRIANGLES);
