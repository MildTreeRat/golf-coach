//! `golf-lab read-powder`, run as the binary on photos and folders this test draws, and as the
//! library over a reader that answers in the test. [M44 P17; the line P18]
//!
//! The done-when of the M44 plan's P17: the verb prints a JSON line a photo through an injected
//! reader, and with `--review` writes each photo's review images and `contact.png`, over synthetic
//! frames. The photos the binary reads for the verb's own workings hold no powder, so each is
//! `no_line` whatever the reader's stages become. Since P18 one drawn photo holds a line, which the
//! reader finds and the verb prints, draws and turns
//! ([`a_drawn_line_across_the_photo_is_found_and_its_turned_review_stands_it_up`]). What the verb
//! prints and draws for a whole scene, a reading and a pick is held over outcomes built by hand
//! ([`a_sequence_reads_against_the_last_read_or_picked_strip_and_draws_what_was_found`]). No real
//! photo is read here: P16's are gitignored, and the gate that reads them is P22's
//! `tests/powder_real.rs` (rule 10).
//!
//! **A folder's order** is held on names, line order and instants that each disagree, because P16's
//! photos cannot catch a reader that sorts by name: theirs agree (the plan's P16 finding 2).

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use contracts::powder::PowderNotRead;
use golf_lab::read_powder::{
    contact_cell, contact_grid, list_photos, read_powder_photos_with, Listed, Request, TimeFrom,
    Toward, BALL_COLOUR, CONTACT_BAR_PX, CONTACT_GAP_PX, CONTACT_SHEET, CONTACT_TILE_PX,
    DIVOT_END_COLOUR, DIVOT_START_COLOUR, LINE_COLOUR, NOT_READ_BAR, PHOTO_REVIEW, PICK_BAR,
    READ_BAR, SHEET_BACKGROUND, STRIP_COLOUR, STRIP_REVIEW, TURNED_REVIEW, UNDECODED_BAR,
};
use image::{Rgb, RgbImage};
use impact::powder::{
    Divot, FoundLine, PowderOutcome, PowderPick, PowderReading, PowderRefusal, ScaleBall, Scene,
    SideFrom, Strip, StripMap, TargetSide, STRIP_HEIGHT_PX, STRIP_LINE_X_PX, STRIP_PX_PER_IN,
    STRIP_WIDTH_PX,
};
use impact::Frame;
use serde_json::{json, Value};

fn golf_lab(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_golf-lab"))
        .args(args)
        .output()
        .expect("golf-lab runs")
}

/// A band up a photo that is no powder: a dry straw colour, with less blue than red and green, so
/// a review can be told to be the photo by it and the reader finds no line in it. [M44 P18: P17
/// drew a bluish white, which the line finder now finds]
const STRAW: Rgb<u8> = Rgb([235, 215, 150]);

/// A photo of grass with a straw band up its middle, `width` by `height`.
fn draw_photo(path: &Path, width: u32, height: u32) {
    let mut image = RgbImage::from_pixel(width, height, Rgb([40, 90, 35]));
    for y in 0..height {
        for x in width / 2 - 3..width / 2 + 3 {
            image.put_pixel(x, y, STRAW);
        }
    }
    image.save(path).unwrap();
}

fn lines(out: &Output) -> Vec<Value> {
    String::from_utf8(out.stdout.clone())
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).expect("each line is one JSON object"))
        .collect()
}

fn stderr(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).unwrap()
}

/// The sheet's size for `count` photos, from the layout's constants.
fn sheet_size(count: usize) -> (u32, u32) {
    let (columns, rows) = contact_grid(count);
    (
        CONTACT_GAP_PX + columns * (CONTACT_TILE_PX + CONTACT_GAP_PX),
        CONTACT_GAP_PX + rows * (CONTACT_TILE_PX + CONTACT_BAR_PX + CONTACT_GAP_PX),
    )
}

/// The middle of the bar under the `index`th photo's tile.
fn bar_at(index: usize, count: usize) -> (u32, u32) {
    let [left, top] = contact_cell(index, contact_grid(count).0);
    (
        left + CONTACT_TILE_PX / 2,
        top + CONTACT_TILE_PX + CONTACT_BAR_PX / 2,
    )
}

#[test]
fn two_photos_give_two_lines_their_reviews_and_the_contact_sheet() {
    let dir = tempfile::tempdir().unwrap();
    let (first, second) = (
        dir.path().join("IMG_0001.png"),
        dir.path().join("IMG_0002.png"),
    );
    draw_photo(&first, 320, 200);
    draw_photo(&second, 200, 300);
    let review = dir.path().join("review");
    let out = golf_lab(&[
        "read-powder",
        &first.to_string_lossy(),
        &second.to_string_lossy(),
        "--sequence",
        "--review",
        &review.to_string_lossy(),
    ]);
    assert!(out.stderr.is_empty(), "{}", stderr(&out));
    assert_eq!(out.status.code(), Some(1), "no photo was read, by the stub");
    let lines = lines(&out);
    assert_eq!(lines.len(), 2);
    for (line, name) in lines.iter().zip(["IMG_0001.png", "IMG_0002.png"]) {
        assert_eq!(
            line,
            &json!({
                "photo": name,
                "previous": null,
                "captured_at": null,
                "captured_from": null,
                "outcome": "not_read",
                "reason": "no_line",
                "sentence": PowderNotRead::NoLine.sentence(),
                "retake_helps": PowderNotRead::NoLine.retake_helps(),
            })
        );
    }
    for (stem, size) in [("IMG_0001", (320, 200)), ("IMG_0002", (200, 300))] {
        let photo = image::open(review.join(stem).join(PHOTO_REVIEW))
            .unwrap()
            .to_rgb8();
        assert_eq!(photo.dimensions(), size, "{stem}");
        assert_eq!(
            photo.get_pixel(size.0 / 2, size.1 / 2),
            &STRAW,
            "{stem}: nothing found, nothing drawn"
        );
        assert!(
            !review.join(stem).join(STRIP_REVIEW).exists(),
            "{stem}: no line, no strip"
        );
    }
    let sheet = image::open(review.join(CONTACT_SHEET)).unwrap().to_rgb8();
    assert_eq!(sheet.dimensions(), sheet_size(2));
    for index in 0..2 {
        let (x, y) = bar_at(index, 2);
        assert_eq!(sheet.get_pixel(x, y), &NOT_READ_BAR, "photo {}", index + 1);
    }
    // The first tile is centred in its square: the band up its middle is in the cell's middle.
    let [left, top] = contact_cell(0, 2);
    assert_eq!(
        sheet.get_pixel(left + CONTACT_TILE_PX / 2, top + CONTACT_TILE_PX / 2),
        &STRAW
    );
    assert_eq!(sheet.get_pixel(left + 10, top + 100), &SHEET_BACKGROUND);
}

/// The reader's own line finder, through the binary: a bluish-white band across a photo of tan grass
/// is found, printed with its width and its turn, and turned up the photo in [`TURNED_REVIEW`]. No
/// ball is drawn by it, so the photo is `no_scale` with its line. [M44 P18]
#[test]
fn a_drawn_line_across_the_photo_is_found_and_its_turned_review_stands_it_up() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("across.png");
    let mut image = RgbImage::from_pixel(300, 200, Rgb([150, 135, 100]));
    for y in 96..104 {
        for x in 20..280 {
            image.put_pixel(x, y, Rgb([214, 222, 233]));
        }
    }
    image.save(&photo).unwrap();
    let review = dir.path().join("review");
    let out = golf_lab(&[
        "read-powder",
        &photo.to_string_lossy(),
        "--review",
        &review.to_string_lossy(),
    ]);
    assert!(out.stderr.is_empty(), "{}", stderr(&out));
    assert_eq!(out.status.code(), Some(1));
    let line = &lines(&out)[0];
    assert_eq!(line["outcome"], "not_read");
    assert_eq!(line["reason"], "no_scale");
    assert_eq!(line["sentence"], PowderNotRead::NoScale.sentence());
    assert!(line.get("ball").is_none() && line.get("strip").is_none());
    // Across the photo: a quarter turn stands it up, one way or the other as its last hair of tilt
    // says, and the end that is up then is the first.
    let found = &line["line"];
    let turn = found["turn_deg"].as_f64().unwrap();
    assert!(
        (turn - 90.0).abs() < 0.5 || (turn + 90.0).abs() < 0.5,
        "{found}"
    );
    let mut ends: Vec<[f64; 2]> = serde_json::from_value(found["ends"].clone()).unwrap();
    assert_eq!(ends[0][0] < ends[1][0], turn > 0.0, "{found}");
    ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
    for (end, x) in ends.iter().zip([20.0, 280.0]) {
        assert!(
            (end[0] - x).abs() < 6.0 && (end[1] - 100.0).abs() < 1.0,
            "{found}"
        );
    }
    assert!(found["width_px"].as_f64().unwrap() >= 8.0, "{found}");

    let shot = image::open(review.join("across").join(PHOTO_REVIEW))
        .unwrap()
        .to_rgb8();
    assert_eq!(shot.get_pixel(150, 100), &LINE_COLOUR);
    // Turned a quarter, the photo stands 200 wide and 300 high, a pixel more each way for the
    // turn's thousandth of a degree, and the line runs straight up it.
    let turned = image::open(review.join("across").join(TURNED_REVIEW))
        .unwrap()
        .to_rgb8();
    let (width, height) = turned.dimensions();
    assert!(
        (200..=201).contains(&width) && (300..=301).contains(&height),
        "{width} × {height}"
    );
    let drawn: Vec<(u32, u32)> = turned
        .enumerate_pixels()
        .filter(|(_, _, pixel)| **pixel == LINE_COLOUR)
        .map(|(x, y, _)| (x, y))
        .collect();
    let rows: Vec<u32> = drawn.iter().map(|&(_, y)| y).collect();
    let columns: Vec<u32> = drawn.iter().map(|&(x, _)| x).collect();
    assert!(
        rows.iter().max().unwrap() - rows.iter().min().unwrap() > 240,
        "the line runs up the turned photo"
    );
    let (left, right) = (columns.iter().min().unwrap(), columns.iter().max().unwrap());
    assert!(
        (95..=105).contains(left) && (95..=105).contains(right),
        "on one column at the photo's middle row, turned: {left} to {right}"
    );
}

/// One line of a folder's record, as Dart writes it.
fn record_line(photo: &str, captured_at: &str) -> String {
    json!({ "photo": photo, "captured_at": captured_at, "source": "library" }).to_string()
}

#[test]
fn a_folder_is_read_in_the_order_its_photos_were_taken_and_every_misplaced_photo_is_named() {
    let dir = tempfile::tempdir().unwrap();
    // The first folder's lines are in three offsets. By instant, a (21:05Z), c (21:07Z), b
    // (21:10Z): neither the line order (b, a, c) nor the name order.
    let mixed = dir.path().join("mixed");
    fs::create_dir(&mixed).unwrap();
    for name in ["a.png", "b.png", "c.png", "stray.png", ".hidden.png"] {
        draw_photo(&mixed.join(name), 40, 30);
    }
    fs::write(mixed.join("photos.json"), b"{}").unwrap();
    let record = [
        record_line("b.png", "2026-11-14T15:10:00-06:00"),
        record_line("a.png", "2026-11-14T22:05:00+01:00"),
        r#"{"photo":"c.png","captured_at":"2026-11-14T21"#.to_owned(),
        record_line("gone.png", "2026-11-14T21:00:00+00:00"),
        record_line("c.png", "2026-11-14T21:07:00+00:00"),
        record_line("b.png", "2026-11-14T20:00:00+00:00"),
    ];
    fs::write(mixed.join("captured.jsonl"), record.join("\n") + "\n").unwrap();

    // The second folder's lines share one offset, so a camera photo with no line is read at it:
    // 15:06:30 at -06:00, between its two neighbours.
    let one_zone = dir.path().join("one_zone");
    fs::create_dir(&one_zone).unwrap();
    for name in ["x.png", "y.png", "camera-20261114-150630.png"] {
        draw_photo(&one_zone.join(name), 40, 30);
    }
    let record = [
        record_line("y.png", "2026-11-14T15:07:00-06:00"),
        record_line("x.png", "2026-11-14T15:06:00-06:00"),
    ];
    fs::write(one_zone.join("captured.jsonl"), record.join("\n")).unwrap();

    // A photo named on the command line is read where it stands, between the two folders.
    let alone = dir.path().join("alone.png");
    draw_photo(&alone, 40, 30);

    let out = golf_lab(&[
        "read-powder",
        &mixed.to_string_lossy(),
        &alone.to_string_lossy(),
        &one_zone.to_string_lossy(),
    ]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let lines = lines(&out);
    let order: Vec<&str> = lines
        .iter()
        .map(|line| line["photo"].as_str().unwrap())
        .collect();
    assert_eq!(
        order,
        [
            "a.png",
            "c.png",
            "b.png",
            "stray.png",
            "alone.png",
            "x.png",
            "camera-20261114-150630.png",
            "y.png",
        ]
    );
    let times: Vec<(&Value, &Value)> = lines
        .iter()
        .map(|line| (&line["captured_at"], &line["captured_from"]))
        .collect();
    assert_eq!(
        times[0],
        (&json!("2026-11-14T22:05:00+01:00"), &json!("record"))
    );
    assert_eq!(
        times[2],
        (&json!("2026-11-14T15:10:00-06:00"), &json!("record"))
    );
    assert_eq!(times[3], (&Value::Null, &Value::Null), "stray has no time");
    assert_eq!(times[4], (&Value::Null, &Value::Null), "alone was named");
    assert_eq!(
        times[6],
        (&json!("2026-11-14T15:06:30-06:00"), &json!("camera_name"))
    );

    let notes = stderr(&out);
    for note in [
        "captured.jsonl: 1 line(s) could not be read and were skipped (line 3)",
        "captured.jsonl line 4 names gone.png, which is not in the folder",
        "captured.jsonl line 6 names b.png again, so its line 1 is kept",
        "stray.png has no line in captured.jsonl and no time could be read from its name or its \
         EXIF, so it is read after every photo with a time",
        "camera-20261114-150630.png has no line in captured.jsonl, so it is placed by its name's \
         wall clock, 2026-11-14T15:06:30, read at -06:00 (the offset of every line in \
         captured.jsonl)",
    ] {
        assert!(
            notes.contains(&format!("golf-lab read-powder: {note}\n")),
            "{note}\n---\n{notes}"
        );
    }
    assert!(!notes.contains("hidden"), "a dotted file is no photo");
    assert!(!notes.contains("photos.json"), "{notes}");
}

#[test]
fn a_photo_with_no_line_in_a_mixed_record_is_read_at_utc_and_says_it_is_a_guess() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a.png", "b.png", "camera-20261114-210600.png"] {
        draw_photo(&dir.path().join(name), 8, 8);
    }
    let record = [
        record_line("a.png", "2026-11-14T15:05:00-06:00"),
        record_line("b.png", "2026-11-14T22:07:00+01:00"),
    ];
    fs::write(dir.path().join("captured.jsonl"), record.join("\n")).unwrap();
    let listing = list_photos(&[dir.path().to_path_buf()]).unwrap();
    let names: Vec<String> = listing
        .photos
        .iter()
        .map(|photo| {
            photo
                .path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(names, ["a.png", "camera-20261114-210600.png", "b.png"]);
    assert_eq!(listing.photos[1].captured_from, Some(TimeFrom::CameraName));
    assert_eq!(
        listing.notes,
        [
            "camera-20261114-210600.png has no line in captured.jsonl, so it is placed by its \
          name's wall clock, 2026-11-14T21:06:00, read at +00:00 (a guess, since the lines in \
          captured.jsonl are in more than one offset)"
        ]
    );
}

#[test]
fn a_photo_that_will_not_decode_is_its_own_line_and_its_cell_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("IMG_0003.jpg");
    fs::write(&photo, b"not a photo").unwrap();
    let review = dir.path().join("review");
    let out = golf_lab(&[
        "read-powder",
        &photo.to_string_lossy(),
        "--review",
        &review.to_string_lossy(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let lines = lines(&out);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["reason"], "decode_failed");
    let error = lines[0]["error"].as_str().unwrap();
    assert!(error.starts_with("could not read image "), "{error}");
    assert!(!review.join("IMG_0003").join(PHOTO_REVIEW).exists());
    let sheet = image::open(review.join(CONTACT_SHEET)).unwrap().to_rgb8();
    let (x, y) = bar_at(0, 1);
    assert_eq!(sheet.get_pixel(x, y), &UNDECODED_BAR);
    let [left, top] = contact_cell(0, 1);
    assert_eq!(
        sheet.get_pixel(left + CONTACT_TILE_PX / 2, top + CONTACT_TILE_PX / 2),
        &SHEET_BACKGROUND
    );
}

#[test]
fn help_is_the_usage_and_every_refusal_names_what_was_wrong() {
    let out = golf_lab(&["read-powder", "--help"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8(out.stdout).unwrap().contains(
        "golf-lab read-powder PHOTO|FOLDER... [--toward PHOTO=up|down|left|right]... \
         [--sequence] [--review DIR]"
    ));

    for (args, problem) in [
        (
            &["read-powder"][..],
            "read-powder: the following arguments are required: PHOTO",
        ),
        (
            &["read-powder", "--toward", "a=left"][..],
            "read-powder: the following arguments are required: PHOTO",
        ),
        (
            &["read-powder", "a.jpg", "--toward"][..],
            "read-powder: argument --toward: expected one argument",
        ),
        (
            &["read-powder", "a.jpg", "--toward", "a"][..],
            "read-powder: argument --toward: invalid value: 'a' (expected \
             PHOTO=up|down|left|right)",
        ),
        (
            &["read-powder", "a.jpg", "--toward=a=sideways"][..],
            "read-powder: argument --toward: invalid value: 'a=sideways' (expected \
             PHOTO=up|down|left|right)",
        ),
        (
            &["read-powder", "a.jpg", "--toward", "=left"][..],
            "read-powder: argument --toward: invalid value: '=left' (expected \
             PHOTO=up|down|left|right)",
        ),
        (
            &["read-powder", "a.jpg", "--review"][..],
            "read-powder: argument --review: expected one argument",
        ),
        (
            &["read-powder", "a.jpg", "--sequence=yes"][..],
            "read-powder: argument --sequence: ignored explicit argument \"yes\"",
        ),
        (
            &["read-powder", "a.jpg", "--label", "x"][..],
            "read-powder: unrecognized arguments: --label",
        ),
        // The hand is gone since P19: the side is the photo's, or given by --toward.
        (
            &["read-powder", "a.jpg", "--hand", "right"][..],
            "read-powder: unrecognized arguments: --hand",
        ),
    ] {
        let out = golf_lab(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let stderr = stderr(&out);
        assert!(
            stderr.starts_with(&format!("golf-lab: {problem}\n")),
            "{args:?}: {stderr}"
        );
        assert!(stderr.contains("usage: golf-lab"), "{args:?}");
    }
}

#[test]
fn a_path_that_is_not_there_is_refused_before_any_is_read_and_so_is_an_empty_folder() {
    let dir = tempfile::tempdir().unwrap();
    let there = dir.path().join("IMG_0001.png");
    draw_photo(&there, 64, 48);
    let absent = dir.path().join("IMG_0002.png");
    let review = dir.path().join("review");
    let out = golf_lab(&[
        "read-powder",
        &there.to_string_lossy(),
        &absent.to_string_lossy(),
        "--review",
        &review.to_string_lossy(),
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty(), "no line, not even the photo there");
    let stderr_text = stderr(&out);
    assert!(
        stderr_text.starts_with("golf-lab read-powder: ")
            && stderr_text.contains("IMG_0002.png not found, so no photo was read"),
        "{stderr_text}"
    );
    assert!(!review.exists(), "nothing was reviewed");

    let empty = dir.path().join("empty");
    fs::create_dir(&empty).unwrap();
    fs::write(empty.join("captured.jsonl"), "").unwrap();
    let out = golf_lab(&["read-powder", &empty.to_string_lossy()]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let stderr_text = stderr(&out);
    assert!(stderr_text.contains("holds no photo\n"), "{stderr_text}");
    assert!(
        stderr_text.ends_with("golf-lab read-powder: no photo to read, so none was read\n"),
        "{stderr_text}"
    );
}

/// The reader's ball and side, through the binary: a drawn line across tan grass with a yellow ball
/// by it and no divot has its ball and no side of its own (`no_direction`), and `--toward` gives
/// it one, printed as `given`; past the side, with no soil by the line, the reader cuts its strip and
/// answers `no_new_divot` with it (P20). A `--toward` naming no photo read is refused before any is.
/// [M44 P19; the strip P20]
#[test]
fn a_side_given_by_hand_reaches_the_reader_and_one_naming_no_photo_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("across.png");
    let mut image = RgbImage::from_pixel(300, 200, Rgb([150, 135, 100]));
    for y in 96..104 {
        for x in 20..280 {
            image.put_pixel(x, y, Rgb([214, 222, 233]));
        }
    }
    for y in 110..150 {
        for x in 130..170 {
            if (f64::from(x) + 0.5 - 150.0).hypot(f64::from(y) + 0.5 - 130.0) <= 12.0 {
                image.put_pixel(x, y, Rgb([216, 228, 52]));
            }
        }
    }
    image.save(&photo).unwrap();

    let out = golf_lab(&["read-powder", &photo.to_string_lossy()]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let line = &lines(&out)[0];
    assert_eq!(line["reason"], "no_direction", "{line}");
    assert_eq!(line["sentence"], PowderNotRead::NoDirection.sentence());
    let ball = &line["ball"];
    let centre: [f64; 2] = serde_json::from_value(ball["centre_px"].clone()).unwrap();
    assert!(
        (centre[0] - 150.0).abs() < 0.5 && (centre[1] - 130.0).abs() < 0.5,
        "{ball}"
    );
    assert!(
        (ball["radius_px"].as_f64().unwrap() - 12.0).abs() < 0.5,
        "{ball}"
    );
    assert!(line.get("side").is_none(), "{line}");

    let out = golf_lab(&[
        "read-powder",
        &photo.to_string_lossy(),
        "--toward",
        "across=down",
    ]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let line = &lines(&out)[0];
    assert_eq!(line["reason"], "no_new_divot", "{line}");
    assert_eq!(line["side"]["from"], "given", "{line}");
    let toward: [f64; 2] = serde_json::from_value(line["side"]["toward"].clone()).unwrap();
    assert!(toward[0].abs() < 0.02 && toward[1] > 0.999, "{line}");
    let strip = &line["strip"];
    assert_eq!(strip["width"], json!(STRIP_WIDTH_PX), "{line}");
    assert_eq!(strip["height"], json!(STRIP_HEIGHT_PX), "{line}");
    assert_eq!(strip["line_x_px"], json!(STRIP_LINE_X_PX), "{line}");
    assert_eq!(strip["px_per_in"], json!(STRIP_PX_PER_IN), "{line}");

    let out = golf_lab(&[
        "read-powder",
        &photo.to_string_lossy(),
        "--toward",
        "IMG_9=left",
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert_eq!(
        stderr(&out),
        "golf-lab read-powder: --toward names IMG_9, which is no photo read, so none was read\n"
    );
}

// --- The verb over a reader that answers in the test ------------------------------------------

/// The photos' size, and a grey that nothing drawn is.
const PHOTO: (usize, usize) = (200, 160);
const GREY: u8 = 60;

/// The stood-in reference's height: the line as long as the stood-in photo ran it, longer than the
/// strip's 120 rows.
const REFERENCE_ROWS: usize = 300;

/// A scene on a 200 × 160 photo, for a right-hander: the line up the photo at `x` 100.5, the ball
/// on it at the bottom, the target to the photo's left, and a 40 × 120 strip turned so that its `+x`
/// runs toward the target, `x` 20 on the line, four pixels an inch. The strip's first byte is
/// `tag`, and so is its reference's, so what a photo is read against is seen by it; the reference
/// is [`REFERENCE_ROWS`] tall, so that it is seen to be the reference and not the strip (P23b).
fn scene(tag: u8) -> Scene {
    let mut strip = vec![90; 40 * 120 * 3];
    strip[0] = tag;
    let mut reference = vec![90; 40 * REFERENCE_ROWS * 3];
    reference[0] = tag;
    Scene {
        line: FoundLine {
            ends: [[100.5, 20.5], [100.5, 140.5]],
            width_px: 6.0,
        },
        ball: ScaleBall {
            centre_px: [100.5, 120.5],
            radius_px: 8.0,
        },
        side: TargetSide {
            toward: [-1.0, 0.0],
            from: SideFrom::Divot,
        },
        strip: Strip {
            frame: Frame {
                width: 40,
                height: 120,
                rgb: strip,
            },
            reference: Frame {
                width: 40,
                height: REFERENCE_ROWS,
                rgb: reference,
            },
            line_x_px: 20.0,
            px_per_in: 4.0,
            map: StripMap {
                origin_px: [120.5, 20.5],
                across_px: [-1.0, 0.0],
                along_px: [0.0, 1.0],
            },
        },
    }
}

/// One divot from 1 in after the line to 4 in after it, 50 pixels down the strip.
fn divot() -> Divot {
    Divot {
        start_px: [24.0, 50.0],
        end_px: [36.0, 50.0],
        start_in: 1.0,
        end_in: 4.0,
    }
}

fn listed(name: &str) -> Listed {
    Listed {
        path: PathBuf::from(name),
        captured_at: None,
        captured_from: None,
    }
}

/// The reader here answers by each photo's first byte: 1 read, 2 a pick, 3 `no_new_divot` with
/// the strip, 4 `no_scale` with the line alone. Each strip it returns carries its photo's byte.
#[test]
fn a_sequence_reads_against_the_last_read_or_picked_strip_and_draws_what_was_found() {
    let dir = tempfile::tempdir().unwrap();
    let review = dir.path().join("review");
    let names = ["a.png", "b.png", "c.png", "d.png", "e.png", "f.png"];
    let photos: Vec<Listed> = names.iter().map(|name| listed(name)).collect();
    let first_byte = |photo: &Path| match photo.to_str().unwrap() {
        "a.png" | "f.png" => 1,
        "d.png" => 2,
        "b.png" => 3,
        _ => 4,
    };
    let mut decode = |photo: &Path| {
        if photo == Path::new("c.png") {
            Err("could not read image c.png: boom".to_owned())
        } else {
            let mut rgb = vec![GREY; PHOTO.0 * PHOTO.1 * 3];
            rgb[0] = first_byte(photo);
            Ok(Frame {
                width: PHOTO.0,
                height: PHOTO.1,
                rgb,
            })
        }
    };
    let against = RefCell::new(Vec::new());
    let given = RefCell::new(Vec::new());
    let mut read = |photo: &Frame, previous: Option<&Frame>, toward: Option<[f64; 2]>| {
        // Since P23b the reference is the strip's whole line, never the strip itself.
        assert!(previous.is_none_or(|strip| strip.height == REFERENCE_ROWS));
        against
            .borrow_mut()
            .push(previous.map(|strip| strip.rgb[0]));
        given.borrow_mut().push(toward);
        let tag = photo.rgb[0];
        let scene = scene(tag);
        match tag {
            1 => PowderOutcome::Read(PowderReading {
                scene,
                new_line: false,
                divots: vec![divot()],
            }),
            2 => PowderOutcome::NeedsPick(PowderPick { scene }),
            3 => PowderOutcome::NotRead {
                reason: PowderRefusal::NoNewDivot,
                line: Some(scene.line),
                ball: Some(scene.ball),
                side: Some(scene.side),
                strip: Some(scene.strip),
            },
            _ => PowderOutcome::NotRead {
                reason: PowderRefusal::NoScale,
                line: Some(scene.line),
                ball: None,
                side: None,
                strip: None,
            },
        }
    };
    // A side given by hand for d, by its stem, and for b twice, by its file name, the last winning.
    let request = Request {
        photos: Vec::new(),
        sequence: true,
        review: Some(review.clone()),
        toward: vec![
            ("b.png".into(), Toward::Up),
            ("d".into(), Toward::Right),
            ("b.png".into(), Toward::Left),
        ],
    };
    let mut out = Vec::new();
    let code =
        read_powder_photos_with(&request, &photos, &mut decode, &mut read, &mut out).unwrap();
    assert_eq!(code, 1);
    // c never reached the reader. b's nothing new left the reference on a, so a retake would
    // still see a's divot as new; d's pick moved it, and e's refusal did not.
    assert_eq!(
        *against.borrow(),
        [None, Some(1), Some(1), Some(2), Some(2)]
    );
    // Each photo is handed its own --toward, as a direction in the photo, and c never reached it.
    assert_eq!(
        *given.borrow(),
        [None, Some([-1.0, 0.0]), Some([1.0, 0.0]), None, None]
    );
    let lines: Vec<Value> = String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let previous: Vec<&Value> = lines.iter().map(|line| &line["previous"]).collect();
    assert_eq!(
        previous,
        [
            &Value::Null,
            &json!("a.png"),
            &Value::Null,
            &json!("a.png"),
            &json!("d.png"),
            &json!("d.png"),
        ]
    );

    // A reading's every field.
    let read_line = &lines[0];
    assert_eq!(read_line["outcome"], "read");
    assert_eq!(
        read_line["line"],
        json!({ "ends": [[100.5, 20.5], [100.5, 140.5]], "width_px": 6.0, "turn_deg": 0.0 })
    );
    assert_eq!(
        read_line["ball"],
        json!({ "centre_px": [100.5, 120.5], "radius_px": 8.0, "px_per_in": 16.0 / 1.68 })
    );
    assert_eq!(
        read_line["side"],
        json!({ "toward": [-1.0, 0.0], "from": "divot" })
    );
    assert_eq!(
        read_line["strip"],
        json!({
            "width": 40,
            "height": 120,
            "line_x_px": 20.0,
            "px_per_in": 4.0,
            "map": {
                "origin_px": [120.5, 20.5],
                "across_px": [-1.0, 0.0],
                "along_px": [0.0, 1.0],
            },
        })
    );
    assert_eq!(read_line["new_line"], false);
    assert_eq!(
        read_line["divots"],
        json!([{ "start_px": [24.0, 50.0], "end_px": [36.0, 50.0], "start_in": 1.0, "end_in": 4.0 }])
    );
    assert!(read_line.get("reason").is_none());

    // A refusal past the strip keeps it; one past the line alone keeps the line.
    assert_eq!(lines[1]["reason"], "no_new_divot");
    assert_eq!(lines[1]["sentence"], PowderNotRead::NoNewDivot.sentence());
    assert_eq!(lines[1]["strip"]["width"], 40);
    assert!(lines[1].get("divots").is_none());
    assert_eq!(lines[2]["reason"], "decode_failed");
    assert_eq!(lines[2]["error"], "could not read image c.png: boom");
    assert_eq!(lines[3]["outcome"], "needs_pick");
    assert_eq!(lines[3]["strip"]["height"], 120);
    assert_eq!(lines[4]["reason"], "no_scale");
    assert!(lines[4].get("line").is_some());
    assert!(lines[4].get("ball").is_none() && lines[4].get("strip").is_none());

    // The reading's review: the line, the ball's ring, the strip's outline, and the divot's start
    // and end carried back through the strip's map, 96.5 and 84.5 across at 70.5 down.
    let shot = image::open(review.join("a").join(PHOTO_REVIEW))
        .unwrap()
        .to_rgb8();
    assert_eq!(shot.dimensions(), (200, 160));
    assert_eq!(shot.get_pixel(100, 40), &LINE_COLOUR);
    assert_eq!(shot.get_pixel(108, 120), &BALL_COLOUR);
    assert_eq!(shot.get_pixel(120, 100), &STRIP_COLOUR);
    assert_eq!(shot.get_pixel(96, 70), &DIVOT_START_COLOUR);
    assert_eq!(shot.get_pixel(84, 70), &DIVOT_END_COLOUR);
    assert_eq!(shot.get_pixel(30, 30), &Rgb([GREY; 3]));
    let strip = image::open(review.join("a").join(STRIP_REVIEW))
        .unwrap()
        .to_rgb8();
    assert_eq!(strip.dimensions(), (40, 120));
    assert_eq!(strip.get_pixel(20, 5), &LINE_COLOUR);
    assert_eq!(strip.get_pixel(24, 50), &DIVOT_START_COLOUR);
    assert_eq!(strip.get_pixel(36, 50), &DIVOT_END_COLOUR);

    // The pick and the no_new_divot have their strips; the no_scale photo has its line alone.
    assert!(review.join("d").join(STRIP_REVIEW).exists());
    assert!(review.join("b").join(STRIP_REVIEW).exists());
    let no_scale = image::open(review.join("e").join(PHOTO_REVIEW))
        .unwrap()
        .to_rgb8();
    assert_eq!(no_scale.get_pixel(100, 40), &LINE_COLOUR);
    assert_eq!(no_scale.get_pixel(108, 120), &Rgb([GREY; 3]), "no ball");
    assert!(!review.join("e").join(STRIP_REVIEW).exists());
    assert!(!review.join("c").exists(), "c was never decoded");
    // A found line is turned up its review: here it runs up the photo already, so no turn at all.
    let turned = image::open(review.join("e").join(TURNED_REVIEW))
        .unwrap()
        .to_rgb8();
    assert_eq!(turned.dimensions(), (200, 160));
    assert_eq!(turned.get_pixel(100, 40), &LINE_COLOUR);
    assert_eq!(turned.get_pixel(30, 30), &Rgb([GREY; 3]));

    // The sheet: each photo's bar by its outcome, in the lines' order, and the reading's tile
    // with its divot drawn.
    let sheet = image::open(review.join(CONTACT_SHEET)).unwrap().to_rgb8();
    assert_eq!(sheet.dimensions(), sheet_size(6));
    for (index, bar) in [
        READ_BAR,
        NOT_READ_BAR,
        UNDECODED_BAR,
        PICK_BAR,
        NOT_READ_BAR,
        READ_BAR,
    ]
    .iter()
    .enumerate()
    {
        let (x, y) = bar_at(index, 6);
        assert_eq!(sheet.get_pixel(x, y), bar, "photo {}", index + 1);
    }
    let [left, top] = contact_cell(0, contact_grid(6).0);
    let tile_left = left + (CONTACT_TILE_PX - 200) / 2;
    let tile_top = top + (CONTACT_TILE_PX - 160) / 2;
    assert_eq!(
        sheet.get_pixel(tile_left + 96, tile_top + 70),
        &DIVOT_START_COLOUR
    );

    // A re-run without --sequence reads every photo as a fresh line's, and all read is exit 0.
    // The stale strip of a photo that now finds none is gone.
    let request = Request {
        sequence: false,
        ..request
    };
    let photos = vec![listed("a.png"), listed("e.png"), listed("f.png")];
    against.borrow_mut().clear();
    given.borrow_mut().clear();
    let mut out = Vec::new();
    let code =
        read_powder_photos_with(&request, &photos[..1], &mut decode, &mut read, &mut out).unwrap();
    assert_eq!(code, 0);
    let mut out = Vec::new();
    read_powder_photos_with(&request, &photos, &mut decode, &mut read, &mut out).unwrap();
    assert_eq!(*against.borrow(), [None, None, None, None]);
    fs::write(review.join("e").join(STRIP_REVIEW), b"old").unwrap();
    read_powder_photos_with(&request, &photos[1..2], &mut decode, &mut read, &mut out).unwrap();
    assert!(
        !review.join("e").join(STRIP_REVIEW).exists(),
        "the stale strip"
    );
}
