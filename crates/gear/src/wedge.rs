//! Wedges, drawn from the spec: an iron's blade at a wedge's proportions, with the club's loft,
//! lie, offset and bounce, and a sole shaped by its grind. [M45 P16]
//!
//! # Drawn as an iron is
//!
//! A wedge is a blade with a taller toe, a wider sole and more bounce, so it is drawn through
//! `iron.rs`'s blade ([`draw_blade`]) at its own [`Proportions`]. Everything that module's doc says
//! holds here: the address frame, how loft, lie, offset and bounce are read back off the mesh, the
//! groups and materials ([`IronHead::FACE`](crate::IronHead::FACE) and the rest), the grooves, the badge and the toe's
//! plate, and the face frame. `tests/wedge.rs` measures each off the mesh as `tests/iron.rs` does.
//! A wedge is not an [`IronShape`](crate::IronShape): that set is D2's four iron heads, and
//! `IronShape::from_head_shape(HeadShape::Wedge)` stays `None`.
//!
//! What differs is the sole. **A grind is a sole shape** ([`WedgeSole`]): how wide the sole is, how
//! steeply its trailing flat rises, and whether it is lifted further toward the heel, the toe or
//! both, which is what a maker's grinder takes off. The spec carries the grind as the maker names
//! it (`ClubSpec.grind`, `"M"`, `"Full"`, `"C"`), and [`WedgeSole::for_grind`] maps a maker's name
//! to one of six soles. **An unknown grind gets the standard sole, and nothing says so**: the left
//! drawer's grind row shows the maker's name as published (or is absent when the spec has none),
//! and the club view adds no line, because C21's table holds only loft, lie and length and this is
//! not one of its cases. That is how P13 draws an unknown shaft material and P14 an unknown
//! offset.
//!
//! # What is not drawn
//!
//! Every wedge has a blade's back, so a cavity-backed wedge (Cleveland's CBX, Wilson's Infinite)
//! is drawn as a blade. A sole's leading-edge relief, a grind's camber heel to toe and a
//! high-toe face are not drawn. The grooves are the irons' (count, pitch and size), stopping where
//! the toe starts to round, though real wedges carry them nearer the toe; the taller face fits
//! one more groove than an iron's.

use contracts::gear::HeadShape;
use serde::Serialize;

use crate::cache::{content_hash, ContentHash};
use crate::head::DrawnHead;
use crate::iron::{
    draw_blade, Back, BladeSpec, Proportions, Sole, BOUNCE_RANGE_DEG, LIE_RANGE_DEG,
    OFFSET_RANGE_MM,
};
use crate::mesh::{input, Mesh, MeshError};
use crate::shaft::Hosel;

/// The loft a wedge is drawn at, in degrees. Wedges are sold from about 44° (a set's pitching
/// wedge sits lower, and is drawn as an iron) to 64°, and this allows a 40° gap wedge and a 66°
/// lob wedge beside them. Past it, the narrow sole's trailing edge comes too near the top line's
/// back for the back to run between them (`iron.rs`'s check says so by name).
pub const WEDGE_LOFT_RANGE_DEG: (f64, f64) = (40.0, 66.0);

/// A wedge's proportions: P16's estimates of a typical 56° wedge, a blade-backed head with a
/// taller toe than any iron's and a wider sole. Nothing published gives them, and a measured head
/// or a finding's raw dimensions would revise them, as `iron.rs`'s do for the irons.
const WEDGE: Proportions = Proportions {
    face_length_mm: 76.0,
    toe_round_mm: 26.0,
    heel_slant_mm: 42.0,
    toe_slant_mm: 62.0,
    top_line_mm: 5.0,
    sole_mm: 24.0,
    plate_share: 0.5,
    back: Back::Muscle,
    offset_mm: 2.0,
    bounce_deg: 10.0,
    pocket: None,
    badge_relief_mm: 0.3,
};

/// A wedge's sole: one of six shapes a maker's grind names ([`WedgeSole::for_grind`]). Each is a
/// width, a trailing flat's rise and the relief at the heel and the toe; the
/// line the sole rests on and the front flat at the bounce are the same in every one, so loft,
/// lie and bounce read the same off any of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WedgeSole {
    /// A plain sole with some trailing-edge relief: what an unknown or unnamed grind gets.
    #[default]
    Standard,
    /// A full sole, barely relieved behind the line it rests on, so it meets the ground across
    /// most of its width.
    Full,
    /// A wider sole than the standard, unrelieved.
    Wide,
    /// The trailing flat lifted toward the heel, so the face can open without the heel rising.
    HeelRelief,
    /// Lifted toward the heel and the toe both: the crescent a "C" or an "M" grind cuts.
    HeelAndToeRelief,
    /// A narrow sole, relieved at the heel and the toe: a low-bounce grind.
    Narrow,
}

/// Each maker's grind names, as far as P16 recalled them, by make, then the grind's name, both as
/// [`normalized`] reads them. **Recalled, not checked against the makers' pages** (no web work
/// ran in P16), so a row is a reading of how the maker describes the grind, and any maker's or
/// grind's absence draws the standard sole. A name read differently by different makers (an "S",
/// a "T") is a row per maker, never one row for all. The sweep's wedge findings (P39 to P45) are
/// where a row is added or corrected, from the maker's own description of the grind.
const GRINDS: [(&str, &str, WedgeSole); 25] = [
    // Vokey Design, under Titleist's name: F, S, M, D, K, L and T.
    ("titleist", "F", WedgeSole::Full),
    ("titleist", "S", WedgeSole::Standard),
    ("titleist", "M", WedgeSole::HeelAndToeRelief),
    ("titleist", "D", WedgeSole::HeelAndToeRelief),
    ("titleist", "K", WedgeSole::Wide),
    ("titleist", "L", WedgeSole::Narrow),
    ("titleist", "T", WedgeSole::Narrow),
    // Cleveland's RTX and RTZ: Full, Mid, Low and XLow.
    ("cleveland", "FULL", WedgeSole::Full),
    ("cleveland", "MID", WedgeSole::HeelRelief),
    ("cleveland", "LOW", WedgeSole::HeelAndToeRelief),
    ("cleveland", "XLOW", WedgeSole::Narrow),
    // Callaway's Jaws and Opus: S, W, C and T. Its X and Z are left out, unread.
    ("callaway", "S", WedgeSole::Standard),
    ("callaway", "W", WedgeSole::Wide),
    ("callaway", "C", WedgeSole::HeelAndToeRelief),
    ("callaway", "T", WedgeSole::Narrow),
    // PING's Glide and S-series: S, W and T. Its H, E and B are left out, unread.
    ("ping", "S", WedgeSole::Standard),
    ("ping", "W", WedgeSole::Wide),
    ("ping", "T", WedgeSole::Narrow),
    // TaylorMade's Milled Grind bounces: SB and HB. Its LB and TW are left out, unread.
    ("taylormade", "SB", WedgeSole::Standard),
    ("taylormade", "HB", WedgeSole::Wide),
    // Cobra's King wedges: Classic, Versatile and Wide Low.
    ("cobra", "CLASSIC", WedgeSole::Standard),
    ("cobra", "VERSATILE", WedgeSole::HeelRelief),
    ("cobra", "WIDELOW", WedgeSole::Wide),
    // Mizuno's T-series: S and C. Its D and X are left out, unread.
    ("mizuno", "S", WedgeSole::Standard),
    ("mizuno", "C", WedgeSole::HeelAndToeRelief),
];

/// A name as [`GRINDS`] keys it: its letters and digits alone, upper case, with the words "grind"
/// and "sole" taken out, so `"M Grind"`, `"m-grind"` and `"M"` are one name, and `"Full Sole"` is
/// `"FULL"`. A make is matched in lower case by the same rule (`"PING"` is `"ping"`).
fn normalized(name: &str) -> String {
    name.to_uppercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !matches!(*word, "GRIND" | "SOLE"))
        .collect()
}

impl WedgeSole {
    /// Every sole, in the order the doc names them.
    pub const ALL: [WedgeSole; 6] = [
        WedgeSole::Standard,
        WedgeSole::Full,
        WedgeSole::Wide,
        WedgeSole::HeelRelief,
        WedgeSole::HeelAndToeRelief,
        WedgeSole::Narrow,
    ];

    /// The sole a maker's grind names (`ClubSpec.make` and `ClubSpec.grind`), or the standard sole
    /// when the make or the grind is not in the table, blank, or unreadable. Nothing reports the
    /// fallback (the module doc's first section): it is drawn, and never shown as a fact.
    pub fn for_grind(make: &str, grind: &str) -> WedgeSole {
        let (make, grind) = (normalized(make).to_lowercase(), normalized(grind));
        GRINDS
            .iter()
            .find(|(m, g, _)| *m == make && *g == grind)
            .map_or(WedgeSole::Standard, |&(_, _, sole)| sole)
    }

    /// The sole as the blade draws it: a share of the wedge's sole width, the trailing flat's rise
    /// in degrees, and the extra rise at the heel and the toe. P16's estimates, chosen so the six
    /// read apart from behind and from the toe; a measured sole would revise them.
    fn sole(self) -> Sole {
        let (width_share, trail, heel, toe) = match self {
            WedgeSole::Standard => (1.0, 12.0, 0.0, 0.0),
            WedgeSole::Full => (1.0, 6.0, 0.0, 0.0),
            WedgeSole::Wide => (1.25, 10.0, 0.0, 0.0),
            WedgeSole::HeelRelief => (1.0, 14.0, 14.0, 0.0),
            WedgeSole::HeelAndToeRelief => (1.0, 14.0, 14.0, 10.0),
            WedgeSole::Narrow => (0.8, 16.0, 14.0, 12.0),
        };
        Sole {
            width_mm: WEDGE.sole_mm * width_share,
            trail_relief_deg: trail,
            heel_relief_deg: heel,
            toe_relief_deg: toe,
        }
    }

    /// The sole's width, leading edge to trailing edge, in millimetres.
    pub fn width_mm(self) -> f64 {
        self.sole().width_mm
    }

    /// Whether the sole is lifted toward the heel, and toward the toe.
    pub fn relieves_heel(self) -> bool {
        self.sole().heel_relief_deg > 0.0
    }

    pub fn relieves_toe(self) -> bool {
        self.sole().toe_relief_deg > 0.0
    }
}

/// A wedge's head, from the spec's loft, lie, offset and bounce and the sole its grind names. One
/// part ([`WedgeHead::PART`]) and one mesh, with an iron's groups ([`IronHead::FACE`](crate::IronHead::FACE) and the
/// rest), and the iron's hosel ([`WedgeHead::hosel`]).
///
/// The fields are what the mesh is built from, so they are what [`WedgeHead::content_hash`]
/// hashes. The sole is the mapped one, so two grind names for one sole draw one mesh under one
/// key, and the name itself is the drawer's alone.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct WedgeHead {
    /// `ClubSpec.loft_deg`, or P20's typical value when that is unknown.
    pub loft_deg: f64,
    /// `ClubSpec.lie_deg`, on the same terms.
    pub lie_deg: f64,
    /// `ClubSpec.offset_mm`. `None` draws [`WedgeHead::TYPICAL_OFFSET_MM`].
    pub offset_mm: Option<f64>,
    /// `ClubSpec.bounce_deg`. `None` draws [`WedgeHead::TYPICAL_BOUNCE_DEG`].
    pub bounce_deg: Option<f64>,
    /// [`WedgeSole::for_grind`] of `ClubSpec.make` and `ClubSpec.grind`.
    pub sole: WedgeSole,
}

impl WedgeHead {
    /// The part's name in the cache key (`cache.rs`).
    pub const PART: &'static str = "wedge-head";
    /// The head shape a finding gives a wedge.
    pub const HEAD_SHAPE: HeadShape = HeadShape::Wedge;
    /// The offset drawn when the spec gives none: P16's estimate of a typical wedge's.
    pub const TYPICAL_OFFSET_MM: f64 = WEDGE.offset_mm;
    /// The bounce drawn when the spec gives none: P16's estimate, a mid bounce for a 56° wedge.
    /// Bounce runs with loft and grind in a real line, and only a published value draws that.
    pub const TYPICAL_BOUNCE_DEG: f64 = WEDGE.bounce_deg;

    /// The shaft's fit at this head: an iron's hosel, as a wedge's is.
    pub const fn hosel(&self) -> Hosel {
        Hosel::IRON
    }

    /// The offset drawn: the spec's, or the typical one.
    pub fn drawn_offset_mm(&self) -> f64 {
        self.offset_mm.unwrap_or(Self::TYPICAL_OFFSET_MM)
    }

    /// The bounce drawn: the spec's, or the typical one.
    pub fn drawn_bounce_deg(&self) -> f64 {
        self.bounce_deg.unwrap_or(Self::TYPICAL_BOUNCE_DEG)
    }

    /// The cache key for this head's mesh.
    pub fn content_hash(&self) -> Result<ContentHash, serde_json::Error> {
        content_hash(Self::PART, self)
    }

    /// The mesh in the address frame: [`WedgeHead::drawn`]'s, with its face frame and lettering
    /// regions left out.
    pub fn mesh(&self) -> Result<Mesh, MeshError> {
        Ok(self.drawn()?.mesh)
    }

    /// The mesh, its face frame and its lettering regions (an iron's two: the badge, and the toe's
    /// plate for the slot's mark), from one build. Refused: a loft, lie, offset or bounce that is
    /// not finite or lies outside its range ([`WEDGE_LOFT_RANGE_DEG`], and the irons'
    /// [`LIE_RANGE_DEG`], [`OFFSET_RANGE_MM`] and [`BOUNCE_RANGE_DEG`]).
    pub fn drawn(&self) -> Result<DrawnHead, MeshError> {
        self.check()?;
        draw_blade(&BladeSpec {
            shape: &WEDGE,
            loft_deg: self.loft_deg,
            lie_deg: self.lie_deg,
            offset_mm: self.drawn_offset_mm(),
            bounce_deg: self.drawn_bounce_deg(),
            sole: self.sole.sole(),
        })
    }

    fn check(&self) -> Result<(), MeshError> {
        let within = |v: f64, (lo, hi): (f64, f64)| v.is_finite() && (lo..=hi).contains(&v);
        let refuse = |what: &str, v: f64, (lo, hi): (f64, f64), unit: &str| {
            Err(input(format!(
                "{what} of {v}{unit}: a wedge is drawn from {lo}{unit} to {hi}{unit}"
            )))
        };
        if !within(self.loft_deg, WEDGE_LOFT_RANGE_DEG) {
            return refuse("a loft", self.loft_deg, WEDGE_LOFT_RANGE_DEG, "°");
        }
        if !within(self.lie_deg, LIE_RANGE_DEG) {
            return refuse("a lie", self.lie_deg, LIE_RANGE_DEG, "°");
        }
        if !within(self.drawn_offset_mm(), OFFSET_RANGE_MM) {
            return refuse("an offset", self.drawn_offset_mm(), OFFSET_RANGE_MM, " mm");
        }
        if !within(self.drawn_bounce_deg(), BOUNCE_RANGE_DEG) {
            return refuse("a bounce", self.drawn_bounce_deg(), BOUNCE_RANGE_DEG, "°");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grinds_name_is_read_whatever_its_case_spacing_or_trailing_word() {
        for spelled in ["M", "m", "M Grind", "m-grind", " M ", "M grind"] {
            assert_eq!(
                WedgeSole::for_grind("Titleist", spelled),
                WedgeSole::HeelAndToeRelief,
                "{spelled:?}"
            );
        }
        assert_eq!(
            WedgeSole::for_grind("Cleveland", "Full Sole"),
            WedgeSole::Full
        );
        assert_eq!(
            WedgeSole::for_grind("Cleveland", "X-Low"),
            WedgeSole::Narrow
        );
        assert_eq!(WedgeSole::for_grind("PING", "W"), WedgeSole::Wide);
        assert_eq!(WedgeSole::for_grind("Cobra", "Wide Low"), WedgeSole::Wide);
    }

    #[test]
    fn an_unknown_blank_or_other_makers_grind_is_the_standard_sole() {
        for (make, grind) in [
            ("Titleist", ""),
            ("Titleist", "Z"),
            ("", "M"),
            ("Edel", "M"),
            ("Callaway", "X"),
            ("TaylorMade", "LB"),
            // A letter is read by its maker's row alone: Vokey's "K" is wide, and no other
            // maker's is.
            ("Callaway", "K"),
        ] {
            assert_eq!(
                WedgeSole::for_grind(make, grind),
                WedgeSole::Standard,
                "{make:?} {grind:?}"
            );
        }
    }

    #[test]
    fn every_row_is_keyed_as_it_is_read_and_no_maker_names_a_grind_twice() {
        for (i, (make, grind, sole)) in GRINDS.iter().enumerate() {
            assert_eq!(normalized(make).to_lowercase(), *make, "{make}");
            assert_eq!(normalized(grind), *grind, "{grind}");
            assert_eq!(WedgeSole::for_grind(make, grind), *sole);
            for (other_make, other_grind, _) in &GRINDS[i + 1..] {
                assert!((make, grind) != (other_make, other_grind), "{make} {grind}");
            }
        }
    }

    #[test]
    fn the_soles_differ_as_their_names_say() {
        let standard = WedgeSole::Standard.sole();
        assert_eq!(standard.width_mm, WEDGE.sole_mm);
        for sole in WedgeSole::ALL {
            let s = sole.sole();
            assert!(
                s.trail_relief_deg > 0.0,
                "{sole:?} rests on its trailing edge"
            );
            assert_eq!(sole.relieves_heel(), s.heel_relief_deg > 0.0);
            assert_eq!(sole.relieves_toe(), s.toe_relief_deg > 0.0);
        }
        assert!(WedgeSole::Wide.width_mm() > standard.width_mm);
        assert!(WedgeSole::Narrow.width_mm() < standard.width_mm);
        assert!(WedgeSole::Full.sole().trail_relief_deg < standard.trail_relief_deg);
        let relieved: Vec<(bool, bool)> = WedgeSole::ALL
            .iter()
            .map(|s| (s.relieves_heel(), s.relieves_toe()))
            .collect();
        assert_eq!(
            relieved,
            [
                (false, false),
                (false, false),
                (false, false),
                (true, false),
                (true, true),
                (true, true)
            ]
        );
    }
}
