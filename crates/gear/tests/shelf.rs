//! The past-clubs shelf (the M45 plan's P24, D14), measured off the meshes as placed: its row never
//! overlaps, runs in the order given and stands centred on its own ground; a shelved club stands
//! exactly as it does fanned out; every name is the entry's and never a scene's; a part the shapes
//! refuse is named and left out of the row; and a shelved mesh is the scene's mesh of the same
//! spec, at the same cache path, in its finding's colours. [M45 P24]

use std::path::Path;

use contracts::club::ClubId;
use contracts::club_spec::ClubSpec;
use contracts::gear::{Appearance, BallSpec, Colour, Finish, HeadShape};
use contracts::Timestamp;
use gear::{
    cache_path, BallInput, ClubInput, GolfBall, Mesh, Scene, SceneInput, Shelf, ShelfBallInput,
    ShelfClubInput, ShelfInput, ShelfNode, ShelfPart, Transform, BALL_DIAMETER_MM, FAN_BUTT_Y_MM,
    FAN_GAP_MM, V3,
};

const ROOT: &str = "/data";

fn at(text: &str) -> Timestamp {
    Timestamp::parse(text).unwrap()
}

fn spec(club: ClubId, loft: f64, lie: f64, length: f64) -> ClubSpec {
    let mut spec = ClubSpec::blank(club);
    spec.loft_deg = Some(loft);
    spec.lie_deg = Some(lie);
    spec.length_in = Some(length);
    spec
}

fn shaped(shape: HeadShape) -> Appearance {
    Appearance {
        head_shape: Some(shape),
        ..Appearance::default()
    }
}

fn shelved(recorded_at: &str, spec: ClubSpec, appearance: Appearance) -> ShelfClubInput {
    ShelfClubInput {
        recorded_at: at(recorded_at),
        club: ClubInput { spec, appearance },
    }
}

fn ball(from: &str, dimples: Option<i64>) -> ShelfBallInput {
    ShelfBallInput {
        from: at(from),
        ball: dimples.map(|dimples| BallInput {
            spec: BallSpec {
                dimples: Some(dimples),
                ..BallSpec::default()
            },
            appearance: Appearance::default(),
        }),
    }
}

/// Two 7 irons that left the bag one after the other, a driver, a hand-typed wedge, a mallet, and
/// two balls, one with a look and one drawn typical: the shelf's widest and narrowest items side by
/// side.
fn history() -> ShelfInput {
    ShelfInput {
        clubs: vec![
            shelved(
                "2026-01-04T10:00:00-05:00",
                spec(ClubId::Driver, 9.0, 56.0, 46.0),
                shaped(HeadShape::Driver),
            ),
            shelved(
                "2026-02-01T10:00:00-05:00",
                spec(ClubId::SevenIron, 33.0, 62.5, 37.0),
                shaped(HeadShape::Blade),
            ),
            shelved(
                "2026-06-01T10:00:00-05:00",
                spec(ClubId::SevenIron, 30.0, 62.5, 37.0),
                shaped(HeadShape::GameImprovement),
            ),
            shelved(
                "2026-03-01T10:00:00-05:00",
                ClubSpec::blank(ClubId::SandWedge),
                Appearance::default(),
            ),
            shelved(
                "2026-04-01T10:00:00-05:00",
                spec(ClubId::Putter, 3.0, 70.0, 35.0),
                shaped(HeadShape::MalletPutter),
            ),
        ],
        balls: vec![
            ball("2026-01-04T10:00:00-05:00", Some(352)),
            ball("2026-05-01T10:00:00-05:00", None),
        ],
    }
}

fn shelf(input: &ShelfInput) -> Shelf {
    Shelf::build(input, Path::new(ROOT)).unwrap()
}

fn positions(mesh: &Mesh, place: &Transform) -> Vec<V3> {
    mesh.positions
        .iter()
        .map(|p| place.point(V3::new(p[0].into(), p[1].into(), p[2].into())))
        .collect()
}

#[derive(Clone, Copy, Debug)]
struct Box3 {
    min: V3,
    max: V3,
}

fn box_of(nodes: &[&ShelfNode]) -> Box3 {
    let mut b = Box3 {
        min: V3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
        max: V3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
    };
    for node in nodes {
        for p in positions(&node.mesh, &node.shelved) {
            b.min = V3::new(b.min.x.min(p.x), b.min.y.min(p.y), b.min.z.min(p.z));
            b.max = V3::new(b.max.x.max(p.x), b.max.y.max(p.y), b.max.z.max(p.z));
        }
    }
    b
}

/// Each item's box as placed, in the row's order: a club's head and shaft as one, then each ball.
fn item_boxes(built: &Shelf) -> Vec<Box3> {
    let mut boxes: Vec<Box3> = built
        .clubs
        .iter()
        .map(|club| {
            box_of(&[
                built.node(&club.head_node).unwrap(),
                built.node(&club.shaft_node).unwrap(),
            ])
        })
        .collect();
    boxes.extend(
        built
            .balls
            .iter()
            .map(|ball| box_of(&[built.node(&ball.node).unwrap()])),
    );
    boxes
}

#[test]
fn the_row_never_overlaps_runs_in_the_order_given_and_stands_centred_on_its_own_ground() {
    let input = history();
    let built = shelf(&input);
    assert!(built.undrawn.is_empty(), "{:?}", built.undrawn);
    let order: Vec<(ClubId, Timestamp)> = built
        .clubs
        .iter()
        .map(|club| (club.club, club.recorded_at))
        .collect();
    let given: Vec<(ClubId, Timestamp)> = input
        .clubs
        .iter()
        .map(|club| (club.club.spec.club, club.recorded_at))
        .collect();
    assert_eq!(order, given);
    let froms: Vec<Timestamp> = built.balls.iter().map(|ball| ball.from).collect();
    assert_eq!(froms, [input.balls[0].from, input.balls[1].from]);

    let boxes = item_boxes(&built);
    assert_eq!(boxes.len(), 7);
    for pair in boxes.windows(2) {
        let gap = pair[1].min.x - pair[0].max.x;
        assert!(gap > FAN_GAP_MM - 1e-6, "{gap} mm between neighbours");
        assert!(gap < FAN_GAP_MM + 1e-6, "{gap} mm between neighbours");
    }
    let (left, right) = (boxes[0].min.x, boxes[6].max.x);
    assert!(
        (left + right).abs() < 1e-6,
        "the row runs {left} to {right}"
    );
    for (i, b) in boxes.iter().enumerate() {
        assert!(b.min.y.abs() < 1e-3, "item {i} stands at {}", b.min.y);
    }
    // A club's shaft stands on `z = 0` and a ball sits there too, so the row is one line deep.
    for ball in &built.balls {
        let place = built.node(&ball.node).unwrap().shelved.point(V3::ZERO);
        assert!(place.z.abs() < 1e-9 && (place.y - BALL_DIAMETER_MM / 2.0).abs() < 1e-9);
    }
}

/// The shelf takes the fan's turn and the fan's height, so a club looks the same on the shelf as in
/// the row in front of the bag, and only where along the row it stands differs.
#[test]
fn a_shelved_club_stands_as_it_does_fanned_out() {
    let input = history();
    let built = shelf(&input);
    for (shelved, given) in built.clubs.iter().zip(&input.clubs) {
        let scene = Scene::build(
            &SceneInput {
                clubs: vec![given.club.clone()],
                ..SceneInput::default()
            },
            Path::new(ROOT),
        )
        .unwrap();
        let fanned = scene.node(&Scene::head_node(shelved.club)).unwrap().fanned;
        let on_shelf = built.node(&shelved.head_node).unwrap().shelved;
        let (a, b) = (fanned.matrix(), on_shelf.matrix());
        for row in 0..3 {
            for col in 0..3 {
                assert!(
                    (a[row][col] - b[row][col]).abs() < 1e-12,
                    "{:?}",
                    shelved.club
                );
            }
        }
        assert!((a[1][3] - b[1][3]).abs() < 1e-9, "{:?}", shelved.club);
        assert!((b[1][3] - FAN_BUTT_Y_MM - shelved.drawing.shaft.length_mm()).abs() < 1e-9);
        assert_eq!(
            built.node(&shelved.shaft_node).unwrap().shelved,
            on_shelf,
            "the head and the shaft share the club's place"
        );
    }
}

#[test]
fn every_name_is_its_entrys_and_never_a_scenes() {
    let input = history();
    let built = shelf(&input);
    let first = &built.clubs[1];
    assert_eq!(
        first.head_node, "shelf.7i.2026-02-01T10:00:00-05:00.head",
        "named by the entry's own spelling"
    );
    assert_eq!(first.shaft_node, "shelf.7i.2026-02-01T10:00:00-05:00.shaft");
    assert_eq!(built.balls[0].node, "shelf.ball.2026-01-04T10:00:00-05:00");
    let names: Vec<&str> = built.nodes.iter().map(|node| node.name.as_str()).collect();
    let mut unique = names.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), names.len(), "{names:?}");

    let scene = Scene::build(
        &SceneInput {
            clubs: vec![input.clubs[1].club.clone()],
            ..SceneInput::default()
        },
        Path::new(ROOT),
    )
    .unwrap();
    for node in &scene.nodes {
        assert!(!names.contains(&node.name.as_str()), "{}", node.name);
    }
}

#[test]
fn a_part_the_shapes_refuse_is_named_and_left_out_of_the_row() {
    let mut input = history();
    input.clubs[2].club.spec.loft_deg = Some(80.0);
    input.balls[0] = ball("2026-01-04T10:00:00-05:00", Some(700));
    let built = shelf(&input);
    assert_eq!(built.undrawn.len(), 2, "{:?}", built.undrawn);
    assert_eq!(
        built.undrawn[0].part,
        ShelfPart::Club(ClubId::SevenIron, at("2026-06-01T10:00:00-05:00"))
    );
    assert!(
        built.undrawn[0].why.contains("a loft of 80"),
        "{}",
        built.undrawn[0].why
    );
    assert_eq!(
        built.undrawn[1].part,
        ShelfPart::Ball(at("2026-01-04T10:00:00-05:00"))
    );
    assert!(
        built.undrawn[1].why.contains("700 dimples"),
        "{}",
        built.undrawn[1].why
    );
    assert_eq!(built.clubs.len(), 4);
    assert_eq!(built.balls.len(), 1);
    assert_eq!(built.nodes.len(), 9);
    // The rest close up: the row is laid out from what is drawn.
    let boxes = item_boxes(&built);
    for pair in boxes.windows(2) {
        assert!((pair[1].min.x - pair[0].max.x - FAN_GAP_MM).abs() < 1e-6);
    }
}

#[test]
fn two_items_of_one_name_are_refused() {
    let mut input = history();
    input.clubs.push(input.clubs[1].clone());
    let refused = Shelf::build(&input, Path::new(ROOT))
        .unwrap_err()
        .to_string();
    assert!(
        refused.contains("the 7i declared at 2026-02-01T10:00:00-05:00 twice"),
        "{refused}"
    );
    let mut input = history();
    input.balls.push(input.balls[0].clone());
    let refused = Shelf::build(&input, Path::new(ROOT))
        .unwrap_err()
        .to_string();
    assert!(refused.contains("twice"), "{refused}");
    // Nothing on the shelf is a shelf too.
    assert!(shelf(&ShelfInput::default()).nodes.is_empty());
}

/// The cache is keyed by what a mesh is built from, so a club put on the shelf reuses the file the
/// bag drew it from, and a ball with no look is the scene's typical ball.
#[test]
fn a_shelved_mesh_is_the_scenes_at_the_same_cache_path_in_its_findings_colours() {
    let navy = Colour::parse("#1f2a44").unwrap();
    let mut input = history();
    input.clubs[1].club.appearance.head_colours = vec![navy.clone()];
    input.clubs[1].club.appearance.finish = Some(Finish::Satin);
    let built = shelf(&input);
    let scene = Scene::build(
        &SceneInput {
            clubs: vec![input.clubs[1].club.clone()],
            ..SceneInput::default()
        },
        Path::new(ROOT),
    )
    .unwrap();
    let (on_shelf, in_scene) = (
        built.node(&built.clubs[1].head_node).unwrap(),
        scene.node(&Scene::head_node(ClubId::SevenIron)).unwrap(),
    );
    assert_eq!(on_shelf.hash, in_scene.hash);
    assert_eq!(on_shelf.gmesh, cache_path(Path::new(ROOT), on_shelf.hash));
    assert_eq!(on_shelf.paints, in_scene.paints);
    assert_eq!(on_shelf.words, in_scene.words);
    let face = on_shelf
        .paints
        .iter()
        .find(|paint| paint.material == "face")
        .unwrap();
    assert_eq!(
        (face.colour.as_ref(), face.finish),
        (Some(&navy), Some(Finish::Satin))
    );
    let typical = built.node(&built.balls[1].node).unwrap();
    assert_eq!(typical.hash, GolfBall::typical().content_hash().unwrap());
    for node in &built.nodes {
        assert_eq!(
            node.gmesh,
            cache_path(Path::new(ROOT), node.hash),
            "{}",
            node.name
        );
    }
}
