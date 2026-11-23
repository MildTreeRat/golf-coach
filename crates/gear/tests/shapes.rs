//! The helpers every shape is built from (the M45 plan's P12): each makes a closed solid of the
//! volume geometry says, with unit normals pointing out, no number that is not finite, creases
//! where the outline names them, and refusals for what cannot make a surface. [M45 P12]

use std::f64::consts::{PI, TAU};

use gear::{
    extrude, lathe, loft, sweep, triangulate, Mesh, MeshError, Outline, Surface, Transform, P2, V3,
};

/// The tolerance the closed checks weld positions under: well above an `f32` step at a club's
/// size (about 0.0001 mm) and far below any feature a shape draws.
const WELD_MM: f32 = 1e-3;

fn mesh_of(surface: &Surface) -> Mesh {
    let mut mesh = Mesh::new();
    mesh.push("part", "steel", surface).unwrap();
    mesh
}

fn face_normal(mesh: &Mesh, t: &[u32]) -> [f64; 3] {
    let p = |i: u32| mesh.positions[i as usize].map(f64::from);
    let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
    let (u, v) = (
        [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
        [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
    );
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}

/// What every mesh a helper makes must be: valid, finite, unit normals, UVs in the unit square,
/// and each vertex normal on the same side as every triangle it is a corner of (pointing out, as
/// the winding does).
fn assert_sound(mesh: &Mesh) {
    mesh.validate().unwrap();
    for (i, n) in mesh.normals.iter().enumerate() {
        let length = n.iter().map(|c| c * c).sum::<f32>().sqrt();
        assert!(
            (length - 1.0).abs() < 1e-5,
            "normal {i} has length {length}"
        );
    }
    assert!(mesh.positions.iter().flatten().all(|c| c.is_finite()));
    assert!(mesh.uvs.iter().flatten().all(|c| (0.0..=1.0).contains(c)));
    for t in mesh.indices.chunks_exact(3) {
        let face = face_normal(mesh, t);
        for &i in t {
            let n = mesh.normals[i as usize].map(f64::from);
            let along = n[0] * face[0] + n[1] * face[1] + n[2] * face[2];
            assert!(
                along > 0.0,
                "vertex {i}'s normal faces away from its triangle {t:?}"
            );
        }
    }
}

fn close(actual: f64, expected: f64, relative: f64) {
    assert!(
        ((actual - expected) / expected).abs() <= relative,
        "{actual} is not within {relative} of {expected}"
    );
}

/// A capped cylinder's profile: out along the bottom, up the side, in across the top, sharp at
/// both rims.
fn cylinder_profile(radius: f64, height: f64) -> Outline {
    Outline::sharp(
        vec![
            P2::new(0.0, 0.0),
            P2::new(radius, 0.0),
            P2::new(radius, height),
            P2::new(0.0, height),
        ],
        false,
    )
}

/// The area of a regular `n`-gon inscribed in a circle of `radius`.
fn polygon_area(radius: f64, n: usize) -> f64 {
    0.5 * n as f64 * radius * radius * (TAU / n as f64).sin()
}

fn ring(radius: f64, n: usize) -> Vec<P2> {
    (0..n)
        .map(|k| {
            let a = TAU * k as f64 / n as f64;
            P2::new(radius * a.cos(), radius * a.sin())
        })
        .collect()
}

fn square(side: f64) -> Vec<P2> {
    vec![
        P2::new(0.0, 0.0),
        P2::new(side, 0.0),
        P2::new(side, side),
        P2::new(0.0, side),
    ]
}

#[test]
fn a_lathed_cylinder_is_closed_and_holds_its_volume() {
    // A shaft's size: 4.5 mm in radius, 900 mm long.
    let mesh = mesh_of(&lathe(&cylinder_profile(4.5, 900.0), 32).unwrap());
    assert_sound(&mesh);
    assert!(mesh.is_closed(WELD_MM));
    close(mesh.volume(), polygon_area(4.5, 32) * 900.0, 1e-5);
    // Sharp at the rims: every normal is the side's (level) or a cap's (straight up or down).
    for n in &mesh.normals {
        assert!(
            n[1].abs() < 1e-6 || (n[1].abs() - 1.0).abs() < 1e-6,
            "{n:?}"
        );
    }
    // A pole is one copy per segment (each its own UV, all one normal), each rim is doubled for
    // its crease, and each ring has a 33rd copy at the seam for its UV: 32 + 33 + 33 + 33 + 33 + 32.
    assert_eq!(mesh.vertex_count(), 196);
    assert_eq!(mesh.triangle_count(), 4 * 32);
}

#[test]
fn the_closed_check_sees_a_hole_and_a_flipped_triangle() {
    let open = lathe(
        &Outline::smooth(vec![P2::new(4.5, 0.0), P2::new(4.5, 900.0)], false),
        32,
    )
    .unwrap();
    assert!(!mesh_of(&open).is_closed(WELD_MM));
    let mut flipped = mesh_of(&lathe(&cylinder_profile(4.5, 900.0), 32).unwrap());
    flipped.indices.swap(4, 5);
    assert!(!flipped.is_closed(WELD_MM));
    // And a tolerance that is not a distance welds nothing, so nothing is closed under it.
    assert!(!mesh_of(&lathe(&cylinder_profile(4.5, 900.0), 32).unwrap()).is_closed(0.0));
}

#[test]
fn a_lathed_sphere_meets_at_its_poles_with_normals_along_its_radius() {
    // A ball's size, 42.67 mm across. The poles are written as exactly 0, because `sin(π)` is not.
    let radius = 21.335;
    let steps = 24;
    let profile: Vec<P2> = (0..=steps)
        .map(|k| {
            let a = PI * f64::from(k) / f64::from(steps);
            let x = if k == 0 || k == steps {
                0.0
            } else {
                radius * a.sin()
            };
            P2::new(x, -radius * a.cos())
        })
        .collect();
    let mesh = mesh_of(&lathe(&Outline::smooth(profile, false), 48).unwrap());
    assert_sound(&mesh);
    assert!(mesh.is_closed(WELD_MM));
    close(mesh.volume(), 4.0 / 3.0 * PI * radius.powi(3), 0.02);
    for (p, n) in mesh.positions.iter().zip(&mesh.normals) {
        let r = p.iter().map(|c| c * c).sum::<f32>().sqrt();
        let along: f32 = (0..3).map(|k| p[k] / r * n[k]).sum();
        assert!(
            along > (3.0f32).to_radians().cos(),
            "{p:?} has normal {n:?}"
        );
    }
    // Each pole is one copy per segment, every copy facing straight out along the axis, because
    // the grid gives a pole's copies one normal; and nothing else faces that way.
    for top in [-1.0f32, 1.0] {
        let at_pole: Vec<&[f32; 3]> = mesh
            .positions
            .iter()
            .zip(&mesh.normals)
            .filter(|(p, _)| p[0] == 0.0 && p[2] == 0.0 && p[1].signum() == top)
            .map(|(_, n)| n)
            .collect();
        assert_eq!(at_pole.len(), 48);
        // One normal for every copy, bit for bit, and along the axis to within the fan's rounding.
        assert!(at_pole.iter().all(|n| n == &at_pole[0]), "{at_pole:?}");
        let n = at_pole[0];
        assert!(
            n[0].abs() < 1e-6 && (n[1] - top).abs() < 1e-6 && n[2].abs() < 1e-6,
            "{n:?}"
        );
    }
    let facing_the_axis = mesh.normals.iter().filter(|n| n[1].abs() > 0.999).count();
    assert_eq!(facing_the_axis, 2 * 48);
}

#[test]
fn a_square_extruded_is_a_closed_box_with_flat_faces() {
    let mesh = mesh_of(&extrude(&Outline::sharp(square(10.0), true), 5.0, true).unwrap());
    assert_sound(&mesh);
    assert!(mesh.is_closed(WELD_MM));
    close(mesh.volume(), 500.0, 1e-6);
    assert_eq!(mesh.triangle_count(), 12);
    // Four sides of four vertices and two caps of four, none shared across a crease.
    assert_eq!(mesh.vertex_count(), 24);
    for n in &mesh.normals {
        assert_eq!(n.iter().filter(|c| c.abs() == 1.0).count(), 1, "{n:?}");
    }
    // Nothing repeats exactly, so welding keeps every vertex.
    assert_eq!(mesh.weld().vertex_count(), 24);
}

#[test]
fn a_clockwise_outline_cannot_be_capped() {
    let mut clockwise = square(10.0);
    clockwise.reverse();
    let refused = extrude(&Outline::sharp(clockwise, true), 5.0, true);
    assert!(matches!(refused, Err(MeshError::Input(_))), "{refused:?}");
}

#[test]
fn a_loft_between_two_squares_is_a_closed_frustum() {
    let centred = |side: f64| {
        Outline::sharp(
            square(side)
                .into_iter()
                .map(|p| P2::new(p.x - side / 2.0, p.y - side / 2.0))
                .collect(),
            true,
        )
    };
    let mesh = mesh_of(
        &loft(
            &[
                (centred(10.0), Transform::IDENTITY),
                (centred(4.0), Transform::translation(V3::new(0.0, 0.0, 6.0))),
            ],
            true,
        )
        .unwrap(),
    );
    assert_sound(&mesh);
    assert!(mesh.is_closed(WELD_MM));
    // A frustum: h/3 × (A1 + A2 + √(A1 A2)).
    close(mesh.volume(), 2.0 * (100.0 + 16.0 + 40.0), 1e-6);
}

#[test]
fn a_sweep_along_a_bend_is_closed_and_does_not_twist() {
    // A square section round a quarter circle of 50 mm in the x-y plane, its top facing +z: a
    // rotation-minimising frame keeps it facing +z all the way, where a frame that twisted would
    // tilt it.
    let centred: Vec<P2> = square(4.0)
        .into_iter()
        .map(|p| P2::new(p.x - 2.0, p.y - 2.0))
        .collect();
    let steps = 32;
    let path: Vec<V3> = (0..=steps)
        .map(|k| {
            let a = PI / 2.0 * f64::from(k) / f64::from(steps);
            V3::new(50.0 * a.sin(), 50.0 - 50.0 * a.cos(), 0.0)
        })
        .collect();
    let scales = vec![1.0; path.len()];
    let surface = sweep(&Outline::sharp(centred, true), &path, &scales, V3::Z, true).unwrap();
    let mesh = mesh_of(&surface);
    assert_sound(&mesh);
    assert!(mesh.is_closed(WELD_MM));
    // Pappus: the section's area times the length its centre runs, near enough on 32 chords.
    close(mesh.volume(), 16.0 * 50.0 * PI / 2.0, 1e-3);
    let facing_up = mesh
        .normals
        .iter()
        .filter(|n| (n[2] - 1.0).abs() < 1e-6)
        .count();
    // The top side's two vertices at each of the 33 path points (the end caps face along the path).
    assert_eq!(facing_up, 2 * path.len());
}

#[test]
fn a_sweep_tapered_to_a_point_closes_that_end_with_no_cap() {
    let path = [V3::ZERO, V3::new(0.0, 0.0, 30.0)];
    let mesh = mesh_of(
        &sweep(
            &Outline::smooth(ring(6.0, 24), true),
            &path,
            &[1.0, 0.0],
            V3::Y,
            true,
        )
        .unwrap(),
    );
    assert_sound(&mesh);
    assert!(mesh.is_closed(WELD_MM));
    close(mesh.volume(), polygon_area(6.0, 24) * 30.0 / 3.0, 1e-6);
}

#[test]
fn a_ring_creased_once_keeps_two_normals_where_a_smooth_one_keeps_one() {
    // The grid smooths by its own topology, not by position: the two copies of a smooth ring's
    // seam share a normal, while a ring creased at that point keeps two although the copies sit in
    // the same place.
    let points = ring(10.0, 16);
    let seam = [10.0f32, 0.0];
    let normals_at_seam = |outline: Outline| {
        let mesh = mesh_of(&extrude(&outline, 5.0, false).unwrap());
        assert_sound(&mesh);
        let mut found: Vec<[f32; 3]> = mesh
            .positions
            .iter()
            .zip(&mesh.normals)
            .filter(|(p, _)| p[0] == seam[0] && p[1] == seam[1] && p[2] == 0.0)
            .map(|(_, n)| *n)
            .collect();
        found.dedup();
        found
    };
    let smooth = normals_at_seam(Outline::smooth(points.clone(), true));
    assert_eq!(smooth.len(), 1, "{smooth:?}");
    assert!((smooth[0][0] - 1.0).abs() < 1e-6);
    let creased = normals_at_seam(Outline::with_creases(points, true, vec![0]).unwrap());
    assert_eq!(creased.len(), 2, "{creased:?}");
}

#[test]
fn creases_are_found_where_the_outline_turns() {
    // A square drawn densely, four points to a side: its corners are its only turns over 30°.
    let mut dense = Vec::new();
    for corner in square(8.0)
        .windows(2)
        .chain([[P2::new(0.0, 8.0), P2::new(0.0, 0.0)].as_slice()])
    {
        for k in 0..4 {
            let t = f64::from(k) / 4.0;
            dense.push(P2::new(
                corner[0].x + t * (corner[1].x - corner[0].x),
                corner[0].y + t * (corner[1].y - corner[0].y),
            ));
        }
    }
    let outline = Outline::creased_over(dense.clone(), true, 30.0);
    assert_eq!(outline.creases(), [0, 4, 8, 12]);
    let mesh = mesh_of(&extrude(&outline, 3.0, true).unwrap());
    assert_sound(&mesh);
    assert!(mesh.is_closed(WELD_MM));
    close(mesh.volume(), 64.0 * 3.0, 1e-6);
    // An open outline's ends are never creases, and an index past the end is refused.
    assert_eq!(
        Outline::creased_over(dense.clone(), false, 30.0).creases(),
        [4, 8, 12]
    );
    assert!(Outline::with_creases(dense.clone(), false, vec![0]).is_err());
    assert!(Outline::with_creases(dense, true, vec![16]).is_err());
}

#[test]
fn triangulate_fills_a_concave_polygon_counter_clockwise() {
    // An L, and a rectangle with a point midway along each long side.
    for (polygon, area) in [
        (
            vec![
                P2::new(0.0, 0.0),
                P2::new(4.0, 0.0),
                P2::new(4.0, 1.0),
                P2::new(1.0, 1.0),
                P2::new(1.0, 3.0),
                P2::new(0.0, 3.0),
            ],
            6.0,
        ),
        (
            vec![
                P2::new(0.0, 0.0),
                P2::new(1.0, 0.0),
                P2::new(2.0, 0.0),
                P2::new(2.0, 1.0),
                P2::new(1.0, 1.0),
                P2::new(0.0, 1.0),
            ],
            2.0,
        ),
    ] {
        let triangles = triangulate(&polygon).unwrap();
        assert_eq!(triangles.len(), polygon.len() - 2);
        let mut total = 0.0;
        for [a, b, c] in triangles {
            let (pa, pb, pc) = (polygon[a], polygon[b], polygon[c]);
            let twice = (pb.x - pa.x) * (pc.y - pa.y) - (pb.y - pa.y) * (pc.x - pa.x);
            assert!(twice > 0.0, "a triangle winds clockwise");
            total += twice / 2.0;
        }
        close(total, area, 1e-12);
    }
    let mut clockwise = square(1.0);
    clockwise.reverse();
    assert!(triangulate(&clockwise).is_err());
    let bow_tie = [
        P2::new(0.0, 0.0),
        P2::new(2.0, 2.0),
        P2::new(2.0, 0.0),
        P2::new(0.0, 2.0),
    ];
    assert!(triangulate(&bow_tie).is_err());
    assert!(triangulate(&square(1.0)[..2]).is_err());
}

#[test]
fn weld_keeps_each_exactly_repeated_vertex_once() {
    let cone = lathe(
        &Outline::smooth(vec![P2::new(0.0, 0.0), P2::new(5.0, 5.0)], false),
        12,
    )
    .unwrap();
    let doubled = mesh_of(&Surface::join([cone.clone(), cone.clone()]));
    let welded = doubled.weld();
    welded.validate().unwrap();
    assert_eq!(welded.vertex_count(), cone.positions().len());
    assert_eq!(welded.triangle_count(), doubled.triangle_count());
    for (a, b) in doubled.indices.iter().zip(&welded.indices) {
        assert_eq!(
            doubled.positions[*a as usize],
            welded.positions[*b as usize]
        );
    }
    // A closed shape stays closed: its seams differ in UV or normal, so welding merges none of them.
    let cylinder = mesh_of(&lathe(&cylinder_profile(4.5, 900.0), 32).unwrap());
    assert_eq!(cylinder.weld(), cylinder);
}

#[test]
fn a_surface_moves_and_turns_rigidly_and_reverses_inside_out() {
    let quarter = Transform::rotation(V3::Z, PI / 2.0).unwrap();
    let turned = quarter.point(V3::X);
    assert!((turned - V3::Y).length() < 1e-12, "{turned:?}");
    let placed = quarter.then(Transform::translation(V3::new(100.0, -40.0, 7.0)));
    let cylinder = lathe(&cylinder_profile(4.5, 900.0), 32).unwrap();
    let moved = mesh_of(&cylinder.transformed(&placed));
    assert_sound(&moved);
    assert!(moved.is_closed(WELD_MM));
    close(moved.volume(), mesh_of(&cylinder).volume(), 1e-6);
    let inside_out = mesh_of(&cylinder.reversed());
    inside_out.validate().unwrap();
    assert!(inside_out.is_closed(WELD_MM));
    close(-inside_out.volume(), mesh_of(&cylinder).volume(), 1e-12);
    // A frame must be square and right-handed.
    assert!(Transform::frame(V3::X, V3::Y, V3::Z, V3::ZERO).is_some());
    assert!(Transform::frame(V3::Y, V3::X, V3::Z, V3::ZERO).is_none());
    assert!(Transform::frame(V3::X, V3::X, V3::Z, V3::ZERO).is_none());
    assert!(Transform::rotation(V3::ZERO, 1.0).is_none());
}

#[test]
fn helpers_refuse_what_cannot_make_a_surface() {
    let input = |result: Result<Surface, MeshError>| {
        assert!(matches!(result, Err(MeshError::Input(_))), "{result:?}");
    };
    let profile = cylinder_profile(4.5, 900.0);
    input(lathe(&profile, 2));
    input(lathe(
        &Outline::smooth(vec![P2::new(-1.0, 0.0), P2::new(1.0, 1.0)], false),
        8,
    ));
    input(lathe(
        &Outline::smooth(vec![P2::new(f64::NAN, 0.0), P2::new(1.0, 1.0)], false),
        8,
    ));
    input(lathe(
        &Outline::smooth(vec![P2::new(0.0, 0.0), P2::new(0.0, 1.0)], false),
        8,
    ));
    input(lathe(&Outline::smooth(vec![P2::new(1.0, 0.0)], false), 8));
    let box_outline = Outline::sharp(square(1.0), true);
    let line = Outline::smooth(vec![P2::new(0.0, 0.0), P2::new(1.0, 0.0)], false);
    input(loft(&[(box_outline.clone(), Transform::IDENTITY)], false));
    input(loft(
        &[
            (box_outline.clone(), Transform::IDENTITY),
            (
                Outline::smooth(square(1.0), true),
                Transform::translation(V3::Z),
            ),
        ],
        false,
    ));
    input(loft(
        &[
            (line.clone(), Transform::IDENTITY),
            (line.clone(), Transform::translation(V3::Z)),
        ],
        true,
    ));
    let circle = Outline::smooth(ring(1.0, 8), true);
    input(sweep(
        &circle,
        &[V3::ZERO, V3::ZERO],
        &[1.0, 1.0],
        V3::Y,
        true,
    ));
    input(sweep(&circle, &[V3::ZERO, V3::Z], &[1.0, 1.0], V3::Z, true));
    input(sweep(
        &circle,
        &[V3::ZERO, V3::Z],
        &[1.0, -1.0],
        V3::Y,
        true,
    ));
    input(sweep(&circle, &[V3::ZERO, V3::Z], &[1.0], V3::Y, true));
    input(sweep(
        &circle,
        &[V3::ZERO, V3::Z, V3::ZERO],
        &[1.0; 3],
        V3::Y,
        true,
    ));
    input(extrude(&box_outline, 0.0, true));
    input(extrude(&box_outline, f64::NAN, true));
}
