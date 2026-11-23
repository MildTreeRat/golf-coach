//! What the shapes' tests read off a mesh (the M45 plan's P13 onward): whether it is sound, a
//! group's points, a group alone, and a shaft's axis found from its points. [M45 P13]
//!
//! Every pin measures the mesh it is given and never asks the builder what it meant to draw. So
//! the axis is fitted to the points here rather than taken from the lie the test asked for, and a
//! builder that placed its parts wrongly cannot pass by agreeing with itself. `tests/shapes.rs`
//! keeps the copy of `assert_sound` it was written with (P12). This one is for the shapes.

#![allow(dead_code)]

use std::collections::HashSet;

use gear::{Group, Mesh, V3};

/// What every shape's mesh must be: valid, finite, unit normals, UVs in the unit square, and each
/// vertex normal on the same side as every triangle it is a corner of (pointing out, as the
/// winding does).
pub fn assert_sound(mesh: &Mesh) {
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
        let [a, b, c] = [0, 1, 2].map(|k| point(mesh, t[k]));
        let face = (b - a).cross(c - a);
        for &i in t {
            let n = mesh.normals[i as usize].map(f64::from);
            let along = V3::new(n[0], n[1], n[2]).dot(face);
            assert!(
                along > 0.0,
                "vertex {i}'s normal faces away from its triangle {t:?}"
            );
        }
    }
}

pub fn point(mesh: &Mesh, index: u32) -> V3 {
    let p = mesh.positions[index as usize].map(f64::from);
    V3::new(p[0], p[1], p[2])
}

/// The distinct positions the named group's triangles use, in first-seen order. Distinct by bits,
/// so a seam's or a pole's copies count once and a ring's points stay evenly spread round it.
pub fn group_points(mesh: &Mesh, name: &str) -> Vec<V3> {
    let group = mesh
        .group(name)
        .unwrap_or_else(|| panic!("no group {name:?}"));
    let (from, to) = (
        group.first_index as usize,
        (group.first_index + group.index_count) as usize,
    );
    let mut seen = HashSet::new();
    mesh.indices[from..to]
        .iter()
        .filter(|&&i| seen.insert(mesh.positions[i as usize].map(f32::to_bits)))
        .map(|&i| point(mesh, i))
        .collect()
}

/// The named group as a mesh of its own: every vertex kept and only its triangles, so
/// [`Mesh::is_closed`] and [`Mesh::volume`] read that part alone.
pub fn group_alone(mesh: &Mesh, name: &str) -> Mesh {
    let group = mesh
        .group(name)
        .unwrap_or_else(|| panic!("no group {name:?}"));
    let (from, to) = (
        group.first_index as usize,
        (group.first_index + group.index_count) as usize,
    );
    Mesh {
        positions: mesh.positions.clone(),
        normals: mesh.normals.clone(),
        uvs: mesh.uvs.clone(),
        indices: mesh.indices[from..to].to_vec(),
        groups: vec![Group {
            first_index: 0,
            ..group.clone()
        }],
    }
}

/// The named groups as one mesh of their own, every vertex kept: a solid drawn as several groups
/// (an iron's face and body, P14) read whole by [`Mesh::is_closed`] and [`Mesh::volume`].
pub fn groups_alone(mesh: &Mesh, names: &[&str]) -> Mesh {
    let mut indices = Vec::new();
    let mut groups = Vec::new();
    for name in names {
        let group = mesh
            .group(name)
            .unwrap_or_else(|| panic!("no group {name:?}"));
        let from = group.first_index as usize;
        groups.push(Group {
            first_index: indices.len() as u32,
            ..group.clone()
        });
        indices.extend_from_slice(&mesh.indices[from..from + group.index_count as usize]);
    }
    Mesh {
        positions: mesh.positions.clone(),
        normals: mesh.normals.clone(),
        uvs: mesh.uvs.clone(),
        indices,
        groups,
    }
}

/// The named group's triangles, as points.
pub fn group_triangles(mesh: &Mesh, name: &str) -> Vec<[V3; 3]> {
    let group = mesh
        .group(name)
        .unwrap_or_else(|| panic!("no group {name:?}"));
    let from = group.first_index as usize;
    mesh.indices[from..from + group.index_count as usize]
        .chunks_exact(3)
        .map(|t| [0, 1, 2].map(|k| point(mesh, t[k])))
        .collect()
}

/// A straight axis: a point on it and its direction, pointing up (`+y`).
#[derive(Clone, Copy, Debug)]
pub struct Axis {
    pub through: V3,
    pub direction: V3,
}

impl Axis {
    /// The line through `points`' centroid along their principal direction: the eigenvector of
    /// their scatter with the largest eigenvalue, found by power iteration. For a solid of
    /// revolution sampled evenly round its axis, every ring's centroid is on the axis, so this is
    /// the axis. A long thin shaft makes the largest eigenvalue thousands of times the next, so
    /// the iteration settles in a few steps.
    pub fn principal(points: &[V3]) -> Axis {
        let n = points.len() as f64;
        let centroid = points.iter().fold(V3::ZERO, |sum, &p| sum + p) * (1.0 / n);
        let mut scatter = [[0.0; 3]; 3];
        for &p in points {
            let d = p - centroid;
            let d = [d.x, d.y, d.z];
            for (i, row) in scatter.iter_mut().enumerate() {
                for (j, cell) in row.iter_mut().enumerate() {
                    *cell += d[i] * d[j];
                }
            }
        }
        let mut v = V3::new(1.0, 1.0, 1.0).normalized().unwrap();
        for _ in 0..200 {
            let row = |r: [f64; 3]| r[0] * v.x + r[1] * v.y + r[2] * v.z;
            v = V3::new(row(scatter[0]), row(scatter[1]), row(scatter[2]))
                .normalized()
                .unwrap();
        }
        if v.y < 0.0 {
            v = -v;
        }
        Axis {
            through: centroid,
            direction: v,
        }
    }

    /// Where the axis meets the ground, `y = 0`.
    pub fn ground_point(&self) -> V3 {
        self.through + self.direction * (-self.through.y / self.direction.y)
    }

    /// How far up the axis `p` is, from the ground point.
    pub fn along(&self, p: V3) -> f64 {
        (p - self.ground_point()).dot(self.direction)
    }

    /// How far `p` is from the axis.
    pub fn across(&self, p: V3) -> f64 {
        let d = p - self.ground_point();
        (d - self.direction * d.dot(self.direction)).length()
    }

    /// The axis's angle above the ground, in degrees.
    pub fn elevation_deg(&self) -> f64 {
        self.direction.y.asin().to_degrees()
    }
}

/// One ring of a solid of revolution: its height up the axis, and the nearest and farthest its
/// points are from the axis. A plain ring has the two equal; a patterned one does not.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub along: f64,
    pub least: f64,
    pub most: f64,
}

/// A solid of revolution's rings, read off its points, from the bottom of the axis to the top.
/// Points within `gap_mm` of a ring's first point up the axis join that ring, because `f32`
/// positions scatter one ring's heights by about 1e-4 mm. A pole at a ring's height joins it too,
/// which makes that ring's `least` 0.
pub fn rings(points: &[V3], axis: &Axis, gap_mm: f64) -> Vec<Ring> {
    let mut placed: Vec<(f64, f64)> = points
        .iter()
        .map(|&p| (axis.along(p), axis.across(p)))
        .collect();
    placed.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Ring> = Vec::new();
    for (along, across) in placed {
        match out.last_mut() {
            Some(ring) if along - ring.along <= gap_mm => {
                ring.least = ring.least.min(across);
                ring.most = ring.most.max(across);
            }
            _ => out.push(Ring {
                along,
                least: across,
                most: across,
            }),
        }
    }
    out
}

/// The named groups' triangles together, as points: a solid drawn as several groups.
pub fn groups_triangles(mesh: &Mesh, names: &[&str]) -> Vec<[V3; 3]> {
    names
        .iter()
        .flat_map(|name| group_triangles(mesh, name))
        .collect()
}

/// The distances along `direction` (unit) from `from` at which the ray crosses `triangles`, by
/// Möller and Trumbore's test, nearest first. A ray along an edge can meet it twice, so a caller
/// aims off the grid's lines. [M45 P15]
pub fn ray_hits(triangles: &[[V3; 3]], from: V3, direction: V3) -> Vec<f64> {
    let mut hits = Vec::new();
    for &[a, b, c] in triangles {
        let (e1, e2) = (b - a, c - a);
        let p = direction.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-12 {
            continue;
        }
        let s = from - a;
        let u = s.dot(p) / det;
        let q = s.cross(e1);
        let v = direction.dot(q) / det;
        if u < 0.0 || v < 0.0 || u + v > 1.0 {
            continue;
        }
        let t = e2.dot(q) / det;
        if t > 1e-9 {
            hits.push(t);
        }
    }
    hits.sort_by(f64::total_cmp);
    hits
}

/// Whether `point` is inside the closed solid `triangles` bound: an odd count of crossings along a
/// skewed direction, which no lofted grid's lines run along. [M45 P15]
pub fn inside(triangles: &[[V3; 3]], point: V3) -> bool {
    let skew = V3::new(0.2311, -0.4127, 0.8809).normalized().unwrap();
    ray_hits(triangles, point, skew).len() % 2 == 1
}

/// What P14's pins read off a head and the shaft that fits it, for any head drawn in the address
/// frame with its face, sole and hosel as named groups: `tests/iron.rs`'s `Measured`, written
/// once for every head after the irons (P16's wedges and putters, P17's woods). The iron's test
/// keeps its own copy, which came first. [M45 P16]
pub struct Stance {
    /// The face's normal: the sum of its triangles' areas times their normals, made unit.
    pub normal: V3,
    /// The shaft's axis, fitted to the assembled shaft's own points.
    pub shaft: Axis,
    /// The points the head rests on the ground with, and the sole line: their direction.
    pub ground: Vec<V3>,
    pub sole: V3,
    /// Along the ground, square to the sole line, toward the face: the target line.
    pub target: V3,
}

impl Stance {
    /// `head`'s `face` group gives the normal, the points of its `resting` groups at the ground
    /// (within 1e-3 mm of `y = 0`) the sole line, and `shaft`'s `shaft_group` the axis.
    pub fn of(
        head: &Mesh,
        face: &str,
        resting: &[&str],
        shaft: &Mesh,
        shaft_group: &str,
    ) -> Stance {
        let normal = group_triangles(head, face)
            .iter()
            .fold(V3::ZERO, |sum, [a, b, c]| sum + (*b - *a).cross(*c - *a))
            .normalized()
            .unwrap();
        let shaft = Axis::principal(&group_points(shaft, shaft_group));
        let ground: Vec<V3> = resting
            .iter()
            .flat_map(|group| group_points(head, group))
            .filter(|p| p.y <= 1e-3)
            .collect();
        assert!(
            ground.len() > 4,
            "{} points rest on the ground",
            ground.len()
        );
        let sole = Axis::principal(&ground).direction;
        let flat = V3::new(normal.x, 0.0, normal.z);
        let target = (flat - sole * flat.dot(sole)).normalized().unwrap();
        Stance {
            normal,
            shaft,
            ground,
            sole,
            target,
        }
    }

    /// The face's angle to the shaft in the plane square to the leading edge: 90° less the angle
    /// between the face's normal and the shaft's axis seen along the sole line.
    pub fn loft_deg(&self) -> f64 {
        let d = self.shaft.direction;
        let seen = (d - self.sole * d.dot(self.sole)).normalized().unwrap();
        90.0 - self.normal.dot(seen).acos().to_degrees()
    }

    /// The angle between the sole line and the shaft's axis.
    pub fn lie_deg(&self) -> f64 {
        self.sole
            .dot(self.shaft.direction)
            .abs()
            .acos()
            .to_degrees()
    }

    /// How far, along the target line, `hosel`'s most forward point is ahead of `face`'s.
    pub fn offset_mm(&self, head: &Mesh, hosel: &str, face: &str) -> f64 {
        let ahead = |name: &str| {
            group_points(head, name)
                .iter()
                .map(|p| p.dot(self.target))
                .fold(f64::MIN, f64::max)
        };
        ahead(hosel) - ahead(face)
    }

    /// The angle above the ground of the line from the resting points to the leading edge (the
    /// face's most forward points), seen along the sole line.
    pub fn bounce_deg(&self, head: &Mesh, face: &str) -> f64 {
        let points = group_points(head, face);
        let front = points
            .iter()
            .map(|p| p.dot(self.target))
            .fold(f64::MIN, f64::max);
        let leading: Vec<V3> = points
            .into_iter()
            .filter(|p| p.dot(self.target) > front - 1e-3)
            .collect();
        let (edge, rest) = (mean(&leading), mean(&self.ground));
        (edge.y - rest.y)
            .atan2((edge - rest).dot(self.target))
            .to_degrees()
    }
}

/// The mean of `points`.
pub fn mean(points: &[V3]) -> V3 {
    points.iter().fold(V3::ZERO, |sum, &p| sum + p) * (1.0 / points.len() as f64)
}

/// The area-weighted normal of the named group's triangles, made unit: a flat group's normal.
pub fn group_normal(mesh: &Mesh, name: &str) -> V3 {
    group_triangles(mesh, name)
        .iter()
        .fold(V3::ZERO, |sum, [a, b, c]| sum + (*b - *a).cross(*c - *a))
        .normalized()
        .unwrap()
}
