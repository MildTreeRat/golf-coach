//! `contracts::gear`: a finding, the one contract every lookup method writes. [M45 P2]
//!
//! **No Python twin and no vector**: nothing writes a finding before `gear-check` (P5) and the seeded
//! tree (P6), so this holds the shape to what it can be held to on its own, ADR-039 clause 1 and the
//! M45 plan's P2: each kind round-trips, the id is derived, the kind matches what is filled, a set's
//! slots are distinct, colours parse, a web method cites pages, and **every value names a source**.
//! Each refusal is checked where it can arrive, assembled in code (`validate`) and read from JSON,
//! because `gear-check` reads files a model wrote (P5) and the app assembles choices in code (P22).
//!
//! **Since P3, the player's gear file and a request** (ADR-039 clause 4, D6), held the same two ways:
//! every id a slug and every finding id of its place's kind, the ball timeline oldest first with no
//! two balls in play at once, an entry linked once, a scan's files where its id puts them, a fit a
//! rotation with finite numbers, an active scan a fitted one of this file, and a request that asks
//! for something with its photo beside it.

use contracts::club::ClubId;
use contracts::club_spec::ClubSpec;
use contracts::gear::{
    finding_id, gear_slug, Appearance, BagChoice, BagSpec, BagType, BallSpec, BallStint, Colour,
    EntryKey, Finding, Finish, Fit, GearKind, GearRequest, HeadShape, LookupMethod, MethodKind,
    PlayerGear, Scan, SlotLink, Source, Variant,
};
use contracts::golfer::Handedness;
use contracts::{Timestamp, Validate};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

fn at() -> Timestamp {
    Timestamp::parse("2026-11-18T12:00:00Z").unwrap()
}

fn colour(text: &str) -> Colour {
    Colour::parse(text).unwrap()
}

fn t150(club: ClubId, loft: f64) -> ClubSpec {
    ClubSpec {
        make: "Titleist".into(),
        model: "T150".into(),
        model_year: Some(2023),
        loft_deg: Some(loft),
        ..ClubSpec::blank(club)
    }
}

fn page(fields: &[&str]) -> Source {
    Source {
        url: Some("https://www.titleist.com/golf-clubs/irons/t150".into()),
        title: "T150 Irons | Specifications".into(),
        retrieved_at: at(),
        fields: fields.iter().map(|field| field.to_string()).collect(),
    }
}

fn agent() -> LookupMethod {
    LookupMethod {
        kind: MethodKind::Agent,
        tool: "claude-code".into(),
        model: "claude-opus-5-5".into(),
    }
}

/// A set of two irons with a players' cavity look, every value on one page's table.
fn iron_set() -> Finding {
    Finding {
        finding_id: "club-set-titleist-t150-2023".into(),
        kind: GearKind::ClubSet,
        make: "Titleist".into(),
        model: "T150".into(),
        model_year: Some(2023),
        variants: vec![],
        clubs: vec![t150(ClubId::SevenIron, 33.0), t150(ClubId::EightIron, 37.0)],
        bag: None,
        ball: None,
        appearance: Appearance {
            head_shape: Some(HeadShape::PlayersCavity),
            finish: Some(Finish::Chrome),
            badge_text: "T150".into(),
            ..Appearance::default()
        },
        sources: vec![page(&[
            "clubs.*",
            "clubs.*.loft_deg",
            "appearance.head_shape",
            "appearance.finish",
            "appearance.badge_text",
        ])],
        method: agent(),
        retrieved_at: at(),
        raw_dir: "raw/club-set-titleist-t150-2023".into(),
        notes: String::new(),
    }
}

/// A stand bag in one colourway.
fn stand_bag() -> Finding {
    Finding {
        finding_id: "bag-titleist-players-4-stadry-2024".into(),
        kind: GearKind::Bag,
        make: "Titleist".into(),
        model: "Players 4 StaDry".into(),
        model_year: Some(2024),
        variants: vec![Variant {
            id: "black-red".into(),
            name: "Black/Red".into(),
            clubs: vec![],
            appearance: Appearance {
                panel_colours: vec![colour("#000000"), colour("#c8102e")],
                ..Appearance::default()
            },
        }],
        clubs: vec![],
        bag: Some(BagSpec {
            bag_type: Some(BagType::Stand),
            dividers: Some(4),
            pockets: Some(7),
            weight_kg: Some(2.2),
            straps: Some(2),
            stand_legs: Some(true),
        }),
        ball: None,
        appearance: Appearance::default(),
        sources: vec![page(&[
            "bag.bag_type",
            "bag.dividers",
            "bag.pockets",
            "bag.weight_kg",
            "bag.straps",
            "bag.stand_legs",
            "variants.black-red",
            "variants.black-red.appearance.panel_colours",
        ])],
        method: agent(),
        retrieved_at: at(),
        raw_dir: "raw/bag-titleist-players-4-stadry-2024".into(),
        notes: String::new(),
    }
}

/// A ball in two colours.
fn ball() -> Finding {
    let cover = |name: &str, id: &str, hex: &str| Variant {
        id: id.into(),
        name: name.into(),
        clubs: vec![],
        appearance: Appearance {
            cover_colour: Some(colour(hex)),
            ..Appearance::default()
        },
    };
    Finding {
        finding_id: "ball-titleist-pro-v1-2025".into(),
        kind: GearKind::Ball,
        make: "Titleist".into(),
        model: "Pro V1".into(),
        model_year: Some(2025),
        variants: vec![
            cover("White", "white", "#ffffff"),
            cover("Yellow", "yellow", "#e5ff00"),
        ],
        clubs: vec![],
        bag: None,
        ball: Some(BallSpec {
            pieces: Some(3),
            cover: "cast urethane".into(),
            compression: None,
            dimples: Some(388),
        }),
        appearance: Appearance {
            print_text: "Pro V1".into(),
            ..Appearance::default()
        },
        sources: vec![page(&[
            "ball.pieces",
            "ball.cover",
            "ball.dimples",
            "appearance.print_text",
            "variants.white",
            "variants.white.appearance.cover_colour",
            "variants.yellow",
            "variants.yellow.appearance.cover_colour",
        ])],
        method: agent(),
        retrieved_at: at(),
        raw_dir: "raw/ball-titleist-pro-v1-2025".into(),
        notes: String::new(),
    }
}

/// The refusal a finding assembled in code meets.
fn refused(finding: &Finding) -> String {
    finding.validate().unwrap_err().to_string()
}

/// The refusal the same finding meets as a file.
fn refused_as_json(finding: &Finding) -> String {
    let value = json_of(finding);
    serde_json::from_value::<Finding>(value)
        .unwrap_err()
        .to_string()
}

/// A finding's JSON, written without the check (`Serialize` checks nothing), so a broken one can be
/// read back as a file would be.
fn json_of(finding: &Finding) -> Value {
    serde_json::to_value(finding).unwrap()
}

/// Both doors refuse, and say the same.
fn refused_both_ways(finding: &Finding, expected: &str) {
    let in_code = refused(finding);
    assert!(in_code.contains(expected), "in code: {in_code}");
    let as_json = refused_as_json(finding);
    assert!(as_json.contains(expected), "as json: {as_json}");
}

#[test]
fn each_kind_round_trips_through_json() {
    for finding in [iron_set(), stand_bag(), ball()] {
        assert_eq!(finding.validate(), Ok(()), "{}", finding.finding_id);
        let text = serde_json::to_string_pretty(&finding).unwrap();
        let restored: Finding = serde_json::from_str(&text).unwrap();
        assert_eq!(restored, finding);
        assert_eq!(serde_json::to_string_pretty(&restored).unwrap(), text);
    }
}

/// The catalogue's habit (`exclude_defaults=True`), in `ClubSpec`'s own order: a slot with one known
/// field is that field and its identity.
#[test]
fn a_set_writes_its_specs_without_their_blanks_in_declaration_order() {
    let text = serde_json::to_string(&iron_set()).unwrap();
    let start = text.find("\"clubs\":[").unwrap() + "\"clubs\":[".len();
    let first = &text[start..text[start..].find('}').unwrap() + start + 1];
    assert_eq!(
        first,
        r#"{"club":"7i","make":"Titleist","model":"T150","model_year":2023,"loft_deg":33.0}"#
    );
    // A bag or a ball writes no `clubs`, and a base look with nothing in it writes no `appearance`.
    let bag = json_of(&stand_bag());
    assert!(bag.get("clubs").is_none() && bag.get("appearance").is_none());
}

#[test]
fn the_wire_names_are_pinned() {
    let wire = |value: Value| value.as_str().unwrap().to_string();
    let kinds: Vec<String> = GearKind::ALL
        .iter()
        .map(|kind| wire(serde_json::to_value(kind).unwrap()))
        .collect();
    assert_eq!(kinds, ["club_set", "bag", "ball"]);
    for kind in GearKind::ALL {
        assert_eq!(wire(serde_json::to_value(kind).unwrap()), kind.as_str());
    }
    let methods = [
        MethodKind::Api,
        MethodKind::Agent,
        MethodKind::Typed,
        MethodKind::Catalogue,
    ]
    .map(|kind| wire(serde_json::to_value(kind).unwrap()));
    assert_eq!(methods, ["api", "agent", "typed", "catalogue"]);
    let shapes = [
        HeadShape::Driver,
        HeadShape::Fairway,
        HeadShape::Hybrid,
        HeadShape::Blade,
        HeadShape::Cavity,
        HeadShape::PlayersCavity,
        HeadShape::GameImprovement,
        HeadShape::Wedge,
        HeadShape::BladePutter,
        HeadShape::MalletPutter,
    ]
    .map(|shape| wire(serde_json::to_value(shape).unwrap()));
    assert_eq!(
        shapes,
        [
            "driver",
            "fairway",
            "hybrid",
            "blade",
            "cavity",
            "players_cavity",
            "game_improvement",
            "wedge",
            "blade_putter",
            "mallet_putter"
        ]
    );
    let finishes = [Finish::Chrome, Finish::Satin, Finish::Black, Finish::Raw]
        .map(|finish| wire(serde_json::to_value(finish).unwrap()));
    assert_eq!(finishes, ["chrome", "satin", "black", "raw"]);
    let bags = [
        BagType::Stand,
        BagType::Cart,
        BagType::Carry,
        BagType::TourStaff,
    ]
    .map(|bag| wire(serde_json::to_value(bag).unwrap()));
    assert_eq!(bags, ["stand", "cart", "carry", "tour_staff"]);
}

#[test]
fn the_id_is_the_slug_of_kind_make_model_and_year() {
    assert_eq!(
        finding_id(GearKind::ClubSet, "Titleist", "T150", Some(2023)),
        "club-set-titleist-t150-2023"
    );
    assert_eq!(
        finding_id(GearKind::Ball, "Titleist", "Pro V1", Some(2025)),
        "ball-titleist-pro-v1-2025"
    );
    // A year nobody established is left out, never guessed (M43's key has one, the Takomo set).
    assert_eq!(
        finding_id(GearKind::ClubSet, "Takomo", "201 MKII", None),
        "club-set-takomo-201-mkii"
    );
    let cases = [
        ("  T150  ", "t150"),
        ("Ai-ONE  Jailbird", "ai-one-jailbird"),
        ("10.5°", "10-5"),
        ("Black/Red", "black-red"),
        ("Z-STAR ♦", "z-star"),
        // The named divergence from `storage`'s `slugify`, which folds this to `bjorn`.
        ("Björn", "bj-rn"),
        ("♦", ""),
    ];
    for (text, slug) in cases {
        assert_eq!(gear_slug(text), slug, "{text:?}");
    }

    let mut wrong = iron_set();
    wrong.finding_id = "titleist-t150".into();
    refused_both_ways(
        &wrong,
        "Finding.finding_id: \"titleist-t150\" is not the slug of its kind, make, model and year \
         (expected \"club-set-titleist-t150-2023\")",
    );
}

#[test]
fn a_year_nobody_established_is_written_as_null() {
    let mut set = iron_set();
    set.model_year = None;
    for spec in &mut set.clubs {
        spec.model_year = None;
    }
    set.finding_id = "club-set-titleist-t150".into();
    set.raw_dir = "raw/club-set-titleist-t150".into();
    assert_eq!(set.validate(), Ok(()));
    assert_eq!(json_of(&set)["model_year"], Value::Null);
}

#[test]
fn a_make_or_model_with_nothing_to_name_it_by_is_refused() {
    let mut finding = iron_set();
    finding.model = "♦".into();
    refused_both_ways(
        &finding,
        "Finding.model: \"♦\" has no letter or digit to name the model by",
    );
    let mut finding = iron_set();
    finding.make = String::new();
    refused_both_ways(&finding, "Finding.make");
}

#[test]
fn the_raw_folder_is_the_ids() {
    let mut finding = iron_set();
    finding.raw_dir = "gear/raw/club-set-titleist-t150-2023".into();
    refused_both_ways(
        &finding,
        "Finding.raw_dir: \"gear/raw/club-set-titleist-t150-2023\" is not \
         \"raw/club-set-titleist-t150-2023\"",
    );
}

#[test]
fn the_kind_matches_what_is_filled() {
    let mut set_with_a_bag = iron_set();
    set_with_a_bag.bag = Some(BagSpec::default());
    refused_both_ways(
        &set_with_a_bag,
        "Finding.bag: a club_set finding holds no bag",
    );

    let mut set_with_no_clubs = iron_set();
    set_with_no_clubs.clubs.clear();
    refused_both_ways(
        &set_with_no_clubs,
        "Finding.clubs: a club_set finding holds its clubs",
    );

    let mut bag_without_its_spec = stand_bag();
    bag_without_its_spec.bag = None;
    refused_both_ways(
        &bag_without_its_spec,
        "Finding.bag: a bag finding holds its bag",
    );

    // A ball's variant holding a club is a club on a ball finding.
    let mut ball_with_a_club = ball();
    ball_with_a_club.variants[0].clubs = vec![ClubSpec {
        make: "Titleist".into(),
        model: "Pro V1".into(),
        model_year: Some(2025),
        ..ClubSpec::blank(ClubId::Driver)
    }];
    refused_both_ways(
        &ball_with_a_club,
        "Finding.clubs: a ball finding holds no clubs",
    );

    // A bag with every field blank is still a bag, when its colourway is what is known.
    let mut bare_bag = stand_bag();
    bare_bag.bag = Some(BagSpec::default());
    bare_bag.sources = vec![page(&[
        "variants.black-red",
        "variants.black-red.appearance.panel_colours",
    ])];
    assert_eq!(bare_bag.validate(), Ok(()));
}

#[test]
fn an_appearance_field_of_another_kind_is_refused() {
    let mut set = iron_set();
    set.appearance.panel_colours = vec![colour("#000000")];
    set.sources[0]
        .fields
        .push("appearance.panel_colours".into());
    refused_both_ways(
        &set,
        "Finding.appearance: panel_colours is not a club_set finding's",
    );

    let mut bag = stand_bag();
    bag.variants[0].appearance.print_text = "Pro V1".into();
    refused_both_ways(
        &bag,
        "Finding.variants[black-red].appearance: print_text is not a bag finding's",
    );
}

#[test]
fn a_slot_appears_once_in_the_base_and_once_in_each_variant() {
    let mut twice = iron_set();
    twice.clubs.push(t150(ClubId::SevenIron, 34.0));
    refused_both_ways(&twice, "Finding.clubs: 7i appears twice");

    let mut power = iron_set();
    power.variants = vec![Variant {
        id: "power-spec".into(),
        name: "Power Spec".into(),
        clubs: vec![t150(ClubId::SevenIron, 31.0), t150(ClubId::SevenIron, 30.0)],
        appearance: Appearance::default(),
    }];
    power.sources[0].fields.extend([
        "variants.power-spec".to_string(),
        "variants.power-spec.clubs.*".to_string(),
        "variants.power-spec.clubs.*.loft_deg".to_string(),
    ]);
    refused_both_ways(
        &power,
        "Finding.variants[power-spec].clubs: 7i appears twice",
    );

    // A variant's slot that the base also has replaces it, which is not a repeat.
    power.variants[0].clubs.pop();
    assert_eq!(power.validate(), Ok(()));
}

#[test]
fn a_spec_of_another_model_is_refused() {
    let mut mixed = iron_set();
    mixed.clubs[1].model = "T100".into();
    refused_both_ways(&mixed, "Finding.clubs[8i]: names \"Titleist\" \"T100\"");

    // The year is the model's too: makers reuse a name across generations (`ClubSpec`'s doc).
    let mut other_year = iron_set();
    other_year.clubs[0].model_year = Some(2025);
    refused_both_ways(&other_year, "Finding.clubs[7i]");
}

#[test]
fn a_set_spec_that_fails_its_own_check_is_refused() {
    let mut backwards = iron_set();
    backwards.clubs[0].loft_range_deg = Some((34.0, 32.0));
    backwards.sources[0]
        .fields
        .push("clubs.7i.loft_range_deg".into());
    // From JSON, `ClubSpec`'s own reader refuses it before the finding's check is reached.
    assert!(refused(&backwards).contains("loft_range_deg (34.0, 32.0) runs high to low"));
    assert!(refused_as_json(&backwards).contains("loft_range_deg (34.0, 32.0) runs high to low"));
}

#[test]
fn a_variants_id_is_its_names_slug_and_appears_once() {
    let mut wrong = stand_bag();
    wrong.variants[0].id = "black".into();
    refused_both_ways(
        &wrong,
        "Variant.id: \"black\" is not the slug of the name \"Black/Red\" (expected \"black-red\")",
    );

    let mut twice = ball();
    twice.variants[1].name = "white".into();
    twice.variants[1].id = "white".into();
    refused_both_ways(&twice, "Finding.variants: \"white\" appears twice");
}

#[test]
fn colours_are_lowercase_rrggbb_and_nothing_else() {
    assert_eq!(colour("#c8102e").rgb(), [200, 16, 46]);
    assert_eq!(colour("#c8102e").as_str(), "#c8102e");
    for text in [
        "#C8102E",
        "#f00",
        "c8102e",
        "red",
        "#c8102e00",
        "#g8102e",
        "",
    ] {
        assert!(Colour::parse(text).is_err(), "{text:?}");
    }
    let mut value = json_of(&stand_bag());
    value["variants"][0]["appearance"]["panel_colours"][0] = json!("#C8102E");
    let message = serde_json::from_value::<Finding>(value)
        .unwrap_err()
        .to_string();
    assert!(
        message.contains("\"#C8102E\" is not a colour written #rrggbb in lowercase"),
        "{message}"
    );
}

/// The rule the plan names first among P2's: a value no source lists is refused.
#[test]
fn a_value_with_no_source_is_refused() {
    let mut finding = iron_set();
    finding.clubs[0].lie_deg = Some(62.5);
    refused_both_ways(
        &finding,
        "Finding.sources: no source supports \"clubs.7i.lie_deg\"",
    );

    // Listed for that one slot, it passes, and a second source may be the one that lists it.
    let mut lie_page = page(&["clubs.7i.lie_deg"]);
    lie_page.url = Some("https://www.titleist.com/t150-lie".into());
    finding.sources.push(lie_page);
    assert_eq!(finding.validate(), Ok(()));

    // A slot's presence is a value too: a set whose slots no source lists is refused.
    let mut slots_unsourced = iron_set();
    slots_unsourced.sources[0].fields.retain(|f| f != "clubs.*");
    refused_both_ways(
        &slots_unsourced,
        "Finding.sources: no source supports \"clubs.7i\"",
    );

    // And so is a variant's existence.
    let mut colourway_unsourced = stand_bag();
    colourway_unsourced.sources[0]
        .fields
        .retain(|f| f != "variants.black-red");
    refused_both_ways(
        &colourway_unsourced,
        "Finding.sources: no source supports \"variants.black-red\"",
    );
}

#[test]
fn a_listed_path_that_names_no_value_is_refused() {
    // A blank field: the source said it supports a lie the finding does not hold.
    let mut blank = iron_set();
    blank.sources[0].fields.push("clubs.7i.lie_deg".into());
    refused_both_ways(
        &blank,
        "Finding.sources[0].fields: \"clubs.7i.lie_deg\" names no value this finding holds",
    );
    // A misspelt field, which would otherwise leave the real one looking sourced by nothing.
    let mut typo = iron_set();
    typo.sources[0].fields.push("clubs.*.loft".into());
    refused_both_ways(&typo, "\"clubs.*.loft\" names no value this finding holds");
}

#[test]
fn a_wildcard_stands_for_a_slot_and_nothing_else() {
    let mut over_fields = stand_bag();
    over_fields.sources[0].fields = vec![
        "bag.*".into(),
        "variants.black-red".into(),
        "variants.black-red.appearance.panel_colours".into(),
    ];
    refused_both_ways(
        &over_fields,
        "Finding.sources[0].fields: \"bag.*\": `*` stands only for a slot, after `clubs.`",
    );

    // Slot by slot, without the wildcard, says the same as `clubs.*`.
    let mut by_slot = iron_set();
    by_slot.sources[0].fields = [
        "clubs.7i",
        "clubs.8i",
        "clubs.7i.loft_deg",
        "clubs.8i.loft_deg",
        "appearance.head_shape",
        "appearance.finish",
        "appearance.badge_text",
    ]
    .map(String::from)
    .to_vec();
    assert_eq!(by_slot.validate(), Ok(()));
}

#[test]
fn a_web_methods_sources_are_pages() {
    let mut memory = iron_set();
    memory.sources[0].url = None;
    refused_both_ways(
        &memory,
        "Finding.sources[0].url: an agent finding cites pages, and this source has no url",
    );
    memory.method = LookupMethod {
        kind: MethodKind::Api,
        tool: "web_search_20260209+web_fetch_20260209".into(),
        model: "claude-opus-5-5".into(),
    };
    refused_both_ways(&memory, "an api finding cites pages");

    // The golfer's word has no page, and neither has a catalogue row.
    for kind in [MethodKind::Typed, MethodKind::Catalogue] {
        let mut word = iron_set();
        word.sources[0].url = None;
        word.sources[0].title = "typed by the golfer".into();
        word.method = LookupMethod {
            kind,
            tool: String::new(),
            model: String::new(),
        };
        assert_eq!(word.validate(), Ok(()), "{kind:?}");
    }

    for url in [
        "ftp://titleist.com/t150",
        "https://",
        "https://titleist.com/t 150",
        "titleist.com",
    ] {
        let mut odd = iron_set();
        odd.sources[0].url = Some(url.into());
        refused_both_ways(&odd, "Source.url");
    }
}

#[test]
fn a_source_that_supports_nothing_is_refused() {
    let mut finding = iron_set();
    let mut empty = page(&[]);
    empty.url = Some("https://www.titleist.com/".into());
    finding.sources.push(empty);
    refused_both_ways(
        &finding,
        "Source.fields: a source supports at least one value, or it is raw material",
    );
}

#[test]
fn a_web_method_names_its_tool_and_model() {
    let mut no_tool = iron_set();
    no_tool.method.tool = String::new();
    refused_both_ways(
        &no_tool,
        "LookupMethod.tool: an agent finding names the tool that made it",
    );
    let mut no_model = iron_set();
    no_model.method = LookupMethod {
        kind: MethodKind::Api,
        tool: "web_search_20260209".into(),
        model: " ".into(),
    };
    refused_both_ways(
        &no_model,
        "LookupMethod.model: an api finding names the model that made it",
    );
}

/// C7: what choosing a finding writes as the bag entry's `SpecProvenance.source`.
#[test]
fn the_provenance_a_choice_writes_names_the_method() {
    let api = LookupMethod {
        kind: MethodKind::Api,
        tool: "web_search_20260209+web_fetch_20260209".into(),
        model: "claude-opus-5-5".into(),
    };
    assert_eq!(api.provenance_source(), "llm:claude-opus-5-5+web");
    assert_eq!(agent().provenance_source(), "agent:claude-code");
    for (kind, source) in [
        (MethodKind::Typed, "typed"),
        (MethodKind::Catalogue, "catalogue"),
    ] {
        let method = LookupMethod {
            kind,
            tool: String::new(),
            model: String::new(),
        };
        assert_eq!(method.provenance_source(), source);
    }
}

#[test]
fn a_finding_with_no_value_is_a_note() {
    let mut nothing = stand_bag();
    nothing.bag = Some(BagSpec::default());
    nothing.variants.clear();
    nothing.sources.clear();
    refused_both_ways(
        &nothing,
        "Finding: holds no value, so it is a note and not a finding",
    );
}

#[test]
fn a_key_the_contract_does_not_know_is_refused_inside_a_spec_too() {
    let mut top = json_of(&iron_set());
    top["colour"] = json!("#000000");
    assert!(serde_json::from_value::<Finding>(top)
        .unwrap_err()
        .to_string()
        .contains("unknown field `colour`"));

    // "loft" for "loft_deg" would otherwise drop the loft and pass every other check.
    let mut spec = json_of(&iron_set());
    spec["clubs"][0]["loft"] = json!(33.0);
    let message = serde_json::from_value::<Finding>(spec)
        .unwrap_err()
        .to_string();
    assert!(
        message.contains("clubs[0]: \"loft\" is not a ClubSpec field"),
        "{message}"
    );

    let mut bag = json_of(&stand_bag());
    bag["bag"]["colourways"] = json!(["Black/Red"]);
    assert!(serde_json::from_value::<Finding>(bag)
        .unwrap_err()
        .to_string()
        .contains("unknown field `colourways`"));

    let mut source = json_of(&ball());
    source["sources"][0]["quote"] = json!("388 dimples");
    assert!(serde_json::from_value::<Finding>(source)
        .unwrap_err()
        .to_string()
        .contains("unknown field `quote`"));
}

/// One way to spoil a bag's spec, and the refusal it meets.
type Spoil = (fn(&mut BagSpec), &'static str);

#[test]
fn a_bags_and_a_balls_numbers_are_bounded() {
    let cases: [Spoil; 4] = [
        (
            |bag| bag.dividers = Some(0),
            "BagSpec.dividers: 0 is not >= 1",
        ),
        (
            |bag| bag.pockets = Some(-1),
            "BagSpec.pockets: -1 is not >= 0",
        ),
        (|bag| bag.straps = Some(3), "BagSpec.straps: 3 is not <= 2"),
        (
            |bag| bag.weight_kg = Some(0.0),
            "BagSpec.weight_kg: 0 is not > 0",
        ),
    ];
    for (spoil, expected) in cases {
        let mut finding = stand_bag();
        spoil(finding.bag.as_mut().unwrap());
        refused_both_ways(&finding, expected);
    }
    // An infinity cannot be written as JSON, so it can only be met in code.
    let mut infinite = stand_bag();
    infinite.bag.as_mut().unwrap().weight_kg = Some(f64::INFINITY);
    assert!(refused(&infinite).contains("BagSpec.weight_kg: inf is not a finite number"));

    let mut no_pieces = ball();
    no_pieces.ball.as_mut().unwrap().pieces = Some(0);
    refused_both_ways(&no_pieces, "BallSpec.pieces: 0 is not >= 1");
}

/// A variant's slot replaces the base's whole, a slot it adds joins in bag order, and the base set
/// alone is `None`.
#[test]
fn a_variants_clubs_replace_the_base_slots_whole() {
    let mut set = iron_set();
    set.clubs[0].lie_deg = Some(62.5);
    set.sources[0].fields.push("clubs.7i.lie_deg".into());
    set.variants = vec![Variant {
        id: "power-spec".into(),
        name: "Power Spec".into(),
        clubs: vec![t150(ClubId::GapWedge, 47.0), t150(ClubId::SevenIron, 31.0)],
        appearance: Appearance::default(),
    }];
    set.sources[0].fields.extend([
        "variants.power-spec".to_string(),
        "variants.power-spec.clubs.*".to_string(),
        "variants.power-spec.clubs.*.loft_deg".to_string(),
    ]);
    assert_eq!(set.validate(), Ok(()));

    let base: Vec<(ClubId, Option<f64>)> = set
        .clubs_for(None)
        .unwrap()
        .iter()
        .map(|spec| (spec.club, spec.loft_deg))
        .collect();
    assert_eq!(
        base,
        [
            (ClubId::SevenIron, Some(33.0)),
            (ClubId::EightIron, Some(37.0))
        ]
    );

    let power = set.clubs_for(Some("power-spec")).unwrap();
    let slots: Vec<(ClubId, Option<f64>)> = power
        .iter()
        .map(|spec| (spec.club, spec.loft_deg))
        .collect();
    assert_eq!(
        slots,
        [
            (ClubId::SevenIron, Some(31.0)),
            (ClubId::EightIron, Some(37.0)),
            (ClubId::GapWedge, Some(47.0)),
        ]
    );
    // Whole: the base 7 iron's lie does not leak into the variant's.
    assert_eq!(power[0].lie_deg, None);

    assert!(set.clubs_for(Some("tour-spec")).is_none());
}

#[test]
fn a_variants_look_lays_over_the_base_field_by_field() {
    let mut finding = ball();
    let yellow = finding.appearance_for(Some("yellow")).unwrap();
    assert_eq!(yellow.print_text, "Pro V1");
    assert_eq!(yellow.cover_colour, Some(colour("#e5ff00")));
    assert_eq!(finding.appearance_for(None).unwrap().cover_colour, None);
    assert!(finding.appearance_for(Some("orange")).is_none());

    // A field the variant gives wins over the base's.
    finding.appearance.cover_colour = Some(colour("#fafafa"));
    finding.sources[0]
        .fields
        .push("appearance.cover_colour".into());
    assert_eq!(finding.validate(), Ok(()));
    let white = finding.appearance_for(Some("white")).unwrap();
    assert_eq!(white.cover_colour, Some(colour("#ffffff")));
}

/// The paths a finding asks its sources for, in the order a refusal names them.
#[test]
fn the_value_paths_are_the_module_docs_table() {
    assert_eq!(
        iron_set().value_paths(),
        [
            "clubs.7i",
            "clubs.7i.loft_deg",
            "clubs.8i",
            "clubs.8i.loft_deg",
            "appearance.head_shape",
            "appearance.finish",
            "appearance.badge_text",
        ]
    );
    assert_eq!(
        ball().value_paths(),
        [
            "ball.pieces",
            "ball.cover",
            "ball.dimples",
            "appearance.print_text",
            "variants.white",
            "variants.white.appearance.cover_colour",
            "variants.yellow",
            "variants.yellow.appearance.cover_colour",
        ]
    );
}

/// A value's sources are the ones whose listed paths cover it by the check's own rule: exactly, or
/// with `*` in the slot's place, and never a path one level up or down. [M45 P25]
#[test]
fn a_values_sources_are_those_whose_paths_cover_it() {
    let mut finding = iron_set();
    let mut lie_page = page(&["clubs.7i.lie_deg"]);
    lie_page.title = "T150 7 iron review".into();
    finding.clubs[0].lie_deg = Some(62.0);
    finding.sources.push(lie_page);
    assert_eq!(finding.validate(), Ok(()));

    let titles = |path: &str| -> Vec<String> {
        finding
            .sources_for(path)
            .into_iter()
            .map(|source| source.title.clone())
            .collect()
    };
    // `clubs.*.loft_deg` covers each slot's loft, and the slot itself through `clubs.*`.
    assert_eq!(titles("clubs.7i.loft_deg"), ["T150 Irons | Specifications"]);
    assert_eq!(titles("clubs.8i"), ["T150 Irons | Specifications"]);
    assert_eq!(titles("clubs.7i.lie_deg"), ["T150 7 iron review"]);
    assert_eq!(titles("appearance.finish"), ["T150 Irons | Specifications"]);
    // A field no source lists, a path cut short, and one too long are supported by nothing.
    assert!(titles("clubs.8i.lie_deg").is_empty());
    assert!(titles("clubs").is_empty());
    assert!(titles("clubs.7i.loft_deg.extra").is_empty());
}

/// The typed T250 7 iron P6 seeds: one slot, the golfer's word, and no page.
#[test]
fn a_typed_single_club_is_a_set_of_one() {
    let finding = Finding {
        finding_id: "club-set-titleist-t250-2025".into(),
        kind: GearKind::ClubSet,
        make: "Titleist".into(),
        model: "T250".into(),
        model_year: Some(2025),
        variants: vec![],
        clubs: vec![ClubSpec {
            make: "Titleist".into(),
            model: "T250".into(),
            model_year: Some(2025),
            loft_deg: Some(30.5),
            lie_deg: Some(63.0),
            length_in: Some(37.0),
            ..ClubSpec::blank(ClubId::SevenIron)
        }],
        bag: None,
        ball: None,
        appearance: Appearance::default(),
        sources: vec![Source {
            url: None,
            title: "typed by the golfer".into(),
            retrieved_at: at(),
            fields: [
                "clubs.7i",
                "clubs.7i.loft_deg",
                "clubs.7i.lie_deg",
                "clubs.7i.length_in",
            ]
            .map(String::from)
            .to_vec(),
        }],
        method: LookupMethod {
            kind: MethodKind::Typed,
            tool: String::new(),
            model: String::new(),
        },
        retrieved_at: at(),
        raw_dir: "raw/club-set-titleist-t250-2025".into(),
        notes: String::new(),
    };
    assert_eq!(finding.validate(), Ok(()));
    let value = json_of(&finding);
    assert_eq!(value["method"], json!({"kind": "typed"}));
    assert!(value["sources"][0].get("url").is_none());
}

// --- The player's gear and a request [M45 P3] ---------------------------------------------------

fn minute(m: u32) -> Timestamp {
    Timestamp::parse(&format!("2026-11-18T12:{m:02}:00Z")).unwrap()
}

const T150: &str = "club-set-titleist-t150-2023";
const T250: &str = "club-set-titleist-t250-2025";
const PRO_V1: &str = "ball-titleist-pro-v1-2025";
const STADRY: &str = "bag-titleist-players-4-stadry-2024";

fn ball_stint(from: u32, to: Option<u32>) -> BallStint {
    BallStint {
        finding_id: PRO_V1.into(),
        variant: Some("white".into()),
        from: minute(from),
        to: to.map(minute),
    }
}

fn link(club: ClubId, at: u32, finding: &str) -> SlotLink {
    SlotLink {
        club,
        recorded_at: minute(at),
        finding_id: finding.into(),
        variant: None,
        continues: None,
    }
}

fn fitted() -> Fit {
    Fit {
        scale: 0.98,
        rotation: [0.0, 0.0, 0.0, 1.0],
        translation_mm: [0.0, 1.5, -2.0],
    }
}

fn scan(id: &str, club: ClubId, at: u32, fit: Option<Fit>) -> Scan {
    Scan {
        scan_id: id.into(),
        club,
        recorded_at: minute(at),
        usdz: Scan::usdz_path(id),
        images_dir: Some(Scan::images_path(id)),
        captured_at: minute(at + 30),
        fit,
    }
}

/// A golfer's gear: a stand bag in black and red; a white Pro V1 played, then a yellow one in play
/// from the instant the white one ended; a T150 7 iron retired (declared at minute 0) and the T250
/// that replaced it (declared at minute 20), each linked to its own set; and the T250's head
/// scanned, fitted and drawn.
fn gear() -> PlayerGear {
    PlayerGear {
        player_id: "aaron".into(),
        handedness: Handedness::Right,
        bag: Some(BagChoice {
            finding_id: STADRY.into(),
            variant: Some("black-red".into()),
            chosen_at: minute(1),
        }),
        balls: vec![
            ball_stint(0, Some(10)),
            BallStint {
                variant: Some("yellow".into()),
                ..ball_stint(10, None)
            },
        ],
        slots: vec![
            link(ClubId::SevenIron, 0, T150),
            link(ClubId::SevenIron, 20, T250),
        ],
        scans: vec![scan("aaron-7i-1", ClubId::SevenIron, 20, Some(fitted()))],
        active_scans: vec!["aaron-7i-1".into()],
        updated_at: minute(59),
    }
}

fn request() -> GearRequest {
    GearRequest {
        request_id: "20261118-120000-takomo".into(),
        player_id: "aaron".into(),
        kind: GearKind::ClubSet,
        make: "Takomo".into(),
        model: "201 MKII".into(),
        model_year: None,
        notes: "the irons in my bag".into(),
        photo: Some("20261118-120000-takomo.heic".into()),
        requested_at: minute(0),
        answered_by: None,
    }
}

/// Refused assembled in code and read from JSON, both saying `expected`.
fn refused_both<T: Validate + Serialize + DeserializeOwned>(value: &T, expected: &str) {
    let in_code = value.validate().unwrap_err().to_string();
    assert!(in_code.contains(expected), "in code: {in_code}");
    let written = serde_json::to_value(value).unwrap();
    let as_json = serde_json::from_value::<T>(written)
        .err()
        .map(|err| err.to_string())
        .unwrap_or_default();
    assert!(as_json.contains(expected), "as json: {as_json}");
}

fn round_trips<T: Validate + Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(
    value: &T,
) {
    assert_eq!(value.validate(), Ok(()));
    let text = serde_json::to_string_pretty(value).unwrap();
    let restored: T = serde_json::from_str(&text).unwrap();
    assert_eq!(&restored, value);
    assert_eq!(serde_json::to_string_pretty(&restored).unwrap(), text);
}

#[test]
fn a_players_gear_round_trips_through_json() {
    round_trips(&gear());
    let written = serde_json::to_value(gear()).unwrap();
    assert_eq!(
        written["slots"][0],
        json!({"club": "7i", "recorded_at": "2026-11-18T12:00:00Z", "finding_id": T150})
    );
    assert_eq!(
        written["balls"][1].get("to"),
        None,
        "the ball in play has no end"
    );
}

/// What the store writes for a golfer who has chosen nothing yet: no empty list or blank choice.
#[test]
fn a_new_gear_file_is_a_player_and_a_time() {
    let fresh = PlayerGear::new("aaron", minute(0));
    let expected = json!({"player_id": "aaron", "updated_at": "2026-11-18T12:00:00Z"});
    assert_eq!(serde_json::to_value(&fresh).unwrap(), expected);
    assert_eq!(
        serde_json::from_value::<PlayerGear>(expected).unwrap(),
        fresh
    );
    assert_eq!(fresh.ball_in_play(), None);
}

/// A file from before the field has no handedness, and reads as right. Left is written, because
/// omitting it would be the same file as a right-handed player's (M45 P45b).
#[test]
fn a_gear_file_with_no_handedness_reads_as_right_and_left_is_written() {
    let without = json!({"player_id": "aaron", "updated_at": "2026-11-18T12:00:00Z"});
    let read = serde_json::from_value::<PlayerGear>(without).unwrap();
    assert_eq!(read.handedness, Handedness::Right);
    let left = PlayerGear {
        handedness: Handedness::Left,
        ..read
    };
    round_trips(&left);
    assert_eq!(serde_json::to_value(&left).unwrap()["handedness"], "left");
}

/// The retired 7 iron and the one that replaced it are one slot and two entries, each with its own.
#[test]
fn an_entry_is_named_by_its_slot_and_when_it_was_declared() {
    let gear = gear();
    let current = EntryKey {
        club: ClubId::SevenIron,
        recorded_at: minute(20),
    };
    let retired = EntryKey {
        club: ClubId::SevenIron,
        recorded_at: minute(0),
    };
    assert_eq!(gear.link_for(current).unwrap().finding_id, T250);
    assert_eq!(gear.link_for(retired).unwrap().finding_id, T150);
    let elsewhere = EntryKey {
        club: ClubId::EightIron,
        recorded_at: minute(20),
    };
    assert_eq!(gear.link_for(elsewhere), None);
    assert_eq!(gear.active_scan_for(current).unwrap().scan_id, "aaron-7i-1");
    assert_eq!(gear.active_scan_for(retired), None);
    assert_eq!(
        current.to_string(),
        "the 7i declared at 2026-11-18T12:20:00Z"
    );
}

#[test]
fn the_ball_in_play_is_the_open_stint() {
    let gear = gear();
    assert_eq!(
        gear.ball_in_play().and_then(|b| b.variant.as_deref()),
        Some("yellow")
    );
    let mut put_away = gear.clone();
    put_away.balls[1].to = Some(minute(40));
    assert_eq!(put_away.validate(), Ok(()));
    assert_eq!(put_away.ball_in_play(), None);
}

#[test]
fn the_players_id_is_held_to_the_golfers_rule() {
    let mut named = gear();
    named.player_id = "Aaron Sierra".into();
    refused_both(
        &named,
        "PlayerGear.player_id: player_id 'Aaron Sierra' is not a slug",
    );
}

#[test]
fn every_id_in_the_gear_file_is_a_slug() {
    let mut bag = gear();
    bag.bag.as_mut().unwrap().variant = Some("Black/Red".into());
    refused_both(
        &bag,
        "BagChoice.variant: \"Black/Red\" is not a slug (lowercase ASCII letters \
         and digits, single hyphens, expected \"black-red\")",
    );

    let mut ball = gear();
    ball.balls[0].finding_id = "ball-Titleist-pro-v1".into();
    refused_both(
        &ball,
        "BallStint.finding_id: \"ball-Titleist-pro-v1\" is not a slug",
    );

    let mut slot = gear();
    slot.slots[1].variant = Some("10.5".into());
    refused_both(&slot, "SlotLink.variant: \"10.5\" is not a slug");

    let mut scanned = gear();
    scanned.scans[0].scan_id = "../aaron".into();
    refused_both(&scanned, "Scan.scan_id: \"../aaron\" is not a slug");

    let mut empty = gear();
    empty.slots[0].finding_id = String::new();
    refused_both(&empty, "SlotLink.finding_id: \"\" is not a slug");

    // From JSON each shape refuses as it is read, so the route to it is named only in code.
    let routes = [
        bag.validate(),
        ball.validate(),
        slot.validate(),
        scanned.validate(),
    ]
    .map(|refusal| refusal.unwrap_err().field);
    assert_eq!(
        routes,
        [
            "PlayerGear.bag -> BagChoice.variant",
            "PlayerGear.balls[0] -> BallStint.finding_id",
            "PlayerGear.slots[1] -> SlotLink.variant",
            "PlayerGear.scans[0] -> Scan.scan_id",
        ]
    );
}

#[test]
fn a_finding_id_is_of_the_kind_its_place_holds() {
    for kind in GearKind::ALL {
        assert_eq!(kind.id_prefix(), format!("{}-", gear_slug(kind.as_str())));
        assert!(finding_id(kind, "Make", "Model", None).starts_with(kind.id_prefix()));
    }

    let mut bag = gear();
    bag.bag.as_mut().unwrap().finding_id = PRO_V1.into();
    refused_both(
        &bag,
        "BagChoice.finding_id: \"ball-titleist-pro-v1-2025\" is not a bag finding's id, which \
         begins \"bag-\"",
    );

    let mut ball = gear();
    ball.balls[1].finding_id = T150.into();
    refused_both(
        &ball,
        "BallStint.finding_id: \"club-set-titleist-t150-2023\" is not a ball finding's id",
    );

    let mut slot = gear();
    slot.slots[0].finding_id = STADRY.into();
    refused_both(
        &slot,
        "SlotLink.finding_id: \"bag-titleist-players-4-stadry-2024\" is not a club_set \
         finding's id, which begins \"club-set-\"",
    );
}

#[test]
fn overlapping_ball_stints_are_refused() {
    let mut overlapping = gear();
    overlapping.balls = vec![ball_stint(0, Some(10)), ball_stint(5, None)];
    refused_both(
        &overlapping,
        "PlayerGear.balls: balls[0] and balls[1] overlap: balls[1] began at \
         2026-11-18T12:05:00Z, before balls[0] ended at 2026-11-18T12:10:00Z, so a shot between \
         would be both balls'",
    );

    // `[from, to)`: a ball that ends at the instant the next begins shares no instant with it.
    let mut touching = gear();
    touching.balls = vec![
        ball_stint(0, Some(10)),
        ball_stint(10, Some(20)),
        ball_stint(20, None),
    ];
    assert_eq!(touching.validate(), Ok(()));
}

#[test]
fn only_the_last_ball_is_in_play() {
    let mut two_open = gear();
    two_open.balls = vec![ball_stint(0, None), ball_stint(10, None)];
    refused_both(
        &two_open,
        "PlayerGear.balls: balls[0] is still open and balls[1] began after it: only the last ball \
         is in play",
    );

    let mut open_between = gear();
    open_between.balls = vec![
        ball_stint(0, Some(5)),
        ball_stint(5, None),
        ball_stint(10, Some(20)),
    ];
    refused_both(
        &open_between,
        "balls[1] is still open and balls[2] began after it",
    );
}

#[test]
fn the_ball_timeline_is_oldest_first() {
    let mut backwards = gear();
    backwards.balls = vec![ball_stint(10, Some(20)), ball_stint(0, Some(5))];
    refused_both(
        &backwards,
        "PlayerGear.balls: balls[1] began at 2026-11-18T12:00:00Z, before balls[0] did, at \
         2026-11-18T12:10:00Z: the timeline is oldest first",
    );
}

/// A ball replaced at the instant it was chosen is kept as a choice and credits nothing; one that
/// ends before it began is refused.
#[test]
fn a_ball_stint_ends_no_earlier_than_it_began() {
    let mut reversed = gear();
    reversed.balls = vec![ball_stint(10, Some(5))];
    refused_both(
        &reversed,
        "BallStint.to: 2026-11-18T12:05:00Z is before the stint began, at \
         2026-11-18T12:10:00Z",
    );

    let mut replaced_at_once = gear();
    replaced_at_once.balls = vec![ball_stint(10, Some(10)), ball_stint(10, None)];
    assert_eq!(replaced_at_once.validate(), Ok(()));
}

#[test]
fn an_entry_is_linked_once_and_a_retired_entry_keeps_its_own() {
    // `gear()` links two 7 irons, one retired, which is two entries and not a repeat.
    assert_eq!(gear().validate(), Ok(()));

    let mut twice = gear();
    twice.slots.push(SlotLink {
        variant: Some("power-spec".into()),
        ..link(ClubId::SevenIron, 20, T150)
    });
    refused_both(
        &twice,
        "PlayerGear.slots: the 7i declared at 2026-11-18T12:20:00Z is linked twice, and an entry \
         is chosen once",
    );
}

/// P21's decision: the golfer says the T150 chosen at minute 20 is the 7 iron already in the slot,
/// declared by hand at minute 0, and the link names that entry by when it was declared.
#[test]
fn a_link_names_the_earlier_entry_it_is_the_same_club_as() {
    let mut same_club = gear();
    same_club.slots = vec![SlotLink {
        continues: Some(minute(0)),
        ..link(ClubId::SevenIron, 20, T150)
    }];
    round_trips(&same_club);
    assert_eq!(
        serde_json::to_value(&same_club).unwrap()["slots"][0],
        json!({
            "club": "7i",
            "recorded_at": "2026-11-18T12:20:00Z",
            "finding_id": T150,
            "continues": "2026-11-18T12:00:00Z"
        })
    );
}

#[test]
fn an_entry_continues_only_one_declared_before_it() {
    for at in [20, 30] {
        let mut looped = gear();
        looped.slots[1].continues = Some(minute(at));
        refused_both(
            &looped,
            &format!(
                "SlotLink.continues: 2026-11-18T12:{at}:00Z is not before this entry was declared, \
                 at 2026-11-18T12:20:00Z: an entry continues one declared before it"
            ),
        );
    }
}

#[test]
fn a_scans_files_are_where_its_id_puts_them() {
    assert_eq!(Scan::usdz_path("aaron-7i-1"), "gear/scans/aaron-7i-1.usdz");
    assert_eq!(
        Scan::images_path("aaron-7i-1"),
        ".app/scans/aaron-7i-1/images"
    );

    let mut elsewhere = gear();
    elsewhere.scans[0].usdz = "gear/scans/other.usdz".into();
    refused_both(
        &elsewhere,
        "Scan.usdz: \"gear/scans/other.usdz\" is not \
         \"gear/scans/aaron-7i-1.usdz\"",
    );

    let mut outside = gear();
    outside.scans[0].images_dir = Some("../../Documents".into());
    refused_both(
        &outside,
        "Scan.images_dir: \"../../Documents\" is not \".app/scans/aaron-7i-1/images\"",
    );

    // A USDZ imported through the document picker came with no images.
    let mut imported = gear();
    imported.scans[0].images_dir = None;
    round_trips(&imported);
}

#[test]
fn a_scan_id_appears_once() {
    let mut twice = gear();
    twice
        .scans
        .push(scan("aaron-7i-1", ClubId::EightIron, 0, None));
    refused_both(&twice, "PlayerGear.scans: \"aaron-7i-1\" appears twice");
}

/// `serde_json` carries no infinity or NaN, so those two reach a fit only in code.
#[test]
fn a_fits_numbers_are_finite() {
    let cases = [
        (
            Fit {
                scale: f64::NAN,
                ..fitted()
            },
            "Fit.scale: NaN is not a finite number",
        ),
        (
            Fit {
                translation_mm: [0.0, f64::INFINITY, 0.0],
                ..fitted()
            },
            "Fit.translation_mm: inf is not a finite number",
        ),
        (
            Fit {
                rotation: [0.0, f64::NEG_INFINITY, 0.0, 1.0],
                ..fitted()
            },
            "Fit.rotation: -inf is not a finite number",
        ),
    ];
    for (fit, expected) in cases {
        let refusal = fit.validate().unwrap_err().to_string();
        assert_eq!(refusal, expected);
    }
    let mut in_gear = gear();
    in_gear.scans[0].fit = Some(Fit {
        scale: f64::NAN,
        ..fitted()
    });
    let refusal = in_gear.validate().unwrap_err().to_string();
    assert!(
        refusal.starts_with("PlayerGear.scans[0] -> Scan.fit -> Fit.scale"),
        "{refusal}"
    );
}

#[test]
fn a_fits_scale_is_positive_and_its_rotation_a_unit_quaternion() {
    refused_both(
        &Fit {
            scale: 0.0,
            ..fitted()
        },
        "Fit.scale: 0 is not > 0",
    );
    refused_both(
        &Fit {
            rotation: [0.0; 4],
            ..fitted()
        },
        "Fit.rotation: [0.0, 0.0, 0.0, 0.0] has length 0, and a rotation is a unit quaternion",
    );
    // Three Euler angles in degrees and a stray 1.0, the mistake the tolerance is there to catch.
    refused_both(
        &Fit {
            rotation: [10.0, 0.0, 5.0, 1.0],
            ..fitted()
        },
        "a rotation is a unit quaternion",
    );
    // What Swift writes: an `f32` `simd_quatf`, 30 degrees about the face's up axis.
    let half = 15.0f32.to_radians();
    let swift = [0.0f32, half.sin(), 0.0, half.cos()].map(f64::from);
    round_trips(&Fit {
        rotation: swift,
        ..fitted()
    });
}

#[test]
fn an_active_scan_is_a_fitted_scan_this_file_holds() {
    let mut unknown = gear();
    unknown.active_scans = vec!["aaron-7i-2".into()];
    refused_both(
        &unknown,
        "PlayerGear.active_scans: \"aaron-7i-2\" names no scan this file holds",
    );

    let mut unfitted = gear();
    unfitted.scans[0].fit = None;
    refused_both(
        &unfitted,
        "PlayerGear.active_scans: \"aaron-7i-1\" has no fit, and only a fitted scan replaces the \
         drawn head (C15)",
    );

    let mut two_heads = gear();
    two_heads
        .scans
        .push(scan("aaron-7i-2", ClubId::SevenIron, 20, Some(fitted())));
    two_heads.active_scans.push("aaron-7i-2".into());
    refused_both(
        &two_heads,
        "PlayerGear.active_scans: the 7i declared at 2026-11-18T12:20:00Z has two heads drawn: \
         \"aaron-7i-2\" and another, and is drawn with one",
    );

    // "Use the drawn head": the id leaves the list and every scan stays.
    let mut drawn_head = two_heads.clone();
    drawn_head.active_scans.clear();
    assert_eq!(drawn_head.validate(), Ok(()));
    assert_eq!(drawn_head.scans.len(), 2);
}

/// The store rewrites the whole file, so a field it does not know would be dropped on its next
/// write. Refused instead, at the top and inside.
#[test]
fn a_key_the_gear_file_does_not_know_is_refused_rather_than_dropped() {
    let mut top = serde_json::to_value(gear()).unwrap();
    top["favourite"] = json!("7i");
    let refusal = serde_json::from_value::<PlayerGear>(top)
        .unwrap_err()
        .to_string();
    assert!(refusal.contains("unknown field `favourite`"), "{refusal}");

    let mut inside = serde_json::to_value(gear()).unwrap();
    inside["slots"][0]["same_club_as"] = json!("2026-11-18T12:00:00Z");
    let refusal = serde_json::from_value::<PlayerGear>(inside)
        .unwrap_err()
        .to_string();
    assert!(
        refusal.contains("unknown field `same_club_as`"),
        "{refusal}"
    );

    let mut asked = serde_json::to_value(request()).unwrap();
    asked["colour"] = json!("black");
    let refusal = serde_json::from_value::<GearRequest>(asked)
        .unwrap_err()
        .to_string();
    assert!(refusal.contains("unknown field `colour`"), "{refusal}");
}

#[test]
fn a_request_round_trips_open_and_answered() {
    let open = request();
    round_trips(&open);
    let written = serde_json::to_value(&open).unwrap();
    assert_eq!(written.get("answered_by"), None);
    assert_eq!(
        written.get("model_year"),
        None,
        "a year not given is not written"
    );

    let answered = GearRequest {
        answered_by: Some(finding_id(GearKind::ClubSet, "Takomo", "201 MKII", None)),
        ..request()
    };
    round_trips(&answered);
    assert_eq!(
        serde_json::to_value(&answered).unwrap()["answered_by"],
        "club-set-takomo-201-mkii"
    );
}

#[test]
fn a_request_asks_for_something() {
    let nothing = GearRequest {
        make: String::new(),
        model: "  ".into(),
        notes: " \n".into(),
        photo: None,
        ..request()
    };
    refused_both(
        &nothing,
        "GearRequest: names no make, model, words or photo, so it asks the lab for nothing",
    );
    // A make with no letter or digit names nothing a search could use.
    refused_both(
        &GearRequest {
            make: "♦".into(),
            ..nothing.clone()
        },
        "asks the lab for nothing",
    );
    let each_alone = [
        GearRequest {
            make: "Takomo".into(),
            ..nothing.clone()
        },
        GearRequest {
            model: "201 MKII".into(),
            ..nothing.clone()
        },
        GearRequest {
            notes: "my dad's old bag".into(),
            ..nothing.clone()
        },
        GearRequest {
            photo: Some("20261118-120000-takomo.jpg".into()),
            ..nothing.clone()
        },
    ];
    for asked in each_alone {
        assert_eq!(asked.validate(), Ok(()), "{asked:?}");
    }
}

#[test]
fn a_requests_photo_is_named_by_its_id_and_sits_beside_it() {
    for photo in [
        "../20261118-120000-takomo.heic",
        "other.heic",
        "20261118-120000-takomo.",
        "20261118-120000-takomo",
        "20261118-120000-takomo.heic/../../x",
        "20261118-120000-takomo.he ic",
        "20261118-120000-takomo-2.heic",
    ] {
        let misplaced = GearRequest {
            photo: Some(photo.into()),
            ..request()
        };
        refused_both(&misplaced, "GearRequest.photo: ");
        assert!(
            misplaced
                .validate()
                .unwrap_err()
                .problem
                .contains("\"20261118-120000-takomo.jpg\""),
            "{photo:?}"
        );
    }
    for photo in ["20261118-120000-takomo.jpg", "20261118-120000-takomo.HEIC"] {
        let beside = GearRequest {
            photo: Some(photo.into()),
            ..request()
        };
        assert_eq!(beside.validate(), Ok(()), "{photo:?}");
    }
}

#[test]
fn a_request_is_answered_by_a_finding_of_its_kind() {
    refused_both(
        &GearRequest {
            answered_by: Some(PRO_V1.into()),
            ..request()
        },
        "GearRequest.answered_by: \"ball-titleist-pro-v1-2025\" is not a club_set finding's id",
    );
    refused_both(
        &GearRequest {
            answered_by: Some("Takomo 201".into()),
            ..request()
        },
        "GearRequest.answered_by: \"Takomo 201\" is not a slug",
    );
    let ball = GearRequest {
        kind: GearKind::Ball,
        answered_by: Some(PRO_V1.into()),
        ..request()
    };
    assert_eq!(ball.validate(), Ok(()));
}

#[test]
fn a_requests_ids_are_slugs() {
    refused_both(
        &GearRequest {
            request_id: "2026-11-18T12:00".into(),
            photo: None,
            ..request()
        },
        "GearRequest.request_id: \"2026-11-18T12:00\" is not a slug",
    );
    refused_both(
        &GearRequest {
            player_id: "../aaron".into(),
            ..request()
        },
        "GearRequest.player_id: player_id '../aaron' is not a slug",
    );
}
