//! A left-handed club is the right-handed mesh mirrored through `z = 0`, and a strike toward the
//! toe stays toward the toe. [M45 P45b]

use std::path::Path;

use contracts::club::ClubId;
use contracts::club_spec::ClubSpec;
use contracts::gear::Appearance;
use contracts::golfer::Handedness;
use contracts::Timestamp;
use gear::{
    mirror_left_handed, ClubDrawing, ClubInput, Mesh, Scene, SceneInput, Shelf, ShelfClubInput,
    ShelfInput,
};

const ROOT: &str = "/data";

fn seven_iron() -> ClubInput {
    let mut spec = ClubSpec::blank(ClubId::SevenIron);
    spec.loft_deg = Some(34.0);
    spec.lie_deg = Some(62.0);
    spec.length_in = Some(37.0);
    ClubInput {
        spec,
        appearance: Appearance::default(),
    }
}

fn scene(hand: Handedness) -> Scene {
    Scene::build_for(
        &SceneInput {
            clubs: vec![seven_iron()],
            ..SceneInput::default()
        },
        Path::new(ROOT),
        hand,
    )
    .unwrap()
}

fn at(text: &str) -> Timestamp {
    Timestamp::parse(text).unwrap()
}

/// The face vertex furthest toward the toe, which is the least `x` (P13: the toe is at `-x`).
fn toe_vertex(mesh: &Mesh) -> usize {
    let group = mesh.group("face").expect("a face");
    let from = group.first_index as usize;
    let to = from + group.index_count as usize;
    mesh.indices[from..to]
        .iter()
        .map(|index| *index as usize)
        .min_by(|&a, &b| {
            mesh.positions[a][0]
                .total_cmp(&mesh.positions[b][0])
                .then_with(|| a.cmp(&b))
        })
        .expect("a face vertex")
}

fn mean_face_normal_z(mesh: &Mesh) -> f64 {
    let group = mesh.group("face").unwrap();
    let from = group.first_index as usize;
    let to = from + group.index_count as usize;
    let (sum, n) = mesh.indices[from..to]
        .iter()
        .fold((0.0, 0.0), |(sum, n), i| {
            (sum + f64::from(mesh.normals[*i as usize][2]), n + 1.0)
        });
    sum / n
}

#[test]
fn a_left_handed_club_is_the_right_handed_mesh_mirrored_and_the_toe_stays_the_toe() {
    let (right, left) = (scene(Handedness::Right), scene(Handedness::Left));
    let (right_head, left_head) = (
        right.node(&Scene::head_node(ClubId::SevenIron)).unwrap(),
        left.node(&Scene::head_node(ClubId::SevenIron)).unwrap(),
    );
    let (right_shaft, left_shaft) = (
        right.node(&Scene::shaft_node(ClubId::SevenIron)).unwrap(),
        left.node(&Scene::shaft_node(ClubId::SevenIron)).unwrap(),
    );

    assert_eq!(left_head.mesh, mirror_left_handed(&right_head.mesh));
    assert_eq!(left_shaft.mesh, mirror_left_handed(&right_shaft.mesh));
    assert_eq!(
        right.node(Scene::BAG).unwrap().mesh,
        left.node(Scene::BAG).unwrap().mesh,
        "the bag is not a club"
    );
    assert_eq!(
        right.node(Scene::BAG).unwrap().hash,
        left.node(Scene::BAG).unwrap().hash
    );
    assert_ne!(right_head.hash, left_head.hash);
    let drawn = ClubDrawing::new(&seven_iron().spec, &seven_iron().appearance);
    assert_eq!(right_head.hash, drawn.head.content_hash().unwrap());

    for (was, mirrored) in [
        (&right_head.mesh, &left_head.mesh),
        (&right_shaft.mesh, &left_shaft.mesh),
    ] {
        assert!(mirrored.volume() > 0.0, "the mirror still faces out");
        assert_eq!(was.uvs, mirrored.uvs);
        for (p, q) in was.positions.iter().zip(&mirrored.positions) {
            assert_eq!(*q, [p[0], p[1], -p[2]]);
        }
        for (n, m) in was.normals.iter().zip(&mirrored.normals) {
            assert_eq!(*m, [n[0], n[1], -n[2]]);
        }
        for (before, after) in was
            .indices
            .chunks_exact(3)
            .zip(mirrored.indices.chunks_exact(3))
        {
            assert_eq!(after, &[before[1], before[0], before[2]]);
        }
    }

    let toe = toe_vertex(&right_head.mesh);
    assert_eq!(toe_vertex(&left_head.mesh), toe);
    let (at_toe, mirrored_toe) = (
        right_head.mesh.positions[toe],
        left_head.mesh.positions[toe],
    );
    assert_eq!(mirrored_toe, [at_toe[0], at_toe[1], -at_toe[2]]);
    assert_eq!(right_head.mesh.uvs[toe], left_head.mesh.uvs[toe]);
    assert!(mean_face_normal_z(&right_head.mesh) > 0.5);
    assert!(mean_face_normal_z(&left_head.mesh) < -0.5);

    let (right_club, left_club) = (&right.clubs[0], &left.clubs[0]);
    let strike = right_club.face.strike(12.0, 3.0);
    let mirrored = left_club.face.strike(12.0, 3.0);
    assert!(
        strike.x < right_club.face.centre().x,
        "toward the toe is toward -x"
    );
    assert!((mirrored.x - strike.x).abs() < 1e-9);
    assert!((mirrored.y - strike.y).abs() < 1e-9);
    assert!((mirrored.z + strike.z).abs() < 1e-9);
    assert_eq!(
        left_club.face.strike_uv(12.0, 3.0),
        right_club.face.strike_uv(12.0, 3.0),
        "the paint's place on the face does not move"
    );
    // The painted strike sits on the toe side of the face, and that vertex did not change side.
    let centre = right_club.face.centre();
    assert!(f64::from(at_toe[0]) < centre.x);

    let shelved = |hand| {
        Shelf::build_for(
            &ShelfInput {
                clubs: vec![ShelfClubInput {
                    recorded_at: at("2026-11-04T09:00:00Z"),
                    club: seven_iron(),
                }],
                ..ShelfInput::default()
            },
            Path::new(ROOT),
            hand,
        )
        .unwrap()
    };
    let (shelf_right, shelf_left) = (shelved(Handedness::Right), shelved(Handedness::Left));
    let (shelf_head_right, shelf_head_left) = (
        shelf_right.clubs[0].head_node.as_str(),
        shelf_left.clubs[0].head_node.as_str(),
    );
    let (was, mirrored) = (
        &shelf_right.node(shelf_head_right).unwrap().mesh,
        &shelf_left.node(shelf_head_left).unwrap().mesh,
    );
    assert_eq!(mirrored, &mirror_left_handed(was));
    assert_ne!(
        shelf_right.node(shelf_head_right).unwrap().hash,
        shelf_left.node(shelf_head_left).unwrap().hash
    );
}
