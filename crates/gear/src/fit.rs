//! A scanned head fitted onto the drawn shaft (the M45 plan's C15): the automatic fit from the
//! scan's box, the golfer's nudges composed into it, and the fit as the matrix Swift draws the scan
//! by. [M45 P37]
//!
//! **Every number is Rust's, and Swift only measures** (rule 8 at its edge, as for the meshes, C2).
//! Only Swift can open a USDZ, so it measures the box round the scan's vertices, in whatever units
//! RealityKit read the file in, and hands the six numbers over. The scale, the turn and the place
//! are worked here, against the drawn head's own mesh, and Swift is handed back sixteen numbers.
//! C15's "Swift scales the scan's bounding box" is that measurement and that drawing: worked out in
//! Swift, the fit would be the one piece of the app's geometry no Rust test could hold.
//!
//! # A fit, as `contracts::gear::Fit` holds it
//!
//! A scan's point `p`, in its own units, is first scaled, then turned, then moved, which lands it in
//! the drawn head's face frame (C10) in millimetres: `translation_mm + rotation · (scale · p)`. The
//! face frame then places it in the address frame the head node is drawn in ([`fit_matrix`]). So a
//! fit stays where it was put on the head when the head is drawn anywhere: in the bag, fanned out,
//! on the shelf or alone.
//!
//! # The automatic fit
//!
//! From the box alone, because a box is all that every model has, a scan of any club in any unit:
//!
//! - **Up is up.** Object Capture's models stand `+y` up, as the object stood on the table, and a
//!   head stands on its sole, so the scan's `+y` is the address frame's.
//! - **Heel to toe is the box's longer side across.** A head is longer heel to toe than it is deep,
//!   an iron by far and a putter too, so the longer of the box's `x` and `z` is laid along the
//!   address frame's `x`, turned a quarter about up when it is `z`. Which way the toe points cannot
//!   be told from a box, and nor can a driver's, nearly as deep as it is long: that is the face
//!   angle control's quarter turn ([`Nudge::FaceAngle`], the facade's step of 90°).
//! - **The scale makes its heel-to-toe length the drawn head's**, the length of the drawn head's own
//!   box along `x`, hosel and all, as a scan's box holds its hosel. Never the scan's stated unit
//!   (the plan's P36 finding 2): ModelIO writes no `metersPerUnit`, whose default is centimetres,
//!   where Object Capture's models are metres.
//! - **Its box's centre goes to the drawn head's box's centre.**
//!
//! So a scan of the very head drawn here comes back onto it, which `scan_fixture_obj`'s head (the
//! Simulator's fixture) is, and the pin is that it does to a millionth of a millimetre.
//!
//! # The nudges
//!
//! C15's three rotations and a slide, each about or along a line a golfer knows at address, and
//! composed into the fit, never stored apart (the plan's P3 finding 3): **face angle**, a turn about
//! the vertical, positive opening the face; **loft**, a turn about the line heel to toe, positive
//! adding loft; **lie**, a turn about the line out of the face, positive lifting the toe; and the
//! **slide** along the shaft's axis, positive up it, since a head is fitted by sliding it onto a
//! shaft's tip. Each turn is about the drawn face's centre, so the part of the scan the golfer is
//! squaring up stays where it is. The senses are for a right-handed club, which is what is drawn
//! (P13's finding 3).

use contracts::gear::Fit;

use crate::geom::V3;
use crate::head::{DrawnHead, FaceFrame};
use crate::shaft::address_frame;

/// The box round a scan's vertices as Swift measured it, in the scan's own units: its low corner
/// and its high one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScanBox {
    pub low: [f64; 3],
    pub high: [f64; 3],
}

/// One of the golfer's moves (the module doc's *The nudges*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nudge {
    /// About the vertical through the face's centre, degrees, positive opening the face.
    FaceAngle,
    /// About the line heel to toe through the face's centre, degrees, positive adding loft.
    Loft,
    /// About the line out of the face through its centre, degrees, positive lifting the toe.
    Lie,
    /// Along the shaft's axis, millimetres, positive up it.
    Slide,
}

/// The automatic fit (the module doc's *The automatic fit*), or `None` for a box with no size
/// along one of its three axes, or one that is not finite, which nothing can be scaled by.
pub fn automatic_fit(head: &DrawnHead, scan: &ScanBox) -> Option<Fit> {
    let low = V3::new(scan.low[0], scan.low[1], scan.low[2]);
    let high = V3::new(scan.high[0], scan.high[1], scan.high[2]);
    let size = high - low;
    if !(low.is_finite() && high.is_finite()) || [size.x, size.y, size.z].iter().any(|s| *s <= 0.0)
    {
        return None;
    }
    let (drawn_low, drawn_high) = drawn_box(head)?;
    let drawn_length = drawn_high.x - drawn_low.x;

    // The longer side across is heel to toe: a quarter turn about up lays the scan's `z` along `x`.
    let across_z = size.z > size.x;
    let heading = if across_z {
        quaternion(V3::Y, std::f64::consts::FRAC_PI_2)
    } else {
        Quaternion::IDENTITY
    };
    let scan_length = if across_z { size.z } else { size.x };
    let scale = drawn_length / scan_length;
    if !(scale.is_finite() && scale > 0.0) {
        return None;
    }

    let scan_centre = (low + high) * 0.5;
    let drawn_centre = (drawn_low + drawn_high) * 0.5;
    let in_address = drawn_centre - heading.rotate(scan_centre * scale);
    let face = Face::of(&head.face);
    // Turned a quarter first where the box says so, then from the address frame's axes into the
    // face frame's, where a fit is held.
    let rotation = heading.then(face.inverse());
    Some(Fit {
        scale,
        rotation: rotation.normalized().array(),
        translation_mm: face.to_face(in_address - face.origin).array(),
    })
}

/// `fit` moved by `amount` of `nudge` (degrees for a turn, millimetres for the slide), on the head
/// whose face frame is `face` at `lie_deg`. `None` for an amount or a fit that is not finite.
pub fn nudged(fit: &Fit, face: &FaceFrame, lie_deg: f64, nudge: Nudge, amount: f64) -> Option<Fit> {
    if !amount.is_finite() {
        return None;
    }
    let frame = Face::of(face);
    let translation = V3::new(
        fit.translation_mm[0],
        fit.translation_mm[1],
        fit.translation_mm[2],
    );
    let rotation = Quaternion::from_array(fit.rotation);
    let turn = |axis: V3, sense: f64| {
        let turn = quaternion(frame.to_face(axis), sense * amount.to_radians());
        (rotation.then(turn), turn.rotate(translation))
    };
    // The senses (the module doc's *The nudges*): the toe is at `-x` and the face looks along `+z`,
    // so opening turns `+z` toward `-x`, adding loft turns it toward `+y`, and lifting the toe
    // turns `-x` toward `+y`, each a turn the other way about its axis.
    let (rotation, translation) = match nudge {
        Nudge::FaceAngle => turn(V3::Y, -1.0),
        Nudge::Loft => turn(V3::X, -1.0),
        Nudge::Lie => turn(V3::Z, -1.0),
        Nudge::Slide => {
            let up = address_frame(lie_deg)?.direction(V3::Y);
            (rotation, translation + frame.to_face(up) * amount)
        }
    };
    let moved = Fit {
        scale: fit.scale,
        rotation: rotation.normalized().array(),
        translation_mm: translation.array(),
    };
    [
        moved.scale,
        moved.translation_mm[0],
        moved.translation_mm[1],
        moved.translation_mm[2],
    ]
    .iter()
    .chain(moved.rotation.iter())
    .all(|v| v.is_finite())
    .then_some(moved)
}

/// From the scan's own units to the address frame the head node is drawn in, millimetres, row by
/// row as [`crate::Transform::matrix`] is, the translation in the fourth column: the face frame
/// after the fit (the module doc's *A fit*). The scale is in the first three columns, which is why
/// this is a matrix and not a [`crate::Transform`], which holds none.
pub fn fit_matrix(face: &FaceFrame, fit: &Fit) -> [[f64; 4]; 4] {
    let frame = Face::of(face);
    let turn = Quaternion::from_array(fit.rotation).normalized();
    let column = |axis: V3| frame.to_address(turn.rotate(axis)) * fit.scale;
    let [x, y, z] = [column(V3::X), column(V3::Y), column(V3::Z)];
    let t = frame.to_address(V3::new(
        fit.translation_mm[0],
        fit.translation_mm[1],
        fit.translation_mm[2],
    )) + frame.origin;
    [
        [x.x, y.x, z.x, t.x],
        [x.y, y.y, z.y, t.y],
        [x.z, y.z, z.z, t.z],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// The drawn head's box in the address frame, `None` for a head with no vertex.
fn drawn_box(head: &DrawnHead) -> Option<(V3, V3)> {
    let mut points = head
        .mesh
        .positions
        .iter()
        .map(|[x, y, z]| V3::new(f64::from(*x), f64::from(*y), f64::from(*z)));
    let first = points.next()?;
    Some(points.fold((first, first), |(low, high), p| {
        (
            V3::new(low.x.min(p.x), low.y.min(p.y), low.z.min(p.z)),
            V3::new(high.x.max(p.x), high.y.max(p.y), high.z.max(p.z)),
        )
    }))
}

/// The face frame's axes and origin in the address frame: what turns a direction into the frame
/// and back.
struct Face {
    x: V3,
    y: V3,
    z: V3,
    origin: V3,
}

impl Face {
    fn of(face: &FaceFrame) -> Face {
        Face {
            x: face.toe_to_heel(),
            y: face.low_to_high(),
            z: face.out(),
            origin: face.centre(),
        }
    }

    /// An address-frame direction in the face frame's axes.
    fn to_face(&self, v: V3) -> V3 {
        V3::new(v.dot(self.x), v.dot(self.y), v.dot(self.z))
    }

    /// A face-frame direction in the address frame's axes.
    fn to_address(&self, v: V3) -> V3 {
        self.x * v.x + self.y * v.y + self.z * v.z
    }

    /// The turn from the address frame's axes to the face frame's: the inverse of the frame's own.
    fn inverse(&self) -> Quaternion {
        Quaternion::from_columns(self.x, self.y, self.z).conjugate()
    }
}

/// A turn as `simd_quatf` holds it, `[x, y, z, w]`, which is the contract's order.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Quaternion {
    v: V3,
    w: f64,
}

/// A turn of `radians` about `axis`, right-handed, as [`crate::Transform::rotation`] turns.
fn quaternion(axis: V3, radians: f64) -> Quaternion {
    let axis = axis.normalized().unwrap_or(V3::Y);
    let (s, c) = (radians / 2.0).sin_cos();
    Quaternion { v: axis * s, w: c }
}

impl Quaternion {
    const IDENTITY: Quaternion = Quaternion {
        v: V3::ZERO,
        w: 1.0,
    };

    fn from_array([x, y, z, w]: [f64; 4]) -> Quaternion {
        Quaternion {
            v: V3::new(x, y, z),
            w,
        }
    }

    fn array(self) -> [f64; 4] {
        [self.v.x, self.v.y, self.v.z, self.w]
    }

    /// The turn whose matrix has these columns, by Shepperd's method: the largest of the four
    /// squares is taken first, so no branch divides by a number near zero.
    fn from_columns(x: V3, y: V3, z: V3) -> Quaternion {
        let (m00, m11, m22) = (x.x, y.y, z.z);
        let trace = m00 + m11 + m22;
        let q = if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            Quaternion {
                v: V3::new((y.z - z.y) / s, (z.x - x.z) / s, (x.y - y.x) / s),
                w: s / 4.0,
            }
        } else if m00 > m11 && m00 > m22 {
            let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
            Quaternion {
                v: V3::new(s / 4.0, (y.x + x.y) / s, (z.x + x.z) / s),
                w: (y.z - z.y) / s,
            }
        } else if m11 > m22 {
            let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
            Quaternion {
                v: V3::new((y.x + x.y) / s, s / 4.0, (z.y + y.z) / s),
                w: (z.x - x.z) / s,
            }
        } else {
            let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
            Quaternion {
                v: V3::new((z.x + x.z) / s, (z.y + y.z) / s, s / 4.0),
                w: (x.y - y.x) / s,
            }
        };
        q.normalized()
    }

    fn conjugate(self) -> Quaternion {
        Quaternion {
            v: -self.v,
            w: self.w,
        }
    }

    /// `self`, then `next`: Hamilton's product `next · self`.
    fn then(self, next: Quaternion) -> Quaternion {
        let (a, b) = (next, self);
        Quaternion {
            v: b.v * a.w + a.v * b.w + a.v.cross(b.v),
            w: a.w * b.w - a.v.dot(b.v),
        }
    }

    fn rotate(self, p: V3) -> V3 {
        let t = self.v.cross(p) * 2.0;
        p + t * self.w + self.v.cross(t)
    }

    /// Back to unit length, which products drift from in their last bits. The identity for a
    /// quaternion with no length, which no turn is.
    fn normalized(self) -> Quaternion {
        let length = (self.v.dot(self.v) + self.w * self.w).sqrt();
        if !(length.is_finite() && length > 0.0) {
            return Quaternion::IDENTITY;
        }
        Quaternion {
            v: self.v * (1.0 / length),
            w: self.w / length,
        }
    }
}

impl V3 {
    fn array(self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }
}

#[cfg(test)]
mod tests {
    use contracts::club::ClubId;
    use contracts::club_spec::ClubSpec;
    use contracts::gear::Appearance;

    use super::*;
    use crate::ClubDrawing;

    fn seven_iron() -> (DrawnHead, f64) {
        let drawing = ClubDrawing::new(&ClubSpec::blank(ClubId::SevenIron), &Appearance::default());
        (drawing.drawn().unwrap().head, drawing.shaft.lie_deg)
    }

    fn placed(matrix: &[[f64; 4]; 4], p: V3) -> V3 {
        let row = |r: [f64; 4]| r[0] * p.x + r[1] * p.y + r[2] * p.z + r[3];
        V3::new(row(matrix[0]), row(matrix[1]), row(matrix[2]))
    }

    fn drawn_points(head: &DrawnHead) -> Vec<V3> {
        head.mesh
            .positions
            .iter()
            .map(|[x, y, z]| V3::new(f64::from(*x), f64::from(*y), f64::from(*z)))
            .collect()
    }

    fn box_of(points: &[V3]) -> ScanBox {
        let mut low = [f64::INFINITY; 3];
        let mut high = [f64::NEG_INFINITY; 3];
        for p in points {
            for (axis, value) in [p.x, p.y, p.z].into_iter().enumerate() {
                low[axis] = low[axis].min(value);
                high[axis] = high[axis].max(value);
            }
        }
        ScanBox { low, high }
    }

    /// The furthest any scan point lands from the drawn vertex it was made from, in millimetres.
    fn furthest(head: &DrawnHead, fit: &Fit, scan: &[V3]) -> f64 {
        let matrix = fit_matrix(&head.face, fit);
        drawn_points(head)
            .iter()
            .zip(scan)
            .map(|(drawn, p)| (placed(&matrix, *p) - *drawn).length())
            .fold(0.0, f64::max)
    }

    #[test]
    fn a_scan_of_the_drawn_head_in_metres_is_fitted_back_onto_the_drawn_head() {
        // The Simulator's fixture: the drawn 7 iron's head, `+y` up, in metres.
        let (head, _) = seven_iron();
        let scan: Vec<V3> = drawn_points(&head).iter().map(|p| *p * 0.001).collect();
        let fit = automatic_fit(&head, &box_of(&scan)).unwrap();
        assert!((fit.scale - 1000.0).abs() < 1e-9, "{}", fit.scale);
        assert!(furthest(&head, &fit, &scan) < 1e-6);
        let length = fit.rotation.iter().map(|v| v * v).sum::<f64>().sqrt();
        assert!((length - 1.0).abs() < 1e-12, "{length}");
    }

    #[test]
    fn a_scan_lying_heel_to_toe_along_its_depth_is_turned_a_quarter_and_any_unit_scales() {
        // The same head turned a quarter about up, so heel to toe runs along its `z`, in centimetres.
        let (head, _) = seven_iron();
        let quarter = quaternion(V3::Y, -std::f64::consts::FRAC_PI_2);
        let scan: Vec<V3> = drawn_points(&head)
            .iter()
            .map(|p| quarter.rotate(*p) * 0.1)
            .collect();
        let size = box_of(&scan);
        assert!(size.high[2] - size.low[2] > size.high[0] - size.low[0]);
        let fit = automatic_fit(&head, &size).unwrap();
        assert!((fit.scale - 10.0).abs() < 1e-9, "{}", fit.scale);
        let far = furthest(&head, &fit, &scan);
        assert!(far < 1e-6, "{far} {fit:?}");
    }

    #[test]
    fn a_box_with_no_size_or_no_number_is_not_fitted() {
        let (head, _) = seven_iron();
        for scan in [
            ScanBox {
                low: [0.0; 3],
                high: [0.07, 0.0, 0.03],
            },
            ScanBox {
                low: [0.0; 3],
                high: [f64::NAN, 0.05, 0.03],
            },
            ScanBox {
                low: [0.1, 0.0, 0.0],
                high: [0.0, 0.05, 0.03],
            },
        ] {
            assert_eq!(automatic_fit(&head, &scan), None, "{scan:?}");
        }
    }

    /// The drawn head's face centre and a point 10 mm out of the face, 30 mm toward the toe and
    /// 10 mm up it, and where a fit puts each after a nudge.
    fn moved(nudge: Nudge, amount: f64) -> (V3, V3, V3, V3) {
        let (head, lie) = seven_iron();
        let scan: Vec<V3> = drawn_points(&head).iter().map(|p| *p * 0.001).collect();
        let fit = automatic_fit(&head, &box_of(&scan)).unwrap();
        let after = nudged(&fit, &head.face, lie, nudge, amount).unwrap();
        let face = &head.face;
        let at = |fit: &Fit, p: V3| placed(&fit_matrix(face, fit), p * (1.0 / fit.scale));
        // The scan's own point that the first fit puts at `p`, since that fit is the drawn head.
        let points = [
            face.centre(),
            face.centre() + face.out() * 10.0,
            face.strike(30.0, 0.0),
            face.centre() + face.low_to_high() * 10.0,
        ];
        let [centre, out, toe, up] = points.map(|p| at(&after, p));
        (
            centre - face.centre(),
            out - centre,
            toe - centre,
            up - centre,
        )
    }

    #[test]
    fn each_turn_is_about_the_face_centre_and_turns_the_way_its_name_says() {
        let (_, out, _, _) = moved(Nudge::FaceAngle, 5.0);
        assert!(
            out.x < 0.0,
            "opening turns the face toward the toe: {out:?}"
        );
        let (_, out, _, _) = moved(Nudge::Loft, 5.0);
        let (_, square, _, _) = moved(Nudge::Loft, 0.0);
        assert!(
            out.y > square.y,
            "adding loft tilts the face up: {out:?} {square:?}"
        );
        let (_, _, toe, _) = moved(Nudge::Lie, 5.0);
        let (_, _, level, _) = moved(Nudge::Lie, 0.0);
        assert!(toe.y > level.y, "toe up lifts the toe: {toe:?} {level:?}");
        let (head, lie) = seven_iron();
        let scan: Vec<V3> = drawn_points(&head).iter().map(|p| *p * 0.001).collect();
        let fit = automatic_fit(&head, &box_of(&scan)).unwrap();
        for nudge in [Nudge::FaceAngle, Nudge::Loft, Nudge::Lie] {
            let (centre, ..) = moved(nudge, 7.0);
            assert!(
                centre.length() < 1e-9,
                "{nudge:?} moved the centre {centre:?}"
            );
            // The turn between the two fits, `after · fit⁻¹`, is the nudge's 7°.
            let after = nudged(&fit, &head.face, lie, nudge, 7.0).unwrap();
            let between = Quaternion::from_array(fit.rotation)
                .conjugate()
                .then(Quaternion::from_array(after.rotation));
            let angle = 2.0 * between.w.abs().min(1.0).acos();
            assert!(
                (angle.to_degrees() - 7.0).abs() < 1e-6,
                "{nudge:?}: {angle}"
            );
        }
    }

    #[test]
    fn the_slide_moves_the_scan_up_the_shafts_axis_by_its_millimetres() {
        let (_, lie) = seven_iron();
        let (centre, ..) = moved(Nudge::Slide, 4.0);
        let up = address_frame(lie).unwrap().direction(V3::Y);
        assert!((centre - up * 4.0).length() < 1e-9, "{centre:?}");
        assert!(
            centre.y > 0.0 && centre.x > 0.0,
            "up the shaft leans toward the heel"
        );
    }

    #[test]
    fn a_nudge_and_its_opposite_put_the_fit_back() {
        let (head, lie) = seven_iron();
        let scan: Vec<V3> = drawn_points(&head).iter().map(|p| *p * 0.001).collect();
        let fit = automatic_fit(&head, &box_of(&scan)).unwrap();
        for nudge in [Nudge::FaceAngle, Nudge::Loft, Nudge::Lie, Nudge::Slide] {
            let there = nudged(&fit, &head.face, lie, nudge, 90.0).unwrap();
            let back = nudged(&there, &head.face, lie, nudge, -90.0).unwrap();
            assert!(furthest(&head, &back, &scan) < 1e-6, "{nudge:?}");
            assert_ne!(there, fit, "{nudge:?} moved nothing");
        }
        assert_eq!(nudged(&fit, &head.face, lie, Nudge::Loft, f64::NAN), None);
    }
}
