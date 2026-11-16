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
//! # One turf, many photos
//!
//! A [`World`] is a patch of turf in inches, the line up its middle, and a [`Pose`] is where a photo
//! of it was taken from: a turn, a scale and a place. [`photo`] draws one through the other, so two
//! photos of one turf share its divots and its pale grass and not its grain, as two real photos do.
//! P21's pairs (`powder_diff.rs`) drew them first, and P22's drills (`powder_synthetic.rs`) draw a
//! whole session's. [M44 P21; moved here at P22]
//!
//! Every pixel has a fixed grain of −3 to +3 levels, so no region is flat.

#![allow(dead_code)] // Each test file that includes this module uses part of it.

use impact::powder::BALL_DIAMETER_IN;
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

/// When `POWDER_DRILL_DIR` names a directory, keeps every photo of a drill there as `<drill> photo
/// <k>.png`, `k` counting the drill's photos from 0, whatever was read from it: what
/// `app/tool/powder_flow.sh` hands the app on the Simulator, the tape's `TAPE_SCENE_DIR` for this
/// drill. Unset, as in every ordinary run, it does nothing. [M44 P28]
pub fn keep_drill_photo(frame: &Frame, drill: &str, k: usize) {
    if let Some(dir) = std::env::var_os("POWDER_DRILL_DIR") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("POWDER_DRILL_DIR can be made");
        write_png(frame, &dir.join(format!("{drill} photo {k}.png")))
            .expect("the photo is written");
    }
}

// --- Worlds and poses ----------------------------------------------------------------------------
//
// [M44 P21, in `powder_diff.rs`; moved here at P22, so that the end-to-end drills draw their turf as
// the pairs do rather than by a second copy.]

/// The side of a photo a [`Pose`] is taken in, pixels.
pub const PHOTO_SIZE: usize = 800;

/// The turf's patches of pale grass, inches: centre, length, width and turn. Two photos of one patch
/// of grass share them, and a line on fresh grass has its own.
pub const TURF: [([f64; 2], f64, f64, f64); 10] = [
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
pub struct World {
    pub line_length_in: f64,
    /// Patches of pale grass, [`TURF`]'s.
    pub pale: Vec<([f64; 2], f64, f64, f64)>,
    /// Each divot's start and end across the line, its width, and its middle along the line.
    pub divots: Vec<([f64; 2], f64, f64)>,
    /// Patches of loose soil, as divots are given.
    pub loose: Vec<([f64; 2], f64, f64)>,
    /// The next ball's centre, inches, or none set yet. [`None` M44 P22]
    pub ball: Option<[f64; 2]>,
}

impl World {
    /// A fresh line 26 in long on [`TURF`], with the next ball on it, 2 in down from its middle.
    pub fn line() -> World {
        World {
            line_length_in: 26.0,
            pale: TURF.to_vec(),
            divots: Vec::new(),
            loose: Vec::new(),
            ball: Some([0.2, 2.0]),
        }
    }

    pub fn with_divot(mut self, span: [f64; 2], width_in: f64, along_in: f64) -> World {
        self.divots.push((span, width_in, along_in));
        self
    }

    pub fn with_ball(mut self, ball: [f64; 2]) -> World {
        self.ball = Some(ball);
        self
    }

    /// The same, on other grass: the turf's patches turned half a turn about the line's middle.
    pub fn elsewhere(mut self) -> World {
        for (centre, _, _, turn) in &mut self.pale {
            *centre = [-centre[1] * 0.8, centre[0] * 1.2];
            *turn += 90.0;
        }
        self
    }

    /// The same, on even grass with no pattern at all.
    pub fn on_even_grass(mut self) -> World {
        self.pale.clear();
        self
    }
}

/// Where a photo was taken from: the world turned `turn_deg` clockwise, at `ppi` photo pixels an
/// inch, its origin at `origin` in the photo.
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub turn_deg: f64,
    pub ppi: f64,
    pub origin: [f64; 2],
}

impl Pose {
    pub fn new(turn_deg: f64, ppi: f64) -> Pose {
        Pose {
            turn_deg,
            ppi,
            origin: [PHOTO_SIZE as f64 / 2.0, PHOTO_SIZE as f64 / 2.0],
        }
    }

    pub fn at(self, origin: [f64; 2]) -> Pose {
        Pose { origin, ..self }
    }

    /// The same turn and scale, placed so that the world's `point` is at the photo's middle: a
    /// photo aimed at it. [M44 P22]
    pub fn looking_at(self, point: [f64; 2]) -> Pose {
        let [x, y] = self.turn(point);
        let middle = PHOTO_SIZE as f64 / 2.0;
        self.at([middle - self.ppi * x, middle - self.ppi * y])
    }

    /// A direction in the world, in the photo.
    pub fn turn(self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (sin, cos) = self.turn_deg.to_radians().sin_cos();
        [x * cos - y * sin, x * sin + y * cos]
    }

    /// A point in the world, in the photo's pixels.
    pub fn place(self, point: [f64; 2]) -> [f64; 2] {
        let [x, y] = self.turn(point);
        [self.origin[0] + self.ppi * x, self.origin[1] + self.ppi * y]
    }

    /// The world's target direction, `+x`, in the photo.
    pub fn target(self) -> [f64; 2] {
        self.turn([1.0, 0.0])
    }
}

/// The photo of `world` from `pose`.
pub fn photo(world: &World, pose: Pose) -> Frame {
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
    let mut scene = Scene::grass(PHOTO_SIZE, PHOTO_SIZE).with_line(line);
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
    if let Some(ball) = world.ball {
        scene
            .balls
            .push((pose.place(ball), BALL_DIAMETER_IN / 2.0 * pose.ppi));
    }
    scene.draw()
}

/// The powder line every drill sprays, inches: longer than a photo is wide, as a line sprayed for a
/// session is, so it runs off both ends of every photo. [M44 P22; here since P24]
pub const LINE_LENGTH_IN: f64 = 50.0;

/// The share of a turf's grid cells left without a patch of pale grass ([`turf`]). [M44 P22; here
/// since P24]
pub const TURF_SKIP: f64 = 0.4;

/// A unit draw in `[0, 1)` from a seed and two counters.
pub fn unit(seed: u64, n: u64, k: u64) -> f64 {
    let mut h = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(n.wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
        .wrapping_add(k.wrapping_mul(0x1656_67B1_9E37_79F9));
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// A patch of turf for a whole line: pale grass on a jittered grid over the line's length and the
/// strip's reach either side, about one patch to 35 sq in. That is twice [`TURF`]'s
/// density: real turf is distinctive (the plan's P21 finding 3), and at `TURF`'s density one pair of
/// P22's drills had too little near its line to register on (the plan's P22 findings). [M44 P22, in
/// `powder_synthetic.rs`; moved here at P24, so that the app's drill through the real reader
/// (`crates/app/tests/powder_record.rs`) draws the turf the gate's drills do]
pub fn turf(seed: u64) -> World {
    let mut pale = Vec::new();
    let mut n = 0;
    for row in -6..=6 {
        for column in -3..=3 {
            n += 1;
            let draw = |k| unit(seed, n, k);
            if draw(0) < TURF_SKIP {
                continue;
            }
            pale.push((
                [
                    f64::from(column) * 4.5 + (draw(1) - 0.5) * 3.0,
                    f64::from(row) * 5.0 + (draw(2) - 0.5) * 3.5,
                ],
                2.5 + 2.0 * draw(3),
                1.5 + draw(4),
                180.0 * draw(5),
            ));
        }
    }
    World {
        line_length_in: LINE_LENGTH_IN,
        pale,
        divots: Vec::new(),
        loose: Vec::new(),
        ball: None,
    }
}
