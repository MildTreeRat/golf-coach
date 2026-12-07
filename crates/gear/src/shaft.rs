//! The shaft, the grip and the ferrule, stood at the club's lie: the part of a club its length and
//! lie decide, and the address frame every head is built in. [M45 P13]
//!
//! # The address frame
//!
//! **A club is built as it stands at address, sole on the ground.** The ground is `y = 0`. The
//! shaft's axis rises from the **ground point**, the origin, where the axis meets the ground, at
//! the lie angle in the plane `z = 0`, leaning toward `+x`. The face looks along `+z`. For a
//! right-handed club, `+x` therefore runs from the toe to the heel and on toward the golfer, and
//! `+z` points at the target. RealityKit's default camera looks down `-z`, so it sees the face. A
//! head (P14 to P17) is built in this frame with its sole on `y = 0`, its hosel's axis on the
//! shaft's, and its hosel's top at [`Hosel::top_mm`] up that axis. Then a shaft and a head that
//! share a lie and a [`Hosel`] fit with no transform between them.
//!
//! The rejected frame put `+x` heel to toe, which made the face look along `-z`, away from the
//! default camera. Neither choice makes C10's face frame right-handed: for a right-handed club,
//! heel to toe, low to high and out of the face is a left-handed triple in any right-handed space.
//! The face frame therefore has to flip an axis whichever way this frame runs.
//!
//! **The club's length runs from the ground point up the axis to the grip cap's top.** That is the
//! measure the plan's P13 pin takes. The USGA measures a wood or an iron against a 60° plane set at
//! its heel, which can land a few millimetres away when a heel sits off the axis. This drawing does
//! not try to see that difference.
//!
//! # Along the axis
//!
//! Measured up the axis from the ground point, for a club `L` long and its head's [`Hosel`]:
//!
//! - the shaft's tip is at `top - bore`, inside the hosel, and its butt at `L - GRIP_CAP_MM`, under
//!   the cap. So the shaft is the club's length less the grip cap and the head's part
//!   ([`ShaftAssembly::shaft_length_mm`]);
//! - the ferrule runs from the hosel's `top` for `ferrule_mm`, from the hosel's diameter in to
//!   just over the shaft's;
//! - the grip runs from `L - GRIP_LENGTH_MM` to `L`, and its cap's top is the club's length.
//!
//! Every part is its own closed solid, and parts overlap where a real club's do (the shaft in the
//! hosel, the ferrule and the grip). A renderer draws overlapping solids correctly, and there are no
//! hidden faces to cut away.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use contracts::club_spec::ShaftMaterial;
use serde::Serialize;

use crate::cache::{content_hash, ContentHash};
use crate::geom::{Transform, P2, V3};
use crate::mesh::{input, Mesh, MeshError};
use crate::surface::{lathe, loft, Outline, Surface};

const MM_PER_IN: f64 = 25.4;

/// What the grip's closed end adds to a club's length beyond the shaft's butt: 1/8 in. This is the
/// clubmaker's usual figure for how much a new grip lengthens a club.
pub const GRIP_CAP_MM: f64 = 0.125 * MM_PER_IN;

/// A standard round grip's length, 10.5 in.
pub const GRIP_LENGTH_MM: f64 = 10.5 * MM_PER_IN;

/// The most triangles the shaft, the ferrule and the grip may use together: a fifth of C19's
/// 40,000 for a club, which leaves a head 32,000. The pin holds every club to it. C19's figure is
/// `budget.rs`'s [`CLUB_TRIANGLES`](crate::CLUB_TRIANGLES), and `tests/iron.rs` pins a head and
/// its assembly together against it (P14). The assembly drawn here is about 5,500.
pub const SHAFT_ASSEMBLY_TRIANGLES: usize = 8_000;

/// The shaft's butt diameter, 0.600 in, which standard grips are made to fit. It is the same for
/// every shaft here: a 0.580 or 0.620 butt is invisible under the grip.
const SHAFT_BUTT_DIAMETER_MM: f64 = 0.600 * MM_PER_IN;

/// Turns about the axis for the shaft and the ferrule. The shaft is under 16 mm across, so 24 sides
/// already draw a smooth silhouette at the club view's closest zoom.
const SHAFT_SEGMENTS: usize = 24;

/// A turn of the shaft's profile sharper than this is a crease. A steel step turns about 6°, so it
/// is drawn as a crisp ring, as chrome shows it. The gentle taper turns well under 1° and stays
/// smooth.
const SHAFT_CREASE_DEG: f64 = 3.0;

/// A steel shaft: a parallel tip, then steps up to a gently tapered butt section. The step count is
/// the usual run on a stepped iron shaft. The shares of the shaft's length are this phase's
/// reading of how such shafts are drawn; nothing published fixes them. Each step's rise is 1/9 of
/// the way from the tip's diameter to the butt section's (about 0.28 mm in radius).
const STEEL_STEPS: usize = 9;
const STEEL_TIP_SHARE: f64 = 0.145;
const STEEL_BUTT_SHARE: f64 = 0.37;
/// How long a step's rise is along the axis.
const STEEL_STEP_RISE_MM: f64 = 2.5;
/// How much the butt section widens, in diameter, from its last step to the butt.
const STEEL_BUTT_TAPER_MM: f64 = 1.2;

/// A graphite shaft, and one whose material is unknown: a short parallel tip, then a taper that is
/// steep near the tip and flattens toward the butt, sampled at this many points. An unknown
/// material is drawn this way because steps would claim steel. Its material name is `shaft`, so P29
/// can draw it neutral and claim no material either.
const SMOOTH_TIP_SHARE: f64 = 0.08;
const SMOOTH_SAMPLES: usize = 16;

/// How far the ferrule's top stands proud of the shaft, in radius.
const FERRULE_LIP_MM: f64 = 0.35;
/// The shortest ferrule drawn. Below it, the rounded top would not fit.
const FERRULE_LEAST_MM: f64 = 2.0;
/// The ferrule's crease angle: its foot's square edge and its top's lip are creases, and its
/// rounded shoulder is not.
const FERRULE_CREASE_DEG: f64 = 30.0;

/// The grip's radius by depth below the cap's top, linear between these points: a standard men's
/// round grip, about 0.90 in across two inches below the cap and narrowing to a mouth just over the
/// shaft. The first depth is the cap's rounded edge ([`CAP_EDGE_MM`]) and the last is
/// [`GRIP_LENGTH_MM`]. A unit test holds both.
const GRIP_RADII: [(f64, f64); 7] = [
    (CAP_EDGE_MM, 11.9),
    (50.8, 11.43),
    (180.0, 10.2),
    (230.0, 9.6),
    (252.0, 9.2),
    (262.0, 8.8),
    (GRIP_LENGTH_MM, 8.5),
];

/// The radius of the rounded edge between the cap's flat top and the grip's side, drawn in this
/// many rows.
const CAP_EDGE_MM: f64 = 2.5;
const CAP_EDGE_ROWS: usize = 4;

/// **The grip's pattern: a crosshatch of shallow helical grooves.** Five grooves start round the
/// grip each way, and they wind once per [`ROWS_PER_PITCH`] rows (about 24 mm), which makes
/// diamonds longer along the grip than across it. A crosshatch is the commonest look of a round
/// grip, and at this size it shows even as small as a phone draws a grip.
///
/// The rejected alternatives were circumferential ribs, which are cheaper but read as a cord
/// wrap, and a texture. A texture would hand the shape to Swift, but the plan's rule 8 keeps every
/// geometry in Rust. Each groove is sampled six times round and six times along, so the lattice
/// lands on vertices and the grooves come out crisp, at about 4,300 triangles. The depth fades in
/// and out over [`GRIP_PATTERN_RAMP_MM`] at each end of [`GRIP_PATTERN_MM`], so the cap and the
/// mouth are round.
const GROOVE_STARTS: usize = 5;
const SAMPLES_PER_GROOVE: usize = 6;
const GRIP_SEGMENTS: usize = GROOVE_STARTS * SAMPLES_PER_GROOVE;
const ROWS_PER_PITCH: usize = 6;
/// The spacing the grip's side rows are drawn at, so the pitch is about `6 x 4 = 24 mm`.
const GRIP_ROW_MM: f64 = 4.0;
const GROOVE_DEPTH_MM: f64 = 0.35;
/// The patterned band, as depths below the cap's top.
const GRIP_PATTERN_MM: (f64, f64) = (10.0, 228.0);
const GRIP_PATTERN_RAMP_MM: f64 = 8.0;

/// The shortest run of bare shaft, between the ferrule's top and the grip's mouth, that an
/// assembly is drawn with. A club shorter than its grip, hosel and ferrule allow is a misread
/// length rather than a club. Junior clubs of the USGA's 18 in minimum still clear it.
const LEAST_VISIBLE_SHAFT_MM: f64 = 100.0;

/// Where a head takes the shaft: the head's part of the club's length, and what the ferrule sits
/// on. Each head shape gives its own (P14 to P17), and the three here are provisional.
///
/// Every value is up or across the shaft's axis, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Hosel {
    /// Up the axis from the ground point to the hosel's top, where the ferrule's foot sits.
    pub top_mm: f64,
    /// How far the shaft's tip goes into the hosel below its top.
    pub bore_mm: f64,
    /// The bore's diameter, which is the shaft's tip.
    pub bore_diameter_mm: f64,
    /// The hosel's diameter at its top, which the ferrule's foot matches.
    pub outer_diameter_mm: f64,
    /// The ferrule's length up the axis. 0 means a head with no ferrule.
    pub ferrule_mm: f64,
}

impl Hosel {
    /// An iron's hosel. **Provisional, P13's**: the diameters are the clubmaker's standard parts
    /// (a 0.355 in parallel tip, a 0.540 in ferrule foot, 0.75 in long), and the top (2.5 in up
    /// the axis) and the bore (1.375 in) are estimates of a typical iron. P14's iron heads kept
    /// them and draw this hosel ([`IronHead::hosel`](crate::IronHead::hosel)): its top and its
    /// diameter there are drawn, and the bore is hidden inside it.
    pub const IRON: Hosel = Hosel {
        top_mm: 2.5 * MM_PER_IN,
        bore_mm: 1.375 * MM_PER_IN,
        bore_diameter_mm: 0.355 * MM_PER_IN,
        outer_diameter_mm: 0.540 * MM_PER_IN,
        ferrule_mm: 0.75 * MM_PER_IN,
    };

    /// A wood's hosel. **Provisional**: P13's 0.335 in tip, 0.500 in ferrule 0.5 in long and
    /// 1.5 in bore, all estimates, with the top 80 mm up the axis, which P17 raised from P13's
    /// 60 mm when the first woods showed a driver's crown standing about 47 mm up the axis at its
    /// heel. This is a driver's; a fairway's and a hybrid's have a lower top
    /// ([`WoodShape::hosel`](crate::WoodShape::hosel)), and an adjustable hosel's sleeve runs up
    /// to the same top ([`WoodHead`](crate::WoodHead)).
    pub const WOOD: Hosel = Hosel {
        top_mm: 80.0,
        bore_mm: 1.5 * MM_PER_IN,
        bore_diameter_mm: 0.335 * MM_PER_IN,
        outer_diameter_mm: 0.500 * MM_PER_IN,
        ferrule_mm: 0.5 * MM_PER_IN,
    };

    /// A putter's neck. **Provisional, P16's**: a 0.370 in tip (a putter shaft's), a 0.500 in
    /// neck with no ferrule, as a plumber's neck has none, the top 3 in up the axis and a 0.75 in
    /// bore. The top is that high because the neck jogs from behind the face onto the shaft's axis
    /// above the head (`putter.rs`'s doc) and the shaft's tip must sit above the jog, in the
    /// neck's straight top. [`PutterHead::hosel`](crate::PutterHead::hosel) draws it.
    pub const PUTTER: Hosel = Hosel {
        top_mm: 3.0 * MM_PER_IN,
        bore_mm: 0.75 * MM_PER_IN,
        bore_diameter_mm: 0.370 * MM_PER_IN,
        outer_diameter_mm: 0.500 * MM_PER_IN,
        ferrule_mm: 0.0,
    };
}

/// A club's shaft, ferrule and grip, from its length, lie, shaft material and hosel. This is one
/// part ([`ShaftAssembly::PART`]) and one mesh, holding the groups [`ShaftAssembly::SHAFT`],
/// [`ShaftAssembly::FERRULE`] (absent when the hosel has none) and [`ShaftAssembly::GRIP`].
///
/// **Every value here is known.** Choosing a typical length or lie when the spec has none is P20's
/// job, from C21's table. An unknown material is the one exception: `None` draws a plain taper in
/// the neutral material `shaft`.
///
/// The fields are what the mesh is built from, so they are what [`ShaftAssembly::content_hash`]
/// hashes. Colours are not among them: they are materials, applied when the mesh is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ShaftAssembly {
    /// The club's length, as the spec gives it (`ClubSpec.length_in`).
    pub length_in: f64,
    /// The angle between the shaft's axis and the ground, in degrees (`ClubSpec.lie_deg`).
    pub lie_deg: f64,
    /// `ClubSpec.shaft_material`: steel is stepped, and the rest are a smooth taper.
    pub material: Option<ShaftMaterial>,
    pub hosel: Hosel,
}

impl ShaftAssembly {
    /// The part's name in the cache key (`cache.rs`).
    pub const PART: &'static str = "shaft";
    /// The shaft's group. Its material is [`ShaftAssembly::shaft_material`].
    pub const SHAFT: &'static str = "shaft";
    /// The ferrule's group, and its material.
    pub const FERRULE: &'static str = "ferrule";
    /// The grip's group, and its material.
    pub const GRIP: &'static str = "grip";

    pub fn length_mm(&self) -> f64 {
        self.length_in * MM_PER_IN
    }

    /// The shaft's own length, tip to butt: the club's length less the grip cap and less the head's
    /// part, which runs up to the hosel's top minus the bore the tip sits in.
    pub fn shaft_length_mm(&self) -> f64 {
        self.length_mm() - GRIP_CAP_MM - (self.hosel.top_mm - self.hosel.bore_mm)
    }

    /// The shaft group's material: the spec's material by its wire name (`steel`, `graphite`,
    /// `multi_material`), or `shaft` when the spec does not say.
    pub fn shaft_material(&self) -> &'static str {
        self.material.map_or("shaft", ShaftMaterial::as_str)
    }

    /// The cache key for this assembly's mesh.
    pub fn content_hash(&self) -> Result<ContentHash, serde_json::Error> {
        content_hash(Self::PART, self)
    }

    /// The mesh in the address frame (the module doc). Refused: a value that is not finite, a lie
    /// not strictly between 0° and 90°, a hosel whose bore does not sit inside it or whose ferrule
    /// cannot cover the shaft, and a club too short to show [`LEAST_VISIBLE_SHAFT_MM`] of bare
    /// shaft between its ferrule and its grip.
    pub fn mesh(&self) -> Result<Mesh, MeshError> {
        self.check()?;
        // Each part is turned about its own axis first, so the lathes' seams (at `+z`) face away
        // from the target and the default camera. Only a texture would show a seam.
        let seam_to_back = Transform::rotation(V3::Y, PI)
            .ok_or_else(|| input("a half turn about the shaft's axis"))?;
        let lean = address_frame(self.lie_deg)
            .ok_or_else(|| input(format!("a lie of {}°", self.lie_deg)))?;
        let place = seam_to_back.then(lean);

        let side = self.shaft_side();
        let mut shaft = vec![P2::new(0.0, side[0].y)];
        shaft.extend(&side);
        shaft.push(P2::new(0.0, side[side.len() - 1].y));
        let shaft = lathe(
            &Outline::creased_over(shaft, false, SHAFT_CREASE_DEG),
            SHAFT_SEGMENTS,
        )?;

        let mut mesh = Mesh::new();
        mesh.push(
            Self::SHAFT,
            self.shaft_material(),
            &shaft.transformed(&place),
        )?;
        if let Some(ferrule) = self.ferrule(&side)? {
            mesh.push(Self::FERRULE, Self::FERRULE, &ferrule.transformed(&place))?;
        }
        mesh.push(Self::GRIP, Self::GRIP, &self.grip()?.transformed(&place))?;
        Ok(mesh)
    }

    fn check(&self) -> Result<(), MeshError> {
        let h = &self.hosel;
        let values = [
            self.length_in,
            self.lie_deg,
            h.top_mm,
            h.bore_mm,
            h.bore_diameter_mm,
            h.outer_diameter_mm,
            h.ferrule_mm,
        ];
        if values.iter().any(|v| !v.is_finite()) {
            return Err(input("a shaft assembly with a value that is not finite"));
        }
        if !(self.lie_deg > 0.0 && self.lie_deg < 90.0) {
            return Err(input(format!(
                "a lie of {}°: a shaft stands between flat on the ground and upright",
                self.lie_deg
            )));
        }
        if !(h.bore_mm > 0.0 && h.bore_mm < h.top_mm) {
            return Err(input(format!(
                "a bore {} mm deep in a hosel whose top is {} mm up: the shaft's tip must sit \
                 inside the hosel, above the ground",
                h.bore_mm, h.top_mm
            )));
        }
        let widest_tip = SHAFT_BUTT_DIAMETER_MM - STEEL_BUTT_TAPER_MM;
        if !(h.bore_diameter_mm > 0.0 && h.bore_diameter_mm < widest_tip) {
            return Err(input(format!(
                "a {} mm tip: a shaft tapers out from its tip to a {SHAFT_BUTT_DIAMETER_MM} mm butt",
                h.bore_diameter_mm
            )));
        }
        if !(h.ferrule_mm == 0.0 || h.ferrule_mm >= FERRULE_LEAST_MM) {
            return Err(input(format!(
                "a ferrule {} mm long: 0 for none, or at least {FERRULE_LEAST_MM} mm",
                h.ferrule_mm
            )));
        }
        let bare = self.length_mm() - GRIP_LENGTH_MM - h.top_mm - h.ferrule_mm;
        if bare < LEAST_VISIBLE_SHAFT_MM {
            return Err(input(format!(
                "a club {} in long leaves {bare:.0} mm of shaft between its ferrule and its grip, \
                 under the {LEAST_VISIBLE_SHAFT_MM} mm drawn",
                self.length_in
            )));
        }
        Ok(())
    }

    /// The shaft's side, tip to butt, as (radius, height up the axis) points: the lathe's profile
    /// less the two points on the axis that close it.
    fn shaft_side(&self) -> Vec<P2> {
        let tip = self.hosel.top_mm - self.hosel.bore_mm;
        let length = self.shaft_length_mm();
        let (r_tip, r_butt) = (
            self.hosel.bore_diameter_mm / 2.0,
            SHAFT_BUTT_DIAMETER_MM / 2.0,
        );
        let at = |up: f64, radius: f64| P2::new(radius, tip + up);
        let mut side = vec![at(0.0, r_tip)];
        if self.material == Some(ShaftMaterial::Steel) {
            let parallel = STEEL_TIP_SHARE * length;
            let butt_from = (1.0 - STEEL_BUTT_SHARE) * length;
            let r_steps = r_butt - STEEL_BUTT_TAPER_MM / 2.0;
            let spacing = (butt_from - parallel) / STEEL_STEPS as f64;
            let after = |step: usize| r_tip + (r_steps - r_tip) * step as f64 / STEEL_STEPS as f64;
            side.push(at(parallel, r_tip));
            for step in 0..STEEL_STEPS {
                let foot = parallel + spacing * step as f64;
                if step > 0 {
                    side.push(at(foot, after(step)));
                }
                side.push(at(foot + STEEL_STEP_RISE_MM, after(step + 1)));
            }
            side.push(at(butt_from, r_steps));
            side.push(at(length, r_butt));
        } else {
            let parallel = SMOOTH_TIP_SHARE * length;
            side.push(at(parallel, r_tip));
            for k in 1..=SMOOTH_SAMPLES {
                let t = k as f64 / SMOOTH_SAMPLES as f64;
                let rise = 1.0 - (1.0 - t) * (1.0 - t);
                side.push(at(
                    parallel + (length - parallel) * t,
                    r_tip + (r_butt - r_tip) * rise,
                ));
            }
        }
        side
    }

    /// The ferrule: a cone from the hosel's diameter to just over the shaft's, its top rounded into
    /// a lip. `None` for a hosel with no ferrule.
    fn ferrule(&self, side: &[P2]) -> Result<Option<Surface>, MeshError> {
        let h = &self.hosel;
        if h.ferrule_mm == 0.0 {
            return Ok(None);
        }
        let (foot, top) = (h.top_mm, h.top_mm + h.ferrule_mm);
        let r_foot = h.outer_diameter_mm / 2.0;
        let r_lip = radius_at(side, top) + FERRULE_LIP_MM;
        if r_foot <= r_lip + 0.25 {
            return Err(input(format!(
                "a hosel {} mm across cannot take a ferrule over a shaft {:.2} mm across",
                h.outer_diameter_mm,
                2.0 * radius_at(side, top)
            )));
        }
        let profile = vec![
            P2::new(0.0, foot),
            P2::new(r_foot, foot),
            P2::new(r_lip + 0.25, top - 0.8),
            P2::new(r_lip + 0.1, top - 0.2),
            P2::new(r_lip, top),
            P2::new(0.0, top),
        ];
        let outline = Outline::creased_over(profile, false, FERRULE_CREASE_DEG);
        Ok(Some(lathe(&outline, SHAFT_SEGMENTS)?))
    }

    /// The grip: a loft of rings from its mouth to its cap, each ring drawn with the crosshatch cut
    /// into it, closed at both ends by a ring shrunk to the axis. A lathe would be one call, but it
    /// cannot vary the radius round the axis, which the pattern needs.
    fn grip(&self) -> Result<Surface, MeshError> {
        let cap_top = self.length_mm();
        let pole = vec![P2::new(0.0, 0.0); GRIP_SEGMENTS];
        // Depth below the cap's top, then the ring, from the mouth up: the order the loft faces
        // out in, as a lathe's profile runs (out across the bottom, up the side, in across the top).
        let mut rows: Vec<(f64, Vec<P2>)> = vec![(GRIP_LENGTH_MM, pole.clone())];
        let span = GRIP_LENGTH_MM - CAP_EDGE_MM;
        let count = (span / GRIP_ROW_MM).round() as usize;
        for row in 0..=count {
            let depth = GRIP_LENGTH_MM - span * row as f64 / count as f64;
            let cut = GROOVE_DEPTH_MM * pattern_window(depth);
            rows.push((
                depth,
                ring(grip_radius(depth), |theta| cut * groove_share(theta, row)),
            ));
        }
        let r_cap = GRIP_RADII[0].1;
        for row in 1..=CAP_EDGE_ROWS {
            let (s, c) = (FRAC_PI_2 * row as f64 / CAP_EDGE_ROWS as f64).sin_cos();
            let radius = r_cap - CAP_EDGE_MM + CAP_EDGE_MM * c;
            rows.push((CAP_EDGE_MM - CAP_EDGE_MM * s, ring(radius, |_| 0.0)));
        }
        rows.push((0.0, pole));
        // A ring's own `x` and `y` are the world's `z` and `x`, and its `+z` is the axis's `+y`.
        // So a ring's point at angle θ lands at `(r sin θ, ·, r cos θ)`, where the lathe puts it.
        let sections = rows
            .into_iter()
            .map(|(depth, points)| {
                let at = Transform::frame(V3::Z, V3::X, V3::Y, V3::new(0.0, cap_top - depth, 0.0))
                    .ok_or_else(|| input("a grip ring's frame"))?;
                Ok((Outline::smooth(points, true), at))
            })
            .collect::<Result<Vec<_>, MeshError>>()?;
        loft(&sections, false)
    }
}

/// The right-handed mesh reflected through the address frame's plane `z = 0`: each position and
/// normal takes `-z`, and each triangle's winding is reversed so it still faces out.
///
/// A left-handed player gets this mesh, not a second finding (M45 P45b). The mirror is `z` to
/// `-z` because that is the reflection P13's finding 3 named, and [`Transform`] is a rotation and
/// a translation, which cannot hold one. `x` is left alone, so the toe stays at `-x`, and the UVs
/// are left on their vertices, so a strike painted toward the toe by the face's UVs still lands
/// on the toe.
pub fn mirror_left_handed(mesh: &Mesh) -> Mesh {
    Mesh {
        positions: mesh.positions.iter().map(|p| [p[0], p[1], -p[2]]).collect(),
        normals: mesh.normals.iter().map(|n| [n[0], n[1], -n[2]]).collect(),
        uvs: mesh.uvs.clone(),
        indices: mesh
            .indices
            .chunks_exact(3)
            .flat_map(|t| [t[1], t[0], t[2]])
            .collect(),
        groups: mesh.groups.clone(),
    }
}

/// The placement from a shaft's own frame to the address frame at `lie_deg`. In the shaft's frame,
/// the axis runs up `+y` from the ground point at the origin. The placement is a turn about `+z`
/// that leans `+y` toward `+x` until it stands `lie_deg` above the ground. A head builds its hosel
/// along the same axis with the same placement. `None` for a lie that is not finite.
pub fn address_frame(lie_deg: f64) -> Option<Transform> {
    Transform::rotation(V3::Z, -(90.0 - lie_deg).to_radians())
}

/// The shaft's radius at a height up the axis, linear between its profile's points.
fn radius_at(side: &[P2], height: f64) -> f64 {
    for pair in side.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if height <= b.y {
            let t = if b.y > a.y {
                ((height - a.y) / (b.y - a.y)).max(0.0)
            } else {
                1.0
            };
            return a.x + (b.x - a.x) * t;
        }
    }
    side[side.len() - 1].x
}

/// The grip's radius at a depth below the cap's top, before the pattern is cut.
fn grip_radius(depth: f64) -> f64 {
    for pair in GRIP_RADII.windows(2) {
        let ((d0, r0), (d1, r1)) = (pair[0], pair[1]);
        if depth <= d1 {
            let t = ((depth - d0) / (d1 - d0)).clamp(0.0, 1.0);
            return r0 + (r1 - r0) * t;
        }
    }
    GRIP_RADII[GRIP_RADII.len() - 1].1
}

/// How much of the groove depth is cut at this depth below the cap: 1 inside the patterned band,
/// easing to 0 over its ramps at each end.
fn pattern_window(depth: f64) -> f64 {
    let ease = |x: f64| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let (from, to) = GRIP_PATTERN_MM;
    ease((depth - from) / GRIP_PATTERN_RAMP_MM) * ease((to - depth) / GRIP_PATTERN_RAMP_MM)
}

/// How deep the crosshatch cuts at angle `theta` on side row `row`, as a share of the full depth.
/// Two families of grooves wind opposite ways, and where they cross, the deeper cut wins rather
/// than the two adding. Each groove has a raised-cosine-squared profile, about a third of its
/// spacing wide.
fn groove_share(theta: f64, row: usize) -> f64 {
    let around = GROOVE_STARTS as f64 * theta;
    let along = TAU * row as f64 / ROWS_PER_PITCH as f64;
    let groove = |phase: f64| ((1.0 + phase.cos()) / 2.0).powi(2);
    groove(around + along).max(groove(around - along))
}

/// One ring of the grip, counter-clockwise in its own plane, with `cut(θ)` taken off its radius.
fn ring(radius: f64, cut: impl Fn(f64) -> f64) -> Vec<P2> {
    (0..GRIP_SEGMENTS)
        .map(|j| {
            let theta = TAU * j as f64 / GRIP_SEGMENTS as f64;
            let r = radius - cut(theta);
            let (s, c) = theta.sin_cos();
            P2::new(r * c, r * s)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grip_table_runs_from_the_cap_edge_to_the_mouth_and_narrows() {
        assert_eq!(GRIP_RADII[0].0, CAP_EDGE_MM);
        assert_eq!(GRIP_RADII[GRIP_RADII.len() - 1].0, GRIP_LENGTH_MM);
        for pair in GRIP_RADII.windows(2) {
            assert!(pair[1].0 > pair[0].0 && pair[1].1 < pair[0].1, "{pair:?}");
        }
        // The pattern lies inside the grip's side: nothing is cut at the cap's edge, nor where
        // the mouth starts to narrow.
        assert_eq!(pattern_window(CAP_EDGE_MM), 0.0);
        assert_eq!(pattern_window(GRIP_RADII[3].0), 0.0);
    }

    #[test]
    fn the_crosshatch_lands_on_the_lattice_it_is_sampled_at() {
        // Six samples per groove round and along: on every row some vertex is a groove's floor.
        for row in 0..ROWS_PER_PITCH {
            let deepest = (0..GRIP_SEGMENTS)
                .map(|j| groove_share(TAU * j as f64 / GRIP_SEGMENTS as f64, row))
                .fold(0.0, f64::max);
            assert!((deepest - 1.0).abs() < 1e-12, "row {row}: {deepest}");
        }
    }

    #[test]
    fn a_shafts_radius_is_read_between_its_profile_points() {
        let side = [P2::new(4.0, 10.0), P2::new(4.0, 20.0), P2::new(6.0, 30.0)];
        assert_eq!(radius_at(&side, 15.0), 4.0);
        assert_eq!(radius_at(&side, 25.0), 5.0);
        assert_eq!(radius_at(&side, 40.0), 6.0);
    }
}
