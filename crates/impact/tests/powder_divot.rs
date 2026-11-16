//! The divot on a fresh line and the strip it is placed on, on synthetic photos of a powder line on
//! dormant grass. [M44 P20]
//!
//! Each photo is drawn by `powder_scene`, so where the divot starts and ends, in inches from the
//! line, is the test's to know. The real-photo check is P16's photos of 2026-11-14, read by eye
//! through `golf-lab read-powder --review` at P20 (the M44 plan's P20 findings), and gated from P22.
//!
//! **The bound**, on every scene here: a read divot's start and end each within [`ENDS_WITHIN_IN`]
//! of the drawn ones, and each drawn on the drawn divot in the photo, through the strip's map. The
//! found ends sit inside the drawn ones, by the soil's smoothing (`SOIL_SMOOTH_IN`), which at a
//! divot's round tip takes about a quarter of an inch: at P20 the worst of the scenes was 0.25 in.
//! P16's photos hold the tuning, and these the method.

mod powder_scene;

use impact::powder::{
    read_powder, PowderOutcome, PowderRefusal, Strip, BALL_DIAMETER_IN, STRIP_HEIGHT_PX,
    STRIP_LINE_X_PX, STRIP_PX_PER_IN, STRIP_WIDTH_PX,
};
use impact::Frame;
use powder_scene::{keep, Divot, Line, Scene};

/// How far a read divot's start or end may lie from the drawn one, inches.
const ENDS_WITHIN_IN: f64 = 0.35;

/// The drawn ball's radius: 20 px, so 23.8 px an inch, a little more than the strip's 20.
const RADIUS: f64 = 20.0;

/// The photo's pixels an inch at the drawn ball.
fn ppi() -> f64 {
    2.0 * RADIUS / BALL_DIAMETER_IN
}

/// A line through the middle of an 800 × 800 photo at `angle_deg`, 480 px long, the next ball
/// just past its far end, a quarter diameter off it.
fn scene(angle_deg: f64) -> (Scene, Line) {
    let line = Line::new([400.0, 400.0], angle_deg, 480.0, 16.0);
    let along = line.along();
    let reach = line.length_px / 2.0 + 1.5 * RADIUS;
    let mut scene = Scene::grass(800, 800).with_line(line);
    scene
        .balls
        .push(([400.0 + along[0] * reach, 400.0 + along[1] * reach], RADIUS));
    (scene, line)
}

/// The drawn line's normal, a quarter turn clockwise from `along`.
fn normal(line: &Line) -> [f64; 2] {
    let [x, y] = line.along();
    [-y, x]
}

/// A 2 in wide divot across `line` from `span[0]` to `span[1]` inches along `toward`, its middle
/// `along_in` along the line from the line's middle.
fn divot(line: &Line, toward: [f64; 2], span: [f64; 2], along_in: f64) -> Divot {
    Divot::across(line, toward, span, 2.0, along_in, ppi())
}

fn read(scene: &Scene, given: Option<[f64; 2]>) -> (Frame, PowderOutcome) {
    let photo = scene.draw();
    let outcome = read_powder(&photo, None, given);
    (photo, outcome)
}

/// The strip is the constants' size, with the line down its column, whatever the outcome.
fn holds_strip(strip: &Strip, name: &str) {
    assert_eq!(
        (strip.frame.width, strip.frame.height),
        (STRIP_WIDTH_PX, STRIP_HEIGHT_PX),
        "{name}"
    );
    assert!(strip.frame.is_well_formed(), "{name}");
    assert_eq!(strip.line_x_px, STRIP_LINE_X_PX, "{name}");
    assert_eq!(strip.px_per_in, STRIP_PX_PER_IN, "{name}");
}

/// Holds a reading of one divot to the drawn one within the bound, and returns its worst end's miss.
fn holds_divot(
    photo: &Frame,
    outcome: &PowderOutcome,
    drawn: &Divot,
    span: [f64; 2],
    name: &str,
) -> f64 {
    let PowderOutcome::Read(reading) = outcome else {
        keep(photo, name);
        panic!("{name}: {outcome:?}");
    };
    assert!(
        !reading.new_line,
        "{name}: no reference, so never a new line"
    );
    holds_strip(&reading.scene.strip, name);
    let [found] = reading.divots.as_slice() else {
        panic!("{name}: {:?}", reading.divots);
    };
    let miss = (found.start_in - span[0])
        .abs()
        .max((found.end_in - span[1]).abs());
    assert!(
        miss <= ENDS_WITHIN_IN,
        "{name}: {:.2}..{:.2} for {:?}",
        found.start_in,
        found.end_in,
        span
    );
    assert!(found.start_px[0] <= found.end_px[0], "{name}");
    for (end, at) in [("start", found.start_px), ("end", found.end_px)] {
        // Half a pixel in from the end, onto the divot's middle there.
        let inward = if end == "start" { 0.5 } else { -0.5 };
        let on_photo = reading.scene.strip.map.to_photo_px([at[0] + inward, at[1]]);
        assert!(
            drawn.holds(on_photo),
            "{name}: the {end} {on_photo:?} is off the divot"
        );
    }
    miss
}

// --- A divot read -------------------------------------------------------------------------------

#[test]
fn one_divot_on_a_fresh_line_reads_its_start_and_end_at_any_turn_either_side() {
    let mut worst: f64 = 0.0;
    for angle in [0.0, 30.0, 90.0, 135.0, 172.0] {
        for flip in [1.0, -1.0] {
            // A fat start, one after the line (P16's IMG_3023), and a long fat one (IMG_2999's).
            for span in [[-1.0, 4.0], [1.0, 4.5], [-2.5, 5.5]] {
                let (mut scene, line) = scene(angle);
                let n = normal(&line);
                let toward = [flip * n[0], flip * n[1]];
                let drawn = divot(&line, toward, span, -3.0);
                scene.divots.push(drawn);
                let name = format!("divot-{angle}-{flip}-{}", span[0]);
                let (photo, outcome) = read(&scene, None);
                worst = worst.max(holds_divot(&photo, &outcome, &drawn, span, &name));
            }
        }
    }
    assert!(worst > 0.0);
    println!("worst end {worst:.3} in");
}

#[test]
fn the_strip_is_centred_on_a_divot_far_along_the_line_from_the_ball() {
    // P16's IMG_2999: the ball about 10 in along the line from the divot, at the line's far end.
    let (mut scene, line) = scene(0.0);
    let n = normal(&line);
    let drawn = divot(&line, n, [-1.0, 4.0], -6.0);
    scene.divots.push(drawn);
    let (photo, outcome) = read(&scene, None);
    holds_divot(&photo, &outcome, &drawn, [-1.0, 4.0], "far");
    let strip = outcome.strip().unwrap();
    let PowderOutcome::Read(reading) = &outcome else {
        unreachable!()
    };
    let middle = (reading.divots[0].start_px[1] + reading.divots[0].end_px[1]) / 2.0;
    assert!(
        (middle - STRIP_HEIGHT_PX as f64 / 2.0).abs() <= STRIP_PX_PER_IN,
        "{middle}"
    );
    // The ball is 17 in along the line from the divot's middle, past the strip's 12 either way, so
    // a strip centred on it would have cut the divot off.
    let ball = scene.balls[0].0;
    let at = strip.map.from_photo_px(ball).unwrap();
    assert!(!(0.0..STRIP_HEIGHT_PX as f64).contains(&at[1]), "{at:?}");
}

// --- Refused, or the golfer's pick --------------------------------------------------------------

#[test]
fn a_bare_line_is_no_new_divot_with_its_strip_centred_on_the_ball() {
    let (bare, line) = scene(90.0);
    let toward = normal(&line);
    let (photo, outcome) = read(&bare, Some(toward));
    let PowderOutcome::NotRead {
        reason: PowderRefusal::NoNewDivot,
        line: Some(_),
        ball: Some(ball),
        side: Some(_),
        strip: Some(strip),
    } = &outcome
    else {
        keep(&photo, "bare");
        panic!("{outcome:?}");
    };
    holds_strip(strip, "bare");
    let at = strip.map.from_photo_px(ball.centre_px).unwrap();
    assert!(
        (at[1] - STRIP_HEIGHT_PX as f64 / 2.0).abs() <= 1.0,
        "the ball's foot is the strip's middle row: {at:?}"
    );
    // Soil away from the line, more than 3 in after it, is no divot of this line's.
    let mut away = bare.clone();
    away.divots.push(divot(&line, toward, [4.0, 8.0], 0.0));
    let (photo, outcome) = read(&away, Some(toward));
    if !matches!(
        outcome,
        PowderOutcome::NotRead {
            reason: PowderRefusal::NoNewDivot,
            strip: Some(_),
            ..
        }
    ) {
        keep(&photo, "away");
        panic!("{outcome:?}");
    }
}

#[test]
fn a_divot_running_out_of_the_photo_is_clipped_with_its_strip() {
    // A line up the photo near its right edge, the target to the right, and a divot running off it.
    let line = Line::new([700.0, 400.0], 0.0, 480.0, 16.0);
    let mut scene = Scene::grass(800, 800).with_line(line);
    scene
        .balls
        .push(([700.0, 400.0 + 240.0 + 1.5 * RADIUS], RADIUS));
    scene
        .divots
        .push(divot(&line, [1.0, 0.0], [-1.0, 6.0], 0.0));
    let (photo, outcome) = read(&scene, None);
    match &outcome {
        PowderOutcome::NotRead {
            reason: PowderRefusal::DivotClipped,
            side: Some(side),
            strip: Some(strip),
            ..
        } => {
            assert!(side.toward[0] > 0.99, "{side:?}");
            holds_strip(strip, "clipped");
        }
        _ => {
            keep(&photo, "clipped");
            panic!("{outcome:?}")
        }
    }
}

#[test]
fn two_divots_are_the_golfers_pick() {
    let (mut scene, line) = scene(30.0);
    let n = normal(&line);
    scene.divots.push(divot(&line, n, [-1.0, 4.0], -4.0));
    scene.divots.push(divot(&line, n, [0.0, 3.5], 2.0));
    let (photo, outcome) = read(&scene, None);
    match &outcome {
        PowderOutcome::NeedsPick(pick) => holds_strip(&pick.scene.strip, "two"),
        _ => {
            keep(&photo, "two");
            panic!("{outcome:?}")
        }
    }
}

#[test]
fn soil_running_on_past_a_divots_end_is_a_pick_and_out_of_the_photo_clipped() {
    // Loose soil from the divot's end on, within the photo: where the divot ends is the golfer's.
    let (clean, line) = scene(0.0);
    let n = normal(&line);
    let drawn = divot(&line, n, [-1.0, 3.0], 0.0);
    let mut runs_on = clean.clone();
    runs_on.divots.push(drawn);
    runs_on.loose.push(divot(&line, n, [2.5, 7.0], 0.0));
    let (photo, outcome) = read(&runs_on, None);
    if !matches!(outcome, PowderOutcome::NeedsPick(_)) {
        keep(&photo, "runs-on");
        panic!("{outcome:?}");
    }
    // P16's troughs: the loose soil runs on out of the photo, so the divot is cut by its edge.
    let line = Line::new([560.0, 400.0], 0.0, 480.0, 16.0);
    let mut scene = Scene::grass(800, 800).with_line(line);
    scene
        .balls
        .push(([560.0, 400.0 + 240.0 + 1.5 * RADIUS], RADIUS));
    scene
        .divots
        .push(divot(&line, [1.0, 0.0], [-1.0, 3.0], 0.0));
    scene.loose.push(divot(&line, [1.0, 0.0], [2.5, 14.0], 0.0));
    let (photo, outcome) = read(&scene, None);
    if !matches!(
        outcome,
        PowderOutcome::NotRead {
            reason: PowderRefusal::DivotClipped,
            strip: Some(_),
            ..
        }
    ) {
        keep(&photo, "runs-out");
        panic!("{outcome:?}");
    }
    // The same divot with grass past its end reads, so it is the loose soil that refused it.
    let mut clean = clean;
    clean.divots.push(drawn);
    let (photo, outcome) = read(&clean, None);
    holds_divot(&photo, &outcome, &drawn, [-1.0, 3.0], "clean-end");
}
