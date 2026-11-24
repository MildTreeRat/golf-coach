//! The scene (the M45 plan's P20), measured off the meshes as placed: the fanned row never
//! overlaps, runs driver to putter left to right and stands on the ground in front of the bag; a
//! full bag stays inside C19's budget; each club stands head up through its slot and leans with
//! the bag; the ball sits in its pocket with its print above the rim, or beside a bag with none;
//! what was not chosen is drawn typical, and what the shapes refuse is named and not drawn. Each
//! club's head is its finding's shape or its slot's, on the head's own hosel, and the scene names
//! every node once, at its cache path, with its finding's colours and words. [M45 P20]

mod common;

use std::path::Path;

use common::Axis;
use contracts::club::ClubId;
use contracts::club_spec::{ClubSpec, ShaftMaterial};
use contracts::gear::{Appearance, BagSpec, BagType, BallSpec, Colour, Finding, Finish, HeadShape};
use gear::{
    cache_path, BagInput, BallInput, ClubDrawing, ClubHead, ClubInput, GolfBag, GolfBall,
    IronShape, LetteringRole, Mesh, PutterShape, Scene, SceneInput, SceneNode, Transform,
    UndrawnPart, WedgeSole, WoodShape, FAN_BUTT_Y_MM, FAN_GAP_MM, MOST_CLUBS, SCENE_TRIANGLES,
    TYPICAL_BAG_TYPE, V3,
};

const ROOT: &str = "/data";

fn colour(hex: &str) -> Colour {
    Colour::parse(hex).unwrap()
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

fn club(spec: ClubSpec, appearance: Appearance) -> ClubInput {
    ClubInput { spec, appearance }
}

/// Fourteen clubs with the largest heads the shapes draw: a 460 cc driver, game improvement irons,
/// wide-soled wedges and a mallet, each at its slot's flattest common lie, which swings a toe
/// furthest from its shaft.
fn big_fourteen() -> Vec<ClubInput> {
    let gi = || shaped(HeadShape::GameImprovement);
    let mut driver = spec(ClubId::Driver, 9.0, 56.0, 46.0);
    driver.adjustable_hosel = Some(true);
    vec![
        club(driver, shaped(HeadShape::Driver)),
        club(
            spec(ClubId::ThreeWood, 15.0, 56.0, 43.5),
            shaped(HeadShape::Fairway),
        ),
        club(
            spec(ClubId::FiveWood, 18.0, 56.5, 42.5),
            shaped(HeadShape::Fairway),
        ),
        club(
            spec(ClubId::FourHybrid, 22.0, 57.0, 40.0),
            shaped(HeadShape::Hybrid),
        ),
        club(spec(ClubId::FiveIron, 21.0, 60.0, 38.5), gi()),
        club(spec(ClubId::SixIron, 24.0, 60.5, 38.0), gi()),
        club(spec(ClubId::SevenIron, 27.0, 61.0, 37.5), gi()),
        club(spec(ClubId::EightIron, 31.0, 61.5, 37.0), gi()),
        club(spec(ClubId::NineIron, 36.0, 62.0, 36.5), gi()),
        club(spec(ClubId::PitchingWedge, 41.0, 62.5, 36.0), gi()),
        club(
            spec(ClubId::GapWedge, 50.0, 63.0, 35.5),
            shaped(HeadShape::Wedge),
        ),
        club(
            spec(ClubId::SandWedge, 56.0, 63.5, 35.25),
            shaped(HeadShape::Wedge),
        ),
        club(
            spec(ClubId::LobWedge, 60.0, 63.5, 35.0),
            shaped(HeadShape::Wedge),
        ),
        club(
            spec(ClubId::Putter, 3.0, 70.0, 35.0),
            shaped(HeadShape::MalletPutter),
        ),
    ]
}

/// Every slot, each at its typical numbers and its slot's head: twenty-two clubs, more than a bag
/// holds.
fn every_slot() -> Vec<ClubInput> {
    ClubId::ALL
        .into_iter()
        .map(|id| club(ClubSpec::blank(id), Appearance::default()))
        .collect()
}

fn tour_bag() -> BagInput {
    BagInput {
        make: "Titleist".to_string(),
        spec: BagSpec {
            bag_type: Some(BagType::TourStaff),
            dividers: Some(6),
            pockets: Some(9),
            weight_kg: None,
            straps: Some(2),
            stand_legs: None,
        },
        appearance: Appearance::default(),
    }
}

fn bag_of(bag_type: BagType, pockets: Option<i64>) -> BagInput {
    BagInput {
        make: "Maker".to_string(),
        spec: BagSpec {
            bag_type: Some(bag_type),
            pockets,
            ..BagSpec::default()
        },
        appearance: Appearance::default(),
    }
}

fn scene(input: &SceneInput) -> Scene {
    Scene::build(input, Path::new(ROOT)).unwrap()
}

fn finding(path: &str) -> Finding {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../gear/findings")
        .join(path);
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

fn positions(mesh: &Mesh, place: &Transform) -> Vec<V3> {
    mesh.positions
        .iter()
        .map(|p| place.point(V3::new(p[0].into(), p[1].into(), p[2].into())))
        .collect()
}

fn group_positions(mesh: &Mesh, group: &str, place: &Transform) -> Vec<V3> {
    let group = mesh.group(group).unwrap();
    let range = group.first_index as usize..(group.first_index + group.index_count) as usize;
    let mesh_points: Vec<V3> = positions(mesh, place);
    mesh.indices[range]
        .iter()
        .map(|&i| mesh_points[i as usize])
        .collect()
}

#[derive(Clone, Copy, Debug)]
struct Box3 {
    min: V3,
    max: V3,
}

impl Box3 {
    fn of(points: &[V3]) -> Box3 {
        let mut b = Box3 {
            min: V3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
            max: V3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
        };
        for p in points {
            b.min = V3::new(b.min.x.min(p.x), b.min.y.min(p.y), b.min.z.min(p.z));
            b.max = V3::new(b.max.x.max(p.x), b.max.y.max(p.y), b.max.z.max(p.z));
        }
        b
    }

    fn apart(&self, other: &Box3) -> bool {
        self.max.x < other.min.x
            || other.max.x < self.min.x
            || self.max.y < other.min.y
            || other.max.y < self.min.y
            || self.max.z < other.min.z
            || other.max.z < self.min.z
    }
}

/// A club's head and shaft as they stand fanned out, as one box.
fn fanned_club(scene: &Scene, id: ClubId) -> Box3 {
    let [head, shaft] = club_nodes(scene, id);
    let mut points = positions(&head.mesh, &head.fanned);
    points.extend(positions(&shaft.mesh, &shaft.fanned));
    Box3::of(&points)
}

fn club_nodes(scene: &Scene, id: ClubId) -> [&SceneNode; 2] {
    [
        scene.node(&Scene::head_node(id)).unwrap(),
        scene.node(&Scene::shaft_node(id)).unwrap(),
    ]
}

fn node_box(node: &SceneNode, place: &Transform) -> Box3 {
    Box3::of(&positions(&node.mesh, place))
}

#[test]
fn a_full_bag_of_the_largest_parts_stays_inside_the_scene_budget() {
    let input = SceneInput {
        bag: Some(BagInput {
            spec: BagSpec {
                dividers: Some(15),
                pockets: Some(17),
                ..tour_bag().spec
            },
            ..tour_bag()
        }),
        clubs: big_fourteen(),
        ball: Some(BallInput {
            spec: BallSpec {
                dimples: Some(600),
                ..BallSpec::default()
            },
            appearance: Appearance::default(),
        }),
    };
    let built = scene(&input);
    assert!(built.undrawn.is_empty(), "{:?}", built.undrawn);
    assert_eq!(built.clubs.len(), MOST_CLUBS);
    assert_eq!(built.nodes.len(), 2 + 2 * MOST_CLUBS);
    let triangles = built.triangle_count();
    assert_eq!(
        triangles,
        built
            .nodes
            .iter()
            .map(|n| n.mesh.indices.len() / 3)
            .sum::<usize>()
    );
    assert!(
        triangles <= SCENE_TRIANGLES,
        "{triangles} triangles against {SCENE_TRIANGLES}"
    );
}

#[test]
fn the_fanned_clubs_never_overlap_and_run_driver_to_putter_left_to_right() {
    let sets = [
        ("the largest fourteen", Some(tour_bag()), big_fourteen()),
        ("every slot, typical", None, every_slot()),
        (
            "a stand bag's half set",
            Some(bag_of(BagType::Stand, None)),
            big_fourteen().into_iter().step_by(2).collect(),
        ),
    ];
    for (what, bag, clubs) in sets {
        let ids: Vec<ClubId> = clubs.iter().map(|c| c.spec.club).collect();
        let built = scene(&SceneInput {
            bag,
            clubs,
            ball: None,
        });
        assert!(built.undrawn.is_empty(), "{what}: {:?}", built.undrawn);
        let boxes: Vec<Box3> = ids.iter().map(|&id| fanned_club(&built, id)).collect();
        for (i, a) in boxes.iter().enumerate() {
            for (j, b) in boxes.iter().enumerate().skip(i + 1) {
                assert!(a.apart(b), "{what}: {:?} and {:?} overlap", ids[i], ids[j]);
                // Left to right in bag order, a gap's width apart at their closest.
                assert!(
                    b.min.x - a.max.x >= FAN_GAP_MM - 1e-6,
                    "{what}: {:?} to {:?}: {} mm",
                    ids[i],
                    ids[j],
                    b.min.x - a.max.x
                );
            }
        }
        // Centred across the bag.
        let (left, right) = (boxes[0].min.x, boxes[boxes.len() - 1].max.x);
        assert!((left + right).abs() < 1e-6, "{what}: {left} to {right}");
        // In front of the bag and the ball, wherever they stand.
        for still in [Scene::BAG, Scene::BALL] {
            let node = built.node(still).unwrap();
            let held = node_box(node, &node.fanned);
            for (b, id) in boxes.iter().zip(&ids) {
                assert!(b.min.z > held.max.z, "{what}: {id:?} meets the {still}");
            }
        }
    }
}

#[test]
fn each_fanned_club_stands_upright_on_its_grip_with_its_back_to_the_viewer() {
    let built = scene(&SceneInput {
        clubs: big_fourteen(),
        ..SceneInput::default()
    });
    for scene_club in &built.clubs {
        let [head, shaft] = club_nodes(&built, scene_club.club);
        let axis = Axis::principal(&group_positions(&shaft.mesh, "shaft", &shaft.fanned));
        assert!(
            axis.elevation_deg() > 89.99,
            "{:?}: the shaft stands at {}°",
            scene_club.club,
            axis.elevation_deg()
        );
        let grip = Box3::of(&group_positions(&shaft.mesh, "grip", &shaft.fanned));
        assert!(
            (grip.min.y - FAN_BUTT_Y_MM).abs() < 1e-3,
            "{:?}: the cap is at {}",
            scene_club.club,
            grip.min.y
        );
        let head_box = node_box(head, &head.fanned);
        assert!(head_box.min.y > grip.max.y, "{:?}", scene_club.club);
        // The face looks back toward the bag, so the back faces the viewer at `+z`.
        let out = head.fanned.direction(scene_club.face.out());
        assert!(
            out.z < -0.4,
            "{:?}: the face looks {out:?}",
            scene_club.club
        );
    }
}

#[test]
fn each_club_stands_head_up_through_its_slot_and_leans_with_the_bag() {
    for bag_type in [BagType::Stand, BagType::Cart, BagType::TourStaff] {
        let input = SceneInput {
            bag: Some(bag_of(bag_type, None)),
            clubs: big_fourteen(),
            ball: None,
        };
        let built = scene(&input);
        let drawn = GolfBag::from_spec(&input.bag.as_ref().unwrap().spec)
            .drawn()
            .unwrap();
        let golf_bag = GolfBag::from_spec(&input.bag.as_ref().unwrap().spec);
        let slots = golf_bag.mouth_slots(MOST_CLUBS).unwrap();
        let (rest, up) = (drawn.rest, drawn.rest.direction(V3::Y));
        assert_eq!(built.node(Scene::BAG).unwrap().in_bag, Some(rest));
        for (scene_club, slot) in built.clubs.iter().zip(&slots) {
            let [head, shaft] = club_nodes(&built, scene_club.club);
            let in_bag = shaft.in_bag.unwrap();
            assert_eq!(head.in_bag, Some(in_bag));
            let axis = Axis::principal(&group_positions(&shaft.mesh, "shaft", &in_bag));
            assert!(
                axis.direction.dot(up).abs() > 1.0 - 1e-9,
                "{bag_type:?} {:?}: the shaft is not along the bag's axis",
                scene_club.club
            );
            let at_mouth = rest.point(*slot);
            let off = at_mouth - axis.through;
            let across = (off - axis.direction * off.dot(axis.direction)).length();
            assert!(
                across < 0.05,
                "{bag_type:?} {:?}: {across} mm off its slot",
                scene_club.club
            );
            let base = rest.point(V3::ZERO);
            let cap = group_positions(&shaft.mesh, "grip", &in_bag)
                .iter()
                .map(|p| (*p - base).dot(up))
                .fold(f64::INFINITY, f64::min);
            assert!(
                (cap - golf_bag.butt_rest_y_mm()).abs() < 1e-3,
                "{bag_type:?} {:?}: the cap rests {cap} mm up the bag",
                scene_club.club
            );
            let head_height = positions(&head.mesh, &in_bag)
                .iter()
                .map(|p| (*p - base).dot(up))
                .fold(f64::INFINITY, f64::min);
            assert!(head_height > cap, "{bag_type:?} {:?}", scene_club.club);
            // Its back to the bag's front.
            let out = in_bag.direction(scene_club.face.out());
            assert!(
                out.dot(rest.direction(V3::Z)) < -0.4,
                "{bag_type:?} {:?}",
                scene_club.club
            );
        }
    }
}

#[test]
fn the_ball_sits_in_its_pocket_with_its_print_turned_up_above_the_rim() {
    for bag_type in [BagType::Stand, BagType::Carry] {
        let input = SceneInput {
            bag: Some(bag_of(bag_type, None)),
            clubs: Vec::new(),
            ball: None,
        };
        let built = scene(&input);
        let drawn = GolfBag::from_spec(&input.bag.as_ref().unwrap().spec)
            .drawn()
            .unwrap();
        let ball = built.node(Scene::BALL).unwrap();
        let place = ball.in_bag.unwrap();
        assert_eq!(ball.fanned, place);
        let centre = drawn.rest.point(drawn.ball.unwrap().point(V3::ZERO));
        let b = node_box(ball, &place);
        let middle = (b.min + b.max) * 0.5;
        assert!(
            (middle - centre).length() < 0.1,
            "{bag_type:?}: the ball is {} mm off its pocket",
            (middle - centre).length()
        );
        let print = group_positions(&ball.mesh, GolfBall::PRINT, &place);
        let mean = print.iter().fold(V3::ZERO, |s, &p| s + p) * (1.0 / print.len() as f64);
        let toward = (mean - centre).normalized().unwrap();
        let rise = toward.dot(drawn.rest.direction(V3::Y)).asin().to_degrees();
        assert!(
            (rise - 25.0).abs() < 2.0,
            "{bag_type:?}: the print's middle is {rise}° above the equator"
        );
        assert!(
            toward.dot(drawn.rest.direction(V3::Z)) > 0.8,
            "{bag_type:?}"
        );
    }
}

#[test]
fn a_bag_with_no_pocket_sets_the_ball_down_on_the_ground_beside_it() {
    let built = scene(&SceneInput {
        bag: Some(bag_of(BagType::Stand, Some(0))),
        clubs: Vec::new(),
        ball: None,
    });
    let bag = built.node(Scene::BAG).unwrap();
    let ball = built.node(Scene::BALL).unwrap();
    let (bag_box, ball_box) = (
        node_box(bag, &bag.fanned),
        node_box(ball, &ball.in_bag.unwrap()),
    );
    assert!(ball_box.min.y.abs() < 0.1, "{}", ball_box.min.y);
    assert!(ball_box.min.x > bag_box.max.x, "the ball meets the bag");
}

#[test]
fn what_was_not_chosen_is_drawn_typical_with_no_words_and_no_colours() {
    let built = scene(&SceneInput {
        clubs: vec![club(
            ClubSpec::blank(ClubId::SevenIron),
            Appearance::default(),
        )],
        ..SceneInput::default()
    });
    let bag = built.node(Scene::BAG).unwrap();
    let ball = built.node(Scene::BALL).unwrap();
    assert_eq!(
        bag.hash,
        GolfBag::typical(TYPICAL_BAG_TYPE).content_hash().unwrap()
    );
    assert_eq!(ball.hash, GolfBall::typical().content_hash().unwrap());
    for node in &built.nodes {
        assert!(node.words.is_empty() || node.name == Scene::head_node(ClubId::SevenIron));
        assert!(
            node.paints
                .iter()
                .all(|p| p.colour.is_none() && p.finish.is_none()),
            "{}",
            node.name
        );
    }
    // The 7 iron still carries its mark, which is its slot's and not a finding's.
    let head = built.node(&Scene::head_node(ClubId::SevenIron)).unwrap();
    let texts: Vec<&str> = head.words.iter().map(|w| w.text.as_str()).collect();
    assert_eq!(texts, ["7"]);
}

#[test]
fn a_part_the_shapes_refuse_is_named_with_their_reason_and_the_rest_is_drawn() {
    let mut clubs = big_fourteen();
    clubs[6].spec.loft_deg = Some(80.0); // the 7 iron
    let input = SceneInput {
        bag: Some(tour_bag()),
        clubs,
        ball: Some(BallInput {
            spec: BallSpec {
                dimples: Some(700),
                ..BallSpec::default()
            },
            appearance: Appearance::default(),
        }),
    };
    let built = scene(&input);
    assert_eq!(built.undrawn.len(), 2, "{:?}", built.undrawn);
    assert_eq!(built.undrawn[0].part, UndrawnPart::Ball);
    assert!(
        built.undrawn[0].why.contains("700 dimples"),
        "{}",
        built.undrawn[0].why
    );
    assert_eq!(built.undrawn[1].part, UndrawnPart::Club(ClubId::SevenIron));
    assert!(
        built.undrawn[1].why.contains("a loft of 80"),
        "{}",
        built.undrawn[1].why
    );
    assert!(built.node(Scene::BALL).is_none());
    assert!(built.node(&Scene::head_node(ClubId::SevenIron)).is_none());
    assert!(built.node(&Scene::shaft_node(ClubId::SevenIron)).is_none());
    // The thirteen left fill the first thirteen slots, in bag order.
    let golf_bag = GolfBag::from_spec(&tour_bag().spec);
    let rest = golf_bag.drawn().unwrap().rest;
    let slots = golf_bag.mouth_slots(13).unwrap();
    assert_eq!(built.clubs.len(), 13);
    for (scene_club, slot) in built.clubs.iter().zip(&slots) {
        let shaft = built.node(&scene_club.shaft_node).unwrap();
        let axis = Axis::principal(&group_positions(
            &shaft.mesh,
            "shaft",
            &shaft.in_bag.unwrap(),
        ));
        let off = rest.point(*slot) - axis.through;
        let across = (off - axis.direction * off.dot(axis.direction)).length();
        assert!(across < 0.05, "{:?}", scene_club.club);
    }
}

#[test]
fn a_bag_the_shapes_refuse_holds_no_club_and_the_clubs_stand_only_in_the_row() {
    let input = SceneInput {
        bag: Some(BagInput {
            spec: BagSpec {
                dividers: Some(20),
                ..tour_bag().spec
            },
            ..tour_bag()
        }),
        clubs: big_fourteen(),
        ball: None,
    };
    let built = scene(&input);
    assert_eq!(built.undrawn.len(), 1);
    assert_eq!(built.undrawn[0].part, UndrawnPart::Bag);
    assert!(
        built.undrawn[0].why.contains("20 openings"),
        "{}",
        built.undrawn[0].why
    );
    assert!(built.node(Scene::BAG).is_none());
    for node in &built.nodes {
        if node.name == Scene::BALL {
            let b = node_box(node, &node.fanned);
            assert!(b.min.y.abs() < 0.1 && b.min.x > 0.0);
        } else {
            assert_eq!(node.in_bag, None, "{}", node.name);
        }
    }
}

#[test]
fn a_bag_of_more_than_fourteen_holds_the_first_fourteen_and_fans_them_all() {
    let built = scene(&SceneInput {
        bag: Some(bag_of(BagType::Cart, None)),
        clubs: every_slot(),
        ball: None,
    });
    assert!(built.undrawn.is_empty(), "{:?}", built.undrawn);
    assert_eq!(built.clubs.len(), ClubId::ALL.len());
    for (i, scene_club) in built.clubs.iter().enumerate() {
        assert_eq!(scene_club.club, ClubId::ALL[i]);
        let [head, shaft] = club_nodes(&built, scene_club.club);
        assert_eq!(
            head.in_bag.is_some(),
            i < MOST_CLUBS,
            "{:?}",
            scene_club.club
        );
        assert_eq!(shaft.in_bag, head.in_bag);
    }
}

#[test]
fn two_clubs_in_one_slot_are_refused() {
    let seven = || club(ClubSpec::blank(ClubId::SevenIron), Appearance::default());
    let refused = Scene::build(
        &SceneInput {
            clubs: vec![seven(), seven()],
            ..SceneInput::default()
        },
        Path::new(ROOT),
    );
    assert!(refused
        .unwrap_err()
        .to_string()
        .contains("two clubs in the 7i slot"));
}

#[test]
fn every_node_is_named_once_and_holds_its_parts_mesh_at_its_cache_path() {
    let input = SceneInput {
        bag: Some(tour_bag()),
        clubs: big_fourteen(),
        ball: None,
    };
    let built = scene(&input);
    let mut names: Vec<&str> = built.nodes.iter().map(|n| n.name.as_str()).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), built.nodes.len());
    for node in &built.nodes {
        assert_eq!(
            node.gmesh,
            cache_path(Path::new(ROOT), node.hash),
            "{}",
            node.name
        );
        node.mesh.validate().unwrap();
    }
    let golf_bag = GolfBag::from_spec(&tour_bag().spec);
    let bag = built.node(Scene::BAG).unwrap();
    assert_eq!(bag.hash, golf_bag.content_hash().unwrap());
    assert_eq!(bag.mesh, golf_bag.mesh().unwrap());
    for (input_club, scene_club) in input.clubs.iter().zip(&built.clubs) {
        let drawing = ClubDrawing::new(&input_club.spec, &input_club.appearance);
        assert_eq!(scene_club.drawing, drawing);
        let [head, shaft] = club_nodes(&built, scene_club.club);
        assert_eq!(head.hash, drawing.head.content_hash().unwrap());
        assert_eq!(shaft.hash, drawing.shaft.content_hash().unwrap());
        let drawn = drawing.drawn().unwrap();
        assert_eq!(head.mesh, drawn.head.mesh);
        assert_eq!(shaft.mesh, drawn.shaft);
        assert_eq!(scene_club.face, drawn.head.face);
        assert_eq!(scene_club.head_node, head.name);
        assert_eq!(scene_club.shaft_node, shaft.name);
    }
}

#[test]
fn the_head_is_the_findings_shape_or_the_slots_on_the_heads_own_hosel() {
    let drawing = |spec: ClubSpec, look: Appearance| ClubDrawing::new(&spec, &look);
    // The finding's shape wins over the slot's.
    let blade = drawing(
        spec(ClubId::SevenIron, 34.0, 62.0, 37.0),
        shaped(HeadShape::Blade),
    );
    assert!(matches!(blade.head, ClubHead::Iron(h) if h.shape == IronShape::Blade));
    // A set's pitching wedge is the set's iron.
    let set_pw = drawing(
        spec(ClubId::PitchingWedge, 46.0, 64.0, 35.75),
        shaped(HeadShape::PlayersCavity),
    );
    assert!(matches!(set_pw.head, ClubHead::Iron(h) if h.shape == IronShape::PlayersCavity));
    // A wedge reads its sole off its maker's grind, and one lofted like an iron is a blade.
    let mut vokey = spec(ClubId::SandWedge, 56.0, 64.0, 35.25);
    vokey.make = "Titleist".to_string();
    vokey.grind = "M".to_string();
    let wedge = drawing(vokey, shaped(HeadShape::Wedge));
    assert!(
        matches!(wedge.head, ClubHead::Wedge(h) if h.sole == WedgeSole::for_grind("Titleist", "M"))
    );
    assert_ne!(WedgeSole::for_grind("Titleist", "M"), WedgeSole::Standard);
    let strong = drawing(
        spec(ClubId::GapWedge, 38.0, 64.0, 35.5),
        shaped(HeadShape::Wedge),
    );
    assert!(matches!(strong.head, ClubHead::Iron(h) if h.shape == IronShape::Blade));
    // No shape: the slot's.
    for (id, expected) in [
        (ClubId::Driver, HeadShape::Driver),
        (ClubId::FiveWood, HeadShape::Fairway),
        (ClubId::ThreeHybrid, HeadShape::Hybrid),
        (ClubId::FourIron, HeadShape::Cavity),
        (ClubId::PitchingWedge, HeadShape::Cavity),
        (ClubId::LobWedge, HeadShape::Wedge),
        (ClubId::Putter, HeadShape::BladePutter),
    ] {
        let d = drawing(ClubSpec::blank(id), Appearance::default());
        assert_eq!(d.head.head_shape(), expected, "{id:?}");
    }
    // A wood takes its own shape's hosel, never the driver's, and no volume (the user's decision).
    let mut fairway = spec(ClubId::ThreeWood, 15.0, 57.0, 43.0);
    fairway.adjustable_hosel = Some(true);
    fairway.shaft_material = Some(ShaftMaterial::Graphite);
    let wood = drawing(fairway, Appearance::default());
    let ClubHead::Wood(head) = wood.head else {
        panic!("a 3 wood is a wood")
    };
    assert_eq!(head.shape, WoodShape::Fairway);
    assert_eq!(head.volume_cc, None);
    assert!(head.adjustable_hosel);
    assert_eq!(wood.shaft.hosel, WoodShape::Fairway.hosel());
    assert_eq!(wood.shaft.material, Some(ShaftMaterial::Graphite));
    let mallet = drawing(
        spec(ClubId::Putter, 3.0, 70.0, 34.0),
        shaped(HeadShape::MalletPutter),
    );
    assert!(matches!(mallet.head, ClubHead::Putter(h) if h.shape == PutterShape::Mallet));
    assert_eq!(mallet.shaft.hosel, mallet.head.hosel());
}

#[test]
fn the_words_are_the_findings_and_each_clubs_mark() {
    let look = Appearance {
        badge_text: "T150".to_string(),
        ..shaped(HeadShape::Cavity)
    };
    let mut vokey = spec(ClubId::SandWedge, 56.0, 64.0, 35.25);
    vokey.make = "Titleist".to_string();
    let mut unlofted = ClubSpec::blank(ClubId::LobWedge);
    unlofted.make = "Titleist".to_string();
    let clubs = vec![
        club(
            spec(ClubId::Driver, 10.5, 58.0, 45.75),
            shaped(HeadShape::Driver),
        ),
        club(ClubSpec::blank(ClubId::ThreeWood), Appearance::default()),
        club(ClubSpec::blank(ClubId::FourHybrid), Appearance::default()),
        club(spec(ClubId::SevenIron, 33.0, 62.0, 37.0), look.clone()),
        club(spec(ClubId::PitchingWedge, 46.0, 64.0, 35.75), look),
        club(vokey, shaped(HeadShape::Wedge)),
        club(unlofted, shaped(HeadShape::Wedge)),
        club(
            ClubSpec::blank(ClubId::Putter),
            Appearance {
                badge_text: "Newport".to_string(),
                ..Appearance::default()
            },
        ),
    ];
    let pro_v1 = finding("ball/ball-titleist-pro-v1-2025.json");
    let mut ball = BallInput::from_finding(&pro_v1, None).unwrap();
    ball.appearance.print_text = "Pro V1".to_string();
    ball.appearance.print_colours = vec![colour("#000000")];
    let hoofer = finding("bag/bag-ping-hoofer-14.json");
    let built = scene(&SceneInput {
        bag: BagInput::from_finding(&hoofer, Some("navy-grey")),
        clubs,
        ball: Some(ball),
    });
    let words = |name: &str| -> Vec<(LetteringRole, String)> {
        let mut words: Vec<_> = built
            .node(name)
            .unwrap()
            .words
            .iter()
            .map(|w| (w.region.role, w.text.clone()))
            .collect();
        words.sort_by_key(|(role, _)| format!("{role:?}"));
        words
    };
    let slot = |text: &str| (LetteringRole::Slot, text.to_string());
    let badge = |text: &str| (LetteringRole::Badge, text.to_string());
    assert_eq!(words(&Scene::head_node(ClubId::Driver)), [slot("10.5°")]);
    // A driver whose loft is not known carries no number: a typical one would be a claim.
    let unknown_driver = scene(&SceneInput {
        clubs: vec![club(ClubSpec::blank(ClubId::Driver), Appearance::default())],
        ..SceneInput::default()
    });
    let driver = unknown_driver
        .node(&Scene::head_node(ClubId::Driver))
        .unwrap();
    assert!(driver.words.is_empty());
    assert_eq!(words(&Scene::head_node(ClubId::ThreeWood)), [slot("3")]);
    assert_eq!(words(&Scene::head_node(ClubId::FourHybrid)), [slot("4H")]);
    assert_eq!(
        words(&Scene::head_node(ClubId::SevenIron)),
        [badge("T150"), slot("7")]
    );
    assert_eq!(
        words(&Scene::head_node(ClubId::PitchingWedge)),
        [badge("T150"), slot("P")]
    );
    assert_eq!(words(&Scene::head_node(ClubId::SandWedge)), [slot("56")]);
    assert_eq!(words(&Scene::head_node(ClubId::LobWedge)), [slot("L")]);
    assert_eq!(words(&Scene::head_node(ClubId::Putter)), [badge("Newport")]);
    assert_eq!(
        words(Scene::BAG),
        [(LetteringRole::Maker, "PING".to_string())]
    );
    let ball = built.node(Scene::BALL).unwrap();
    assert_eq!(ball.words.len(), 1);
    assert_eq!(ball.words[0].region.role, LetteringRole::Print);
    assert_eq!(ball.words[0].text, "Pro V1");
    assert_eq!(ball.words[0].colour, Some(colour("#000000")));
    for node in &built.nodes {
        for w in &node.words {
            assert!(node.mesh.group(w.region.group).is_some(), "{}", node.name);
        }
    }
}

#[test]
fn the_paints_take_the_findings_colours_material_by_material() {
    let (red, white, black, grey) = (
        colour("#cc0000"),
        colour("#ffffff"),
        colour("#111111"),
        colour("#888888"),
    );
    let look = Appearance {
        head_shape: Some(HeadShape::Driver),
        finish: Some(Finish::Satin),
        head_colours: vec![black.clone(), red.clone()],
        shaft_colour: Some(grey.clone()),
        ferrule_colour: Some(red.clone()),
        grip_colours: vec![black.clone(), white.clone()],
        ..Appearance::default()
    };
    let iron_look = Appearance {
        head_shape: Some(HeadShape::Cavity),
        finish: Some(Finish::Chrome),
        head_colours: vec![grey.clone()],
        ..Appearance::default()
    };
    let mut driver = spec(ClubId::Driver, 10.5, 58.0, 45.75);
    driver.adjustable_hosel = Some(true);
    driver.shaft_material = Some(ShaftMaterial::Graphite);
    let built = scene(&SceneInput {
        bag: Some(BagInput {
            appearance: Appearance {
                panel_colours: vec![white.clone(), red.clone()],
                ..Appearance::default()
            },
            ..bag_of(BagType::Stand, None)
        }),
        clubs: vec![
            club(driver, look),
            club(spec(ClubId::SevenIron, 33.0, 62.0, 37.0), iron_look),
        ],
        ball: Some(BallInput {
            spec: BallSpec::default(),
            appearance: Appearance {
                cover_colour: Some(colour("#ffee00")),
                ..Appearance::default()
            },
        }),
    });
    let paint = |name: &str, material: &str| {
        let p = built
            .node(name)
            .unwrap()
            .paints
            .iter()
            .find(|p| p.material == material)
            .unwrap_or_else(|| panic!("{name} has no {material}"))
            .clone();
        (p.colour, p.finish)
    };
    let driver = Scene::head_node(ClubId::Driver);
    assert_eq!(
        paint(&driver, "face"),
        (Some(black.clone()), Some(Finish::Satin))
    );
    assert_eq!(
        paint(&driver, "head"),
        (Some(black.clone()), Some(Finish::Satin))
    );
    assert_eq!(paint(&driver, "crown"), (Some(red.clone()), None));
    assert_eq!(paint(&driver, "badge"), (Some(red.clone()), None));
    assert_eq!(paint(&driver, "sleeve"), (None, None));
    let shaft = Scene::shaft_node(ClubId::Driver);
    assert_eq!(paint(&shaft, "graphite"), (Some(grey.clone()), None));
    assert_eq!(paint(&shaft, "ferrule"), (Some(red.clone()), None));
    assert_eq!(paint(&shaft, "grip"), (Some(black.clone()), None));
    let seven = Scene::head_node(ClubId::SevenIron);
    assert_eq!(
        paint(&seven, "head"),
        (Some(grey.clone()), Some(Finish::Chrome))
    );
    // With one head colour, the badge is drawn as the head.
    assert_eq!(
        paint(&seven, "badge"),
        (Some(grey.clone()), Some(Finish::Chrome))
    );
    assert_eq!(paint(&seven, "groove"), (None, None));
    // Two panel colours: the third, `trim`, repeats from the first.
    assert_eq!(paint(Scene::BAG, "panel"), (Some(white.clone()), None));
    assert_eq!(paint(Scene::BAG, "accent"), (Some(red.clone()), None));
    assert_eq!(paint(Scene::BAG, "trim"), (Some(white.clone()), None));
    assert_eq!(paint(Scene::BAG, "lining"), (None, None));
    assert_eq!(paint(Scene::BALL, "cover"), (Some(colour("#ffee00")), None));
    // One paint per material each mesh names, and none it does not.
    for node in &built.nodes {
        let mut named: Vec<&str> = node
            .mesh
            .groups
            .iter()
            .map(|g| g.material.as_str())
            .collect();
        named.sort();
        named.dedup();
        let mut painted: Vec<&str> = node.paints.iter().map(|p| p.material.as_str()).collect();
        painted.sort();
        assert_eq!(painted, named, "{}", node.name);
    }
}

#[test]
fn the_committed_findings_draw_a_whole_scene() {
    let t150 = finding("club_set/club-set-titleist-t150-2023.json");
    let hybrids = finding("club_set/club-set-cobra-king-tec-hybrid-2025.json");
    let r9 = finding("club_set/club-set-taylormade-r9-460-2009.json");
    let mut clubs: Vec<ClubInput> = Vec::new();
    for (set, variant) in [(&r9, Some("10-5")), (&hybrids, None), (&t150, None)] {
        let look = set.appearance_for(variant).unwrap();
        for spec in set.clubs_for(variant).unwrap() {
            if clubs.iter().all(|c| c.spec.club != spec.club) {
                clubs.push(club(spec.clone(), look.clone()));
            }
        }
    }
    clubs.truncate(MOST_CLUBS);
    let built = scene(&SceneInput {
        bag: BagInput::from_finding(&finding("bag/bag-ping-hoofer-14.json"), None),
        clubs,
        ball: BallInput::from_finding(&finding("ball/ball-titleist-pro-v1-2025.json"), None),
    });
    assert!(built.undrawn.is_empty(), "{:?}", built.undrawn);
    // The T150's slots with no loft are drawn at the table's, and say so.
    let typical: Vec<ClubId> = built
        .clubs
        .iter()
        .filter(|c| !c.drawing.typical().is_empty())
        .map(|c| c.club)
        .collect();
    assert!(!typical.is_empty());
    assert!(typical
        .iter()
        .all(|id| t150.clubs.iter().any(|s| s.club == *id)));
    assert!(built.triangle_count() <= SCENE_TRIANGLES);
}

#[test]
fn a_placements_matrix_is_its_point_and_direction() {
    let place = Transform::rotation(V3::new(1.0, 2.0, 3.0), 0.7)
        .unwrap()
        .then(Transform::translation(V3::new(10.0, -4.0, 2.5)));
    let m = place.matrix();
    assert_eq!(m[3], [0.0, 0.0, 0.0, 1.0]);
    let p = V3::new(3.0, -1.0, 7.0);
    let by_matrix = |w: f64| {
        let v = [p.x, p.y, p.z, w];
        let row = |r: [f64; 4]| r.iter().zip(v).map(|(a, b)| a * b).sum::<f64>();
        V3::new(row(m[0]), row(m[1]), row(m[2]))
    };
    assert!((by_matrix(1.0) - place.point(p)).length() < 1e-12);
    assert!((by_matrix(0.0) - place.direction(p)).length() < 1e-12);
}
