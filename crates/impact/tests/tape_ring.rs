//! The ring finder, on synthetic photos of a label stuck on a club. [M47 P2]
//!
//! Each photo is drawn by `tape_scene` through a pinhole camera, so where the printed ring and cross
//! land is the camera's answer, and the finder never sees it. The real-photo check is the 30 range
//! photos of 2026-11-14, run by hand at P2 (the M47 plan's P2 findings) and gated from P5.

mod tape_scene;

use impact::tape::{find_ring, Ring, RingMiss, STRIKEPRO_DRIVER, STRIKEPRO_HYBRID, STRIKEPRO_IRON};
use tape_scene::{keep, ring_radius_mm, tilted_poses, Camera, Mark, Scene};

/// How far the found centre may lie from the cross's true place in the photo, pixels. The scenes
/// sample about 5 pixels a millimetre at 200 mm, so this is about a seventh of a millimetre.
const CENTRE_WITHIN_PX: f64 = 0.75;

/// How far any point of the printed ring may lie from the found ellipse, pixels.
const CURVE_WITHIN_PX: f64 = 0.6;

/// Draws the scene, finds its ring, and holds it to the camera's truth.
fn found(scene: &Scene, name: &str) -> Ring {
    let photo = scene.draw();
    let ring = match find_ring(&photo) {
        Ok(ring) => ring,
        Err(miss) => {
            keep(&photo, name);
            panic!("{name}: no ring ({miss:?})");
        }
    };
    let truth = scene.photo_of([0.0, 0.0]);
    let off = (ring.centre[0] - truth[0]).hypot(ring.centre[1] - truth[1]);
    assert!(
        off <= CENTRE_WITHIN_PX,
        "{name}: centre {off:.2} px off ({ring:?})"
    );
    let radius = ring_radius_mm(scene.label);
    let worst = (0..36)
        .map(|i| {
            let a = f64::from(i) * std::f64::consts::TAU / 36.0;
            ring.conic
                .distance(scene.photo_of([radius * a.cos(), radius * a.sin()]))
        })
        .fold(0.0, f64::max);
    assert!(
        worst <= CURVE_WITHIN_PX,
        "{name}: the ring lies {worst:.2} px off the ellipse"
    );
    ring
}

#[test]
fn every_label_type_face_on_has_its_ring_and_cross_found() {
    for label in [&STRIKEPRO_DRIVER, &STRIKEPRO_HYBRID, &STRIKEPRO_IRON] {
        let ring = found(&Scene::new(label, Camera::face_on(200.0)), label.id);
        assert!(
            ring.arms_met,
            "{}: a clean cross gives the centre",
            label.id
        );
        assert!(ring.coverage >= 0.95, "{}: {ring:?}", label.id);
    }
}

#[test]
fn the_ring_is_found_at_every_turn_of_the_photo() {
    // The club held any way: the M47 plan's D1.
    for roll in (0..360).step_by(30) {
        let camera = Camera::new(0.0, 0.0, f64::from(roll), 200.0, [0.0, 0.0]);
        found(
            &Scene::new(&STRIKEPRO_IRON, camera),
            &format!("roll_{roll}"),
        );
    }
}

#[test]
fn the_ring_is_found_tilted_as_far_as_the_tilted_poses_go_either_way_up() {
    for (k, pose) in tilted_poses().iter().enumerate() {
        found(&pose.scene(), &format!("pose_{k}"));
    }
}

#[test]
fn a_mark_across_the_ring_and_one_arm_still_leaves_it_found() {
    let mut scene = Scene::new(
        &STRIKEPRO_IRON,
        Camera::new(15.0, -10.0, 40.0, 200.0, [0.0, 0.0]),
    );
    let r = ring_radius_mm(scene.label);
    scene.marks = vec![Mark {
        centre_mm: [r * 0.7, -r * 0.7],
        radius_mm: 4.5,
    }];
    found(&scene, "mark_on_ring");
}

#[test]
fn a_photo_with_no_label_has_no_ring() {
    let mut scene = Scene::new(&STRIKEPRO_IRON, Camera::face_on(200.0));
    scene.no_label = true;
    let miss = find_ring(&scene.draw()).expect_err("no label, no ring");
    assert!(
        matches!(miss, RingMiss::NoRed | RingMiss::NoRing),
        "{miss:?}"
    );
}

#[test]
fn two_labels_in_one_photo_are_refused_and_not_chosen_between() {
    let mut scene = Scene::new(&STRIKEPRO_IRON, Camera::face_on(260.0));
    scene.label_at_mm = [-20.0, 0.0];
    scene.second_label_at_mm = Some([20.0, 0.0]);
    assert_eq!(find_ring(&scene.draw()), Err(RingMiss::Ambiguous));
}

#[test]
fn a_photo_that_is_not_pixels_has_no_ring() {
    let photo = impact::Frame {
        width: 10,
        height: 10,
        rgb: vec![0; 7],
    };
    assert_eq!(find_ring(&photo), Err(RingMiss::NoRed));
}
