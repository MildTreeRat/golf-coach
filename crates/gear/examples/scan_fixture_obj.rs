//! A P14 iron head written as a Wavefront OBJ file in metres: the input `app/tool/scan_fixture.sh`
//! hands to ModelIO, which writes the USD layer `usdzip` packs into the Simulator's fixture scan
//! (the M45 plan's P36). So the repo holds no binary scan, and the fixture is a real head's shape.
//!
//!     cargo run -q -p gear --example scan_fixture_obj -- <out.obj>
//!
//! **A stand-in for Object Capture's output, not a copy of it**: a typed 7 iron's head as P14 draws
//! it, at the slot's typical loft and lie, in the address frame (`+y` up, as Object Capture's models
//! are, and the face along `+z`), its positions turned from the mesh's millimetres into metres, the
//! unit Object Capture's models are measured in. It carries no texture, which a real scan's model
//! does, and its materials are plain grey. Each mesh group is an OBJ group, so the face is still a
//! part a person can pick out in a viewer, and each names its material in the `.mtl` written beside
//! the OBJ: **without one ModelIO binds every group to a material that is not there**, and USD
//! prints a `Coding Error` per group as it writes (measured at P36), though the file is written. An
//! example and not a binary, so nothing reaches the crate's edges (C20).

use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::Write as _;
use std::path::Path;

use contracts::club::ClubId;
use contracts::club_spec::ClubSpec;
use contracts::gear::Appearance;
use gear::ClubDrawing;

fn main() -> Result<(), Box<dyn Error>> {
    let out = std::env::args()
        .nth(1)
        .ok_or("usage: scan_fixture_obj <out.obj>")?;
    let drawing = ClubDrawing::new(&ClubSpec::blank(ClubId::SevenIron), &Appearance::default());
    let mesh = drawing.drawn()?.head.mesh;
    let metres = |mm: f32| mm / 1000.0;

    let mtl = Path::new(&out).with_extension("mtl");
    let mtl_name = mtl
        .file_name()
        .ok_or("the OBJ's path names no file")?
        .to_string_lossy();
    let mut obj = String::new();
    writeln!(
        obj,
        "# A typed 7 iron's head as crates/gear draws it, in metres, +y up: the M45 plan's P36 fixture."
    )?;
    writeln!(obj, "mtllib {mtl_name}")?;
    for [x, y, z] in &mesh.positions {
        writeln!(obj, "v {} {} {}", metres(*x), metres(*y), metres(*z))?;
    }
    for [x, y, z] in &mesh.normals {
        writeln!(obj, "vn {x} {y} {z}")?;
    }
    for [u, v] in &mesh.uvs {
        writeln!(obj, "vt {u} {v}")?;
    }
    for group in &mesh.groups {
        writeln!(obj, "g {}", group.name)?;
        writeln!(obj, "usemtl {}", group.material)?;
        let first = group.first_index as usize;
        let triangles = &mesh.indices[first..first + group.index_count as usize];
        for triangle in triangles.chunks_exact(3) {
            // OBJ counts from 1, and each corner names its position, UV and normal alike, since the
            // mesh keeps one of each per vertex.
            let [a, b, c] = [triangle[0] + 1, triangle[1] + 1, triangle[2] + 1];
            writeln!(obj, "f {a}/{a}/{a} {b}/{b}/{b} {c}/{c}/{c}")?;
        }
    }
    std::fs::write(&out, obj)?;
    let materials: BTreeSet<&str> = mesh
        .groups
        .iter()
        .map(|group| group.material.as_str())
        .collect();
    let mut grey = String::new();
    for material in materials {
        writeln!(grey, "newmtl {material}\nKd 0.7 0.7 0.7")?;
    }
    std::fs::write(&mtl, grey)?;
    println!(
        "{out}: {} vertices, {} triangles",
        mesh.positions.len(),
        mesh.indices.len() / 3
    );
    Ok(())
}
