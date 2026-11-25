//! The club view's left drawer: every value the club's specification and its finding state, each
//! with where it came from, and the one line the club view says about its drawing. [M45 P25]
//!
//! Outside `api` because the codegen binds what is `pub` there (rule 7). It adds no store and no
//! rule of its own about which club is which: the bag and the gear file are read through
//! `BagStore` and `GearStore` (tolerant reads, as every screen's), the club a key names is
//! `analysis::gear`'s stint, its spec and its look are read as `crate::bag_scene` reads them, and
//! the drawing is `gear::ClubDrawing`'s. What this holds is the rows, their words and their sources.
//!
//! # Which club
//!
//! The club view is opened with the key the bag screen handed out (`SceneClubView`'s `club` and
//! `recorded_at`), which names a bag entry. The drawer is the club that entry is part of: its
//! stint's key (`analysis::gear::Stint::key`), the entry in the bag, or for a club that has left
//! the last declared. So an earlier entry the golfer joined to the club in the bag opens that club
//! as the bag shows it, and the drawer and the bag's drawing are one club's.
//!
//! # A row per known value, and none for a blank
//!
//! The rows are the bag entry's `ClubSpec` field by field, then the look its finding gives for the
//! variant chosen (`Finding::appearance_for`), each in a section named as `ClubSpec` groups its
//! fields. A blank, `None` or text with nothing in it, is no row, never `0` and never "unknown"
//! (the M45 plan's rule 6), and a section with no row is not given. **The spec's identity and the
//! variant are the drawer's title, not rows**: `club`, `make`, `model` and `model_year` are the
//! question a lookup was asked rather than a value it found, so a finding gives them no source
//! path to cite (`contracts::gear`'s module doc), and the bag screen's title already says them.
//!
//! **The spec rows read the bag, the look rows the finding.** The bag entry is what the club is
//! drawn from and what the flight reads its loft from (C7), so the drawer and the drawing state one
//! specification (ADR-039's "one specification makes both"). The look has no field in the bag, so
//! it is the finding's as the database read holds it, which is also what the drawing is painted in.
//!
//! **The drawer reads the spec, never the drawing** (P18's finding 9, P20's finding 7). A loft, lie
//! or length the drawing took from C21's table is no row, and the club view says so in one line,
//! [`ClubSpecsView::drawing_note`]: *"Drawn with a typical 5-iron loft: this club's loft is not
//! known"*. A drawing the shapes refuse says that instead, in the bag screen's words, since a line
//! about a typical value would describe a drawing that is not there.
//!
//! # Where each value came from
//!
//! **A spec value is cited to its finding's pages only when the finding still says it.** The value
//! is cited to the sources whose paths cover it (`Finding::sources_for`, by the rule the finding's
//! check holds them to) when the finding the database now holds gives that same value for the slot
//! and variant chosen. Otherwise it is cited to the bag entry's own provenance, in words: a club
//! typed in, a finding the database read does not hold, or one corrected at the lab after the club
//! was chosen. The last matters because a choice copies the spec into the bag (C7) and a newer
//! database changes no bag entry, so a page that now says 33° must not be shown behind the 32° the
//! bag still holds. Two values are the same when they are shown the same, since every value here is
//! shown exactly (an `f64`'s shortest round-trip spelling).
//!
//! A look value is the finding's, so it is cited to the sources of the variant's path where the
//! variant gives that field, else of the base's.
//!
//! # A ball's rows (M45 P27)
//!
//! The ball view's rows are built here by the same rules, [`ball_sections`]: `BallSpec` field by
//! field under `Ball`, then the ball's look under `Look`. **A ball has no copy in any bag**, so
//! every row reads the finding the database holds and is cited to it (`ball.<field>`, which a
//! variant never holds, and the look by the variant's path or the base's). A dimple count the
//! drawing took from `gear::TYPICAL_DIMPLES` is no row, as a typical loft is none (P19's finding 6),
//! and the ball view says so in one line.

use ::gear::{ClubDrawing, TypicalField};
use contracts::bag::BagEntry;
use contracts::club::ClubId;
use contracts::club_spec::{ClubSpec, ShaftFlex, ShaftMaterial};
use contracts::gear::{Appearance, BallSpec, Colour, EntryKey, Finding, Finish, HeadShape, Source};

use crate::api::gear::{ClubSpecsView, SpecRowView, SpecSectionView};
use crate::bag_scene::{club_title, entry_named, look_of, not_drawn, stint_named};
use crate::gear::{database, stores};
use crate::{club_id, parse_now};

/// The drawer's sections, in the order shown: `ClubSpec`'s own grouping (identity, head, shaft,
/// assembly and head performance), then the finding's look. And the ball view's `Ball`, which no
/// club row is in (M45 P27).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Model,
    Head,
    Shaft,
    Assembly,
    Performance,
    Look,
    Ball,
}

impl Section {
    /// A club's, in the order the drawer shows them.
    const ALL: [Section; 6] = [
        Section::Model,
        Section::Head,
        Section::Shaft,
        Section::Assembly,
        Section::Performance,
        Section::Look,
    ];

    /// A ball's, in the order its view shows them.
    const BALL: [Section; 2] = [Section::Ball, Section::Look];

    fn title(self) -> &'static str {
        match self {
            Section::Model => "Model",
            Section::Head => "Head",
            Section::Shaft => "Shaft",
            Section::Assembly => "Assembly",
            Section::Performance => "Performance",
            Section::Look => "Look",
            Section::Ball => "Ball",
        }
    }
}

/// One value as shown.
#[derive(Debug, Clone, PartialEq)]
struct Shown {
    display: String,
    unit: Option<&'static str>,
    swatches: Vec<[u8; 3]>,
}

/// One field of a shape the drawer shows, and how its value is shown. `read` is `None` for a blank.
struct Field<T> {
    /// The contract's name for it, which is also the last part of its source path.
    name: &'static str,
    section: Section,
    label: &'static str,
    read: fn(&T) -> Option<Shown>,
}

/// Every `ClubSpec` field but its identity (`club`, `make`, `model`, `model_year`), in its
/// declaration order. A unit test holds this to the fields `ClubSpec` writes, so a field added
/// there fails until it has a row here.
const SPEC_FIELDS: [Field<ClubSpec>; 24] = [
    Field {
        name: "head_type",
        section: Section::Model,
        label: "Head type",
        read: |spec| words(&spec.head_type),
    },
    Field {
        name: "set_composition",
        section: Section::Model,
        label: "Set",
        read: |spec| words(&spec.set_composition),
    },
    Field {
        name: "loft_deg",
        section: Section::Head,
        label: "Loft",
        read: |spec| angle(spec.loft_deg),
    },
    Field {
        name: "lie_deg",
        section: Section::Head,
        label: "Lie",
        read: |spec| angle(spec.lie_deg),
    },
    Field {
        name: "bounce_deg",
        section: Section::Head,
        label: "Bounce",
        read: |spec| angle(spec.bounce_deg),
    },
    Field {
        name: "grind",
        section: Section::Head,
        label: "Grind",
        read: |spec| words(&spec.grind),
    },
    Field {
        name: "offset_mm",
        section: Section::Head,
        label: "Offset",
        read: |spec| measure(spec.offset_mm, "mm"),
    },
    Field {
        name: "face_angle_deg",
        section: Section::Head,
        label: "Face angle",
        read: |spec| angle(spec.face_angle_deg),
    },
    Field {
        name: "head_weight_g",
        section: Section::Head,
        label: "Weight",
        read: |spec| measure(spec.head_weight_g, "g"),
    },
    Field {
        name: "adjustable_hosel",
        section: Section::Head,
        label: "Adjustable hosel",
        read: |spec| yes_no(spec.adjustable_hosel),
    },
    Field {
        name: "loft_range_deg",
        section: Section::Head,
        label: "Loft range",
        read: |spec| {
            spec.loft_range_deg.map(|(low, high)| Shown {
                display: format!("{}° to {}°", number(low), number(high)),
                unit: Some("°"),
                swatches: Vec::new(),
            })
        },
    },
    Field {
        name: "shaft_model",
        section: Section::Shaft,
        label: "Model",
        read: |spec| words(&spec.shaft_model),
    },
    Field {
        name: "shaft_material",
        section: Section::Shaft,
        label: "Material",
        read: |spec| {
            spec.shaft_material
                .map(|material| word(material_words(material)))
        },
    },
    Field {
        name: "shaft_flex",
        section: Section::Shaft,
        label: "Flex",
        read: |spec| spec.shaft_flex.map(|flex| word(flex_words(flex))),
    },
    Field {
        name: "shaft_weight_g",
        section: Section::Shaft,
        label: "Weight",
        read: |spec| measure(spec.shaft_weight_g, "g"),
    },
    Field {
        name: "shaft_torque_deg",
        section: Section::Shaft,
        label: "Torque",
        read: |spec| angle(spec.shaft_torque_deg),
    },
    Field {
        name: "shaft_kick_point",
        section: Section::Shaft,
        label: "Kick point",
        read: |spec| words(&spec.shaft_kick_point),
    },
    Field {
        name: "length_in",
        section: Section::Assembly,
        label: "Length",
        read: |spec| measure(spec.length_in, "in"),
    },
    Field {
        name: "swing_weight",
        section: Section::Assembly,
        label: "Swing weight",
        read: |spec| words(&spec.swing_weight),
    },
    Field {
        name: "total_weight_g",
        section: Section::Assembly,
        label: "Total weight",
        read: |spec| measure(spec.total_weight_g, "g"),
    },
    Field {
        name: "grip",
        section: Section::Assembly,
        label: "Grip",
        read: |spec| words(&spec.grip),
    },
    Field {
        name: "cor",
        section: Section::Performance,
        label: "COR",
        read: |spec| spec.cor.map(|cor| word(&number(cor))),
    },
    Field {
        name: "moi_g_cm2",
        section: Section::Performance,
        label: "MOI",
        read: |spec| measure(spec.moi_g_cm2, "g·cm²"),
    },
    Field {
        name: "usga_conforming",
        section: Section::Performance,
        label: "USGA conforming",
        read: |spec| yes_no(spec.usga_conforming),
    },
];

/// Every `Appearance` field a club set's finding may hold (`contracts::gear`'s
/// `APPEARANCE_FIELDS`), in declaration order. A unit test holds this to them.
const LOOK_FIELDS: [Field<Appearance>; 7] = [
    Field {
        name: "head_shape",
        section: Section::Look,
        label: "Head shape",
        read: |look| look.head_shape.map(|shape| word(head_shape_words(shape))),
    },
    Field {
        name: "finish",
        section: Section::Look,
        label: "Finish",
        read: |look| look.finish.map(|finish| word(finish_words(finish))),
    },
    Field {
        name: "head_colours",
        section: Section::Look,
        label: "Head colours",
        read: |look| colours(&look.head_colours),
    },
    Field {
        name: "badge_text",
        section: Section::Look,
        label: "Lettering",
        read: |look| words(&look.badge_text),
    },
    Field {
        name: "ferrule_colour",
        section: Section::Look,
        label: "Ferrule colour",
        read: |look| colours(look.ferrule_colour.as_slice()),
    },
    Field {
        name: "shaft_colour",
        section: Section::Look,
        label: "Shaft colour",
        read: |look| colours(look.shaft_colour.as_slice()),
    },
    Field {
        name: "grip_colours",
        section: Section::Look,
        label: "Grip colours",
        read: |look| colours(&look.grip_colours),
    },
];

/// Every `BallSpec` field, in its declaration order. A unit test holds this to the fields `BallSpec`
/// writes, as `SPEC_FIELDS` is held to `ClubSpec`'s. [M45 P27]
const BALL_FIELDS: [Field<BallSpec>; 4] = [
    Field {
        name: "pieces",
        section: Section::Ball,
        label: "Pieces",
        read: |ball| count(ball.pieces),
    },
    Field {
        name: "cover",
        section: Section::Ball,
        label: "Cover",
        read: |ball| words(&ball.cover),
    },
    Field {
        name: "compression",
        section: Section::Ball,
        label: "Compression",
        read: |ball| count(ball.compression),
    },
    Field {
        name: "dimples",
        section: Section::Ball,
        label: "Dimples",
        read: |ball| count(ball.dimples),
    },
];

/// Every `Appearance` field a ball's finding may hold, in declaration order. A unit test holds this
/// to them. [M45 P27]
const BALL_LOOK_FIELDS: [Field<Appearance>; 3] = [
    Field {
        name: "cover_colour",
        section: Section::Look,
        label: "Cover colour",
        read: |look| colours(look.cover_colour.as_slice()),
    },
    Field {
        name: "print_text",
        section: Section::Look,
        label: "Print",
        read: |look| words(&look.print_text),
    },
    Field {
        name: "print_colours",
        section: Section::Look,
        label: "Print colours",
        read: |look| colours(&look.print_colours),
    },
];

/// `club_view_specs`' body.
pub(crate) fn view(
    root: &str,
    player_id: &str,
    club: &str,
    recorded_at: &str,
) -> Result<ClubSpecsView, String> {
    let asked = EntryKey {
        club: club_id(club)?,
        recorded_at: parse_now(recorded_at)?,
    };
    let database = database(root)?.database;
    let (bags, gears) = stores(root);
    let gear = gears.get(player_id);
    let gear = gear.as_ref();
    let held_nowhere = || {
        format!(
            "{player_id:?}'s bag holds no {} declared at {}",
            asked.club, asked.recorded_at
        )
    };
    let bag = bags.get(player_id).ok_or_else(held_nowhere)?;
    let stint = stint_named(&bag, gear, asked).ok_or_else(held_nowhere)?;
    let key = stint.key();
    let entry = entry_named(&bag, key).ok_or_else(held_nowhere)?;

    // The finding the club was chosen from, where the database read holds it.
    let chosen = gear.and_then(|gear| gear.link_for(key)).and_then(|link| {
        let finding = database.get(&link.finding_id)?;
        Some((finding, link.variant.as_deref()))
    });

    let mut rows: Vec<(Section, SpecRowView)> = SPEC_FIELDS
        .iter()
        .filter_map(|field| {
            let shown = (field.read)(&entry.spec)?;
            let source = chosen
                .and_then(|(finding, variant)| spec_source(finding, variant, key, field, &shown))
                .unwrap_or_else(|| provenance_words(entry));
            Some((field.section, row(field, shown, source)))
        })
        .collect();
    if let Some((finding, variant)) = chosen {
        rows.extend(look_rows(finding, variant, &LOOK_FIELDS));
    }
    let sections = sectioned(&Section::ALL, rows);

    let drawing = ClubDrawing::new(&entry.spec, &look_of(&database, gear, key));
    Ok(ClubSpecsView {
        club: key.club.as_str().to_string(),
        recorded_at: key.recorded_at.to_string(),
        title: club_title(&database, gear, key, entry),
        sections,
        drawing_note: drawing_note(&drawing),
    })
}

/// The ball view's rows (the module doc's *A ball's rows*): its spec, then its look for the variant
/// in play, each cited to the finding. Empty for a finding that states nothing. [M45 P27]
pub(crate) fn ball_sections(finding: &Finding, variant: Option<&str>) -> Vec<SpecSectionView> {
    let mut rows: Vec<(Section, SpecRowView)> = finding
        .ball
        .iter()
        .flat_map(|ball| {
            BALL_FIELDS.iter().filter_map(move |field| {
                let shown = (field.read)(ball)?;
                let source = cited(&finding.sources_for(&format!("ball.{}", field.name)))
                    .unwrap_or_else(|| unsourced(finding));
                Some((field.section, row(field, shown, source)))
            })
        })
        .collect();
    rows.extend(look_rows(finding, variant, &BALL_LOOK_FIELDS));
    sectioned(&Section::BALL, rows)
}

/// The rows grouped under their sections in `order`, a section with no row left out.
fn sectioned(order: &[Section], rows: Vec<(Section, SpecRowView)>) -> Vec<SpecSectionView> {
    order
        .iter()
        .filter_map(|&section| {
            let rows: Vec<SpecRowView> = rows
                .iter()
                .filter(|(of, _)| *of == section)
                .map(|(_, row)| row.clone())
                .collect();
            (!rows.is_empty()).then(|| SpecSectionView {
                title: section.title().to_string(),
                rows,
            })
        })
        .collect()
}

fn row<T>(field: &Field<T>, shown: Shown, source: String) -> SpecRowView {
    SpecRowView {
        field: field.name.to_string(),
        label: field.label.to_string(),
        display: shown.display,
        unit: shown.unit.map(str::to_string),
        swatches: shown
            .swatches
            .iter()
            .map(|rgb| rgb.iter().copied().map(i64::from).collect())
            .collect(),
        source,
    }
}

/// The finding's sources for a spec value the bag holds, or `None` when the finding no longer
/// gives that value for the slot and variant chosen (the module doc's *Where each value came
/// from*).
fn spec_source(
    finding: &Finding,
    variant: Option<&str>,
    key: EntryKey,
    field: &Field<ClubSpec>,
    shown: &Shown,
) -> Option<String> {
    let said = finding
        .clubs_for(variant)?
        .into_iter()
        .find(|spec| spec.club == key.club)?;
    if (field.read)(said).as_ref() != Some(shown) {
        return None;
    }
    // A variant's spec for the slot replaces the base's whole (`Finding::clubs_for`), so its
    // values are sourced under the variant.
    let own = variant
        .and_then(|id| finding.variant(id))
        .filter(|own| own.clubs.iter().any(|spec| spec.club == key.club));
    let path = match own {
        Some(own) => format!("variants.{}.clubs.{}.{}", own.id, key.club, field.name),
        None => format!("clubs.{}.{}", key.club, field.name),
    };
    cited(&finding.sources_for(&path))
}

/// The look's rows over `fields` (a club set's or a ball's), each cited under the variant where the
/// variant gives the field, since a variant's look lays over the base's field by field
/// (`Finding::appearance_for`).
fn look_rows(
    finding: &Finding,
    variant: Option<&str>,
    fields: &[Field<Appearance>],
) -> Vec<(Section, SpecRowView)> {
    let Some(look) = finding.appearance_for(variant) else {
        return Vec::new();
    };
    let own = variant.and_then(|id| finding.variant(id));
    fields
        .iter()
        .filter_map(|field| {
            let shown = (field.read)(&look)?;
            let path = match own.filter(|own| (field.read)(&own.appearance).is_some()) {
                Some(own) => format!("variants.{}.appearance.{}", own.id, field.name),
                None => format!("appearance.{}", field.name),
            };
            let source = cited(&finding.sources_for(&path)).unwrap_or_else(|| unsourced(finding));
            Some((field.section, row(field, shown, source)))
        })
        .collect()
}

/// A finding's value no source lists. A finding the database read holds has passed its check, which
/// refuses such a value, so this names the finding rather than leave the source blank.
fn unsourced(finding: &Finding) -> String {
    format!("Gear finding {}", finding.finding_id)
}

/// One line naming the first source and counting the rest. A page's title, else its address.
fn cited(sources: &[&Source]) -> Option<String> {
    let (first, rest) = sources.split_first()?;
    let title = first.title.trim();
    let name = match (&first.url, title.is_empty()) {
        (_, false) => title.to_string(),
        (Some(url), true) => url.clone(),
        (None, true) => "A source with no title".to_string(),
    };
    Some(match rest.len() {
        0 => name,
        1 => format!("{name}, and 1 more source"),
        more => format!("{name}, and {more} more sources"),
    })
}

/// The bag entry's provenance in words, with the day it was retrieved. An entry with none is one
/// declared by hand: the phone's setup writes none (`api::setup::set_bag_slot`), and every
/// writer that sources a spec says so (ADR-026's `"typed"`, `"catalogue"` and `"llm:…"`, ADR-039's
/// `"agent:…"` and `"llm:…+web"`).
fn provenance_words(entry: &BagEntry) -> String {
    let Some(provenance) = &entry.provenance else {
        return format!("Typed in on {}", entry.recorded_at.date_ymd());
    };
    let on = provenance.retrieved_at.date_ymd();
    let source = provenance.source.trim();
    if source == "typed" {
        return format!("Typed in on {on}");
    }
    if source == "catalogue" {
        return format!("The lab's club catalogue, {on}");
    }
    if let Some(model) = source.strip_prefix("llm:") {
        return match model.strip_suffix("+web") {
            Some(model) => format!("Looked up on the web with {model}, {on}"),
            None => format!("Looked up with {model}, without the web, {on}"),
        };
    }
    if let Some(tool) = source.strip_prefix("agent:") {
        return format!("Looked up on the web with {tool}, {on}");
    }
    format!("{source}, {on}")
}

/// C21's line, or the refusal when the shapes refuse the club (the module doc).
fn drawing_note(drawing: &ClubDrawing) -> Option<String> {
    if let Err(refused) = drawing.drawn() {
        return Some(not_drawn(&refused.to_string()));
    }
    let typical: Vec<&str> = drawing
        .typical()
        .into_iter()
        .map(|field| match field {
            TypicalField::Loft => "loft",
            TypicalField::Lie => "lie",
            TypicalField::Length => "length",
        })
        .collect();
    let (last, rest) = typical.split_last()?;
    let (listed, verb) = if rest.is_empty() {
        (last.to_string(), "is")
    } else {
        (format!("{} and {last}", rest.join(", ")), "are")
    };
    Some(format!(
        "Drawn with a typical {} {listed}: this club's {listed} {verb} not known",
        spoken(drawing.club)
    ))
}

/// A club as a golfer says it, `5-iron` or `pitching wedge`, for a sentence. `ClubId`'s spelling
/// (`5i`, `pw`) names a club everywhere else on the phone (P22's finding 7), and this is the one
/// table of spoken names (the M45 plan's P22 finding 7 left it to this phase). Every name is one
/// `contracts::club::parse_club` reads back as its club, which a unit test holds.
pub(crate) fn spoken(club: ClubId) -> &'static str {
    match club {
        ClubId::Driver => "driver",
        ClubId::ThreeWood => "3-wood",
        ClubId::FiveWood => "5-wood",
        ClubId::SevenWood => "7-wood",
        ClubId::TwoHybrid => "2-hybrid",
        ClubId::ThreeHybrid => "3-hybrid",
        ClubId::FourHybrid => "4-hybrid",
        ClubId::FiveHybrid => "5-hybrid",
        ClubId::OneIron => "1-iron",
        ClubId::TwoIron => "2-iron",
        ClubId::ThreeIron => "3-iron",
        ClubId::FourIron => "4-iron",
        ClubId::FiveIron => "5-iron",
        ClubId::SixIron => "6-iron",
        ClubId::SevenIron => "7-iron",
        ClubId::EightIron => "8-iron",
        ClubId::NineIron => "9-iron",
        ClubId::PitchingWedge => "pitching wedge",
        ClubId::GapWedge => "gap wedge",
        ClubId::SandWedge => "sand wedge",
        ClubId::LobWedge => "lob wedge",
        ClubId::Putter => "putter",
    }
}

/// An `f64` as its shortest exact spelling, `32` and not `32.0`, as the bag screen's titles write a
/// loft.
fn number(value: f64) -> String {
    format!("{value}")
}

fn word(text: &str) -> Shown {
    Shown {
        display: text.to_string(),
        unit: None,
        swatches: Vec::new(),
    }
}

/// Free text as written, or no row when there is nothing in it.
fn words(text: &str) -> Option<Shown> {
    let text = text.trim();
    (!text.is_empty()).then(|| word(text))
}

/// Degrees sit against the number, as a spec sheet prints them.
fn angle(value: Option<f64>) -> Option<Shown> {
    value.map(|value| Shown {
        display: format!("{}°", number(value)),
        unit: Some("°"),
        swatches: Vec::new(),
    })
}

fn measure(value: Option<f64>, unit: &'static str) -> Option<Shown> {
    value.map(|value| Shown {
        display: format!("{} {unit}", number(value)),
        unit: Some(unit),
        swatches: Vec::new(),
    })
}

/// A whole number as written, `388`, with no unit: a count or a rating. [M45 P27]
fn count(value: Option<i64>) -> Option<Shown> {
    value.map(|value| word(&value.to_string()))
}

/// `None` is unknown and no row, which is why it is not "No" (`ClubSpec.adjustable_hosel`'s doc).
fn yes_no(value: Option<bool>) -> Option<Shown> {
    value.map(|value| word(if value { "Yes" } else { "No" }))
}

/// A colour field's colours as written, the main one first, with their swatches.
fn colours(colours: &[Colour]) -> Option<Shown> {
    (!colours.is_empty()).then(|| Shown {
        display: colours
            .iter()
            .map(Colour::as_str)
            .collect::<Vec<_>>()
            .join(", "),
        unit: None,
        swatches: colours.iter().map(Colour::rgb).collect(),
    })
}

fn material_words(material: ShaftMaterial) -> &'static str {
    match material {
        ShaftMaterial::Steel => "Steel",
        ShaftMaterial::Graphite => "Graphite",
        ShaftMaterial::MultiMaterial => "Multi-material",
    }
}

fn flex_words(flex: ShaftFlex) -> &'static str {
    match flex {
        ShaftFlex::Ladies => "Ladies",
        ShaftFlex::Senior => "Senior",
        ShaftFlex::Regular => "Regular",
        ShaftFlex::Stiff => "Stiff",
        ShaftFlex::XStiff => "X-stiff",
        ShaftFlex::XxStiff => "XX-stiff",
    }
}

fn head_shape_words(shape: HeadShape) -> &'static str {
    match shape {
        HeadShape::Driver => "Driver",
        HeadShape::Fairway => "Fairway wood",
        HeadShape::Hybrid => "Hybrid",
        HeadShape::Blade => "Blade",
        HeadShape::Cavity => "Cavity back",
        HeadShape::PlayersCavity => "Players cavity",
        HeadShape::GameImprovement => "Game improvement",
        HeadShape::Wedge => "Wedge",
        HeadShape::BladePutter => "Blade putter",
        HeadShape::MalletPutter => "Mallet putter",
    }
}

fn finish_words(finish: Finish) -> &'static str {
    match finish {
        Finish::Chrome => "Chrome",
        Finish::Satin => "Satin",
        Finish::Black => "Black",
        Finish::Raw => "Raw",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contracts::club::parse_club;
    use contracts::club_spec::SpecProvenance;
    use contracts::Timestamp;
    use serde_json::Value;

    fn keys_written<T: serde::Serialize>(shape: &T) -> Vec<String> {
        match serde_json::to_value(shape).unwrap() {
            Value::Object(map) => map.into_iter().map(|(key, _)| key).collect(),
            other => panic!("not an object: {other}"),
        }
    }

    /// Every field `ClubSpec` writes but its identity has exactly one row, so a field added to the
    /// contract fails here until the drawer can show it, rather than being left out silently.
    #[test]
    fn every_spec_field_but_the_identity_has_a_row() {
        let mut written = keys_written(&ClubSpec::blank(ClubId::SevenIron));
        written.retain(|key| !["club", "make", "model", "model_year"].contains(&key.as_str()));
        written.sort();
        let mut rows: Vec<String> = SPEC_FIELDS.iter().map(|f| f.name.to_string()).collect();
        rows.sort();
        assert_eq!(rows, written);
    }

    /// The look's rows are a club set's appearance fields, every one: the fields a bag or a ball
    /// holds are refused on a club set's finding (`contracts::gear`'s check), so they never reach
    /// a club.
    #[test]
    fn every_club_set_look_field_has_a_row() {
        let full = Appearance {
            head_shape: Some(HeadShape::Blade),
            finish: Some(Finish::Satin),
            head_colours: vec![Colour::parse("#c0c4c8").unwrap()],
            badge_text: "T150".into(),
            ferrule_colour: Some(Colour::parse("#000000").unwrap()),
            shaft_colour: Some(Colour::parse("#808080").unwrap()),
            grip_colours: vec![Colour::parse("#202020").unwrap()],
            ..Appearance::default()
        };
        let mut written = keys_written(&full);
        written.sort();
        let mut rows: Vec<String> = LOOK_FIELDS.iter().map(|f| f.name.to_string()).collect();
        rows.sort();
        assert_eq!(rows, written);
        assert!(LOOK_FIELDS
            .iter()
            .all(|field| (field.read)(&full).is_some()));
    }

    /// Every field `BallSpec` writes has exactly one row, each shown when given and none when
    /// blank, as `ClubSpec`'s fields are held. [M45 P27]
    #[test]
    fn every_ball_spec_field_has_a_row() {
        let full = BallSpec {
            pieces: Some(3),
            cover: "cast urethane".into(),
            compression: Some(90),
            dimples: Some(388),
        };
        let mut written = keys_written(&full);
        written.sort();
        let mut rows: Vec<String> = BALL_FIELDS.iter().map(|f| f.name.to_string()).collect();
        rows.sort();
        assert_eq!(rows, written);
        let shown: Vec<String> = BALL_FIELDS
            .iter()
            .map(|field| (field.read)(&full).unwrap().display)
            .collect();
        assert_eq!(shown, ["3", "cast urethane", "90", "388"]);
        assert!(BALL_FIELDS
            .iter()
            .all(|field| (field.read)(&BallSpec::default()).is_none()));
    }

    /// The ball's look rows are every appearance field a ball's finding may hold. [M45 P27]
    #[test]
    fn every_ball_look_field_has_a_row() {
        let full = Appearance {
            cover_colour: Some(Colour::parse("#f4f4f0").unwrap()),
            print_text: "Pro V1".into(),
            print_colours: vec![Colour::parse("#000000").unwrap()],
            ..Appearance::default()
        };
        let mut written = keys_written(&full);
        written.sort();
        let mut rows: Vec<String> = BALL_LOOK_FIELDS
            .iter()
            .map(|f| f.name.to_string())
            .collect();
        rows.sort();
        assert_eq!(rows, written);
        assert!(BALL_LOOK_FIELDS
            .iter()
            .all(|field| (field.read)(&full).is_some()));
    }

    /// A ball's rows read the finding and cite it: its spec under `ball.`, and a colour the variant
    /// gives under the variant, with the base's own look cited to the base's page. [M45 P27]
    #[test]
    fn a_balls_rows_are_cited_to_its_finding_and_a_colour_to_its_variant() {
        let finding: Finding = serde_json::from_value(serde_json::json!({
            "finding_id": "ball-titleist-pro-v1-2025",
            "kind": "ball",
            "make": "Titleist",
            "model": "Pro V1",
            "model_year": 2025,
            "variants": [
                {"id": "white", "name": "White"},
                {"id": "yellow", "name": "Yellow",
                 "appearance": {"cover_colour": "#f2e600"}}
            ],
            "ball": {"pieces": 3, "dimples": 388},
            "appearance": {"cover_colour": "#f4f4f0", "print_text": "Pro V1"},
            "sources": [
                {"url": "https://example.com/maker", "title": "The maker's page",
                 "retrieved_at": "2026-11-18T22:51:28Z",
                 "fields": ["ball.pieces", "ball.dimples", "appearance.cover_colour",
                            "appearance.print_text", "variants.white", "variants.yellow"]},
                {"url": "https://example.com/review", "title": "A review",
                 "retrieved_at": "2026-11-18T22:51:28Z",
                 "fields": ["ball.dimples", "variants.yellow.appearance.cover_colour"]}
            ],
            "method": {"kind": "agent", "tool": "claude-code", "model": "claude-opus-5-5"},
            "retrieved_at": "2026-11-18T22:51:28Z",
            "raw_dir": "raw/ball-titleist-pro-v1-2025"
        }))
        .expect("a ball finding");
        let rows = |variant: Option<&str>| -> Vec<(String, String, String, String)> {
            ball_sections(&finding, variant)
                .into_iter()
                .flat_map(|section| {
                    section
                        .rows
                        .into_iter()
                        .map(move |row| (section.title.clone(), row.field, row.display, row.source))
                })
                .collect()
        };
        let row = |section: &str, field: &str, display: &str, source: &str| {
            (section.into(), field.into(), display.into(), source.into())
        };
        assert_eq!(
            rows(Some("yellow")),
            [
                row("Ball", "pieces", "3", "The maker's page"),
                row(
                    "Ball",
                    "dimples",
                    "388",
                    "The maker's page, and 1 more source"
                ),
                row("Look", "cover_colour", "#f2e600", "A review"),
                row("Look", "print_text", "Pro V1", "The maker's page"),
            ]
        );
        assert_eq!(
            rows(Some("white"))[2],
            row("Look", "cover_colour", "#f4f4f0", "The maker's page")
        );
    }

    /// A blank is no row, whatever its type: `None`, an empty string and one of only spaces.
    #[test]
    fn a_blank_spec_shows_no_row_and_a_full_one_shows_each_in_its_unit() {
        let mut spec = ClubSpec::blank(ClubId::SevenIron);
        spec.grip = "   ".into();
        assert!(SPEC_FIELDS
            .iter()
            .all(|field| (field.read)(&spec).is_none()));

        spec.loft_deg = Some(32.0);
        spec.offset_mm = Some(2.5);
        spec.length_in = Some(37.0);
        spec.moi_g_cm2 = Some(5200.0);
        spec.cor = Some(0.83);
        spec.loft_range_deg = Some((8.0, 12.0));
        spec.adjustable_hosel = Some(false);
        spec.shaft_flex = Some(ShaftFlex::XStiff);
        let shown = |name: &str| {
            let field = SPEC_FIELDS.iter().find(|f| f.name == name).unwrap();
            let shown = (field.read)(&spec).unwrap();
            (shown.display, shown.unit)
        };
        assert_eq!(shown("loft_deg"), ("32°".into(), Some("°")));
        assert_eq!(shown("offset_mm"), ("2.5 mm".into(), Some("mm")));
        assert_eq!(shown("length_in"), ("37 in".into(), Some("in")));
        assert_eq!(shown("moi_g_cm2"), ("5200 g·cm²".into(), Some("g·cm²")));
        assert_eq!(shown("cor"), ("0.83".into(), None));
        assert_eq!(shown("loft_range_deg"), ("8° to 12°".into(), Some("°")));
        // A fixed hosel is known, and says so: only `None` is no row.
        assert_eq!(shown("adjustable_hosel"), ("No".into(), None));
        assert_eq!(shown("shaft_flex"), ("X-stiff".into(), None));
    }

    /// The spoken names are ones the tolerant parser reads back as their own club, so a sentence
    /// never names a club the rest of the app would not recognise.
    #[test]
    fn every_clubs_spoken_name_reads_back_as_that_club() {
        for club in ClubId::ALL {
            assert_eq!(parse_club(spoken(club)), Some(club), "{}", spoken(club));
        }
    }

    fn drawing_for(spec: &ClubSpec) -> ClubDrawing {
        ClubDrawing::new(spec, &Appearance::default())
    }

    /// C21's words for one, two and three typical values, and none when the spec gives all three.
    #[test]
    fn the_typical_line_names_each_value_the_table_gave() {
        let mut spec = ClubSpec::blank(ClubId::FiveIron);
        assert_eq!(
            drawing_note(&drawing_for(&spec)).as_deref(),
            Some(
                "Drawn with a typical 5-iron loft, lie and length: this club's loft, lie and \
                 length are not known"
            )
        );
        spec.lie_deg = Some(61.5);
        assert_eq!(
            drawing_note(&drawing_for(&spec)).as_deref(),
            Some(
                "Drawn with a typical 5-iron loft and length: this club's loft and length are \
                 not known"
            )
        );
        spec.length_in = Some(38.0);
        assert_eq!(
            drawing_note(&drawing_for(&spec)).as_deref(),
            Some("Drawn with a typical 5-iron loft: this club's loft is not known")
        );
        spec.loft_deg = Some(26.0);
        assert_eq!(drawing_note(&drawing_for(&spec)), None);
    }

    /// A club the shapes refuse is not drawn, so no line speaks of a typical value it was drawn
    /// with: the refusal is said instead, in the bag screen's words.
    #[test]
    fn a_club_the_shapes_refuse_says_so_and_not_the_typical_line() {
        let spec = ClubSpec {
            loft_deg: Some(340.0),
            ..ClubSpec::blank(ClubId::SevenIron)
        };
        let note = drawing_note(&drawing_for(&spec)).unwrap();
        assert!(note.starts_with("Not drawn: "), "{note}");
        assert!(!note.contains("typical"), "{note}");
    }

    fn entry_with(provenance: Option<(&str, &str)>) -> BagEntry {
        BagEntry {
            spec: ClubSpec::blank(ClubId::SevenIron),
            recorded_at: Timestamp::parse("2026-11-04T20:42:00-05:00").unwrap(),
            retired_at: None,
            provenance: provenance.map(|(source, at)| SpecProvenance {
                source: source.into(),
                retrieved_at: Timestamp::parse(at).unwrap(),
                notes: String::new(),
            }),
        }
    }

    #[test]
    fn each_provenance_a_writer_stamps_is_said_in_words_with_its_day() {
        let said = |provenance| provenance_words(&entry_with(provenance));
        let day = "2026-09-01T13:51:39Z";
        assert_eq!(said(None), "Typed in on 2026-11-04");
        assert_eq!(said(Some(("typed", day))), "Typed in on 2026-09-01");
        assert_eq!(
            said(Some(("catalogue", day))),
            "The lab's club catalogue, 2026-09-01"
        );
        assert_eq!(
            said(Some(("llm:claude-opus-5", day))),
            "Looked up with claude-opus-5, without the web, 2026-09-01"
        );
        assert_eq!(
            said(Some(("llm:claude-opus-5-5+web", day))),
            "Looked up on the web with claude-opus-5-5, 2026-09-01"
        );
        assert_eq!(
            said(Some(("agent:claude-code", day))),
            "Looked up on the web with claude-code, 2026-09-01"
        );
        assert_eq!(
            said(Some(("a scale at the range", day))),
            "a scale at the range, 2026-09-01"
        );
    }

    #[test]
    fn a_value_is_cited_to_its_first_source_and_the_rest_are_counted() {
        let page = |title: &str, url: Option<&str>| Source {
            url: url.map(str::to_string),
            title: title.into(),
            retrieved_at: Timestamp::parse("2026-11-18T12:00:00Z").unwrap(),
            fields: vec!["clubs.7i.loft_deg".into()],
        };
        let maker = page(
            "T150 Irons | Specifications",
            Some("https://titleist.com/t150"),
        );
        let review = page("A review", Some("https://example.com/review"));
        let untitled = page("", Some("https://example.com/untitled"));
        assert_eq!(cited(&[]), None);
        assert_eq!(
            cited(&[&maker]).as_deref(),
            Some("T150 Irons | Specifications")
        );
        assert_eq!(
            cited(&[&maker, &review]).as_deref(),
            Some("T150 Irons | Specifications, and 1 more source")
        );
        assert_eq!(
            cited(&[&maker, &review, &untitled]).as_deref(),
            Some("T150 Irons | Specifications, and 2 more sources")
        );
        assert_eq!(
            cited(&[&untitled]).as_deref(),
            Some("https://example.com/untitled")
        );
    }
}
