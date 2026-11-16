//! The newest divot on a line's later photo, against the line's last strip, on synthetic pairs of
//! photos of a powder line on dormant grass. [M44 P21]
//!
//! Each pair is one patch of turf, a [`World`] in inches, drawn twice by `powder_scene` through two
//! camera poses ([`Pose`]): a turn, a scale and a place in the photo, as two photos taken from where
//! the golfer stood are. The first photo is read as a fresh line's and its strip is the line's last
//! (C12); the second is read against it. So which divot is new, where it starts and ends, and which
//! side the target is on, are the test's to know. The real-photo check is P16's photos of
//! 2026-11-14, read pair by pair at P21 (the M44 plan's P21 findings), and gated from P22.
//!
//! **The bound**, on every reading here: each end within [`ENDS_WITHIN_IN`] of the drawn one, as
//! `powder_divot.rs`'s. The grass is the renderer's, a hash of each photo's own pixels, so two
//! photos of one turf share its soil and its patches of pale grass ([`TURF`]) and not its grain, as
//! two real photos do (P21 found the grain uncorrelated between real photos, and the turf's pattern
//! correlated).

mod powder_scene;

use impact::powder::{
    read_powder, PowderOutcome, PowderRefusal, SideFrom, Strip, BALL_DIAMETER_IN, STRIP_HEIGHT_PX,
    STRIP_WIDTH_PX,
};
use impact::Frame;
use powder_scene::{keep, Divot, Line, Scene};

/// How far a read divot's start or end may lie from the drawn one, inches: `powder_divot.rs`'s.
const ENDS_WITHIN_IN: f64 = 0.35;

/// The photo's size, pixels.
const SIZE: usize = 800;

/// The turf's patches of pale grass, inches: centre, length, width and turn. Two photos of one patch
/// of grass share them, and a line on fresh grass has its own.
const TURF: [([f64; 2], f64, f64, f64); 10] = [
    ([-9.0, -12.0], 4.0, 2.0, 30.0),
    ([6.0, -14.0], 3.0, 2.5, 80.0),
    ([-5.0, -6.0], 3.0, 1.5, 120.0),
    ([9.0, -3.0], 4.0, 2.0, 10.0),
    ([-11.0, 2.0], 3.0, 2.0, 60.0),
    ([6.5, 9.0], 3.5, 2.0, 150.0),
    ([-7.0, 12.0], 4.0, 1.8, 20.0),
    ([11.0, 13.0], 3.0, 2.5, 100.0),
    ([2.0, -10.0], 2.5, 1.5, 45.0),
    ([-3.0, 15.0], 3.0, 2.0, 170.0),
];

/// A patch of turf in inches: the line up its middle (`x` across it toward the target, `y` down it,
/// the line's middle at the origin), its divots, its loose soil, its pale grass, and the next ball.
#[derive(Debug, Clone)]
struct World {
    line_length_in: f64,
    /// Patches of pale grass, [`TURF`]'s.
    pale: Vec<([f64; 2], f64, f64, f64)>,
    /// Each divot's start and end across the line, its width, and its middle along the line.
    divots: Vec<([f64; 2], f64, f64)>,
    /// Patches of loose soil, as divots are given.
    loose: Vec<([f64; 2], f64, f64)>,
    /// The next ball's centre, inches.
    ball: [f64; 2],
}

impl World {
    /// A fresh line 26 in long on [`TURF`], with the next ball on it, 2 in down from its middle.
    fn line() -> World {
        World {
            line_length_in: 26.0,
            pale: TURF.to_vec(),
            divots: Vec::new(),
            loose: Vec::new(),
            ball: [0.2, 2.0],
        }
    }

    fn with_divot(mut self, span: [f64; 2], width_in: f64, along_in: f64) -> World {
        self.divots.push((span, width_in, along_in));
        self
    }

    fn with_ball(mut self, ball: [f64; 2]) -> World {
        self.ball = ball;
        self
    }

    /// The same, on other grass: the turf's patches turned half a turn about the line's middle.
    fn elsewhere(mut self) -> World {
        for (centre, _, _, turn) in &mut self.pale {
            *centre = [-centre[1] * 0.8, centre[0] * 1.2];
            *turn += 90.0;
        }
        self
    }

    /// The same, on even grass with no pattern at all.
    fn on_even_grass(mut self) -> World {
        self.pale.clear();
        self
    }
}

/// Where a photo was taken from: the world turned `turn_deg` clockwise, at `ppi` photo pixels an
/// inch, its origin at `origin` in the photo.
#[derive(Debug, Clone, Copy)]
struct Pose {
    turn_deg: f64,
    ppi: f64,
    origin: [f64; 2],
}

impl Pose {
    fn new(turn_deg: f64, ppi: f64) -> Pose {
        Pose {
            turn_deg,
            ppi,
            origin: [SIZE as f64 / 2.0, SIZE as f64 / 2.0],
        }
    }

    fn at(self, origin: [f64; 2]) -> Pose {
        Pose { origin, ..self }
    }

    /// A direction in the world, in the photo.
    fn turn(self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (sin, cos) = self.turn_deg.to_radians().sin_cos();
        [x * cos - y * sin, x * sin + y * cos]
    }

    /// A point in the world, in the photo's pixels.
    fn place(self, point: [f64; 2]) -> [f64; 2] {
        let [x, y] = self.turn(point);
        [self.origin[0] + self.ppi * x, self.origin[1] + self.ppi * y]
    }

    /// The world's target direction, `+x`, in the photo.
    fn target(self) -> [f64; 2] {
        self.turn([1.0, 0.0])
    }
}

/// The photo of `world` from `pose`.
fn photo(world: &World, pose: Pose) -> Frame {
    let line = Line::new(
        pose.place([0.0, 0.0]),
        pose.turn_deg,
        world.line_length_in * pose.ppi,
        0.7 * pose.ppi,
    );
    let patch = |&([from, to], width, along): &([f64; 2], f64, f64)| Divot {
        centre: pose.place([(from + to) / 2.0, along]),
        angle_deg: 90.0 + pose.turn_deg,
        length_px: (to - from) * pose.ppi,
        width_px: width * pose.ppi,
    };
    let mut scene = Scene::grass(SIZE, SIZE).with_line(line);
    scene.divots = world.divots.iter().map(patch).collect();
    scene.loose = world.loose.iter().map(patch).collect();
    scene.pale = world
        .pale
        .iter()
        .map(|&(centre, length, width, turn)| Divot {
            centre: pose.place(centre),
            angle_deg: turn + pose.turn_deg,
            length_px: length * pose.ppi,
            width_px: width * pose.ppi,
        })
        .collect();
    scene
        .balls
        .push((pose.place(world.ball), BALL_DIAMETER_IN / 2.0 * pose.ppi));
    scene.draw()
}

/// The strip a fresh read of `world` from `pose` cuts, which becomes the line's last: from a
/// reading, or from a pick when `given` is needed to say the side.
fn last_strip(world: &World, pose: Pose, given: Option<[f64; 2]>, name: &str) -> Frame {
    let frame = photo(world, pose);
    let outcome = read_powder(&frame, None, given);
    match &outcome {
        PowderOutcome::Read(_) | PowderOutcome::NeedsPick(_) => {
            outcome.strip().expect("a strip").frame.clone()
        }
        _ => {
            keep(&frame, name);
            panic!("{name}: the first photo {}", describe(&outcome))
        }
    }
}

/// An outcome in a line, without its strip's pixels.
fn describe(outcome: &PowderOutcome) -> String {
    match outcome {
        PowderOutcome::Read(reading) => format!(
            "read new_line={} side={:?} divots={:?}",
            reading.new_line,
            reading.scene.side,
            reading
                .divots
                .iter()
                .map(|divot| [divot.start_in, divot.end_in])
                .collect::<Vec<_>>()
        ),
        PowderOutcome::NeedsPick(pick) => format!("pick side={:?}", pick.scene.side),
        PowderOutcome::NotRead { reason, side, .. } => {
            format!("not read {} side={side:?}", reason.as_str())
        }
    }
}

fn holds_strip(strip: &Strip, name: &str) {
    assert_eq!(
        (strip.frame.width, strip.frame.height),
        (STRIP_WIDTH_PX, STRIP_HEIGHT_PX),
        "{name}"
    );
}

/// The direction `toward` lies within a degree of `expected`.
fn same_way(toward: [f64; 2], expected: [f64; 2]) -> bool {
    toward[0] * expected[0] + toward[1] * expected[1] > 1f64.to_radians().cos()
}

/// Holds a reading against `previous` to the drawn new divots, by their spans, and returns its
/// worst end's miss.
fn holds_new(
    frame: &Frame,
    outcome: &PowderOutcome,
    pose: Pose,
    spans: &[[f64; 2]],
    name: &str,
) -> f64 {
    let PowderOutcome::Read(reading) = outcome else {
        keep(frame, name);
        panic!("{name}: {}", describe(outcome));
    };
    assert!(!reading.new_line, "{name}: the same line");
    assert_eq!(reading.scene.side.from, SideFrom::Carried, "{name}");
    assert!(
        same_way(reading.scene.side.toward, pose.target()),
        "{name}: {:?} for {:?}",
        reading.scene.side,
        pose.target()
    );
    holds_strip(&reading.scene.strip, name);
    let mut found: Vec<[f64; 2]> = reading
        .divots
        .iter()
        .map(|divot| [divot.start_in, divot.end_in])
        .collect();
    found.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut drawn = spans.to_vec();
    drawn.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(found.len(), drawn.len(), "{name}: {found:?}");
    let mut worst: f64 = 0.0;
    for (found, drawn) in found.iter().zip(&drawn) {
        let miss = (found[0] - drawn[0]).abs().max((found[1] - drawn[1]).abs());
        assert!(miss <= ENDS_WITHIN_IN, "{name}: {found:?} for {drawn:?}");
        worst = worst.max(miss);
    }
    worst
}

/// A line hit once: the first divot 4 in up the line from its middle, the next ball where the
/// second will be.
fn hit_once() -> World {
    World::line()
        .with_divot([-1.0, 4.0], 2.0, -4.0)
        .with_ball([0.2, 3.0])
}

/// The first photo's pose, and the second's at five turns, scales and places.
fn first_pose() -> Pose {
    Pose::new(10.0, 23.8)
}

fn second_poses() -> [Pose; 5] {
    [
        Pose::new(0.0, 23.8),
        Pose::new(37.0, 22.0).at([420.0, 380.0]),
        Pose::new(90.0, 25.0).at([380.0, 410.0]),
        Pose::new(200.0, 21.0),
        Pose::new(-75.0, 24.5).at([410.0, 420.0]),
    ]
}

// --- Read against the last strip ------------------------------------------------------------------

#[test]
fn a_new_divot_on_a_used_line_is_read_against_its_last_strip_at_any_pose() {
    let previous = last_strip(&hit_once(), first_pose(), None, "first");
    let span = [-0.5, 4.5];
    let world = hit_once().with_divot(span, 2.0, 3.0).with_ball([0.2, 8.0]);
    let mut worst: f64 = 0.0;
    for (n, pose) in second_poses().into_iter().enumerate() {
        let frame = photo(&world, pose);
        let outcome = read_powder(&frame, Some(&previous), None);
        worst = worst.max(holds_new(
            &frame,
            &outcome,
            pose,
            &[span],
            &format!("new-{n}"),
        ));
    }
    println!("worst end {worst:.3} in");
}

#[test]
fn two_new_divots_are_read_when_a_photo_was_missed() {
    let previous = last_strip(&hit_once(), first_pose(), None, "first");
    let spans = [[-0.5, 4.5], [0.5, 5.0]];
    let world = hit_once()
        .with_divot(spans[0], 2.0, 3.0)
        .with_divot(spans[1], 2.0, 8.0)
        .with_ball([0.2, 12.0]);
    for (n, pose) in second_poses().into_iter().enumerate().take(3) {
        let frame = photo(&world, pose);
        let outcome = read_powder(&frame, Some(&previous), None);
        holds_new(&frame, &outcome, pose, &spans, &format!("two-{n}"));
    }
}

#[test]
fn a_photo_with_nothing_new_since_the_last_strip_is_no_new_divot() {
    // D20: a swing that took no divot leaves the turf as the last photo showed it.
    let previous = last_strip(&hit_once(), first_pose(), None, "first");
    for (n, pose) in second_poses().into_iter().enumerate() {
        let frame = photo(&hit_once(), pose);
        let outcome = read_powder(&frame, Some(&previous), None);
        match &outcome {
            PowderOutcome::NotRead {
                reason: PowderRefusal::NoNewDivot,
                side: Some(side),
                strip: Some(strip),
                ..
            } => {
                assert_eq!(side.from, SideFrom::Carried);
                assert!(same_way(side.toward, pose.target()), "{side:?}");
                holds_strip(strip, "same");
            }
            _ => {
                keep(&frame, &format!("same-{n}"));
                panic!("same-{n}: {}", describe(&outcome))
            }
        }
    }
}

// --- The golfer's pick, and refusals -------------------------------------------------------------

#[test]
fn a_new_divot_run_into_an_old_one_is_a_pick() {
    let previous = last_strip(&hit_once(), first_pose(), None, "first");
    // The new divot's back end overlaps the old one's front: which soil is whose is not the photo's.
    let world = hit_once()
        .with_divot([2.0, 7.0], 2.0, -3.0)
        .with_ball([0.2, 8.0]);
    for (n, pose) in second_poses().into_iter().enumerate().take(3) {
        let frame = photo(&world, pose);
        let outcome = read_powder(&frame, Some(&previous), None);
        if !matches!(outcome, PowderOutcome::NeedsPick(_)) {
            keep(&frame, &format!("joined-{n}"));
            panic!("joined-{n}: {}", describe(&outcome));
        }
    }
}

#[test]
fn a_new_divot_running_off_the_photo_is_clipped_and_an_old_trough_off_it_is_not() {
    let previous = last_strip(&hit_once(), first_pose(), None, "first");
    // The second photo framed so the photo's right edge is 4 in after the line: a new divot from 1
    // to 6 in runs off it.
    let pose = Pose::new(0.0, 23.8).at([SIZE as f64 - 4.0 * 23.8, 400.0]);
    let world = hit_once()
        .with_divot([1.0, 6.0], 2.0, 3.0)
        .with_ball([0.2, 8.0]);
    let frame = photo(&world, pose);
    let outcome = read_powder(&frame, Some(&previous), None);
    if !matches!(
        outcome,
        PowderOutcome::NotRead {
            reason: PowderRefusal::DivotClipped,
            strip: Some(_),
            ..
        }
    ) {
        keep(&frame, "clipped");
        panic!("clipped: {}", describe(&outcome));
    }
    // The old divot runs off the same frame (it reaches 4 in) and the new one lies whole inside it:
    // the old one is old, clipped or not, and the new one is read.
    let span = [-1.5, 2.5];
    let world = World::line()
        .with_divot([-1.0, 5.0], 2.0, -4.0)
        .with_ball([0.2, 3.0]);
    let previous = last_strip(&world, first_pose(), None, "first-long");
    let world = world.with_divot(span, 2.0, 3.0).with_ball([0.2, 8.0]);
    let frame = photo(&world, pose);
    let outcome = read_powder(&frame, Some(&previous), None);
    holds_new(&frame, &outcome, pose, &[span], "old-off-the-photo");
}

#[test]
fn a_last_strip_that_is_no_strip_sends_the_photo_to_a_pick_never_a_reading() {
    // P7 finding 4: bytes of the wrong length, or a strip of nothing but black.
    let world = hit_once()
        .with_divot([-0.5, 4.5], 2.0, 3.0)
        .with_ball([0.2, 8.0]);
    let frame = photo(&world, first_pose());
    for previous in [
        Frame {
            width: STRIP_WIDTH_PX,
            height: STRIP_HEIGHT_PX - 1,
            rgb: vec![120; STRIP_WIDTH_PX * (STRIP_HEIGHT_PX - 1) * 3],
        },
        Frame {
            width: STRIP_WIDTH_PX,
            height: STRIP_HEIGHT_PX,
            rgb: vec![0; STRIP_WIDTH_PX * STRIP_HEIGHT_PX * 3],
        },
    ] {
        let outcome = read_powder(&frame, Some(&previous), None);
        match &outcome {
            PowderOutcome::NeedsPick(pick) => holds_strip(&pick.scene.strip, "not-a-strip"),
            _ => panic!("{}", describe(&outcome)),
        }
    }
}

// --- Which line, and which side -----------------------------------------------------------------

#[test]
fn a_photo_of_a_fresh_line_on_new_turf_is_read_as_a_new_line() {
    // The last strip shows two old divots; the golfer has sprayed a line on fresh grass and hit it
    // once. No shift keeps both old divots, so the photo does not register and is a line's first.
    let used = hit_once().with_divot([0.0, 4.5], 2.0, 3.0);
    let previous = last_strip(&used, first_pose(), None, "used");
    let span = [0.5, 5.5];
    let fresh = World::line()
        .elsewhere()
        .with_divot(span, 1.6, -2.0)
        .with_ball([0.2, 4.0]);
    for (n, pose) in second_poses().into_iter().enumerate().take(3) {
        let frame = photo(&fresh, pose);
        let outcome = read_powder(&frame, Some(&previous), None);
        let PowderOutcome::Read(reading) = &outcome else {
            keep(&frame, &format!("fresh-{n}"));
            panic!("fresh-{n}: {}", describe(&outcome));
        };
        assert!(reading.new_line, "fresh-{n}");
        assert_eq!(reading.scene.side.from, SideFrom::Divot, "fresh-{n}");
        let [divot] = reading.divots.as_slice() else {
            panic!("fresh-{n}: {:?}", reading.divots);
        };
        let miss = (divot.start_in - span[0])
            .abs()
            .max((divot.end_in - span[1]).abs());
        assert!(miss <= ENDS_WITHIN_IN, "fresh-{n}: {divot:?}");
    }
}

#[test]
fn a_fresh_line_whose_one_divot_matches_the_last_strips_is_taken_for_it() {
    // The module doc's limit, pinned so that a change to it is seen: one old divot and one fresh
    // one of its shape line up, and the fresh line's divot is old. "No divot" is the golfer's word.
    let previous = last_strip(&hit_once().on_even_grass(), first_pose(), None, "first");
    let fresh = World::line()
        .on_even_grass()
        .with_divot([-1.0, 4.0], 2.0, 5.0)
        .with_ball([0.2, 11.0]);
    let frame = photo(&fresh, Pose::new(30.0, 23.0));
    let outcome = read_powder(&frame, Some(&previous), None);
    assert!(
        matches!(
            outcome,
            PowderOutcome::NotRead {
                reason: PowderRefusal::NoNewDivot,
                ..
            }
        ),
        "{}",
        describe(&outcome)
    );
}

#[test]
fn the_side_is_carried_along_the_line_where_the_photo_cannot_show_its_own() {
    // A divot centred on the line shows no side, so the line's first photo needs the golfer's word,
    // and a later photo of only centred divots shows none either: it takes the line's.
    let centred = World::line()
        .with_divot([-2.0, 2.0], 2.0, -4.0)
        .with_ball([0.2, 3.0]);
    let first = first_pose();
    let previous = last_strip(&centred, first, Some(first.target()), "centred");
    let span = [-2.0, 2.0];
    let world = centred.with_divot(span, 2.0, 3.0).with_ball([0.2, 8.0]);
    for (n, pose) in second_poses().into_iter().enumerate() {
        let frame = photo(&world, pose);
        let alone = read_powder(&frame, None, None);
        assert!(
            matches!(
                alone,
                PowderOutcome::NotRead {
                    reason: PowderRefusal::NoDirection,
                    ..
                }
            ),
            "carried-{n} alone: {}",
            describe(&alone)
        );
        let outcome = read_powder(&frame, Some(&previous), None);
        holds_new(&frame, &outcome, pose, &[span], &format!("carried-{n}"));
    }
}

#[test]
fn a_carried_side_the_photos_own_soil_opposes_is_no_direction_and_a_given_one_wins() {
    // The golfer said the line's target was to the world's left, against its first divot's soil,
    // and the facade did not pass their word with the next photo: the line's side and the photo's
    // own soil disagree, and the golfer is asked again.
    let first = first_pose();
    let against = [-first.target()[0], -first.target()[1]];
    let previous = last_strip(&hit_once(), first, Some(against), "given");
    let world = hit_once()
        .with_divot([-0.5, 4.5], 2.0, 3.0)
        .with_ball([0.2, 8.0]);
    let pose = second_poses()[1];
    let frame = photo(&world, pose);
    let outcome = read_powder(&frame, Some(&previous), None);
    assert!(
        matches!(
            outcome,
            PowderOutcome::NotRead {
                reason: PowderRefusal::NoDirection,
                line: Some(_),
                ball: Some(_),
                side: None,
                strip: None,
            }
        ),
        "{}",
        describe(&outcome)
    );
    // Passed with the photo, the golfer's word is the side, and the photo registers its way round.
    let given = [-pose.target()[0], -pose.target()[1]];
    let outcome = read_powder(&frame, Some(&previous), Some(given));
    let PowderOutcome::Read(reading) = &outcome else {
        panic!("{}", describe(&outcome));
    };
    assert!(!reading.new_line);
    assert_eq!(reading.scene.side.from, SideFrom::Given);
    assert!(same_way(reading.scene.side.toward, given));
    // Measured from the line toward the golfer's target, the new divot runs backwards.
    let [divot] = reading.divots.as_slice() else {
        panic!("{:?}", reading.divots);
    };
    assert!(
        (divot.start_in + 4.5).abs() <= ENDS_WITHIN_IN
            && (divot.end_in - 0.5).abs() <= ENDS_WITHIN_IN,
        "{divot:?}"
    );
}

#[test]
fn like_divots_on_even_grass_are_a_pick_since_either_could_be_new() {
    // With nothing but the divots to line up on, the last strip's one divot lines up as well on the
    // old divot as on the new one beside it, which is its double: which is new is the golfer's.
    let previous = last_strip(&hit_once().on_even_grass(), first_pose(), None, "even");
    let world = hit_once()
        .on_even_grass()
        .with_divot([-1.0, 4.0], 2.0, 3.0)
        .with_ball([0.2, 8.0]);
    for (n, pose) in second_poses().into_iter().enumerate().take(3) {
        let frame = photo(&world, pose);
        let outcome = read_powder(&frame, Some(&previous), None);
        if !matches!(outcome, PowderOutcome::NeedsPick(_)) {
            keep(&frame, &format!("twins-{n}"));
            panic!("twins-{n}: {}", describe(&outcome));
        }
    }
}
