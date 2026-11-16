//! Synthetic photos of a foot-powder line on dormant grass, for the powder reader's tests. [M44 P18]
//!
//! The reader is tuned on P16's 12 real photos (`data/raw/powder/2026-11-14/`, gitignored), and
//! these scenes are what the tests can hold it to without them: a line drawn where the test knows it
//! is, at any turn, and the things P16's photos put beside it. It lives under `tests/` in a
//! directory, as `tape_scene` does, so each test file that wants it says `mod powder_scene;`. Later
//! stages (P19 to P22) add to it rather than draw their own.
//!
//! # What a photo holds
//!
//! - **Grass**, dormant and tan as P16's is, each pixel by a hash: mostly tan, with pale blades,
//!   dark gaps and a little green. The pale blades are bluer than the tan by less than
//!   `POWDER_COOL_MIN`, as the palest real ones are, and the gaps bluer by more but dark, so both
//!   are near misses the reader must turn down.
//! - **Powder lines** ([`Line`]): a band of bluish white, sprayed, so only [`Line::cover`] of its
//!   pixels are powder and the grass shows through the rest.
//! - **Divots** ([`Divot`]): dark soil over the grass and the powder, which breaks a line where it
//!   crosses it. [`Divot::across`] places one by inches from a line, as the reader measures it.
//! - **Loose soil** ([`Scene::loose`]): turned soil with dead grass through it, lighter than a
//!   divot's and darker than grass, under the divots: what P16's troughs run on into. [M44 P20]
//! - **Pale grass** ([`Scene::pale`]): patches where the pale blades are thick, under the lines,
//!   the turf's own pattern at the soil's scale, which two photos of one patch of grass share and
//!   the diff registers on besides the divots (P21 found real turf to vary so, and its grain not to
//!   correlate between photos). [M44 P21]
//! - **Things**: white shoes ([`Scene::shoes`], solid ellipses), yellow range balls, and an orange
//!   alignment stick, each a colour P16's photos hold.
//!
//! Every pixel has a fixed grain of −3 to +3 levels, so no region is flat.

#![allow(dead_code)] // Each test file that includes this module uses part of it.

use impact::Frame;

#[path = "../tape_scene/mod.rs"]
mod tape_scene;

pub use tape_scene::write_png;

pub const TAN: [u8; 3] = [150, 135, 100];
pub const PALE_BLADE: [u8; 3] = [192, 186, 152];
pub const DARK_GAP: [u8; 3] = [92, 82, 64];
pub const GREEN: [u8; 3] = [108, 124, 78];
pub const POWDER: [u8; 3] = [214, 222, 233];
pub const SOIL: [u8; 3] = [78, 62, 46];
/// Between the reader's soil floor and its loose-soil one on this grass (`LOOSE_SOIL_RATIO`).
pub const LOOSE_SOIL: [u8; 3] = [104, 88, 64];
pub const SHOE: [u8; 3] = [238, 240, 243];
pub const BALL: [u8; 3] = [216, 228, 52];
pub const STICK: [u8; 3] = [236, 132, 32];

/// A straight band of powder.
#[derive(Debug, Clone, Copy)]
pub struct Line {
    /// Its middle, photo pixels.
    pub centre: [f64; 2],
    /// Its direction, degrees clockwise from the photo's up. 0 runs up the photo, 90 across it.
    pub angle_deg: f64,
    pub length_px: f64,
    pub width_px: f64,
    /// The share of its pixels that are powder.
    pub cover: f64,
}

impl Line {
    /// A line through `centre` at `angle_deg`, a fresh one's cover.
    pub fn new(centre: [f64; 2], angle_deg: f64, length_px: f64, width_px: f64) -> Line {
        Line {
            centre,
            angle_deg,
            length_px,
            width_px,
            cover: 0.7,
        }
    }

    /// The unit vector along it, toward its end at `+length / 2`.
    pub fn along(&self) -> [f64; 2] {
        let a = self.angle_deg.to_radians();
        [a.sin(), -a.cos()]
    }

    /// Its two ends, the one it points toward first.
    pub fn ends(&self) -> [[f64; 2]; 2] {
        let [dx, dy] = self.along();
        let half = self.length_px / 2.0;
        [
            [self.centre[0] + dx * half, self.centre[1] + dy * half],
            [self.centre[0] - dx * half, self.centre[1] - dy * half],
        ]
    }

    /// The turn that stands it up the photo, as `FoundLine::turn_deg` gives it: in `(−90, 90]`.
    pub fn turn_deg(&self) -> f64 {
        let mut turn = -self.angle_deg;
        while turn <= -90.0 {
            turn += 180.0;
        }
        while turn > 90.0 {
            turn -= 180.0;
        }
        turn
    }

    /// Where a photo point lies against it: along from its middle, and across.
    fn local(&self, [x, y]: [f64; 2]) -> (f64, f64) {
        let [ax, ay] = self.along();
        let (dx, dy) = (x - self.centre[0], y - self.centre[1]);
        (dx * ax + dy * ay, dx * -ay + dy * ax)
    }
}

/// A patch of turned soil: an ellipse, its long axis at `angle_deg` clockwise from up.
#[derive(Debug, Clone, Copy)]
pub struct Divot {
    pub centre: [f64; 2],
    pub angle_deg: f64,
    pub length_px: f64,
    pub width_px: f64,
}

impl Divot {
    /// A divot across `line`, its long axis across it, from `from_in` to `to_in` inches from the
    /// line's axis along `toward` (a unit vector across the line), `width_in` wide, its middle
    /// `along_in` inches along the line from the line's middle (toward [`Line::along`]), at `ppi`
    /// photo pixels an inch.
    pub fn across(
        line: &Line,
        toward: [f64; 2],
        [from_in, to_in]: [f64; 2],
        width_in: f64,
        along_in: f64,
        ppi: f64,
    ) -> Divot {
        let middle = (from_in + to_in) / 2.0 * ppi;
        let along = line.along();
        Divot {
            centre: [
                line.centre[0] + toward[0] * middle + along[0] * along_in * ppi,
                line.centre[1] + toward[1] * middle + along[1] * along_in * ppi,
            ],
            angle_deg: toward[0].atan2(-toward[1]).to_degrees(),
            length_px: (to_in - from_in) * ppi,
            width_px: width_in * ppi,
        }
    }

    /// Whether a photo point lies in it.
    pub fn holds(&self, at: [f64; 2]) -> bool {
        in_ellipse(
            self.centre,
            self.angle_deg,
            self.length_px,
            self.width_px,
            at,
        )
    }
}

/// A solid ellipse of one colour.
#[derive(Debug, Clone, Copy)]
pub struct Blob {
    pub centre: [f64; 2],
    pub angle_deg: f64,
    pub length_px: f64,
    pub width_px: f64,
}

fn in_ellipse(centre: [f64; 2], angle_deg: f64, length: f64, width: f64, [x, y]: [f64; 2]) -> bool {
    let a = angle_deg.to_radians();
    let (ax, ay) = (a.sin(), -a.cos());
    let (dx, dy) = (x - centre[0], y - centre[1]);
    let along = dx * ax + dy * ay;
    let across = -dx * ay + dy * ax;
    (along / (length / 2.0)).powi(2) + (across / (width / 2.0)).powi(2) <= 1.0
}

/// One photo: grass and its pale patches, then lines, then loose soil, then divots, then things,
/// each over the last.
#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub width: usize,
    pub height: usize,
    pub lines: Vec<Line>,
    pub divots: Vec<Divot>,
    /// Patches of loose soil, drawn under the divots. [M44 P20]
    pub loose: Vec<Divot>,
    /// Patches of pale grass, drawn under the lines. [M44 P21]
    pub pale: Vec<Divot>,
    pub shoes: Vec<Blob>,
    /// Balls: centre and radius.
    pub balls: Vec<([f64; 2], f64)>,
    /// Alignment sticks: their two ends and their width.
    pub sticks: Vec<([[f64; 2]; 2], f64)>,
}

impl Scene {
    /// Bare grass, `width × height`.
    pub fn grass(width: usize, height: usize) -> Scene {
        Scene {
            width,
            height,
            ..Scene::default()
        }
    }

    pub fn with_line(mut self, line: Line) -> Scene {
        self.lines.push(line);
        self
    }

    pub fn draw(&self) -> Frame {
        let mut rgb = Vec::with_capacity(self.width * self.height * 3);
        for row in 0..self.height {
            for column in 0..self.width {
                let at = [column as f64 + 0.5, row as f64 + 0.5];
                let colour = self.colour(column, row, at);
                let grain = noise(column, row);
                rgb.extend(colour.map(|c| (f64::from(c) + grain).clamp(0.0, 255.0) as u8));
            }
        }
        Frame {
            width: self.width,
            height: self.height,
            rgb,
        }
    }

    fn colour(&self, column: usize, row: usize, at: [f64; 2]) -> [u8; 3] {
        if self
            .balls
            .iter()
            .any(|&(centre, radius)| (at[0] - centre[0]).hypot(at[1] - centre[1]) <= radius)
        {
            return BALL;
        }
        if self.shoes.iter().any(|shoe| {
            in_ellipse(
                shoe.centre,
                shoe.angle_deg,
                shoe.length_px,
                shoe.width_px,
                at,
            )
        }) {
            return SHOE;
        }
        if self.sticks.iter().any(|&([a, b], width)| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length = dx.hypot(dy);
            let t = ((at[0] - a[0]) * dx + (at[1] - a[1]) * dy) / (length * length);
            let off = ((at[0] - a[0]) * dy - (at[1] - a[1]) * dx).abs() / length;
            (0.0..=1.0).contains(&t) && off <= width / 2.0
        }) {
            return STICK;
        }
        if self.divots.iter().any(|divot| {
            in_ellipse(
                divot.centre,
                divot.angle_deg,
                divot.length_px,
                divot.width_px,
                at,
            )
        }) {
            return SOIL;
        }
        if self.loose.iter().any(|patch| patch.holds(at)) {
            return LOOSE_SOIL;
        }
        let draw = hash(column, row, 1);
        for line in &self.lines {
            let (along, across) = line.local(at);
            if along.abs() <= line.length_px / 2.0
                && across.abs() <= line.width_px / 2.0
                && draw < line.cover
            {
                return POWDER;
            }
        }
        // Pale grass: more than half its pixels pale blades.
        let pale = if self.pale.iter().any(|patch| patch.holds(at)) {
            0.55
        } else {
            0.18
        };
        match hash(column, row, 2) {
            share if share < pale => PALE_BLADE,
            share if share < pale + 0.12 => DARK_GAP,
            share if share < pale + 0.18 => GREEN,
            _ => TAN,
        }
    }
}

/// A pixel's draw in `[0, 1)`, by a hash of its place and a salt.
fn hash(column: usize, row: usize, salt: u64) -> f64 {
    let mut h = (column as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (row as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// A fixed grain of −3 to +3 levels, the same on every channel.
fn noise(column: usize, row: usize) -> f64 {
    (hash(column, row, 3) * 7.0).floor() - 3.0
}

/// When `POWDER_SCENE_DIR` names a directory, keeps `frame` there as `<name>.png`, for a person to
/// look at or to run `golf-lab read-powder --review` over. Unset, as in every ordinary run, it does
/// nothing.
pub fn keep(frame: &Frame, name: &str) {
    if let Some(dir) = std::env::var_os("POWDER_SCENE_DIR") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("POWDER_SCENE_DIR can be made");
        write_png(frame, &dir.join(format!("{name}.png"))).expect("the photo is written");
    }
}
