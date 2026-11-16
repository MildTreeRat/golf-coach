//! The newest divot on a line's later photo, against the line's last strip, on synthetic pairs of
//! photos of a powder line on dormant grass. [M44 P21]
//!
//! Each pair is one patch of turf, a [`World`] in inches, drawn twice by `powder_scene` through two
//! camera poses ([`Pose`], both `powder_scene`'s since P22, which moved them there): a turn, a scale
//! and a place in the photo, as two photos taken from where the golfer stood are. The first photo is
//! read as a fresh line's and its 24 in strip is the line's last (C12, and [`last_strip`] for why
//! not the reader's whole-line reference since P23b); the second is read against it. So which divot is new, where it starts
//! and ends, and which side the target is on, are the test's to know. The real-photo check is P16's photos of
//! 2026-11-14, read pair by pair at P21 (the M44 plan's P21 findings), and gated from P22.
//!
//! **The bound**, on every reading here: each end within [`ENDS_WITHIN_IN`] of the drawn one, as
//! `powder_divot.rs`'s. The grass is the renderer's, a hash of each photo's own pixels, so two
//! photos of one turf share its soil and its patches of pale grass (`powder_scene::TURF`) and not its grain, as
//! two real photos do (P21 found the grain uncorrelated between real photos, and the turf's pattern
//! correlated).

mod powder_scene;

use impact::powder::{
    read_powder, PowderOutcome, PowderRefusal, SideFrom, Strip, STRIP_HEIGHT_PX, STRIP_WIDTH_PX,
};
use impact::Frame;
use powder_scene::{keep, photo, Pose, World, PHOTO_SIZE};

/// How far a read divot's start or end may lie from the drawn one, inches: `powder_divot.rs`'s.
const ENDS_WITHIN_IN: f64 = 0.35;

/// The strip a fresh read of `world` from `pose` cuts, as the line's last: from a reading, or from a
/// pick when `given` is needed to say the side.
///
/// **The 24 in strip, not the reader's reference** (P23b). Since P23b the reader leaves its photo's
/// whole search strip as the line's last ([`Strip::reference`]), and these pairs keep P21's 24 in
/// one, which is still a last strip, the one a photo showing 24 in of the line leaves. It holds the
/// diff's rules where the last strip lies wholly over the second photo at every shift that matters,
/// so that two shifts compare on the turf alone: against the whole line, the even-grass twins'
/// first pose registers with a rival of 0.895, under [`impact::powder::DIFF_MAX_RIVAL`], because
/// on even grass the two shifts differ only in how much of the longer strip each leaves over the
/// photo, and a cost is a mean over what it leaves. It reads the new divot right by that alone (the
/// plan's P23b findings). The drills read against the
/// reader's own reference (`powder_synthetic.rs`), and so does the real gate.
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
fn a_new_divot_off_a_photo_showing_too_little_turf_to_register_is_a_pick_and_an_old_trough_off_it_is_not(
) {
    let previous = last_strip(&hit_once(), first_pose(), None, "first");
    // The second photo framed so the photo's right edge is 4 in after the line: a new divot from 1
    // to 6 in runs off it. Until P28b the old divot lined the two photos up, and the new one was
    // `divot_clipped`. Since P28b the soil is left out of the registration, and the turf this photo
    // shares, `TURF`'s sparse patches before the line and 3 in after it, does not pick a shift out
    // (its best is 0.79 of the median, over `DIFF_MAX_SHARE`). So the photo is a new line's, and two
    // runs on a new line are the golfer's pick. On the drills' denser turf the same framing still
    // registers and is `divot_clipped` (`powder_synthetic.rs`'s `up_the_photo`).
    let pose = Pose::new(0.0, 23.8).at([PHOTO_SIZE as f64 - 4.0 * 23.8, 400.0]);
    let world = hit_once()
        .with_divot([1.0, 6.0], 2.0, 3.0)
        .with_ball([0.2, 8.0]);
    let frame = photo(&world, pose);
    let outcome = read_powder(&frame, Some(&previous), None);
    match &outcome {
        PowderOutcome::NeedsPick(pick) => assert_eq!(pick.scene.side.from, SideFrom::Divot),
        _ => {
            keep(&frame, "clipped");
            panic!("clipped: {}", describe(&outcome));
        }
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
    // P7 finding 4: bytes of the wrong length, or a strip of nothing but black. Since P23b a last
    // strip is any number of whole rows, so the wrong length is one that is not, framed as a caller
    // rebuilding it from the bytes would frame it.
    let world = hit_once()
        .with_divot([-0.5, 4.5], 2.0, 3.0)
        .with_ball([0.2, 8.0]);
    let frame = photo(&world, first_pose());
    let ragged = STRIP_WIDTH_PX * (STRIP_HEIGHT_PX - 1) * 3 + 5;
    for previous in [
        Frame {
            width: STRIP_WIDTH_PX,
            height: ragged / (STRIP_WIDTH_PX * 3),
            rgb: vec![120; ragged],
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
fn a_fresh_line_whose_one_divot_matches_the_last_strips_is_read_as_a_new_line() {
    // Until P28b this was the module doc's limit, pinned: one old divot and one fresh one of its
    // shape lined up, and the fresh line's divot was old, `no_new_divot`. Since P28b the soil is left
    // out of the registration, and on even grass nothing else lines up, so the photo registers
    // neither way round and its one divot is read as a new line's, as it is.
    let previous = last_strip(&hit_once().on_even_grass(), first_pose(), None, "first");
    let span = [-1.0, 4.0];
    let fresh = World::line()
        .on_even_grass()
        .with_divot(span, 2.0, 5.0)
        .with_ball([0.2, 11.0]);
    let pose = Pose::new(30.0, 23.0);
    let frame = photo(&fresh, pose);
    let outcome = read_powder(&frame, Some(&previous), None);
    let PowderOutcome::Read(reading) = &outcome else {
        panic!("{}", describe(&outcome));
    };
    assert!(reading.new_line);
    assert_eq!(reading.scene.side.from, SideFrom::Divot);
    let [divot] = reading.divots.as_slice() else {
        panic!("{:?}", reading.divots);
    };
    let miss = (divot.start_in - span[0])
        .abs()
        .max((divot.end_in - span[1]).abs());
    assert!(miss <= ENDS_WITHIN_IN, "{divot:?}");
}

#[test]
fn a_miss_on_even_grass_reads_the_old_divot_as_a_new_lines() {
    // The limit P28b leaves, pinned so that a change to it is seen (the module doc's *What it
    // cannot tell*, and the plan's P28b findings): the twin of the test above, a used line on even
    // grass photographed after a swing that took no divot (D20). The registration leaves the soil
    // out, and even grass holds nothing else to line up on, so the photo registers neither way round
    // and is read as a new line's, its old divot as new. Until P28b the old divot itself lined the
    // two up, and the photo was `no_new_divot`. P16's real turf registers on its own (P28b's real
    // gate); P29's session is the measure of how often turf is this bare.
    let even = hit_once().on_even_grass();
    let previous = last_strip(&even, first_pose(), None, "first");
    let world = even.with_ball([0.2, 8.0]);
    for (n, pose) in second_poses().into_iter().enumerate().take(3) {
        let frame = photo(&world, pose);
        let outcome = read_powder(&frame, Some(&previous), None);
        let PowderOutcome::Read(reading) = &outcome else {
            keep(&frame, &format!("even-miss-{n}"));
            panic!("even-miss-{n}: {}", describe(&outcome));
        };
        assert!(reading.new_line, "even-miss-{n}");
        let [divot] = reading.divots.as_slice() else {
            panic!("even-miss-{n}: {:?}", reading.divots);
        };
        let miss = (divot.start_in + 1.0).abs().max((divot.end_in - 4.0).abs());
        assert!(miss <= ENDS_WITHIN_IN, "even-miss-{n}: {divot:?}");
    }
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
