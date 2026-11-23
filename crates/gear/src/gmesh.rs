//! The `.gmesh` file, written and read: C2's layout, byte for byte (the crate doc's *The `.gmesh`
//! file*). [M45 P12]
//!
//! Bytes in and bytes out, never a path: the caller owns where a file goes (the cache's path is
//! [`cache_path`](crate::cache_path)), and reading from a slice means a corrupt header's counts are
//! compared with the bytes actually there before anything is allocated from them.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::mesh::{Group, Mesh, MeshError};

/// The file layout's version, the header's `version`. It moves only when the layout does (what
/// Swift's reader parses), and a reader refuses any other. It is not [`MESH_VERSION`](crate::MESH_VERSION),
/// which moves whenever the geometry does; a layout change raises both, since every cached file
/// would then be one the new reader refuses.
pub const GMESH_FORMAT: u32 = 1;

/// The unit every position is in, the header's `unit`, named in the file so that Swift reads it
/// rather than assumes it.
pub const GMESH_UNIT: &str = "mm";

/// The JSON header, in field order. Unknown keys are refused, as every gear shape refuses them
/// (the M45 plan's P3 finding 2): a reader that skipped a newer writer's key would draw a mesh it
/// did not understand.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    version: u32,
    unit: String,
    vertex_count: u32,
    index_count: u32,
    groups: Vec<Group>,
}

/// Why a mesh could not be written, or bytes could not be read as one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GmeshError {
    /// The mesh itself breaks a rule, whether about to be written or just read.
    Mesh(MeshError),
    /// The bytes are not the layout: short, long, or a header this build does not read.
    Format(String),
}

impl fmt::Display for GmeshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GmeshError::Mesh(why) => write!(f, "{why}"),
            GmeshError::Format(why) => write!(f, "not a .gmesh file: {why}"),
        }
    }
}

impl std::error::Error for GmeshError {}

impl From<MeshError> for GmeshError {
    fn from(why: MeshError) -> GmeshError {
        GmeshError::Mesh(why)
    }
}

fn format(why: impl Into<String>) -> GmeshError {
    GmeshError::Format(why.into())
}

/// The bytes after the header, per vertex: three `f32` of position, three of normal, two of UV.
const VERTEX_BYTES: u64 = 4 * (3 + 3 + 2);

/// `mesh` as a `.gmesh` file's bytes. Refused: a mesh [`Mesh::validate`] refuses.
///
/// The header is padded with spaces (JSON's own whitespace, so any JSON reader still reads it) to
/// end on a 4-byte boundary, which puts every `f32` and `u32` after it at an aligned offset, so
/// Swift can read the arrays in place.
pub fn write_gmesh(mesh: &Mesh) -> Result<Vec<u8>, GmeshError> {
    mesh.validate()?;
    let header = Header {
        version: GMESH_FORMAT,
        unit: GMESH_UNIT.to_owned(),
        vertex_count: mesh.positions.len() as u32,
        index_count: mesh.indices.len() as u32,
        groups: mesh.groups.clone(),
    };
    let mut json = serde_json::to_vec(&header).map_err(|e| format(e.to_string()))?;
    while !(4 + json.len()).is_multiple_of(4) {
        json.push(b' ');
    }
    let data = VERTEX_BYTES as usize * mesh.positions.len() + 4 * mesh.indices.len();
    let mut out = Vec::with_capacity(4 + json.len() + data);
    out.extend((json.len() as u32).to_le_bytes());
    out.extend(json);
    for value in mesh
        .positions
        .iter()
        .flatten()
        .chain(mesh.normals.iter().flatten())
        .chain(mesh.uvs.iter().flatten())
    {
        out.extend(value.to_le_bytes());
    }
    for index in &mesh.indices {
        out.extend(index.to_le_bytes());
    }
    Ok(out)
}

/// The mesh in a `.gmesh` file's bytes. Refused: bytes shorter or longer than the header's counts
/// make them, a header of another format version or unit or with a key this build does not know,
/// and a mesh [`Mesh::validate`] refuses.
pub fn read_gmesh(bytes: &[u8]) -> Result<Mesh, GmeshError> {
    let Some((length, rest)) = bytes.split_first_chunk::<4>() else {
        return Err(format("shorter than its header's length"));
    };
    let length = u32::from_le_bytes(*length) as usize;
    if rest.len() < length {
        return Err(format(format!(
            "a header of {length} bytes in {} after the length",
            rest.len()
        )));
    }
    let (json, data) = rest.split_at(length);
    let header: Header =
        serde_json::from_slice(json).map_err(|e| format(format!("the header: {e}")))?;
    if header.version != GMESH_FORMAT {
        return Err(format(format!(
            "format version {}, where this build reads {GMESH_FORMAT}",
            header.version
        )));
    }
    if header.unit != GMESH_UNIT {
        return Err(format(format!(
            "positions in {:?}, where this build reads {GMESH_UNIT:?}",
            header.unit
        )));
    }
    let (vertices, indices) = (header.vertex_count as usize, header.index_count as usize);
    let expected = VERTEX_BYTES * vertices as u64 + 4 * indices as u64;
    if data.len() as u64 != expected {
        return Err(format(format!(
            "{} bytes after the header, where {vertices} vertices and {indices} indices take {expected}",
            data.len()
        )));
    }
    let mut words = data.chunks_exact(4).map(|w| [w[0], w[1], w[2], w[3]]);
    let mut float = || f32::from_le_bytes(words.next().expect("counted above"));
    let positions = (0..vertices).map(|_| [float(), float(), float()]).collect();
    let normals = (0..vertices).map(|_| [float(), float(), float()]).collect();
    let uvs = (0..vertices).map(|_| [float(), float()]).collect();
    let indices = words.map(u32::from_le_bytes).collect();
    let mesh = Mesh {
        positions,
        normals,
        uvs,
        indices,
        groups: header.groups,
    };
    mesh.validate()?;
    Ok(mesh)
}
