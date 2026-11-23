//! The mesh a `.gmesh` file holds, the rules it is held to, and the checks the shapes' pins read
//! off it. [M45 P12]

use std::collections::{HashMap, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::surface::Surface;

/// Why a shape could not be built or a mesh breaks a rule. Each carries the sentence that says
/// which, because the caller of a refused shape is a phase's test or the facade's log, never a
/// golfer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MeshError {
    /// A helper's input cannot make a surface: too few points, a number that is not finite, a
    /// polygon that winds the wrong way or crosses itself.
    Input(String),
    /// A mesh breaks one of the rules [`Mesh::validate`] holds every written and read mesh to.
    Invalid(String),
}

impl fmt::Display for MeshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MeshError::Input(why) => write!(f, "cannot build the shape: {why}"),
            MeshError::Invalid(why) => write!(f, "not a valid mesh: {why}"),
        }
    }
}

impl std::error::Error for MeshError {}

pub(crate) fn input(why: impl Into<String>) -> MeshError {
    MeshError::Input(why.into())
}

fn invalid(why: impl Into<String>) -> MeshError {
    MeshError::Invalid(why.into())
}

/// One named run of triangles and the material it is drawn in: a submesh, which Swift turns into
/// one `MeshDescriptor` part (C2). Lettering (C4) names its region by a group's `name`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub name: String,
    pub material: String,
    /// The group's first entry in [`Mesh::indices`]; a multiple of 3.
    pub first_index: u32,
    /// How many entries of [`Mesh::indices`] it holds; a multiple of 3, never 0.
    pub index_count: u32,
}

/// A triangle mesh in groups: the in-memory form of a `.gmesh` file (the crate doc's *The `.gmesh`
/// file*), in millimetres, with one normal and one UV per vertex.
///
/// The fields are public so that the file reader and the tests can build one, and
/// [`Mesh::validate`] is what makes a mesh one: [`write_gmesh`](crate::write_gmesh) and
/// [`read_gmesh`](crate::read_gmesh) both refuse a mesh it refuses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    /// Unit length, pointing out of the solid.
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    /// Three per triangle, counter-clockwise seen from outside.
    pub indices: Vec<u32>,
    /// In index order, tiling [`Mesh::indices`] with no gap and no overlap, so every triangle has
    /// exactly one material.
    pub groups: Vec<Group>,
}

/// How far from 1 a normal's length may be. A unit `f64` normal narrowed to `f32` lands within
/// about 1e-7; 1e-4 refuses a normal nobody normalised and allows any that was.
pub const NORMAL_TOLERANCE: f32 = 1e-4;

impl Mesh {
    /// An empty mesh, to [`push`](Mesh::push) groups onto. It is not [valid](Mesh::validate) until it
    /// holds one.
    pub fn new() -> Mesh {
        Mesh::default()
    }

    /// Appends `surface` as a new group drawn in `material`. Refused: an empty name or material, a
    /// name already used, an empty surface, and a mesh past `u32`'s indices.
    pub fn push(&mut self, name: &str, material: &str, surface: &Surface) -> Result<(), MeshError> {
        if name.is_empty() || material.is_empty() {
            return Err(invalid("a group needs a name and a material"));
        }
        if self.groups.iter().any(|g| g.name == name) {
            return Err(invalid(format!("the group name {name:?} is already used")));
        }
        if surface.triangles().is_empty() {
            return Err(invalid(format!("the group {name:?} has no triangles")));
        }
        let vertices = self.positions.len() + surface.positions().len();
        let indices = self.indices.len() + 3 * surface.triangles().len();
        if u32::try_from(vertices).is_err() || u32::try_from(indices).is_err() {
            return Err(invalid("past what a u32 index counts"));
        }
        let (offset, first_index) = (self.positions.len() as u32, self.indices.len() as u32);
        self.positions
            .extend(surface.positions().iter().map(|p| narrow(p.x, p.y, p.z)));
        self.normals
            .extend(surface.normals().iter().map(|n| narrow(n.x, n.y, n.z)));
        self.uvs.extend(
            surface
                .uvs()
                .iter()
                .map(|uv| [uv[0] as f32 + 0.0, uv[1] as f32 + 0.0]),
        );
        self.indices.extend(
            surface
                .triangles()
                .iter()
                .flat_map(|t| t.iter().map(|i| i + offset)),
        );
        self.groups.push(Group {
            name: name.to_owned(),
            material: material.to_owned(),
            first_index,
            index_count: 3 * surface.triangles().len() as u32,
        });
        Ok(())
    }

    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn group(&self, name: &str) -> Option<&Group> {
        self.groups.iter().find(|g| g.name == name)
    }

    /// The rules every `.gmesh` is held to, written or read: one normal and one UV per position;
    /// every number finite; every normal unit length (within [`NORMAL_TOLERANCE`]); whole
    /// triangles, each index naming a vertex; and groups with distinct, non-empty names and
    /// materials tiling the indices in order. An empty mesh is refused: nothing draws it.
    pub fn validate(&self) -> Result<(), MeshError> {
        let vertices = self.positions.len();
        if self.normals.len() != vertices || self.uvs.len() != vertices {
            return Err(invalid(format!(
                "{vertices} positions, {} normals and {} UVs",
                self.normals.len(),
                self.uvs.len()
            )));
        }
        if self.indices.is_empty() {
            return Err(invalid("no triangles"));
        }
        if !self.indices.len().is_multiple_of(3) {
            return Err(invalid(format!(
                "{} indices are not whole triangles",
                self.indices.len()
            )));
        }
        if u32::try_from(vertices).is_err() || u32::try_from(self.indices.len()).is_err() {
            return Err(invalid("past what a u32 counts"));
        }
        let finite = |v: &[f32]| v.iter().all(|c| c.is_finite());
        if let Some(i) = self.positions.iter().position(|p| !finite(p)) {
            return Err(invalid(format!("position {i} is not finite")));
        }
        if let Some(i) = self.uvs.iter().position(|uv| !finite(uv)) {
            return Err(invalid(format!("UV {i} is not finite")));
        }
        for (i, n) in self.normals.iter().enumerate() {
            let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if !finite(n) || (length - 1.0).abs() > NORMAL_TOLERANCE {
                return Err(invalid(format!("normal {i} has length {length}")));
            }
        }
        if let Some(&index) = self.indices.iter().find(|&&i| i as usize >= vertices) {
            return Err(invalid(format!(
                "index {index} names no vertex of {vertices}"
            )));
        }
        let mut next = 0u64;
        let mut names = HashSet::new();
        for g in &self.groups {
            if g.name.is_empty() || g.material.is_empty() {
                return Err(invalid("a group needs a name and a material"));
            }
            if !names.insert(g.name.as_str()) {
                return Err(invalid(format!(
                    "the group name {:?} is used twice",
                    g.name
                )));
            }
            if u64::from(g.first_index) != next
                || g.index_count == 0
                || !g.index_count.is_multiple_of(3)
                || !g.first_index.is_multiple_of(3)
            {
                return Err(invalid(format!(
                    "the group {:?} ({} from {}) does not continue the groups before it at {next}",
                    g.name, g.index_count, g.first_index
                )));
            }
            next += u64::from(g.index_count);
        }
        if next != self.indices.len() as u64 {
            return Err(invalid(format!(
                "the groups hold {next} of {} indices",
                self.indices.len()
            )));
        }
        Ok(())
    }

    /// The mesh with every exactly repeated vertex (position, normal and UV, bit for bit) kept
    /// once, in first-seen order. The triangles and groups are unchanged, only re-indexed, so a
    /// shape can be built from pieces that repeat vertices and stored without the repeats. A seam
    /// whose two copies differ in UV or normal keeps both: that is what a seam is.
    pub fn weld(&self) -> Mesh {
        let mut seen: HashMap<[u32; 8], u32> = HashMap::new();
        let mut kept = Mesh {
            groups: self.groups.clone(),
            ..Mesh::default()
        };
        let mut remap = Vec::with_capacity(self.positions.len());
        for i in 0..self.positions.len() {
            let (p, n, uv) = (self.positions[i], self.normals[i], self.uvs[i]);
            let key = [
                p[0].to_bits(),
                p[1].to_bits(),
                p[2].to_bits(),
                n[0].to_bits(),
                n[1].to_bits(),
                n[2].to_bits(),
                uv[0].to_bits(),
                uv[1].to_bits(),
            ];
            let index = *seen.entry(key).or_insert_with(|| {
                kept.positions.push(p);
                kept.normals.push(n);
                kept.uvs.push(uv);
                (kept.positions.len() - 1) as u32
            });
            remap.push(index);
        }
        kept.indices = self.indices.iter().map(|&i| remap[i as usize]).collect();
        kept
    }

    /// Whether the triangles enclose a solid: with positions within `tolerance_mm` of each other
    /// taken as one point, every edge is shared by exactly two triangles that run it in opposite
    /// directions. That is closed and consistently wound at once, so a hole, a flap and a flipped
    /// triangle each fail it. Triangles that collapse to a line under the tolerance are skipped.
    pub fn is_closed(&self, tolerance_mm: f32) -> bool {
        let Some(point) = weld_points(&self.positions, tolerance_mm) else {
            return false;
        };
        let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
        for t in self.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| point[t[k] as usize]);
            if a == b || b == c || c == a {
                continue;
            }
            for edge in [(a, b), (b, c), (c, a)] {
                *edges.entry(edge).or_insert(0) += 1;
            }
        }
        !edges.is_empty()
            && edges
                .iter()
                .all(|(&(a, b), &count)| count == 1 && edges.get(&(b, a)) == Some(&1))
    }

    /// The signed volume enclosed, in cubic millimetres: positive when the triangles wind
    /// counter-clockwise seen from outside, as every shape here does. Meaningful only for a
    /// [closed](Mesh::is_closed) mesh. P17 pins a wood's head volume with it.
    pub fn volume(&self) -> f64 {
        let at = |i: u32| {
            let p = self.positions[i as usize];
            [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]
        };
        self.indices
            .chunks_exact(3)
            .map(|t| {
                let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
                let bc = [
                    b[1] * c[2] - b[2] * c[1],
                    b[2] * c[0] - b[0] * c[2],
                    b[0] * c[1] - b[1] * c[0],
                ];
                (a[0] * bc[0] + a[1] * bc[1] + a[2] * bc[2]) / 6.0
            })
            .sum()
    }
}

/// `f64` to `f32`, with a negative zero made positive (`-0.0 + 0.0` is `+0.0`), so that two
/// copies of one point a sine left on opposite sides of zero weld as the same bits.
fn narrow(x: f64, y: f64, z: f64) -> [f32; 3] {
    [x as f32 + 0.0, y as f32 + 0.0, z as f32 + 0.0]
}

/// Each position's representative: an earlier representative within `tolerance` of it, or itself.
/// Found by hashing representatives into cells `tolerance` wide and looking in the 27 around each
/// point, so a point is always compared with every representative within tolerance of it, in a
/// fixed order. `None` for a tolerance that is not positive.
fn weld_points(positions: &[[f32; 3]], tolerance: f32) -> Option<Vec<u32>> {
    if !(tolerance.is_finite() && tolerance > 0.0) {
        return None;
    }
    let cell = |p: [f32; 3]| p.map(|c| (f64::from(c) / f64::from(tolerance)).floor() as i64);
    let mut cells: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
    let mut point = Vec::with_capacity(positions.len());
    for (i, &p) in positions.iter().enumerate() {
        let home = cell(p);
        let mut found = None;
        'search: for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let near = [home[0] + dx, home[1] + dy, home[2] + dz];
                    for &r in cells.get(&near).map(Vec::as_slice).unwrap_or(&[]) {
                        let q = positions[r as usize];
                        let d2: f32 = (0..3).map(|k| (p[k] - q[k]) * (p[k] - q[k])).sum();
                        if d2 <= tolerance * tolerance {
                            found = Some(r);
                            break 'search;
                        }
                    }
                }
            }
        }
        point.push(found.unwrap_or_else(|| {
            cells.entry(home).or_default().push(i as u32);
            i as u32
        }));
    }
    Some(point)
}
