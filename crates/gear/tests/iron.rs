//! Iron heads (the M45 plan's P14), measured off the mesh. Read off the face, the sole, the hosel
//! and an assembled shaft, never off the numbers the head was built from: the face normal's angle
//! to the shaft gives the loft within 0.1°, the sole line's angle to the shaft the lie within 0.1°,
//! the leading edge sits the offset behind the hosel's front within 0.2 mm, and the sole leaves the
//! ground at the bounce within 0.2°. Every head is a closed, sound solid inside C19's budget with
//! its shaft. [M45 P14]

mod common;

use common::{assert_sound, group_alone, group_points, group_triangles, groups_alone, rings, Axis};
use contracts::club_spec::ShaftMaterial;
use contracts::gear::HeadShape;
use gear::{
    read_gmesh, write_gmesh, Hosel, IronHead, IronShape, Mesh, MeshError, ShaftAssembly,
    CLUB_TRIANGLES, HEAD_TRIANGLES, HOSEL_BASE_DIAMETER_MM, V3,
};

const fn head(
    shape: IronShape,
    loft_deg: f64,
    lie_deg: f64,
    offset_mm: Option<f64>,
    bounce_deg: Option<f64>,
) -> IronHead {
    IronHead {
        shape,
        loft_deg,
        lie_deg,
        offset_mm,
        bounce_deg,
    }
}

/// A set's spread for one shape, with the edges of every range: a 2 iron's low loft, a 7 iron
/// drawn at the shape's typical offset and bounce, a gap wedge with no offset and no bounce, and
/// the extremes the ranges allow (the highest loft with onset and the most bounce, the flattest
/// and the most upright lie, the most offset).
fn set(shape: IronShape) -> Vec<(&'static str, IronHead)> {
    vec![
        ("2 iron", head(shape, 17.0, 59.5, Some(4.0), Some(1.0))),
        ("4 iron", head(shape, 21.0, 61.0, Some(3.5), Some(3.0))),
        ("7 iron, typical", head(shape, 34.0, 62.5, None, None)),
        (
            "pitching wedge",
            head(shape, 46.0, 64.0, Some(2.0), Some(8.0)),
        ),
        (
            "gap wedge, flat sole",
            head(shape, 50.0, 64.0, Some(0.0), Some(0.0)),
        ),
        (
            "highest loft, onset",
            head(shape, 65.0, 66.0, Some(-10.0), Some(20.0)),
        ),
        (
            "flattest lie",
            head(shape, 30.0, 40.0, Some(15.0), Some(5.0)),
        ),
        (
            "most upright lie",
            head(shape, 25.0, 80.0, Some(6.0), Some(2.0)),
        ),
    ]
}

fn every_head() -> Vec<(String, IronHead)> {
    IronShape::ALL
        .iter()
        .flat_map(|&shape| {
            set(shape)
                .into_iter()
                .map(move |(name, head)| (format!("{shape:?} {name}"), head))
        })
        .collect()
}

const SEVEN_IRON: IronHead = head(IronShape::Cavity, 34.0, 62.5, Some(4.0), Some(5.0));

/// The tolerance the closed checks weld positions under, as the other shapes' tests have it.
const WELD_MM: f32 = 1e-3;

/// The ground's own tolerance: a point this close to `y = 0` rests on it.
const GROUND_MM: f64 = 1e-3;

/// The shaft that fits a head: its lie and its hosel, a 7 iron's length.
fn shaft(head: &IronHead) -> Mesh {
    ShaftAssembly {
        length_in: 37.0,
        lie_deg: head.lie_deg,
        material: Some(ShaftMaterial::Steel),
        hosel: head.hosel(),
    }
    .mesh()
    .unwrap()
}

/// What the pins read off one head and the shaft that fits it.
struct Measured {
    mesh: Mesh,
    /// The face's normal: the sum of its triangles' areas times their normals, made unit.
    normal: V3,
    /// The shaft's axis, fitted to the assembled shaft's own points.
    shaft: Axis,
    /// The sole line: the direction of the points the sole rests on the ground with.
    sole: V3,
    /// Along the ground, square to the sole line, toward the face: the target line.
    target: V3,
}

impl Measured {
    fn of(head: &IronHead) -> Measured {
        let mesh = head.mesh().unwrap();
        let normal = group_triangles(&mesh, IronHead::FACE)
            .iter()
            .fold(V3::ZERO, |sum, [a, b, c]| sum + (*b - *a).cross(*c - *a))
            .normalized()
            .unwrap();
        let shaft = Axis::principal(&group_points(&shaft(head), ShaftAssembly::SHAFT));
        let ground = ground(&mesh);
        assert!(
            ground.len() > 4,
            "{} points rest on the ground",
            ground.len()
        );
        let sole = Axis::principal(&ground).direction;
        let flat = V3::new(normal.x, 0.0, normal.z);
        let target = (flat - sole * flat.dot(sole)).normalized().unwrap();
        Measured {
            mesh,
            normal,
            shaft,
            sole,
            target,
        }
    }

    /// The face's angle to the shaft in the plane square to the leading edge: 90° less the
    /// angle between the face's normal and the shaft's axis seen along the sole line.
    fn loft_deg(&self) -> f64 {
        let d = self.shaft.direction;
        let seen = (d - self.sole * d.dot(self.sole)).normalized().unwrap();
        90.0 - self.normal.dot(seen).acos().to_degrees()
    }

    /// The angle between the sole line and the shaft's axis.
    fn lie_deg(&self) -> f64 {
        self.sole
            .dot(self.shaft.direction)
            .abs()
            .acos()
            .to_degrees()
    }

    /// How far, along the target line, the hosel's most forward point is ahead of the face's.
    fn offset_mm(&self) -> f64 {
        let ahead = |name: &str| {
            group_points(&self.mesh, name)
                .iter()
                .map(|p| p.dot(self.target))
                .fold(f64::MIN, f64::max)
        };
        ahead(IronHead::HOSEL) - ahead(IronHead::FACE)
    }

    /// The angle above the ground of the line from the sole's lowest points to the leading edge,
    /// the face's most forward points, seen along the sole line.
    fn bounce_deg(&self) -> f64 {
        let face = group_points(&self.mesh, IronHead::FACE);
        let front = face
            .iter()
            .map(|p| p.dot(self.target))
            .fold(f64::MIN, f64::max);
        let leading: Vec<V3> = face
            .into_iter()
            .filter(|p| p.dot(self.target) > front - 1e-3)
            .collect();
        let (edge, rest) = (mean(&leading), mean(&ground(&self.mesh)));
        (edge.y - rest.y)
            .atan2((edge - rest).dot(self.target))
            .to_degrees()
    }
}

/// The body's points resting on the ground: the line the sole rests on, and the leading edge too
/// where a sole has no bounce.
fn ground(mesh: &Mesh) -> Vec<V3> {
    group_points(mesh, IronHead::BODY)
        .into_iter()
        .filter(|p| p.y <= GROUND_MM)
        .collect()
}

fn mean(points: &[V3]) -> V3 {
    points.iter().fold(V3::ZERO, |sum, &p| sum + p) * (1.0 / points.len() as f64)
}

fn spec_offset(head: &IronHead) -> f64 {
    head.offset_mm
        .unwrap_or_else(|| head.shape.typical_offset_mm())
}

fn spec_bounce(head: &IronHead) -> f64 {
    head.bounce_deg
        .unwrap_or_else(|| head.shape.typical_bounce_deg())
}

#[test]
fn the_face_normals_angle_to_the_shaft_gives_the_loft() {
    for (name, head) in every_head() {
        let loft = Measured::of(&head).loft_deg();
        assert!(
            (loft - head.loft_deg).abs() <= 0.1,
            "{name}: the face is {loft}° to the shaft, for a {}° loft",
            head.loft_deg
        );
        // Not a wide tolerance in use: the face is one plane, exact to f32.
        assert!((loft - head.loft_deg).abs() < 1e-3, "{name}: {loft}");
    }
}

#[test]
fn the_sole_lines_angle_to_the_shaft_is_the_lie() {
    for (name, head) in every_head() {
        let lie = Measured::of(&head).lie_deg();
        assert!(
            (lie - head.lie_deg).abs() <= 0.1,
            "{name}: the sole line is {lie}° to the shaft, for a {}° lie",
            head.lie_deg
        );
        assert!((lie - head.lie_deg).abs() < 1e-3, "{name}: {lie}");
    }
}

#[test]
fn the_leading_edge_sits_the_offset_behind_the_hosels_front() {
    for (name, head) in every_head() {
        let offset = Measured::of(&head).offset_mm();
        let spec = spec_offset(&head);
        assert!(
            (offset - spec).abs() <= 0.2,
            "{name}: the leading edge is {offset} mm behind the hosel, for a {spec} mm offset"
        );
        assert!((offset - spec).abs() < 1e-3, "{name}: {offset}");
    }
}

#[test]
fn the_sole_leaves_the_ground_at_the_bounce() {
    for (name, head) in every_head() {
        let bounce = Measured::of(&head).bounce_deg();
        let spec = spec_bounce(&head);
        assert!(
            (bounce - spec).abs() <= 0.2,
            "{name}: the sole's front rises {bounce}° to the leading edge, for {spec}° of bounce"
        );
        assert!((bounce - spec).abs() < 1e-2, "{name}: {bounce}");
    }
}

#[test]
fn an_unknown_offset_and_bounce_are_drawn_at_the_shapes_typical_figures() {
    for shape in IronShape::ALL {
        let unknown = head(shape, 34.0, 62.5, None, None);
        let typical = head(
            shape,
            34.0,
            62.5,
            Some(shape.typical_offset_mm()),
            Some(shape.typical_bounce_deg()),
        );
        assert_eq!(
            unknown.mesh().unwrap(),
            typical.mesh().unwrap(),
            "{shape:?}"
        );
        assert_eq!(unknown.drawn_offset_mm(), shape.typical_offset_mm());
        assert_eq!(unknown.drawn_bounce_deg(), shape.typical_bounce_deg());
        // Drawn alike, keyed apart: the inputs differ, and the cache keys what it was given.
        assert_ne!(
            unknown.content_hash().unwrap(),
            typical.content_hash().unwrap()
        );
    }
}

#[test]
fn the_face_is_one_plane_square_to_the_target_and_the_toe_rounds_to_a_point_on_it() {
    for (name, head) in every_head() {
        let m = Measured::of(&head);
        // Square: the face's normal has nothing along the sole line, and the sole line runs along
        // the ground heel to toe.
        assert!(m.normal.dot(m.sole).abs() < 1e-6, "{name}: {:?}", m.normal);
        assert!(m.sole.y.abs() < 1e-6 && m.sole.z.abs() < 1e-6, "{name}");
        let face = group_points(&m.mesh, IronHead::FACE);
        let origin = face[0];
        for p in &face {
            let off = (*p - origin).dot(m.normal);
            assert!(
                off.abs() < 1e-3,
                "{name}: a face point {off} mm off its plane"
            );
        }
        // The toe's tip is the face's most toeward point, and the body has none beyond it: the
        // toe closes on the face.
        let toeward = |points: &[V3]| points.iter().map(|p| p.x).fold(f64::MAX, f64::min);
        let body = group_points(&m.mesh, IronHead::BODY);
        assert!((toeward(&face) - toeward(&body)).abs() < 1e-3, "{name}");
        // And the toe faces the golfer's left: `-x` for a right-handed club.
        assert!(toeward(&face) < -50.0, "{name}: {}", toeward(&face));
    }
}

#[test]
fn the_sole_rests_on_the_ground_and_nothing_is_below_it() {
    for (name, head) in every_head() {
        let m = Measured::of(&head);
        let lowest = m
            .mesh
            .positions
            .iter()
            .map(|p| p[1])
            .fold(f32::MAX, f32::min);
        assert!(
            lowest.abs() < 1e-6,
            "{name}: the lowest point is at {lowest}"
        );
        // The line it rests on runs most of the face's length, heel to toe.
        let ground = ground(&m.mesh);
        let run = ground.iter().map(|p| p.x).fold(f64::MIN, f64::max)
            - ground.iter().map(|p| p.x).fold(f64::MAX, f64::min);
        assert!(run > 40.0, "{name}: the sole rests on {run} mm");
    }
}

#[test]
fn the_hosel_is_on_the_shafts_axis_and_its_top_takes_the_ferrule() {
    for (name, head) in every_head() {
        let mesh = head.mesh().unwrap();
        let m = Measured::of(&head);
        let hosel = Axis::principal(&group_points(&mesh, IronHead::HOSEL));
        assert!(
            (hosel.direction - m.shaft.direction).length() < 1e-4,
            "{name}: the hosel's axis {:?}, the shaft's {:?}",
            hosel.direction,
            m.shaft.direction
        );
        assert!(
            (hosel.ground_point() - m.shaft.ground_point()).length() < 0.01,
            "{name}"
        );
        // Its top ring is where the ferrule's foot sits, at the foot's diameter.
        let fit: Hosel = head.hosel();
        let rings = rings(&group_points(&mesh, IronHead::HOSEL), &hosel, 0.05);
        let top = rings.iter().rfind(|r| r.most > 1.0).unwrap();
        assert!((top.along - fit.top_mm).abs() < 0.01, "{name}: {top:?}");
        assert!(
            (top.most - fit.outer_diameter_mm / 2.0).abs() < 0.01,
            "{name}: {top:?}"
        );
        // Its widest ring is what offset is measured from.
        let widest = rings.iter().map(|r| r.most).fold(0.0, f64::max);
        assert!(
            (widest - HOSEL_BASE_DIAMETER_MM / 2.0).abs() < 0.01,
            "{name}: {widest}"
        );
        // And it holds the shaft's tip: the tip's ring is inside the hosel, below its top.
        let shaft = shaft(&head);
        let tip = rings_of(&shaft, ShaftAssembly::SHAFT, &hosel)[0];
        assert!(
            tip.along > rings[1].along && tip.along < fit.top_mm,
            "{name}: {tip:?}"
        );
    }
}

fn rings_of(mesh: &Mesh, group: &str, axis: &Axis) -> Vec<common::Ring> {
    rings(&group_points(mesh, group), axis, 0.05)
}

#[test]
fn every_head_is_a_closed_sound_solid() {
    for (name, head) in every_head() {
        let mesh = head.mesh().unwrap();
        assert_sound(&mesh);
        // The face, its grooves (P15) and the body close each other; the hosel is its own solid,
        // and so is each plate set into the back (P15).
        let blade = groups_alone(&mesh, &[IronHead::FACE, IronHead::BODY, IronHead::GROOVES]);
        assert!(blade.is_closed(WELD_MM), "{name}: the blade is open");
        assert!(blade.volume() > 0.0, "{name}: {}", blade.volume());
        let hosel = group_alone(&mesh, IronHead::HOSEL);
        assert!(hosel.is_closed(WELD_MM), "{name}: the hosel is open");
        assert!(hosel.volume() > 0.0, "{name}");
        for plate in [
            [IronHead::BADGE, IronHead::BADGE_LETTERING],
            [IronHead::TOE_PLATE, IronHead::TOE_LETTERING],
        ] {
            if mesh.group(plate[0]).is_some() {
                let solid = groups_alone(&mesh, &plate);
                assert!(solid.is_closed(WELD_MM), "{name}: {plate:?} is open");
                assert!(solid.volume() > 0.0, "{name}: {plate:?}");
            }
        }
        // None alone is closed: the face is a skin over the body's opening, with the grooves cut
        // through it.
        for group in [IronHead::FACE, IronHead::BODY, IronHead::GROOVES] {
            assert!(!group_alone(&mesh, group).is_closed(WELD_MM), "{group}");
        }
    }
}

#[test]
fn a_head_and_its_shaft_stay_inside_c19s_budget_for_a_club() {
    for (name, head) in every_head() {
        let count = head.mesh().unwrap().triangle_count();
        assert!(count <= HEAD_TRIANGLES, "{name}: {count} triangles");
        let club = count + shaft(&head).triangle_count();
        assert!(
            club <= CLUB_TRIANGLES,
            "{name}: {club} triangles with its shaft"
        );
    }
}

#[test]
fn the_shapes_grow_from_blade_to_game_improvement_measured_off_the_face() {
    // The same 7 iron in each shape: each larger head's face is longer heel to toe and taller
    // up its slope.
    let sizes: Vec<(f64, f64)> = IronShape::ALL
        .iter()
        .map(|&shape| {
            let m = Measured::of(&IronHead {
                shape,
                ..SEVEN_IRON
            });
            let face = group_points(&m.mesh, IronHead::FACE);
            let up = m.normal.cross(m.sole).normalized().unwrap();
            let extent = |along: V3| {
                let values: Vec<f64> = face.iter().map(|p| p.dot(along)).collect();
                values.iter().fold(f64::MIN, |a, &b| a.max(b))
                    - values.iter().fold(f64::MAX, |a, &b| a.min(b))
            };
            (extent(m.sole), extent(up))
        })
        .collect();
    for (pair, shapes) in sizes.windows(2).zip(IronShape::ALL.windows(2)) {
        assert!(pair[1].0 > pair[0].0, "{shapes:?}: lengths {pair:?}");
        assert!(pair[1].1 > pair[0].1, "{shapes:?}: heights {pair:?}");
    }
    // A 7 iron's face, about three inches long and two high in every shape.
    for (length, height) in sizes {
        assert!((65.0..90.0).contains(&length), "{length}");
        assert!((40.0..60.0).contains(&height), "{height}");
    }
}

#[test]
fn the_groups_are_named_and_the_face_has_a_material_of_its_own() {
    let mesh = SEVEN_IRON.mesh().unwrap();
    let named: Vec<(&str, &str)> = mesh
        .groups
        .iter()
        .map(|g| (g.name.as_str(), g.material.as_str()))
        .collect();
    // P14's three, then P15's detail: the grooves, and each plate's rim and lettered face.
    assert_eq!(
        named,
        [
            ("face", "face"),
            ("body", "head"),
            ("hosel", "head"),
            ("grooves", "groove"),
            ("badge", "badge"),
            ("badge-lettering", "badge"),
            ("toe-plate", "head"),
            ("toe-lettering", "head"),
        ]
    );
}

#[test]
fn a_head_round_trips_through_a_gmesh_file() {
    let mesh = SEVEN_IRON.mesh().unwrap();
    assert_eq!(read_gmesh(&write_gmesh(&mesh).unwrap()).unwrap(), mesh);
}

#[test]
fn the_cache_key_moves_with_every_input() {
    let key = |h: &IronHead| h.content_hash().unwrap();
    let base = key(&SEVEN_IRON);
    assert_eq!(base, key(&{ SEVEN_IRON }));
    let changed = [
        IronHead {
            shape: IronShape::Blade,
            ..SEVEN_IRON
        },
        IronHead {
            loft_deg: 34.5,
            ..SEVEN_IRON
        },
        IronHead {
            lie_deg: 63.0,
            ..SEVEN_IRON
        },
        IronHead {
            offset_mm: Some(4.5),
            ..SEVEN_IRON
        },
        IronHead {
            offset_mm: None,
            ..SEVEN_IRON
        },
        IronHead {
            bounce_deg: Some(5.5),
            ..SEVEN_IRON
        },
        IronHead {
            bounce_deg: None,
            ..SEVEN_IRON
        },
    ];
    for (i, other) in changed.iter().enumerate() {
        assert_ne!(key(other), base, "change {i} kept the key");
        for later in &changed[i + 1..] {
            assert_ne!(key(other), key(later));
        }
    }
    // A head and a shaft built from the same numbers are two parts and two keys.
    assert_ne!(
        base,
        gear::content_hash(ShaftAssembly::PART, &SEVEN_IRON).unwrap()
    );
}

#[test]
fn a_head_that_cannot_be_drawn_is_refused() {
    let refused = |head: IronHead, why: &str| match head.mesh() {
        Err(MeshError::Input(message)) => {
            assert!(message.contains(why), "{message:?} does not say {why:?}")
        }
        other => panic!("{why}: {other:?}"),
    };
    for loft in [4.9, 65.1, f64::NAN, f64::INFINITY] {
        refused(
            IronHead {
                loft_deg: loft,
                ..SEVEN_IRON
            },
            "a loft of",
        );
    }
    for lie in [39.9, 80.1, f64::NAN] {
        refused(
            IronHead {
                lie_deg: lie,
                ..SEVEN_IRON
            },
            "a lie of",
        );
    }
    for offset in [-10.1, 15.1, f64::NAN] {
        refused(
            IronHead {
                offset_mm: Some(offset),
                ..SEVEN_IRON
            },
            "an offset of",
        );
    }
    for bounce in [-0.1, 20.1, f64::NEG_INFINITY] {
        refused(
            IronHead {
                bounce_deg: Some(bounce),
                ..SEVEN_IRON
            },
            "a bounce of",
        );
    }
}

#[test]
fn an_iron_shape_is_the_findings_head_shape_by_its_wire_name() {
    let iron = [
        HeadShape::Blade,
        HeadShape::PlayersCavity,
        HeadShape::Cavity,
        HeadShape::GameImprovement,
    ];
    for shape in IronShape::ALL {
        assert_eq!(IronShape::from_head_shape(shape.head_shape()), Some(shape));
        assert_eq!(
            serde_json::to_string(&shape).unwrap(),
            serde_json::to_string(&shape.head_shape()).unwrap()
        );
        assert!(iron.contains(&shape.head_shape()));
    }
    for other in [
        HeadShape::Driver,
        HeadShape::Fairway,
        HeadShape::Hybrid,
        HeadShape::Wedge,
        HeadShape::BladePutter,
        HeadShape::MalletPutter,
    ] {
        assert_eq!(IronShape::from_head_shape(other), None, "{other:?}");
    }
}
