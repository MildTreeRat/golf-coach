//! The scale ball and the target's side, on synthetic photos of a powder line on dormant grass.
//! [M44 P19]
//!
//! Each photo is drawn by `powder_scene`, so where the ball and the divot lie is the test's to know.
//! The real-photo check is P16's 12 photos of 2026-11-14, read by eye through `golf-lab read-powder
//! --review` at P19 (the M44 plan's P19 findings), and gated from P22.
//!
//! **The bound**, on every scene here: the found ball's centre within [`CENTRE_WITHIN_SHARE`] of its
//! drawn radius from the drawn centre, and its radius within [`RADIUS_WITHIN_SHARE`] of the drawn
//! radius; and the side's `toward` within [`TOWARD_WITHIN_DEG`] of the drawn line's normal on the
//! target's side. At P19 the worst of the scenes were 0.002 of the radius, 0.009 of it, and 0.03°.
//! The ball's bound is wider than that by design: a real ball is shaded, striped and crossed by
//! blades, and a scene's is not, so the bound holds the method and P16's photos hold the tuning.

mod powder_scene;

use impact::powder::{
    divot_reach, find_line, find_scale_ball, read_powder, FoundLine, PowderOutcome, PowderRefusal,
    ScaleBall, SideFrom, TargetSide, BALL_DIAMETER_IN,
};
use impact::Frame;
use powder_scene::{keep, Divot, Line, Scene};

/// How far the found centre may lie from the drawn one, as a share of the drawn radius.
const CENTRE_WITHIN_SHARE: f64 = 0.05;

/// How far the found radius may lie from the drawn one, as a share of it.
const RADIUS_WITHIN_SHARE: f64 = 0.02;

/// How far the side's direction may lie from the drawn line's normal, degrees.
const TOWARD_WITHIN_DEG: f64 = 0.5;

/// The drawn ball's radius on every scene but the sizes test: 20 px, so 23.8 px an inch.
const RADIUS: f64 = 20.0;

/// A scene on an 800 × 800 photo: a line through its middle at `angle_deg`, 480 px long, and the
/// next ball just beyond the line's end at the far end of `+along`, a quarter of a diameter off it.
fn scene(angle_deg: f64) -> (Scene, Line, [f64; 2]) {
    let line = Line::new([400.0, 400.0], angle_deg, 480.0, 16.0);
    let along = line.along();
    let reach = line.length_px / 2.0 + 1.5 * RADIUS;
    let ball = [400.0 + along[0] * reach, 400.0 + along[1] * reach];
    let mut scene = Scene::grass(800, 800).with_line(line);
    scene.balls.push((ball, RADIUS));
    (scene, line, ball)
}

/// The drawn line's normal, a quarter turn clockwise from `along`: its right as drawn.
fn normal(line: &Line) -> [f64; 2] {
    let [x, y] = line.along();
    [-y, x]
}

/// The photo's pixels an inch at the drawn ball.
fn ppi() -> f64 {
    2.0 * RADIUS / BALL_DIAMETER_IN
}

/// A divot across the line's middle, its long axis across the line: `from_in` to `to_in` inches
/// along `toward` from the line's axis, 2 in wide.
fn divot(line: &Line, toward: [f64; 2], from_in: f64, to_in: f64) -> Divot {
    let middle = (from_in + to_in) / 2.0 * ppi();
    let n = normal(line);
    Divot {
        centre: [
            line.centre[0] + toward[0] * middle,
            line.centre[1] + toward[1] * middle,
        ],
        angle_deg: n[0].atan2(-n[1]).to_degrees(),
        length_px: (to_in - from_in) * ppi(),
        width_px: 2.0 * ppi(),
    }
}

fn found_line(photo: &Frame, name: &str) -> FoundLine {
    find_line(photo).unwrap_or_else(|| {
        keep(photo, name);
        panic!("{name}: no line")
    })
}

/// Holds a found ball to the drawn one within the bound.
fn holds_ball(ball: &ScaleBall, centre: [f64; 2], radius: f64, name: &str) {
    let off = (ball.centre_px[0] - centre[0]).hypot(ball.centre_px[1] - centre[1]);
    assert!(
        off <= CENTRE_WITHIN_SHARE * radius,
        "{name}: centre {off:.2} px off ({ball:?})"
    );
    assert!(
        (ball.radius_px - radius).abs() <= RADIUS_WITHIN_SHARE * radius,
        "{name}: radius {:.2} for {radius} ({ball:?})",
        ball.radius_px
    );
}

/// Holds a side to a drawn direction within the bound.
fn holds_side(side: &TargetSide, toward: [f64; 2], name: &str) {
    let dot = side.toward[0] * toward[0] + side.toward[1] * toward[1];
    let off = dot.clamp(-1.0, 1.0).acos().to_degrees();
    assert!(
        off <= TOWARD_WITHIN_DEG,
        "{name}: toward {off:.2}° off ({side:?})"
    );
}

/// The reader's answer past the side: P19's stand-in `no_new_divot`, with the line, the ball and
/// the side and no strip, until P20 cuts it. Returns the side.
fn read_side(photo: &Frame, given: Option<[f64; 2]>, name: &str) -> TargetSide {
    match read_powder(photo, None, given) {
        PowderOutcome::NotRead {
            reason: PowderRefusal::NoNewDivot,
            line: Some(_),
            ball: Some(_),
            side: Some(side),
            strip: None,
        } => side,
        outcome => {
            keep(photo, name);
            panic!("{name}: {outcome:?}")
        }
    }
}

// --- The ball ------------------------------------------------------------------------------------

#[test]
fn the_ball_by_the_line_is_found_at_any_turn_and_any_size() {
    for angle in [0.0, 37.0, 90.0, 151.0] {
        let (scene, _, centre) = scene(angle);
        let photo = scene.draw();
        let name = format!("ball-{angle}");
        let line = found_line(&photo, &name);
        let Some(ball) = find_scale_ball(&photo, &line) else {
            keep(&photo, &name);
            panic!("{name}: no ball");
        };
        holds_ball(&ball, centre, RADIUS, &name);
    }
    // From as far as P16's IMG_2999 to as near as IMG_3014, at the photo's scale.
    for radius in [9.0, 35.0, 70.0] {
        let line = Line::new([400.0, 400.0], 0.0, 480.0, 16.0);
        let centre = [400.0 + 2.5 * radius, 400.0 + 200.0];
        let mut scene = Scene::grass(800, 800).with_line(line);
        scene.balls.push((centre, radius));
        let photo = scene.draw();
        let name = format!("ball-r{radius}");
        let line = found_line(&photo, &name);
        let ball = find_scale_ball(&photo, &line).unwrap_or_else(|| {
            keep(&photo, &name);
            panic!("{name}: no ball")
        });
        holds_ball(&ball, centre, radius, &name);
        assert!(
            (ball.px_per_in() - 2.0 * radius / BALL_DIAMETER_IN).abs() <= 0.03 * ball.px_per_in()
        );
    }
}

#[test]
fn a_basket_and_loose_balls_further_off_are_passed_over_for_the_ball_by_the_line() {
    let (mut scene, _, centre) = scene(0.0);
    // A basket: seven balls touching, one ragged run of yellow.
    for (dx, dy) in [
        (0.0, 0.0),
        (38.0, 0.0),
        (-38.0, 0.0),
        (19.0, 33.0),
        (-19.0, 33.0),
        (19.0, -33.0),
        (-19.0, -33.0),
    ] {
        scene.balls.push(([140.0 + dx, 640.0 + dy], RADIUS));
    }
    // Loose balls by the basket, six and more diameters from the line.
    scene.balls.push(([150.0, 520.0], RADIUS));
    scene.balls.push(([120.0, 470.0], RADIUS));
    let photo = scene.draw();
    let line = found_line(&photo, "basket");
    let ball = find_scale_ball(&photo, &line).expect("the next ball");
    holds_ball(&ball, centre, RADIUS, "basket");
}

#[test]
fn no_ball_by_the_line_is_no_scale_with_the_line() {
    let line = Line::new([400.0, 400.0], 0.0, 480.0, 16.0);
    let mut scene = Scene::grass(800, 800).with_line(line);
    // Four diameters from the line's segment, past BALL_MAX_GAP.
    scene
        .balls
        .push(([400.0 + 20.0 + 4.0 * 40.0 + 2.0, 300.0], RADIUS));
    // An orange stick and white shoes beside the line are no ball either.
    scene.sticks.push(([[300.0, 700.0], [500.0, 700.0]], 8.0));
    let photo = scene.draw();
    match read_powder(&photo, None, None) {
        PowderOutcome::NotRead {
            reason: PowderRefusal::NoScale,
            line: Some(_),
            ball: None,
            side: None,
            strip: None,
        } => {}
        outcome => {
            keep(&photo, "no-ball");
            panic!("{outcome:?}")
        }
    }
}

// --- The side -----------------------------------------------------------------------------------

#[test]
fn a_divot_running_further_onto_one_side_gives_that_side_at_any_turn() {
    for angle in [0.0, 25.0, 90.0, 118.0, 179.0] {
        for flip in [1.0, -1.0] {
            let (mut scene, line, _) = scene(angle);
            let n = normal(&line);
            let toward = [flip * n[0], flip * n[1]];
            // A fat start an inch before the line, and 4 in after it.
            scene.divots.push(divot(&line, toward, -1.0, 4.0));
            let photo = scene.draw();
            let name = format!("side-{angle}-{flip}");
            let side = read_side(&photo, None, &name);
            assert_eq!(side.from, SideFrom::Divot, "{name}");
            holds_side(&side, toward, &name);
        }
    }
}

#[test]
fn a_divot_starting_after_the_line_gives_its_side() {
    // P16's IMG_3023: a short divot after the line, not reaching it.
    let (mut scene, line, _) = scene(90.0);
    let n = normal(&line);
    let toward = [-n[0], -n[1]];
    scene.divots.push(divot(&line, toward, 1.0, 4.0));
    let photo = scene.draw();
    let side = read_side(&photo, None, "after");
    holds_side(&side, toward, "after");
}

#[test]
fn a_divot_centred_on_the_line_none_by_it_or_one_cut_off_short_is_no_direction() {
    let (centred, line, _) = scene(0.0);
    let mut centred = centred;
    centred.divots.push(divot(&line, normal(&line), -2.5, 2.5));
    let (bare, _, _) = scene(0.0);
    // A line near the photo's left edge, with a divot running right of it 4 in and off the photo
    // to its left: the short side's reach is not known.
    let near_edge = Line::new([40.0, 400.0], 0.0, 480.0, 16.0);
    let mut cut = Scene::grass(800, 800).with_line(near_edge);
    cut.balls
        .push(([40.0 + 2.0 * RADIUS, 400.0 + 280.0], RADIUS));
    cut.divots.push(divot(&near_edge, [1.0, 0.0], -3.0, 4.0));
    for (scene, name) in [(centred, "centred"), (bare, "bare"), (cut, "cut")] {
        let photo = scene.draw();
        match read_powder(&photo, None, None) {
            PowderOutcome::NotRead {
                reason: PowderRefusal::NoDirection,
                line: Some(_),
                ball: Some(_),
                side: None,
                strip: None,
            } => {}
            outcome => {
                keep(&photo, name);
                panic!("{name}: {outcome:?}")
            }
        }
    }
    // What the cut one measured: its short side clipped by the photo's edge.
    let photo = {
        let near_edge = Line::new([40.0, 400.0], 0.0, 480.0, 16.0);
        let mut cut = Scene::grass(800, 800).with_line(near_edge);
        cut.balls
            .push(([40.0 + 2.0 * RADIUS, 400.0 + 280.0], RADIUS));
        cut.divots.push(divot(&near_edge, [1.0, 0.0], -3.0, 4.0));
        cut.draw()
    };
    let line = found_line(&photo, "cut");
    let ball = find_scale_ball(&photo, &line).unwrap();
    let reach = divot_reach(&photo, &line, &ball).unwrap();
    assert!(reach.minus.clipped && !reach.plus.clipped, "{reach:?}");
    assert!(
        reach.plus.area_sq_in > 1.5 * reach.minus.area_sq_in,
        "{reach:?}"
    );
}

#[test]
fn a_given_direction_wins_over_the_divot_and_one_along_the_line_says_nothing() {
    // A line up the photo with its divot running right, and the golfer saying left.
    let (mut scene, line, _) = scene(0.0);
    scene.divots.push(divot(&line, [1.0, 0.0], -1.0, 4.0));
    let photo = scene.draw();
    let side = read_side(&photo, Some([-1.0, 0.3]), "given-left");
    assert_eq!(side.from, SideFrom::Given);
    holds_side(&side, [-1.0, 0.0], "given-left");
    // Up the line says nothing, and the divot's own side stands.
    let side = read_side(&photo, Some([0.0, -1.0]), "given-along");
    assert_eq!(side.from, SideFrom::Divot);
    holds_side(&side, [1.0, 0.0], "given-along");
    // With no divot, a given side is the only side, and one along the line is none.
    let (bare, _, _) = scene_bare_across();
    let photo = bare.draw();
    let side = read_side(&photo, Some([0.0, 1.0]), "given-down");
    assert_eq!(side.from, SideFrom::Given);
    holds_side(&side, [0.0, 1.0], "given-down");
    assert!(matches!(
        read_powder(&photo, None, Some([1.0, 0.0])),
        PowderOutcome::NotRead {
            reason: PowderRefusal::NoDirection,
            ..
        }
    ));
}

/// A line across the photo with its ball and no divot.
fn scene_bare_across() -> (Scene, Line, [f64; 2]) {
    scene(90.0)
}
