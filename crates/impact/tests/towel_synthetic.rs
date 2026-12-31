//! The towel reader on drawn profile frames: the M54 plan's P20 gate. [M54 P20]
//!
//! Each clip is a ball, a towel behind it, and a club, drawn noise-free on a mat, as D16's
//! profile sees them. A club that meets the towel before the ball is contacted, with inches
//! behind the ball. A club that reaches the ball with the towel untouched is cleared, inches
//! blank. No ball, or no towel, is unclear and carries no flag and no inches. The version on
//! every reading is 2.

use impact::towel::{read_towel, TowelFlag, TowelReading, BALL_DIAMETER_IN, READER_VERSION};
use impact::Frame;

const WIDTH: usize = 640;
const HEIGHT: usize = 360;
const MAT: [u8; 3] = [36, 92, 42];
const BALL_RGB: [u8; 3] = [250, 250, 250];
const TOWEL_RGB: [u8; 3] = [196, 42, 42];
const CLUB_RGB: [u8; 3] = [176, 176, 176];

/// Ball diameter, pixels. 40 px is 1.68 in, so an inch is 40/1.68 px.
const D: f64 = 40.0;
/// Ball centre. Target to the right: the towel sits to the left, behind the ball.
const BALL: [f64; 2] = [400.0, 280.0];
/// How far behind the ball the towel's centre is drawn, inches.
const TOWEL_BEHIND_IN: f64 = 3.0;
const TOWEL_WIDTH_IN: f64 = 2.0;
const TOWEL_HEIGHT_IN: f64 = 0.40;
const CLUB_LENGTH: f64 = 56.0;
const CLUB_WIDTH: f64 = 12.0;

fn px_per_in() -> f64 {
    D / BALL_DIAMETER_IN
}

fn px(inches: f64) -> f64 {
    inches * px_per_in()
}

fn field() -> Frame {
    Frame {
        width: WIDTH,
        height: HEIGHT,
        rgb: MAT.repeat(WIDTH * HEIGHT),
    }
}

fn set(frame: &mut Frame, x: usize, y: usize, rgb: [u8; 3]) {
    let at = (y * frame.width + x) * 3;
    frame.rgb[at..at + 3].copy_from_slice(&rgb);
}

fn paint(
    frame: &mut Frame,
    center: [f64; 2],
    reach: f64,
    rgb: [u8; 3],
    inside: impl Fn(f64, f64) -> bool,
) {
    let span = |c: f64, limit: usize| {
        let low = (c - reach).floor().max(0.0) as usize;
        let high = ((c + reach).ceil().max(0.0) as usize).min(limit);
        low..high
    };
    for y in span(center[1], frame.height) {
        for x in span(center[0], frame.width) {
            if inside(x as f64 + 0.5 - center[0], y as f64 + 0.5 - center[1]) {
                set(frame, x, y, rgb);
            }
        }
    }
}

fn draw_ball(frame: &mut Frame, center: [f64; 2]) {
    let radius = D / 2.0;
    paint(frame, center, radius + 1.0, BALL_RGB, |dx, dy| {
        dx * dx + dy * dy <= radius * radius
    });
}

fn draw_towel(frame: &mut Frame, center: [f64; 2]) {
    let half_w = px(TOWEL_WIDTH_IN) / 2.0;
    let half_h = px(TOWEL_HEIGHT_IN) / 2.0;
    paint(frame, center, half_w + half_h + 1.0, TOWEL_RGB, |dx, dy| {
        dx.abs() <= half_w && dy.abs() <= half_h
    });
}

fn draw_club(frame: &mut Frame, center: [f64; 2]) {
    paint(
        frame,
        center,
        (CLUB_LENGTH + CLUB_WIDTH) / 2.0 + 1.0,
        CLUB_RGB,
        |dx, dy| dx.abs() <= CLUB_LENGTH / 2.0 && dy.abs() <= CLUB_WIDTH / 2.0,
    );
}

fn ground_y() -> f64 {
    BALL[1] + D / 2.0
}

fn towel_center(behind_positive_x: bool) -> [f64; 2] {
    let dx = px(TOWEL_BEHIND_IN);
    let x = if behind_positive_x {
        BALL[0] - dx
    } else {
        BALL[0] + dx
    };
    [x, ground_y() - px(TOWEL_HEIGHT_IN) / 2.0]
}

fn scene(with_ball: bool, with_towel: bool, towel_left: bool, club: Option<[f64; 2]>) -> Frame {
    let mut frame = field();
    if with_towel {
        draw_towel(&mut frame, towel_center(towel_left));
    }
    if with_ball {
        draw_ball(&mut frame, BALL);
    }
    if let Some(club) = club {
        draw_club(&mut frame, club);
    }
    frame
}

fn club_on_towel(towel_left: bool) -> [f64; 2] {
    let towel = towel_center(towel_left);
    [towel[0], towel[1] - CLUB_WIDTH / 2.0]
}

fn club_on_ball() -> [f64; 2] {
    [BALL[0], BALL[1] - D / 2.0 - CLUB_WIDTH / 2.0]
}

fn club_high() -> [f64; 2] {
    [BALL[0] - px(1.0), 80.0]
}

fn assert_version(reading: &TowelReading) {
    assert_eq!(reading.reader_version, 2);
    assert_eq!(reading.reader_version, READER_VERSION);
}

#[test]
fn towel_synthetic_contacted_with_inches_behind() {
    let frames = [
        scene(true, true, true, Some(club_high())),
        scene(true, true, true, Some(club_on_towel(true))),
        scene(true, true, true, Some(club_on_towel(true))),
    ];
    let reading = read_towel(&frames);
    assert_version(&reading);
    assert_eq!(reading.flag, Some(TowelFlag::Contacted));
    let inches = reading
        .low_point_in
        .expect("the drawn ball has a known width, so the contact is scaled");
    assert!(inches < 0.0, "a towel hit is behind the ball, got {inches}");
    assert!(
        (inches + TOWEL_BEHIND_IN).abs() <= 0.4,
        "drawn {TOWEL_BEHIND_IN} in behind, read {inches}"
    );
}

#[test]
fn towel_synthetic_mirrored_still_behind() {
    let frames = [
        scene(true, true, false, Some([BALL[0] + px(1.0), 80.0])),
        scene(true, true, false, Some(club_on_towel(false))),
    ];
    let reading = read_towel(&frames);
    assert_version(&reading);
    assert_eq!(reading.flag, Some(TowelFlag::Contacted));
    let inches = reading.low_point_in.expect("scaled by the drawn ball");
    assert!(inches < 0.0, "behind is negative either way, got {inches}");
    assert!((inches + TOWEL_BEHIND_IN).abs() <= 0.4);
}

#[test]
fn towel_synthetic_cleared_inches_blank() {
    let frames = [
        scene(true, true, true, Some(club_high())),
        scene(true, true, true, Some(club_on_ball())),
        scene(true, true, true, Some(club_on_ball())),
    ];
    let reading = read_towel(&frames);
    assert_version(&reading);
    assert_eq!(reading.flag, Some(TowelFlag::Cleared));
    assert_eq!(reading.low_point_in, None);
}

#[test]
fn towel_synthetic_no_ball_is_unclear() {
    let frames = [scene(false, true, true, Some(club_on_towel(true)))];
    let reading = read_towel(&frames);
    assert_version(&reading);
    assert_eq!(reading.flag, None);
    assert_eq!(reading.low_point_in, None);
}

#[test]
fn towel_synthetic_no_towel_is_unclear() {
    let frames = [scene(true, false, true, Some(club_on_ball()))];
    let reading = read_towel(&frames);
    assert_version(&reading);
    assert_eq!(reading.flag, None);
    assert_eq!(reading.low_point_in, None);
}

#[test]
fn towel_synthetic_empty_clip_is_unclear() {
    let reading = read_towel(&[]);
    assert_version(&reading);
    assert_eq!(reading.flag, None);
    assert_eq!(reading.low_point_in, None);
}
