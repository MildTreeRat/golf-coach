//! The powder reader end to end, on synthetic drills with a known truth: the M44 plan's P22 gate.
//! [M44 P22]
//!
//! P18 to P21 each held one stage on its own scenes (`powder_line.rs`, `powder_ball.rs`,
//! `powder_divot.rs`, `powder_diff.rs`). This holds [`read_powder`] whole, as a session uses it:
//! a line sprayed on one patch of turf, ball after ball hit off it a few inches apart, and a photo
//! after each swing from wherever the golfer stood, each read against the line's last strip by
//! **the phone's rule**: the reference moves on a reading or a pick and on nothing else (C12, the
//! module doc of `crates/app/src/powder.rs`, and `golf-lab read-powder --sequence`'s). So the
//! drills hold what a single pair cannot: a refusal that leaves the reference behind, a retake
//! after it, a pick that moves it, and a fresh line sprayed mid-session.
//!
//! Three drills, each on its own turf and its own thread:
//!
//! - **Up the photo** ([`up_the_photo`]): turns within 25° of the line running up it. The first
//!   divot read off its own soil; one a swing after it, carried; a photo missed, so two new; a
//!   swing that took no divot (D20); a divot run off the photo's edge and its retake; a divot run
//!   into the last (a pick); a photo with no line in it and its retake; then a fresh line on other
//!   turf, read as a new line, and one swing on it.
//! - **Across the photo** ([`across_the_photo`]): turns within 10° of the line lying across it,
//!   D21's commonest case on the user's photos (8 of P16's 12). A photo before the next ball was
//!   set (`no_scale`) and its retake, and a second photo of an unchanged turf.
//! - **The golfer at the top** ([`golfer_at_the_top`]): turns near half a turn, as IMG_2999's.
//!   The line's first divot centred on it, so the photo cannot say the side (`no_direction`), and
//!   the golfer's answer read with it (D21 step 3); every later photo carries that side by its
//!   registration and is passed no answer.
//!
//! **Each photo is aimed between the newest divot and the next ball**, as the overlay asks ("The
//! line, the new divot and your next ball in frame", C17), at 28 to 32 px an inch, where an 800 px
//! photo shows about 26 in of the line, a little more than the strip's 24 (`STRIP_ALONG_IN`).
//! **The same drills run again framed wider** ([`every_drill_framed_at_about_35_in_of_line_reads_too`]),
//! at 21 to 25 px an inch, about 35 in of line. At P22 they failed: the line's last strip was the
//! 24 in strip centred on its newest divot, so a second photo of an unchanged turf showed a sliver
//! of the first divot 20 in back that the reference never saw, and was a pick, and that pick's
//! strip, centred on the old divot, became the reference, so the photo after it picked too (the
//! plan's P22 finding 3). **Since P23b the reference is the last photo's whole search strip**, and
//! they pass. What is left of the limit is pinned on its own
//! ([`a_wide_photo_reads_after_a_wide_one_and_is_a_pick_after_a_close_one`]): a photo framed
//! further back along the line than the one before shows divots the last photo never did.
//!
//! **The gate is C20's, on drawn truth.** A reading is **wrong** when its divots are not the new
//! ones in count, when an end lies more than [`ENDS_WITHIN_IN`] from the drawn one, when its side is
//! not the drawn target's or comes from the wrong place, or when it says `new_line` where none was
//! sprayed or misses one that was. Every photo's outcome is also held to what its scene calls for,
//! so a reader that starts withholding fails here rather than passing with nothing read.
//!
//! **The record**: each drill's outcomes, and the ends' errors at P50 and P95, printed with
//! `--nocapture` for the plan's findings. A synthetic error is not the reader's real one, so it sets
//! no floor: `READ_AT_LEAST` is the real gate's, set at P23 (`crates/lab/tests/powder_real.rs`).
//!
//! A debug build draws and reads an 800 px photo in two to three seconds, so the drills run on
//! their own threads.
//!
//! **The Simulator's drill is drawn here** [M44 P28]: with `POWDER_DRILL_DIR` set, every photo of
//! every drill is kept as `<drill> photo <k>.png` (`powder_scene::keep_drill_photo`), and
//! `app/tool/powder_flow.sh` hands the app `up`'s and `top`'s, so the photos the phone's chain reads
//! are the ones this gate holds the reader to. `top photo 0` is the app's committed fixture,
//! `app/test/fixtures/powder-no-direction-photo-0.png`, byte for byte.

mod powder_scene;

use std::thread;

use impact::powder::Strip;
use impact::powder::{
    read_powder, PowderOutcome, PowderRefusal, SideFrom, STRIP_HEIGHT_PX, STRIP_WIDTH_PX,
};
use impact::Frame;
use powder_scene::{keep, keep_drill_photo, photo, turf, Pose, PHOTO_SIZE};

/// How far a read divot's start or end may lie from the drawn one, inches: `powder_divot.rs`'s and
/// `powder_diff.rs`'s.
const ENDS_WITHIN_IN: f64 = 0.35;

/// How far a side may lie from the drawn target's direction, degrees: `powder_diff.rs`'s.
const SIDE_WITHIN_DEG: f64 = 1.0;

/// Where the next ball sits across the line, inches: on it, a little after, as P16's do.
const BALL_ACROSS_IN: f64 = 0.2;

/// How far after the line a clipping photo's edge lies, inches: past every older divot's end, and
/// inside the long divot it clips, so that only the new divot runs off the photo.
const CLIPPED_AT_IN: f64 = 6.0;

/// How far after the line a close-up's near edge lies, inches, so that no line is in it.
const AWAY_EDGE_IN: f64 = 2.5;

/// What the scene calls for, for one photo.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Expect {
    /// Every divot struck since the reference, read, with the side from where it says.
    Read { new_line: bool, from: SideFrom },
    /// The golfer's pick, with the side from where it says.
    Pick(SideFrom),
    /// A refusal, with the side, when one was settled before it.
    NotRead(PowderRefusal, Option<SideFrom>),
}

use Expect::{NotRead, Pick, Read};
use PowderRefusal::{DivotClipped, NoDirection, NoLine, NoNewDivot, NoScale};
use SideFrom::{Carried, Divot, Given};

/// How a photo is framed.
#[derive(Debug, Clone, Copy)]
enum Framing {
    /// Aimed at the newest divot and the next ball.
    Aimed,
    /// Its edge [`CLIPPED_AT_IN`] after the line, through the newest divot: the turn must be a
    /// whole quarter, so that the edge lies square to the target.
    Clipping,
    /// Close up after the newest divot, at three times the scale, its near edge [`AWAY_EDGE_IN`]
    /// after the line, so no line is in it.
    Away,
}

/// One thing that happens at the line, in order.
#[derive(Debug, Clone)]
enum Step {
    /// A fresh line sprayed on other turf: the turf, its line and its divots are new.
    FreshLine(u64),
    /// The next ball set on the line, this far along it, inches.
    Ball(f64),
    /// A swing at the ball: a divot from and to inches after the line, this wide, its middle where
    /// the ball was. It lifts the ball.
    Swing([f64; 2], f64),
    /// A swing that took no divot (D13, D20): it lifts the ball and leaves the turf as it was.
    Miss,
    /// A photo: its turn and scale, its framing, whether the golfer's answer to "Which direction
    /// were you hitting in?" is passed with it, what it calls for, and what it calls for framed
    /// [`WIDER_BY_PPI`] wider when that is not the same ([`wider`]).
    Photo {
        turn_deg: f64,
        ppi: f64,
        framing: Framing,
        given: bool,
        expect: Expect,
        when_wider: Option<Expect>,
    },
}

use Framing::{Aimed, Away, Clipping};
use Step::{Ball, FreshLine, Miss, Swing};

fn shot(turn_deg: f64, ppi: f64, expect: Expect) -> Step {
    Step::Photo {
        turn_deg,
        ppi,
        framing: Aimed,
        given: false,
        expect,
        when_wider: None,
    }
}

fn framed(turn_deg: f64, ppi: f64, framing: Framing, expect: Expect) -> Step {
    Step::Photo {
        turn_deg,
        ppi,
        framing,
        given: false,
        expect,
        when_wider: None,
    }
}

fn answered(turn_deg: f64, ppi: f64, expect: Expect) -> Step {
    Step::Photo {
        turn_deg,
        ppi,
        framing: Aimed,
        given: true,
        expect,
        when_wider: None,
    }
}

/// `photo` calling for `expect` when framed [`WIDER_BY_PPI`] wider ([`wider`]).
fn when_wider(photo: Step, expect: Expect) -> Step {
    match photo {
        Step::Photo {
            turn_deg,
            ppi,
            framing,
            given,
            expect: closer,
            ..
        } => Step::Photo {
            turn_deg,
            ppi,
            framing,
            given,
            expect: closer,
            when_wider: Some(expect),
        },
        step => step,
    }
}

const fn read(from: SideFrom) -> Expect {
    Read {
        new_line: false,
        from,
    }
}

/// One drill's photos, as they came out.
#[derive(Debug, Default)]
struct Run {
    lines: Vec<String>,
    wrong: Vec<String>,
    errors: Vec<f64>,
    read: usize,
    picked: usize,
    refused: usize,
}

/// An outcome in a line, without its strip's pixels.
fn describe(outcome: &PowderOutcome) -> String {
    let side = |side: Option<&impact::powder::TargetSide>| {
        side.map_or("none".to_owned(), |side| {
            format!(
                "[{:.2}, {:.2}] {}",
                side.toward[0],
                side.toward[1],
                side.from.as_str()
            )
        })
    };
    match outcome {
        PowderOutcome::Read(reading) => format!(
            "read new_line={} side {} divots {:?}",
            reading.new_line,
            side(Some(&reading.scene.side)),
            reading
                .divots
                .iter()
                .map(|divot| [divot.start_in, divot.end_in])
                .collect::<Vec<_>>()
        ),
        PowderOutcome::NeedsPick(pick) => format!("pick side {}", side(Some(&pick.scene.side))),
        PowderOutcome::NotRead { reason, .. } => {
            format!("not read {} side {}", reason.as_str(), side(outcome.side()))
        }
    }
}

/// The direction `toward` lies within [`SIDE_WITHIN_DEG`] of `expected`.
fn same_way(toward: [f64; 2], expected: [f64; 2]) -> bool {
    toward[0] * expected[0] + toward[1] * expected[1] >= SIDE_WITHIN_DEG.to_radians().cos()
}

/// Whether a strip's reference is the photo's line as P23b cuts it: the strip's width, well formed,
/// and at least as long as the strip, since every photo here shows more of the line than 24 in.
fn holds_its_photos_line(strip: &Strip) -> bool {
    let reference = &strip.reference;
    reference.width == STRIP_WIDTH_PX
        && reference.height >= STRIP_HEIGHT_PX
        && reference.is_well_formed()
}

/// What is wrong with `outcome`, held to `expect` and the divots struck since the reference: an
/// empty list when nothing is. Each read end's miss is pushed onto `errors`.
fn judge(
    outcome: &PowderOutcome,
    expect: Expect,
    pending: &[[f64; 2]],
    target: [f64; 2],
    errors: &mut Vec<f64>,
) -> Vec<String> {
    let mut wrong = Vec::new();
    let from = outcome.side().map(|side| side.from);
    if let Some(side) = outcome.side() {
        if !same_way(side.toward, target) {
            wrong.push(format!(
                "its side {:?} is not the target's {target:?}",
                side.toward
            ));
        }
    }
    if let Some(strip) = outcome.strip() {
        if (strip.frame.width, strip.frame.height) != (STRIP_WIDTH_PX, STRIP_HEIGHT_PX) {
            wrong.push(format!(
                "its strip is {} × {}",
                strip.frame.width, strip.frame.height
            ));
        }
        if !holds_its_photos_line(strip) {
            wrong.push(format!(
                "its reference is {} × {}, not its search strip's whole width and at least the \
                 strip's length",
                strip.reference.width, strip.reference.height
            ));
        }
    }
    match (expect, outcome) {
        (
            Read {
                new_line,
                from: want,
            },
            PowderOutcome::Read(reading),
        ) => {
            if reading.new_line != new_line {
                wrong.push(format!("new_line {} for {new_line}", reading.new_line));
            }
            if from != Some(want) {
                wrong.push(format!("its side is from {from:?} for {want:?}"));
            }
            let mut found: Vec<[f64; 2]> = reading
                .divots
                .iter()
                .map(|divot| [divot.start_in, divot.end_in])
                .collect();
            let mut drawn = pending.to_vec();
            found.sort_by(|a, b| a[0].total_cmp(&b[0]));
            drawn.sort_by(|a, b| a[0].total_cmp(&b[0]));
            if found.len() != drawn.len() {
                wrong.push(format!("{found:?} for {drawn:?}"));
            } else {
                for (found, drawn) in found.iter().zip(&drawn) {
                    let miss = (found[0] - drawn[0]).abs().max((found[1] - drawn[1]).abs());
                    errors.push(miss);
                    if miss > ENDS_WITHIN_IN {
                        wrong.push(format!("{found:?} for {drawn:?}"));
                    }
                }
            }
        }
        (Pick(want), PowderOutcome::NeedsPick(_)) if from == Some(want) => {}
        (NotRead(reason, want), PowderOutcome::NotRead { reason: got, .. })
            if *got == reason && from == want => {}
        _ => wrong.push(format!("the scene calls for {expect:?}")),
    }
    wrong
}

/// A drill through the reader by the phone's rule (the module doc).
fn run_drill(name: &str, first_turf: u64, steps: &[Step]) -> Run {
    let mut run = Run::default();
    let mut world = turf(first_turf);
    // The line's last strip, and the divots struck since it was cut.
    let mut reference: Option<Frame> = None;
    let mut pending: Vec<[f64; 2]> = Vec::new();
    // Where the last swing's divot lies, inches across and along, for a photo to aim at.
    let mut newest = [2.0, 0.0];
    let mut ball_along = 0.0;
    // The drill's photos so far, which names each kept for the Simulator's drill (P28).
    let mut photos = 0;
    for (n, step) in steps.iter().enumerate() {
        match step {
            FreshLine(seed) => {
                world = turf(*seed);
                pending.clear();
            }
            Ball(along) => {
                ball_along = *along;
                world.ball = Some([BALL_ACROSS_IN, *along]);
            }
            Swing(span, width) => {
                world.divots.push((*span, *width, ball_along));
                pending.push(*span);
                newest = [(span[0] + span[1]) / 2.0, ball_along];
                world.ball = None;
            }
            Miss => world.ball = None,
            Step::Photo {
                turn_deg,
                ppi,
                framing,
                given,
                expect,
                ..
            } => {
                let pose = Pose::new(*turn_deg, *ppi);
                let between = (newest[1] + ball_along) / 2.0;
                let pose = match framing {
                    Aimed => pose.looking_at([2.0, between]),
                    Clipping => {
                        pose.looking_at([CLIPPED_AT_IN - PHOTO_SIZE as f64 / 2.0 / ppi, newest[1]])
                    }
                    Away => Pose::new(*turn_deg, 3.0 * ppi).looking_at([
                        AWAY_EDGE_IN + PHOTO_SIZE as f64 / 2.0 / (3.0 * ppi),
                        newest[1],
                    ]),
                };
                let frame = photo(&world, pose);
                keep_drill_photo(&frame, name, photos);
                photos += 1;
                let target = pose.target();
                let outcome = read_powder(&frame, reference.as_ref(), given.then_some(target));
                let wrong = judge(&outcome, *expect, &pending, target, &mut run.errors);
                run.lines.push(format!(
                    "{name} {n:2}: {} (turn {turn_deg}°, {ppi} px/in, {} pending)",
                    describe(&outcome),
                    pending.len()
                ));
                if !wrong.is_empty() {
                    keep(&frame, &format!("{name}-{n}"));
                    run.wrong.push(format!(
                        "{name} step {n}: {} — {}",
                        describe(&outcome),
                        wrong.join("; ")
                    ));
                }
                match &outcome {
                    PowderOutcome::Read(_) => run.read += 1,
                    PowderOutcome::NeedsPick(_) => run.picked += 1,
                    PowderOutcome::NotRead { .. } => run.refused += 1,
                }
                // The phone's rule: the reference moves on a reading or a pick, to the strip's whole
                // line (P23b).
                if let PowderOutcome::Read(_) | PowderOutcome::NeedsPick(_) = &outcome {
                    if let Some(strip) = outcome.strip() {
                        reference = Some(strip.reference.clone());
                        pending.clear();
                    }
                }
            }
        }
    }
    run
}

/// Turns within 25° of the line running up the photo (the module doc).
fn up_the_photo() -> Vec<Step> {
    vec![
        Ball(-16.0),
        Swing([-0.6, 4.4], 2.0),
        Ball(-12.0),
        shot(5.0, 30.0, read(Divot)),
        Swing([0.4, 5.1], 1.8),
        Ball(-8.0),
        shot(-20.0, 29.0, read(Carried)),
        // The golfer forgot a photo: two new divots on the next.
        Swing([-1.0, 3.8], 2.1),
        Ball(-4.0),
        Swing([0.9, 5.6], 1.7),
        Ball(0.0),
        shot(15.0, 31.0, read(Carried)),
        // No divot: the turf is as the last photo showed it.
        Miss,
        Ball(4.0),
        shot(0.0, 30.0, NotRead(NoNewDivot, Some(Carried))),
        // A divot run off the photo's edge, then the retake. The next ball is set close, so that
        // the next divot runs into this one.
        Swing([0.5, 7.5], 2.0),
        Ball(5.6),
        framed(0.0, 30.0, Clipping, NotRead(DivotClipped, Some(Carried))),
        shot(-10.0, 29.0, read(Carried)),
        // A divot run into the last one: which soil is new is the golfer's.
        Swing([2.2, 6.8], 2.0),
        Ball(10.0),
        shot(20.0, 30.0, Pick(Carried)),
        // A photo with no line in it, then the retake.
        Swing([-0.4, 4.6], 1.9),
        Ball(14.0),
        framed(-5.0, 30.0, Away, NotRead(NoLine, None)),
        shot(-5.0, 30.0, read(Carried)),
        // A fresh line on other turf, hit once, then again.
        FreshLine(11),
        Ball(-2.0),
        Swing([0.5, 5.5], 1.6),
        Ball(2.5),
        shot(
            10.0,
            30.0,
            Read {
                new_line: true,
                from: Divot,
            },
        ),
        Swing([-0.3, 4.9], 2.0),
        Ball(6.5),
        shot(-15.0, 31.0, read(Carried)),
    ]
}

/// Turns within 10° of the line lying across the photo (the module doc).
fn across_the_photo() -> Vec<Step> {
    vec![
        Ball(-14.0),
        Swing([-0.8, 4.2], 2.0),
        Ball(-10.0),
        shot(90.0, 30.0, read(Divot)),
        Swing([0.6, 5.4], 1.8),
        Ball(-6.0),
        shot(-88.0, 29.0, read(Carried)),
        // The photo taken before the next ball was set, then the retake with it.
        Swing([-0.2, 4.6], 2.1),
        shot(92.0, 31.0, NotRead(NoScale, None)),
        Ball(-2.0),
        shot(85.0, 30.0, read(Carried)),
        Swing([1.0, 5.8], 1.7),
        Ball(2.0),
        shot(-95.0, 28.0, read(Carried)),
        Swing([0.0, 4.0], 1.9),
        Ball(6.0),
        shot(-90.0, 32.0, read(Carried)),
        // A second photo of the same turf: nothing new. Framed wider it is the golfer's pick: at 23 px
        // an inch against the photo before's 25, it shows about 1.4 in more of the line at each end,
        // and at its far end a sliver of the line's first divot, which that photo, its reference,
        // did not reach. The one photo of the wider drills the whole-line reference leaves a pick
        // (the plan's P23b findings), where at P22 this pick's strip made the next photo one too.
        when_wider(
            shot(80.0, 30.0, NotRead(NoNewDivot, Some(Carried))),
            Pick(Carried),
        ),
        Swing([0.3, 5.2], 2.0),
        Ball(10.0),
        shot(90.0, 30.0, read(Carried)),
    ]
}

/// Turns near half a turn, the line's first divot centred on it (the module doc).
fn golfer_at_the_top() -> Vec<Step> {
    vec![
        Ball(-12.0),
        Swing([-2.0, 2.0], 2.0),
        Ball(-8.0),
        // The photo cannot say the side, so the golfer is asked, and the photo read with the answer.
        shot(180.0, 30.0, NotRead(NoDirection, None)),
        answered(180.0, 30.0, read(Given)),
        Swing([0.5, 5.0], 1.8),
        Ball(-4.0),
        shot(170.0, 29.0, read(Carried)),
        Swing([-0.5, 4.5], 2.0),
        Ball(0.0),
        Swing([0.8, 5.6], 1.7),
        Ball(4.0),
        shot(195.0, 31.0, read(Carried)),
        Swing([-1.0, 3.5], 2.2),
        Ball(8.0),
        shot(160.0, 30.0, read(Carried)),
    ]
}

/// A drill: its name, the seed of its first turf, and its steps.
type Drill = (&'static str, u64, fn() -> Vec<Step>);

/// The value at quantile `p` of sorted values.
fn quantile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

/// The three drills (the module doc).
const DRILLS: [Drill; 3] = [
    ("up", 1, up_the_photo),
    ("across", 2, across_the_photo),
    ("top", 3, golfer_at_the_top),
];

/// How many fewer pixels an inch every photo of the wider drills is: 28 to 32 become 21 to 25, about
/// 35 in of the line in an 800 px photo, the framing P22 finding 3 measured failing.
const WIDER_BY_PPI: f64 = 7.0;

/// `steps` with every photo framed [`WIDER_BY_PPI`] wider, calling for what it calls for so framed
/// ([`when_wider`]), and nothing else changed.
fn wider(steps: Vec<Step>) -> Vec<Step> {
    steps
        .into_iter()
        .map(|step| match step {
            Step::Photo {
                turn_deg,
                ppi,
                framing,
                given,
                expect,
                when_wider,
            } => Step::Photo {
                turn_deg,
                ppi: ppi - WIDER_BY_PPI,
                framing,
                given,
                expect: when_wider.unwrap_or(expect),
                when_wider: None,
            },
            step => step,
        })
        .collect()
}

#[test]
fn every_drill_is_read_end_to_end_with_no_wrong_reading() {
    hold_drills("", |steps| steps);
}

#[test]
fn every_drill_framed_at_about_35_in_of_line_reads_too() {
    // P22 finding 3's failure, which P23b's whole-line reference answers: every outcome the drills
    // call for at the closer framing is called for here too, but one, a photo framed wider than
    // its reference (`across_the_photo`'s second photo of the same turf).
    hold_drills("wider ", wider);
}

/// Runs every drill, each on its own thread, with its steps through `frame`, prints the record, and
/// fails on any wrong reading.
fn hold_drills(prefix: &'static str, frame: fn(Vec<Step>) -> Vec<Step>) {
    let runs: Vec<Run> = DRILLS
        .map(|(name, seed, steps)| {
            thread::spawn(move || run_drill(&format!("{prefix}{name}"), seed, &frame(steps())))
        })
        .into_iter()
        .map(|handle| handle.join().expect("a drill runs"))
        .collect();
    let mut wrong = Vec::new();
    let mut errors = Vec::new();
    for run in &runs {
        for line in &run.lines {
            println!("{line}");
        }
        wrong.extend(run.wrong.iter().cloned());
        errors.extend(&run.errors);
    }
    errors.sort_by(f64::total_cmp);
    let (read, picked, refused) = runs.iter().fold((0, 0, 0), |(r, p, n), run| {
        (r + run.read, p + run.picked, n + run.refused)
    });
    println!(
        "{read} read, {picked} picked, {refused} refused; {} ends, P50 {:.3} in, P95 {:.3} in, worst \
         {:.3} in",
        errors.len(),
        quantile(&errors, 0.5),
        quantile(&errors, 0.95),
        errors.last().copied().unwrap_or(f64::NAN)
    );
    assert!(wrong.is_empty(), "wrong readings:\n{}", wrong.join("\n"));
}

/// Five swings along a line, each photographed at `ppi` and read, then a sixth: the module doc's
/// limit's set-up (the test below).
fn along_a_line(ppi: f64, last: Step) -> Vec<Step> {
    vec![
        Ball(-20.0),
        Swing([-0.5, 4.5], 2.0),
        Ball(-16.0),
        shot(0.0, ppi, read(Divot)),
        Swing([0.6, 5.2], 1.8),
        Ball(-12.0),
        shot(10.0, ppi, read(Carried)),
        Swing([-0.9, 3.9], 2.1),
        Ball(-8.0),
        shot(-10.0, ppi, read(Carried)),
        Swing([0.8, 5.5], 1.7),
        Ball(-4.0),
        shot(5.0, ppi, read(Carried)),
        Swing([-0.2, 4.7], 1.9),
        Ball(0.0),
        shot(-5.0, ppi, read(Carried)),
        Swing([0.4, 5.0], 2.0),
        Ball(4.0),
        last,
    ]
}

#[test]
fn a_wide_photo_reads_after_a_wide_one_and_is_a_pick_after_a_close_one() {
    // `diff.rs`'s *What it cannot tell*, pinned so that a change to it is seen. The sixth swing
    // photographed from further off, at about the scale a phone held at the chest gives, shows the
    // first divot, 20 in back. Until P23b the line's last strip was 24 in of the line centred on its
    // newest divot, so that photo was a pick whatever came before it (the plan's P22 finding 3).
    // Since P23b the last strip is the last photo's whole line: after five photos taken as wide,
    // which showed every divot, it reads; after five taken close, the first divot is one the last
    // photo never showed, and it is still the golfer's to tell apart.
    let branches = [
        ("close", 30.0, shot(0.0, 30.0, read(Carried))),
        ("wide", 16.0, shot(0.0, 16.0, read(Carried))),
        ("wide after close", 30.0, shot(0.0, 16.0, Pick(Carried))),
    ];
    let runs: Vec<Run> = branches
        .map(|(name, ppi, last)| {
            thread::spawn(move || run_drill(name, 7, &along_a_line(ppi, last)))
        })
        .into_iter()
        .map(|handle| handle.join().expect("a drill runs"))
        .collect();
    for run in &runs {
        for line in &run.lines {
            println!("{line}");
        }
    }
    let wrong: Vec<&String> = runs.iter().flat_map(|run| &run.wrong).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn two_new_divots_three_balls_on_from_the_last_strip_can_register_onto_two_old_ones() {
    // A limit P24 found, wiring the reader into the facade, pinned so that a change to it is seen
    // (the plan's P24 findings). `up_the_photo`'s first swings with the swing that took no divot
    // photographed *before* the two that were not: the no-divot photo leaves the reference on the
    // second photo's line (C12), so the last photo is aimed 12 in further along the line than the
    // photo its reference came from, and its two new divots lie 4 in apart, as the reference's two
    // old ones do. The registration then takes the shift that lays the new pair over the old, 12 in
    // (240 strip pixels) from the true one: there the soil matches and only the faint pale grass
    // does not, where at the true shift both new divots are soil over the reference's grass. Its
    // rival share is 0.80, under `DIFF_MAX_RIVAL`, so it stands, and the photo is `no_new_divot`.
    // The same turf photographed 2 or 4 in further back registers truly and reads both divots.
    let steps = vec![
        Ball(-16.0),
        Swing([-0.6, 4.4], 2.0),
        Ball(-12.0),
        shot(5.0, 30.0, read(Divot)),
        Swing([0.4, 5.1], 1.8),
        Ball(-8.0),
        shot(-20.0, 29.0, read(Carried)),
        Miss,
        Ball(-4.0),
        shot(0.0, 30.0, NotRead(NoNewDivot, Some(Carried))),
        Swing([-1.0, 3.8], 2.1),
        Ball(0.0),
        Swing([0.9, 5.6], 1.7),
        Ball(4.0),
        // Two new divots, which the scene calls to be read.
        shot(15.0, 31.0, NotRead(NoNewDivot, Some(Carried))),
    ];
    let run = run_drill("pattern", 1, &steps);
    for line in &run.lines {
        println!("{line}");
    }
    assert!(run.wrong.is_empty(), "{:#?}", run.wrong);
}
