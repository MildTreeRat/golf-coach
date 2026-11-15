//! The line finder, on synthetic photos of a powder line on dormant grass. [M44 P18]
//!
//! Each photo is drawn by `powder_scene`, so where the line lies is the test's to know, and the
//! finder never sees it. The real-photo check is P16's 12 photos of 2026-11-14, read by eye through
//! `golf-lab read-powder --review` at P18 (the M44 plan's P18 findings), and gated from P22.
//!
//! **The bound**, on every scene here: the found line's turn within [`TURN_WITHIN_DEG`] of the drawn
//! line's, the drawn line's middle within [`AXIS_WITHIN_SHARE`] of the drawn width from the found
//! line, and each found end within [`END_WITHIN_SHARE`] of the photo's long side from the drawn end
//! it stands for. At P18 the worst of the scenes were 0.15°, 0.05 of the width and 0.008 of the
//! long side, and the bound is about half as much again.

mod powder_scene;

use impact::powder::{find_line, recentre, FoundLine};
use powder_scene::{keep, Blob, Divot, Line, Scene};

/// How far the found turn may lie from the drawn line's, degrees.
const TURN_WITHIN_DEG: f64 = 0.25;

/// How far the drawn line's middle may lie from the found line, as a share of the drawn width.
const AXIS_WITHIN_SHARE: f64 = 0.1;

/// How far each found end may lie from its drawn end, as a share of the photo's long side: about
/// one stretch of the band search's (`BIN_SHARE` of the working copy's short side).
const END_WITHIN_SHARE: f64 = 0.012;

/// The distance from `point` to the found line, extended both ways.
fn off_axis(line: &FoundLine, point: [f64; 2]) -> f64 {
    let [a, b] = line.ends;
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    ((point[0] - a[0]) * dy - (point[1] - a[1]) * dx).abs() / dx.hypot(dy)
}

/// Draws the scene, finds its line, and holds it to the drawn `truth` within the bound.
fn found(scene: &Scene, truth: &Line, name: &str) -> FoundLine {
    let photo = scene.draw();
    let Some(line) = find_line(&photo) else {
        keep(&photo, name);
        panic!("{name}: no line");
    };
    let fail = |what: String| -> ! {
        keep(&photo, name);
        panic!("{name}: {what} ({line:?})");
    };
    let mut turn_off = (line.turn_deg() - truth.turn_deg()).abs();
    // Across the photo the two turns are 90° and just past −90°: the same line.
    if turn_off > 90.0 {
        turn_off = 180.0 - turn_off;
    }
    if turn_off > TURN_WITHIN_DEG {
        fail(format!("turn {turn_off:.2}° off"));
    }
    let off = off_axis(&line, truth.centre);
    if off > AXIS_WITHIN_SHARE * truth.width_px {
        fail(format!("middle {off:.2} px off the axis"));
    }
    let long = scene.width.max(scene.height) as f64;
    let [p, q] = truth.ends();
    let distance = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    let worst = (distance(line.ends[0], p).max(distance(line.ends[1], q)))
        .min(distance(line.ends[0], q).max(distance(line.ends[1], p)));
    if worst > END_WITHIN_SHARE * long {
        fail(format!("an end {worst:.1} px off"));
    }
    line
}

#[test]
fn a_line_up_the_photo_is_found_end_to_end_with_no_turn() {
    let truth = Line::new([300.0, 400.0], 0.0, 520.0, 16.0);
    let line = found(&Scene::grass(600, 800).with_line(truth), &truth, "up");
    assert!(line.turn_deg().abs() < TURN_WITHIN_DEG);
    assert!(
        line.ends[0][1] < line.ends[1][1],
        "the up end first: {line:?}"
    );
    assert!(
        (8.0..=48.0).contains(&line.width_px),
        "a band from the ladder within a third of the drawn width each way: {line:?}"
    );
}

#[test]
fn a_line_at_any_turn_is_found_and_its_turn_stands_it_up() {
    for angle in [
        0.0, 7.0, 20.0, 33.0, 45.0, 58.0, 71.0, 84.0, 90.0, 97.0, 115.0, 135.0, 152.0, 169.0, 178.0,
    ] {
        let truth = Line::new([400.0, 300.0], angle, 440.0, 14.0);
        let scene = Scene::grass(800, 600).with_line(truth);
        let line = found(&scene, &truth, &format!("turn-{angle}"));
        // The recentre: turned by the line's turn, both its ends lie on one column, the up end on top.
        let turned = recentre(&scene.draw(), &line, 1000);
        let [up, down] = line.ends.map(|end| turned.map.from_photo_px(end).unwrap());
        assert!(
            (up[0] - down[0]).abs() < 0.5,
            "{angle}°: turned ends {up:?} {down:?}"
        );
        assert!(up[1] < down[1], "{angle}°: the up end on top");
    }
}

#[test]
fn a_line_broken_by_a_divot_is_one_line_across_it() {
    let truth = Line::new([400.0, 300.0], 90.0, 600.0, 14.0);
    let mut scene = Scene::grass(800, 600).with_line(truth);
    // A divot across the line's middle, wider than a fifth of the photo.
    scene.divots.push(Divot {
        centre: [420.0, 290.0],
        angle_deg: 10.0,
        length_px: 260.0,
        width_px: 130.0,
    });
    let line = found(&scene, &truth, "divot");
    assert!(line.length_px() > 560.0, "{line:?}");
}

#[test]
fn shoes_balls_a_stick_and_grass_are_no_line() {
    let mut scene = Scene::grass(600, 800);
    scene.shoes = shoes();
    scene.balls = vec![([300.0, 500.0], 14.0), ([90.0, 700.0], 15.0)];
    scene.sticks = vec![([[40.0, 250.0], [560.0, 260.0]], 8.0)];
    let photo = scene.draw();
    if let Some(line) = find_line(&photo) {
        keep(&photo, "things");
        panic!("a line in a photo with none: {line:?}");
    }
    assert_eq!(
        find_line(&Scene::grass(600, 800).draw()),
        None,
        "bare grass"
    );
}

/// Two white shoes inside the frame, side by side, toes up the photo, as the golfer stands at
/// address with the camera held low.
fn shoes() -> Vec<Blob> {
    [170.0, 330.0]
        .map(|x| Blob {
            centre: [x, 150.0],
            angle_deg: 0.0,
            length_px: 190.0,
            width_px: 72.0,
        })
        .to_vec()
}

#[test]
fn beside_shoes_a_ball_and_a_stick_the_line_is_still_the_line() {
    let truth = Line::new([300.0, 560.0], 84.0, 460.0, 12.0);
    let mut scene = Scene::grass(600, 800).with_line(truth);
    scene.shoes = shoes();
    scene.balls = vec![([420.0, 530.0], 14.0)];
    scene.sticks = vec![([[40.0, 330.0], [560.0, 340.0]], 8.0)];
    found(&scene, &truth, "beside-things");
}

#[test]
fn a_white_thing_off_the_lines_end_does_not_turn_it() {
    // IMG_3005's case: a short, wide line, and the powder can's white label up the photo off its
    // end and a little to one side, so a band through both holds more line than the line alone.
    // Without step 3 (solid things taken out) this line is found through the label, 9° off.
    let truth = Line {
        cover: 0.85,
        ..Line::new([330.0, 600.0], 0.0, 170.0, 30.0)
    };
    let mut scene = Scene::grass(600, 800).with_line(truth);
    scene.shoes = vec![Blob {
        centre: [280.0, 300.0],
        angle_deg: 0.0,
        length_px: 80.0,
        width_px: 56.0,
    }];
    found(&scene, &truth, "label-in-line");
}

#[test]
fn a_dense_piece_and_a_sparse_one_across_a_trough_are_one_line() {
    // IMG_3008's case: an old line broken by a trough, a short dense piece on one side and a sparse
    // one on the other. The sparse piece is only weak line (step 5), which counts beside the strong:
    // without it, the dense piece alone is answered, with an end 330 px short.
    let truth = Line::new([400.0, 300.0], 90.0, 420.0, 22.0);
    let dense = Line {
        cover: 0.8,
        ..Line::new([235.0, 300.0], 90.0, 90.0, 22.0)
    };
    let sparse = Line {
        cover: 0.12,
        ..Line::new([540.0, 300.0], 90.0, 140.0, 22.0)
    };
    let mut scene = Scene::grass(800, 600).with_line(dense).with_line(sparse);
    scene.divots.push(Divot {
        centre: [375.0, 300.0],
        angle_deg: 0.0,
        length_px: 420.0,
        width_px: 150.0,
    });
    found(&scene, &truth, "dense-and-sparse");
}

#[test]
fn the_fresh_line_is_found_over_an_older_one_broken_by_a_trough() {
    let truth = Line::new([400.0, 420.0], 90.0, 520.0, 14.0);
    let old = Line {
        cover: 0.35,
        ..Line::new([400.0, 220.0], 92.0, 520.0, 14.0)
    };
    let mut scene = Scene::grass(800, 600).with_line(truth).with_line(old);
    // The trough across the old line only, running up the photo to the fresh line.
    scene.divots.push(Divot {
        centre: [400.0, 180.0],
        angle_deg: 0.0,
        length_px: 380.0,
        width_px: 200.0,
    });
    found(&scene, &truth, "fresh-over-old");
}

#[test]
fn a_sparse_line_is_found_and_a_short_one_or_a_spill_is_not() {
    let faint = Line {
        cover: 0.35,
        ..Line::new([300.0, 400.0], 12.0, 400.0, 10.0)
    };
    found(&Scene::grass(600, 800).with_line(faint), &faint, "faint");

    // Under a tenth of the short side.
    let short = Line::new([300.0, 400.0], 12.0, 40.0, 10.0);
    let photo = Scene::grass(600, 800).with_line(short).draw();
    assert_eq!(find_line(&photo), None, "too short");

    // A spill: as wide as it is long.
    let spill = Line::new([300.0, 400.0], 30.0, 120.0, 110.0);
    let photo = Scene::grass(600, 800).with_line(spill).draw();
    assert_eq!(find_line(&photo), None, "a spill");
}

#[test]
fn a_large_photo_is_read_on_its_working_copy_and_answered_in_its_own_pixels() {
    // 1800 × 2400 is cut into 4 × 4 blocks; the answer is in the photo's pixels all the same.
    let truth = Line::new([900.0, 1300.0], 77.0, 1500.0, 40.0);
    found(&Scene::grass(1800, 2400).with_line(truth), &truth, "large");
}
