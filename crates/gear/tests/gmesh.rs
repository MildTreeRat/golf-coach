//! The `.gmesh` file (the M45 plan's C2): its layout spelled out independently of the writer, a
//! round trip byte for byte, and every refusal on both sides. [M45 P12]
//!
//! `raw` below is the layout written a second time, by hand and with no validation, so the writer
//! is pinned against the spelling Swift's reader (P28) will follow, and bytes the writer would never
//! make can still be fed to the reader.

use gear::{
    lathe, read_gmesh, sweep, write_gmesh, GmeshError, Group, Mesh, MeshError, Outline,
    GMESH_FORMAT, P2, V3,
};
use serde_json::{json, Value};

/// C2's layout with nothing checked: a little-endian length, the header padded with spaces to a
/// 4-byte boundary, then positions, normals, UVs and indices.
fn raw(header: &str, mesh: &Mesh) -> Vec<u8> {
    let mut text = header.as_bytes().to_vec();
    while !(4 + text.len()).is_multiple_of(4) {
        text.push(b' ');
    }
    let mut out = (text.len() as u32).to_le_bytes().to_vec();
    out.extend(text);
    for p in &mesh.positions {
        p.iter().for_each(|c| out.extend(c.to_le_bytes()));
    }
    for n in &mesh.normals {
        n.iter().for_each(|c| out.extend(c.to_le_bytes()));
    }
    for uv in &mesh.uvs {
        uv.iter().for_each(|c| out.extend(c.to_le_bytes()));
    }
    mesh.indices
        .iter()
        .for_each(|i| out.extend(i.to_le_bytes()));
    out
}

/// The header the writer is to write for `mesh`, key for key and in order. Spelled as text,
/// because a `serde_json::Value` sorts its keys and the layout's order is part of what is pinned.
fn header_of(mesh: &Mesh) -> String {
    format!(
        r#"{{"version":{GMESH_FORMAT},"unit":"mm","vertex_count":{},"index_count":{},"groups":{}}}"#,
        mesh.positions.len(),
        mesh.indices.len(),
        serde_json::to_string(&mesh.groups).unwrap()
    )
}

fn one_triangle() -> Mesh {
    Mesh {
        positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        indices: vec![0, 1, 2],
        groups: vec![Group {
            name: "face".into(),
            material: "steel".into(),
            first_index: 0,
            index_count: 3,
        }],
    }
}

/// A capped cylinder and a bent tube, as two groups: every helper's output kind in one file.
fn two_groups() -> Mesh {
    let profile = Outline::sharp(
        vec![
            P2::new(0.0, 0.0),
            P2::new(4.5, 0.0),
            P2::new(4.5, 900.0),
            P2::new(0.0, 900.0),
        ],
        false,
    );
    let ring: Vec<P2> = (0..12)
        .map(|k| {
            let a = std::f64::consts::TAU * f64::from(k) / 12.0;
            P2::new(10.0 * a.cos(), 10.0 * a.sin())
        })
        .collect();
    let path: Vec<V3> = (0..=8)
        .map(|k| {
            let t = f64::from(k) / 8.0;
            V3::new(30.0 * t, 900.0 + 250.0 * t, 20.0 * t * t)
        })
        .collect();
    let mut mesh = Mesh::new();
    mesh.push("shaft", "steel", &lathe(&profile, 24).unwrap())
        .unwrap();
    mesh.push(
        "grip",
        "rubber",
        &sweep(&Outline::smooth(ring, true), &path, &[1.0; 9], V3::X, true).unwrap(),
    )
    .unwrap();
    mesh
}

#[test]
fn a_mesh_round_trips_byte_for_byte() {
    let mesh = two_groups();
    let bytes = write_gmesh(&mesh).unwrap();
    let back = read_gmesh(&bytes).unwrap();
    assert_eq!(back, mesh);
    assert_eq!(write_gmesh(&back).unwrap(), bytes);
}

#[test]
fn the_writer_writes_c2s_layout_exactly() {
    for mesh in [one_triangle(), two_groups()] {
        assert_eq!(write_gmesh(&mesh).unwrap(), raw(&header_of(&mesh), &mesh));
    }
}

#[test]
fn the_header_is_this_json_padded_to_a_four_byte_boundary() {
    // Spelled as text so that a change of key, order or spacing is seen here, where Swift's reader
    // (P28) would otherwise be the first to find it.
    let bytes = write_gmesh(&one_triangle()).unwrap();
    let length = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
    let header = std::str::from_utf8(&bytes[4..4 + length]).unwrap();
    assert_eq!(
        header.trim_end(),
        r#"{"version":1,"unit":"mm","vertex_count":3,"index_count":3,"groups":[{"name":"face","material":"steel","first_index":0,"index_count":3}]}"#
    );
    assert!(header[header.trim_end().len()..].bytes().all(|b| b == b' '));
    assert_eq!((4 + length) % 4, 0);
    assert_eq!(bytes.len(), 4 + length + 3 * 32 + 3 * 4);
    // The second position's x, then the last index, at the offsets the layout puts them.
    let float_at = |at: usize| f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    assert_eq!(float_at(4 + length + 12), 1.0);
    let end = bytes.len();
    assert_eq!(u32::from_le_bytes(bytes[end - 4..].try_into().unwrap()), 2);
}

fn format_refused(bytes: &[u8]) -> String {
    match read_gmesh(bytes) {
        Err(GmeshError::Format(why)) => why,
        other => panic!("expected a format refusal, got {other:?}"),
    }
}

#[test]
fn bytes_that_are_not_the_layout_are_refused() {
    let mesh = one_triangle();
    let good = write_gmesh(&mesh).unwrap();
    format_refused(&[]);
    format_refused(&good[..3]);
    format_refused(&good[..good.len() - 1]);
    let mut long = good.clone();
    long.push(0);
    format_refused(&long);
    let mut past = good.clone();
    past[..4].copy_from_slice(&(good.len() as u32).to_le_bytes());
    format_refused(&past);
    let mut not_json = good.clone();
    not_json[4] = b'[';
    format_refused(&not_json);

    let edited = |edit: &dyn Fn(&mut Value)| {
        let mut header: Value = serde_json::from_str(&header_of(&mesh)).unwrap();
        edit(&mut header);
        raw(&header.to_string(), &mesh)
    };
    assert!(format_refused(&edited(&|h| h["version"] = json!(2))).contains("version 2"));
    assert!(format_refused(&edited(&|h| h["unit"] = json!("m"))).contains("\"m\""));
    format_refused(&edited(&|h| h["up"] = json!("+y")));
    format_refused(&edited(&|h| h["groups"][0]["colour"] = json!("red")));
    format_refused(&edited(&|h| h["vertex_count"] = json!(4)));
}

/// Each way a mesh can break a rule, refused on the way out and, written by hand, on the way in.
#[test]
fn a_mesh_breaking_a_rule_is_refused_by_the_writer_and_the_reader() {
    type Breakage = Box<dyn Fn(&mut Mesh)>;
    let cases: Vec<(&str, Breakage)> = vec![
        ("a NaN position", Box::new(|m| m.positions[1][0] = f32::NAN)),
        ("an infinite UV", Box::new(|m| m.uvs[0][1] = f32::INFINITY)),
        (
            "a short normal",
            Box::new(|m| m.normals[2] = [0.0, 0.0, 0.5]),
        ),
        ("a NaN normal", Box::new(|m| m.normals[0] = [f32::NAN; 3])),
        ("an index past the vertices", Box::new(|m| m.indices[2] = 3)),
        (
            "a missing normal",
            Box::new(|m| {
                m.normals.pop();
            }),
        ),
        (
            "half a triangle",
            Box::new(|m| {
                m.indices.push(0);
                m.groups[0].index_count = 4;
            }),
        ),
        (
            "a group short of the indices",
            Box::new(|m| m.groups[0].index_count = 0),
        ),
        (
            "no group",
            Box::new(|m| {
                m.groups.clear();
            }),
        ),
        ("an unnamed group", Box::new(|m| m.groups[0].name.clear())),
        (
            "nothing at all",
            Box::new(|m| {
                *m = Mesh::new();
            }),
        ),
    ];
    for (what, break_it) in cases {
        let mut mesh = one_triangle();
        break_it(&mut mesh);
        assert!(
            matches!(
                write_gmesh(&mesh),
                Err(GmeshError::Mesh(MeshError::Invalid(_)))
            ),
            "{what} was written"
        );
        // A missing normal cannot be written in the layout at all: its arrays are one count long,
        // so the reader sees bytes short of the header's counts, which is a format refusal.
        let bytes = raw(&header_of(&mesh), &mesh);
        let read = read_gmesh(&bytes);
        let expected = if what == "a missing normal" {
            matches!(read, Err(GmeshError::Format(_)))
        } else {
            matches!(read, Err(GmeshError::Mesh(MeshError::Invalid(_))))
        };
        assert!(expected, "{what} was read as {read:?}");
    }
}

#[test]
fn groups_must_tile_the_indices_in_order_under_distinct_names() {
    let mut mesh = one_triangle();
    mesh.indices.extend([0, 2, 1]);
    mesh.groups[0].index_count = 6;
    assert!(mesh.validate().is_ok());
    let second = |first_index, name: &str| Group {
        name: name.into(),
        material: "paint".into(),
        first_index,
        index_count: 3,
    };
    for groups in [
        vec![second(0, "a"), second(3, "a")],
        vec![second(0, "a"), second(0, "b")],
        vec![second(3, "a"), second(0, "b")],
        vec![second(0, "a")],
    ] {
        let mut broken = mesh.clone();
        broken.groups = groups;
        assert!(broken.validate().is_err(), "{:?}", broken.groups);
    }
    let mut split = mesh.clone();
    split.groups = vec![second(0, "a"), second(3, "b")];
    assert!(split.validate().is_ok());
}

#[test]
fn push_refuses_a_reused_name_and_an_empty_material() {
    let surface = lathe(
        &Outline::smooth(vec![P2::new(0.0, 0.0), P2::new(1.0, 1.0)], false),
        8,
    )
    .unwrap();
    let mut mesh = Mesh::new();
    mesh.push("cone", "steel", &surface).unwrap();
    assert!(mesh.push("cone", "steel", &surface).is_err());
    assert!(mesh.push("cone-2", "", &surface).is_err());
    assert!(mesh.push("", "steel", &surface).is_err());
    assert_eq!(mesh.groups.len(), 1);
    assert_eq!(
        mesh.group("cone").unwrap().index_count as usize,
        3 * surface.triangles().len()
    );
}
