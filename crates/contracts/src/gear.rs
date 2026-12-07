//! The player's gear: each model of a club set, a bag or a ball as a lookup found it, with every
//! value tied to the source that said it [M45 P2], and what one golfer chose of them and asked the
//! lab to find [M45 P3].
//!
//! [ADR-039](../../../docs/decisions/039-the-players-gear.md) clause 1 is the decision: *which club
//! is this* is one question with many methods (ADR-037 clause 1's pattern), and every method writes
//! **one contract**, this one. Prod (`find_gear`, Claude with web search on the API key) and dev
//! (the `/gear-lookup` skill, a Claude Code session) both write a [`Finding`], and `golf-lab
//! gear-check` holds a file from either to the same [`Validate`]. "The output is the same" is this
//! module's check, not an agreement between two prompts.
//!
//! **No Python twin, and none is coming**, as with [`crate::strike`]: gear was asked for after the
//! pivot (ADR-034), and frozen Python never gains it (ADR-035 clause 4). The one Python file that
//! will write a finding, `clubs/lookup.py`'s `find_gear` (M45 P9), writes this shape's JSON and is
//! validated by `gear-check` before anything is kept.
//!
//! # A finding is a proposal
//!
//! ADR-026 §5's two acts, kept (ADR-039 clause 2): a finding writes nothing into any bag. Choosing
//! one on the phone writes a [`ClubSpec`] out of [`Finding::clubs_for`] into the bag through
//! `BagStore`, with [`LookupMethod::provenance_source`] as its `SpecProvenance.source`, so `ClubSpec`
//! is not widened (C7) and every existing reader sees a chosen club as it sees any declared one. That
//! is why a set's specs each carry the finding's make, model and year: what is chosen is written
//! as it stands.
//!
//! # Every value names its source
//!
//! **A finding records only what its sources said** (ADR-039 clause 2, the plan's rule 6), so each
//! [`Source`] lists the values it supports as paths, and [`Finding`]'s check refuses a value no
//! source lists and a listed path that names no value. The paths, one per value a finding holds:
//!
//! | Path | The value |
//! |---|---|
//! | `clubs.<club>` | that the set has this slot, `clubs.7i` |
//! | `clubs.<club>.<field>` | one [`ClubSpec`] field of one slot, `clubs.7i.loft_deg` |
//! | `bag.<field>`, `ball.<field>` | one [`BagSpec`] or [`BallSpec`] field |
//! | `appearance.<field>` | one [`Appearance`] field |
//! | `variants.<id>` | that the model is sold in this variant |
//! | `variants.<id>.clubs.<club>…`, `variants.<id>.appearance.<field>` | as above, inside one variant |
//!
//! **`*` stands for a slot and nothing else**: `clubs.*.loft_deg` is a spec table giving every slot's
//! loft, which is how a maker's page reads, and a list of eight paths that say the same is noise.
//! It is not allowed over fields, because a page that gave the loft and not the lie should say so,
//! and `bag.*` would hide which. A slot's identity (`club`, `make`, `model`, `model_year`) is the
//! question the lookup was asked, not a value it found, so it has no path.
//!
//! What the check cannot see is a source that lists a value it did not give. That over-claim is the
//! raw folder's to expose (`raw_dir`, D11: every page's excerpt kept), and C13's eval's to grade.
//!
//! **A web method cites a page.** A finding made by [`MethodKind::Api`] or [`MethodKind::Agent`]
//! researched the web, so each of its sources has a `url`, and one without is a model's memory, the
//! thing M12's lookup and M43's eval both caught inventing lofts. A typed finding's source is the
//! golfer and a catalogue finding's is the remembered row, and neither has a page.
//!
//! # Variants: one finding holds every one
//!
//! C22: a model sold in several variants is one finding. A set's lofts (a driver in 9° and 10.5°, a
//! power-spec iron set), a bag's colourways and a ball's colours are all [`Variant`]s, each with a
//! slug `id` derived from its `name`, which is what the player's gear file names (P3's `variant`).
//! **A variant's clubs replace the base set's same slots whole** ([`Finding::clubs_for`]): a variant
//! spec is complete on its own and sourced on its own, because merging it field by field into the
//! base would hand a 10.5° head the 9° head's sourced face angle. **Its appearance overlays the
//! base's field by field** ([`Finding::appearance_for`]), because a colourway changes the panels and
//! not the bag's shape.
//!
//! The plan's P2 sketch put colourways in [`BagSpec`] and colours in [`BallSpec`] as well as a
//! `variants` list on the finding. They are one thing, so they live once, as variants: the gear
//! file's `variant` then names the same kind of thing for a set, a bag and a ball.
//!
//! # The id is derived, and its fold is ASCII
//!
//! A `finding_id` is the slug of the kind, make, model and year ([`finding_id`]), and the check
//! refuses one that is not, so a file's id and its contents cannot disagree. The fold is
//! [`gear_slug`]'s, ASCII only: `storage`'s `slugify` folds a name through NFD, which needs a Unicode
//! table this crate does not carry (`golfer`'s module doc), so a non-ASCII letter here separates where
//! `slugify` would fold it (`"Björn"` is `bj-rn` here and `bjorn` there). Gear ids are their own
//! namespace and meet no catalogue key, so the difference reaches nothing, and two models that fold
//! to one id are refused by the findings reader as a duplicate (P4) rather than merged.
//!
//! # The wire: compact, and closed
//!
//! **A finding's specs are written without their blanks**, as frozen Python wrote the catalogue
//! (`exclude_defaults=True`): a slot with three known fields is three keys, not twenty-eight, and
//! `ClubSpec`'s `#[serde(default)]`s read the rest back as the blanks they were. Keys stay in
//! `ClubSpec`'s declaration order, which needs no `serde_json` feature to hold (`ordered_entries`).
//!
//! **Every shape here refuses a key it does not know**, the specs inside a finding included. A
//! method that writes `"loft": 34` instead of `"loft_deg"` would otherwise lose the loft silently and
//! pass every other check. The cost is that an app reading a finding written by a newer contract
//! refuses it, which is what a newer pushed database falling back to the bundled one is for (C6, P4).
//!
//! # The player's gear: what one golfer chose [M45 P3]
//!
//! ADR-039 clause 4: `ClubSpec`, `BagEntry` and `Bag` keep their fields (C7), so what the typed spec
//! has no field for lives in one file per golfer beside the bag, `golfers/<player>.gear.json`, which
//! is a [`PlayerGear`]: the bag carried and its colourway, the balls played and when, each bag
//! entry's link to the finding and variant it was chosen from, and the scans of its head with their
//! fitted transforms. It names findings by id and copies none, so a finding corrected at the lab
//! reaches every golfer who chose it with the next push.
//!
//! **A bag entry is named by its slot and the instant it was declared**, `(club, recorded_at)`, in
//! [`SlotLink`] and [`Scan`] alike ([`EntryKey`]). That is the one name an entry has without
//! widening `BagEntry`, and it is how a retired 7 iron keeps its own finding and scan beside the 7
//! iron that replaced it (ADR-039 clause 5). `BagStore` moves no entry's `recorded_at` on an edit or
//! a retirement (`BagEntry::same_club_as`), so the name holds for the entry's life. Whether the bag
//! holds an entry by that name is the store's and the facade's to check (P4, P22), since this
//! contract cannot see the bag.
//!
//! **One physical club can be two entries, and the gear file is what says so** [M45 P21]. `BagStore`
//! retires an entry whenever its spec changes, so choosing a finding for the club already in a slot
//! (M38's phone bag holds at most a loft, and the finding fills in the rest) retires a club the golfer
//! never took out, and a club put back from the shelf returns under a fresh `recorded_at`. When the
//! golfer says the new entry is the club already in the slot, its [`SlotLink::continues`] names the
//! earlier entry, and `analysis::gear` joins the two into one stint and keeps the earlier off the
//! past-clubs shelf (ADR-039's Consequences, the user's decision of 2026-11-24). The link is the gear
//! file's and the bag is untouched, so no shape the storage vectors pin moves. It names an entry of
//! its own slot, since the question is asked of a slot, by its `recorded_at`, which must be earlier,
//! so links cannot cycle. An entry declared by hand has no link and so continues nothing.
//!
//! **The balls are a timeline and the bag is one choice.** A ball is credited with shots (D13: a
//! ball window is clause 5's rule over [`PlayerGear::balls`]), so each ball keeps its `[from, to)`,
//! oldest first, and no two overlap, since a shot inside both would be credited to two balls. Only
//! the last may be open, and it is the ball in play. A bag is drawn and credits nothing, so
//! choosing another replaces it.
//!
//! **Every id here is a slug** by [`gear_slug`]'s rule, because each becomes a file or folder name
//! (a finding's file, a scan's folder, a request's file), and a finding's id must also be of the
//! kind its place holds ([`GearKind::id_prefix`]): a ball's finding linked to a 7 iron is a mixed-up
//! file. The player's id is the golfer's, held to `Golfer`'s and `Bag`'s rule
//! ([`crate::golfer::check_player_id`]) and refused in their words, so every golfer with a bag can
//! have a gear file.
//!
//! **A key this file does not know is refused here too**, for a reason of its own. The store reads,
//! changes and rewrites the whole file (P4), so a field a newer build wrote would be dropped,
//! silently, by an older build's next write, as frozen Python's rewrite of a manifest drops M35's
//! `intent`. Refusing the file keeps the field (the user's theme: never too much data).
//!
//! # A request: what a golfer could not find
//!
//! [`GearRequest`] is D6: a golfer who cannot find a club set, a bag or a ball in the database asks
//! the lab from the phone with whatever they know, the request rides the next export, and the lab
//! answers it with a finding, named in `answered_by`. A request asks for something (a make, a
//! model, words or a photo), and its photo is named by the request's own id and sits beside it, so
//! one request file reads the same in each folder it passes through: the phone's `gear/requests/`,
//! the lab's `data/processed/gear/requests/`, and the committed `gear/requests/` (C5, C17).

use std::collections::BTreeSet;
use std::fmt;

use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::club::ClubId;
use crate::club_spec::ClubSpec;
use crate::golfer::{check_player_id, Handedness};
use crate::{each, ge, gt, le, nested, ContractError, Timestamp, Validate};

/// What a finding is about: which of [`Finding`]'s `clubs`, `bag` and `ball` it fills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GearKind {
    /// One model's clubs, a whole iron set or a single driver: the unit ADR-026 §6 looks up.
    ClubSet,
    Bag,
    Ball,
}

impl GearKind {
    /// Every kind, in declaration order.
    pub const ALL: [GearKind; 3] = [GearKind::ClubSet, GearKind::Bag, GearKind::Ball];

    /// The wire name, which is also the folder under `gear/findings/` (C5) and the id's first part.
    pub const fn as_str(self) -> &'static str {
        match self {
            GearKind::ClubSet => "club_set",
            GearKind::Bag => "bag",
            GearKind::Ball => "ball",
        }
    }

    /// What every finding id of this kind starts with. [`finding_id`] puts the kind first, so the
    /// gear file can tell a ball's finding from a bag's by its id alone, without the finding.
    pub const fn id_prefix(self) -> &'static str {
        match self {
            GearKind::ClubSet => "club-set-",
            GearKind::Bag => "bag-",
            GearKind::Ball => "ball-",
        }
    }
}

impl fmt::Display for GearKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Which method made a finding (ADR-039 clause 1's table, and the two older ways a club arrives).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MethodKind {
    /// Prod: `find_gear`, Claude with the API's web tools on the API key (C11).
    Api,
    /// Dev: the `/gear-lookup` skill, a Claude Code subagent with WebSearch and WebFetch (C12).
    Agent,
    /// The golfer said it: a club typed in, as the T250 7 iron was (P6).
    Typed,
    /// A row of ADR-026's `club_catalogue.json`, imported as it was confirmed (P6).
    Catalogue,
}

impl MethodKind {
    /// Did this method read the web? Then every source it cites is a page with a url.
    pub const fn reads_the_web(self) -> bool {
        matches!(self, MethodKind::Api | MethodKind::Agent)
    }

    const fn as_str(self) -> &'static str {
        match self {
            MethodKind::Api => "api",
            MethodKind::Agent => "agent",
            MethodKind::Typed => "typed",
            MethodKind::Catalogue => "catalogue",
        }
    }
}

/// How a finding was made: the method, and for a web method the tool and the model that ran it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct LookupMethod {
    pub kind: MethodKind,
    /// What ran it: `"claude-code"` for the skill, the web tools' names for prod. Empty for a typed
    /// or catalogue finding, which no tool made.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tool: String,
    /// The model id, `"claude-opus-5-5"`: part of the answer, as `SpecProvenance.source` says.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub model: String,
}

crate::validated!(LookupMethod);

impl LookupMethod {
    /// What choosing this finding writes as the bag entry's `SpecProvenance.source` (C7), so a
    /// looked-up loft stays distinguishable from a typed one: `llm:claude-opus-5-5+web` for prod,
    /// `agent:claude-code` for dev, and `typed` or `catalogue` as ADR-026 spelled them.
    pub fn provenance_source(&self) -> String {
        match self.kind {
            MethodKind::Api => format!("llm:{}+web", self.model),
            MethodKind::Agent => format!("agent:{}", self.tool),
            MethodKind::Typed => "typed".to_string(),
            MethodKind::Catalogue => "catalogue".to_string(),
        }
    }
}

/// A web method names its tool and its model (C12: "with the tool and model named"), because two
/// models' findings are graded apart (C13) and the provenance string is built from them.
impl Validate for LookupMethod {
    fn validate(&self) -> Result<(), ContractError> {
        if !self.kind.reads_the_web() {
            return Ok(());
        }
        for (name, value) in [("tool", &self.tool), ("model", &self.model)] {
            if value.trim().is_empty() {
                return Err(ContractError {
                    field: format!("LookupMethod.{name}"),
                    problem: format!(
                        "an {} finding names the {name} that made it",
                        self.kind.as_str()
                    ),
                });
            }
        }
        Ok(())
    }
}

/// One place a finding's values came from, and which of them it supports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct Source {
    /// The page. Required of a web method's source and absent from the golfer's word or a
    /// catalogue row (the module doc).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The page's title, or for a source with no page, what it was: `"typed by the golfer"`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// When it was read, which dates the reading and not the club.
    pub retrieved_at: Timestamp,
    /// The paths of the values it supports (the module doc's table). Never empty: a page that
    /// supported nothing kept belongs in the raw folder, not here.
    pub fields: Vec<String>,
}

crate::validated!(Source);

impl Validate for Source {
    fn validate(&self) -> Result<(), ContractError> {
        if let Some(url) = &self.url {
            let rest = url
                .strip_prefix("https://")
                .or_else(|| url.strip_prefix("http://"));
            if rest.is_none_or(|rest| rest.is_empty() || url.contains(char::is_whitespace)) {
                return Err(ContractError {
                    field: "Source.url".to_string(),
                    problem: format!("{url:?} is not an http(s) address"),
                });
            }
        }
        if self.fields.is_empty() {
            return Err(ContractError {
                field: "Source.fields".to_string(),
                problem: "a source supports at least one value, or it is raw material".to_string(),
            });
        }
        Ok(())
    }
}

/// A colour as `#rrggbb`, lowercase, and nothing else.
///
/// One spelling, so two findings of one colour compare equal and the bundle does not churn on case.
/// Built only by [`Colour::parse`], so a `Colour` that exists is a valid one, and a named colour
/// (`"red"`) or a short form (`"#f00"`) is refused rather than guessed at.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Colour(String);

impl Colour {
    pub fn parse(text: &str) -> Result<Colour, ContractError> {
        let hex = text.strip_prefix('#').unwrap_or("");
        if hex.len() == 6
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Ok(Colour(text.to_string()));
        }
        Err(ContractError {
            field: "Colour".to_string(),
            problem: format!("{text:?} is not a colour written #rrggbb in lowercase"),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The three channels, for whatever draws it.
    pub fn rgb(&self) -> [u8; 3] {
        let channel = |at: usize| u8::from_str_radix(&self.0[at..at + 2], 16).unwrap_or(0);
        [channel(1), channel(3), channel(5)]
    }
}

impl TryFrom<String> for Colour {
    type Error = ContractError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Colour::parse(&text)
    }
}

impl From<Colour> for String {
    fn from(colour: Colour) -> String {
        colour.0
    }
}

/// Which drawn head a club set takes (D2's list). A closed set, unlike `ClubSpec.head_type`'s
/// marketing words, because each member is a shape `crates/gear` builds (P14 to P17).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeadShape {
    Driver,
    Fairway,
    Hybrid,
    Blade,
    Cavity,
    PlayersCavity,
    GameImprovement,
    Wedge,
    BladePutter,
    MalletPutter,
}

/// A head's finish, as the renderer's materials have it (P29): four, because those are the
/// surfaces it draws. A colour beyond them is [`Appearance::head_colours`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Finish {
    Chrome,
    Satin,
    Black,
    Raw,
}

/// What a model looks like, as far as its sources showed it. Every field is blank when unknown and
/// is drawn from a default then (D2: "colours from the finding where it gave them").
///
/// One shape for every kind, with each field belonging to one kind (`APPEARANCE_FIELDS`), and the
/// finding's check refuses a field on the wrong kind: a ball with panel colours is a mixed-up file.
/// Lettering is words for Swift to draw (C4), never a logo (rule 10).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Appearance {
    // --- A club set's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_shape: Option<HeadShape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish: Option<Finish>,
    /// The head's colours, the main one first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub head_colours: Vec<Colour>,
    /// What the head is lettered with, as it prints it: `"T150"`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub badge_text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ferrule_colour: Option<Colour>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shaft_colour: Option<Colour>,
    /// The grip's colours, the main one first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grip_colours: Vec<Colour>,

    // --- A bag's.
    /// The bag's panel colours, the main one first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub panel_colours: Vec<Colour>,

    // --- A ball's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_colour: Option<Colour>,
    /// What the ball is printed with: `"Pro V1"`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub print_text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub print_colours: Vec<Colour>,
}

/// Each appearance field and the one kind it belongs to. A test holds it to every field
/// [`Appearance`] writes, so a field added there fails until it is placed here.
const APPEARANCE_FIELDS: [(&str, GearKind); 11] = [
    ("head_shape", GearKind::ClubSet),
    ("finish", GearKind::ClubSet),
    ("head_colours", GearKind::ClubSet),
    ("badge_text", GearKind::ClubSet),
    ("ferrule_colour", GearKind::ClubSet),
    ("shaft_colour", GearKind::ClubSet),
    ("grip_colours", GearKind::ClubSet),
    ("panel_colours", GearKind::Bag),
    ("cover_colour", GearKind::Ball),
    ("print_text", GearKind::Ball),
    ("print_colours", GearKind::Ball),
];

impl Appearance {
    pub fn is_empty(&self) -> bool {
        *self == Appearance::default()
    }

    /// The first field this holds that belongs to a kind other than `kind`.
    fn misplaced_for(&self, kind: GearKind) -> Option<String> {
        ordered_entries(self).into_iter().find_map(|(key, _)| {
            let owner = APPEARANCE_FIELDS
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, owner)| *owner);
            (owner != Some(kind)).then_some(key)
        })
    }
}

/// Colours are valid by construction ([`Colour::parse`]) and every other field is free, so an
/// appearance on its own carries no check. Where a field may appear is the finding's.
impl Validate for Appearance {
    fn validate(&self) -> Result<(), ContractError> {
        Ok(())
    }
}

/// The bag's four shapes (D2), each a different mesh (`crates/gear`'s `bag.rs`, the M45 plan's
/// P18).
///
/// **A bag's type is what it has, not what its maker calls it.** PING calls the Hoofer 14 a "Carry
/// Bag", its word for any bag walked with, while the bag has legs and every retailer says "Stand
/// Bag" (the M45 plan's P7 finding 10). A lookup takes the definition below that fits the bag its
/// pages describe and keeps the maker's word in the raw answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BagType {
    /// **Has legs**: two that swing out from its back and stand it on the ground leaning back,
    /// usually with a double strap to carry it. A bag with legs is a stand bag whatever else it is
    /// sold as (a "cart-stand hybrid" is one).
    Stand,
    /// Rides on a trolley or a buggy: **no legs**, a flat base that sits on the cart's, and a handle
    /// or one strap at most. The fullest top and the most pockets, often 14 ways.
    Cart,
    /// Carried and laid down, never stood: **no legs**, light and narrow, with one strap or two and
    /// few dividers (a "Sunday" or "pencil" bag).
    Carry,
    /// The tour professional's bag, carried by a caddie: **no legs**, the largest and heaviest, a
    /// round, stiff body with a wide top and one padded strap.
    TourStaff,
}

/// A bag model's specification, as published. Colourways are [`Variant`]s (the module doc).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct BagSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bag_type: Option<BagType>,
    /// The top's dividers as the maker counts them: a "14-way top" is 14.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dividers: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pockets: Option<i64>,
    /// Kilograms, converted when the maker printed pounds: a conversion, not an inference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_kg: Option<f64>,
    /// Shoulder straps: 2 for a double strap, 0 for a cart bag with none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub straps: Option<i64>,
    /// `None` is unknown and not `false`, as `ClubSpec.adjustable_hosel`'s is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stand_legs: Option<bool>,
}

crate::validated!(BagSpec);

impl Validate for BagSpec {
    fn validate(&self) -> Result<(), ContractError> {
        ge("BagSpec.dividers", self.dividers, 1)?;
        ge("BagSpec.pockets", self.pockets, 0)?;
        positive("BagSpec.weight_kg", self.weight_kg)?;
        ge("BagSpec.straps", self.straps, 0)?;
        le("BagSpec.straps", self.straps, 2)
    }
}

/// A ball model's specification, as published. Its colours are [`Variant`]s (the module doc).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct BallSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pieces: Option<i64>,
    /// The cover's material in the maker's words (`"cast urethane"`, `"ionomer"`): marketing
    /// vocabulary, a string for `ClubSpec.head_type`'s reason.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cover: String,
    /// The compression rating, where the maker prints a number. A word ("mid") stays in the raw
    /// answer, since it is not a point on the scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compression: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dimples: Option<i64>,
}

crate::validated!(BallSpec);

impl Validate for BallSpec {
    fn validate(&self) -> Result<(), ContractError> {
        ge("BallSpec.pieces", self.pieces, 1)?;
        ge("BallSpec.compression", self.compression, 0)?;
        ge("BallSpec.dimples", self.dimples, 1)
    }
}

/// One variant a model is sold in: a loft, a set's loft spec, a colourway or a colour (C22).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct Variant {
    /// [`gear_slug`] of `name`, which the player's gear file names a variant by.
    pub id: String,
    /// The maker's words: `"10.5°"`, `"Power Spec"`, `"Black/Red"`.
    pub name: String,
    /// The slots this variant has its own spec for, each replacing the base set's whole.
    #[serde(default, skip_serializing_if = "Vec::is_empty", with = "compact_specs")]
    pub clubs: Vec<ClubSpec>,
    /// What this variant changes about the look, laid over the finding's field by field.
    #[serde(default, skip_serializing_if = "Appearance::is_empty")]
    pub appearance: Appearance,
}

crate::validated!(Variant);

/// The id is the name's slug, so the two cannot disagree. Where a variant may hold clubs, and
/// whether its specs match the finding, is the finding's to check.
impl Validate for Variant {
    fn validate(&self) -> Result<(), ContractError> {
        let slug = gear_slug(&self.name);
        if slug.is_empty() || self.id != slug {
            return Err(ContractError {
                field: "Variant.id".to_string(),
                problem: format!(
                    "{:?} is not the slug of the name {:?} (expected {slug:?})",
                    self.id, self.name
                ),
            });
        }
        each("Variant.clubs", &self.clubs)
    }
}

/// One model of a club set, a bag or a ball, as a method found it. The module doc says what it
/// holds and why.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct Finding {
    /// [`finding_id`] of the kind, make, model and year, and the file's name (C5).
    pub finding_id: String,
    pub kind: GearKind,
    pub make: String,
    pub model: String,
    /// `None` is a year nobody established, as `ClubSpec.model_year`'s is, and written as `null`
    /// so a reader sees the blank was meant. The Takomo 201 MKII is the first such (M43's key).
    #[serde(default)]
    pub model_year: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<Variant>,
    /// A club set's base slots, one spec each. Empty for a bag or a ball.
    #[serde(default, skip_serializing_if = "Vec::is_empty", with = "compact_specs")]
    pub clubs: Vec<ClubSpec>,
    /// Present exactly when `kind` is a bag, even with every field blank: a bag known only by its
    /// colourways is still a bag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bag: Option<BagSpec>,
    /// Present exactly when `kind` is a ball.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ball: Option<BallSpec>,
    #[serde(default, skip_serializing_if = "Appearance::is_empty")]
    pub appearance: Appearance,
    pub sources: Vec<Source>,
    pub method: LookupMethod,
    /// When the finding was made.
    pub retrieved_at: Timestamp,
    /// The raw answer's folder, relative to the tree's root (`gear/`): always `raw/<finding_id>`
    /// (D11, C5), held here so a reader of one file can find it.
    pub raw_dir: String,
    /// What the method said about its own answer, verbatim. Empty is the normal case.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
}

crate::validated!(Finding);

impl Finding {
    /// The variant with this id.
    pub fn variant(&self, id: &str) -> Option<&Variant> {
        self.variants.iter().find(|variant| variant.id == id)
    }

    /// The set as one variant sells it, in bag order: the base slots, each replaced whole by the
    /// variant's spec for it, plus the variant's slots the base lacks. `None` is the base set
    /// alone. `None` back means no variant has that id.
    pub fn clubs_for(&self, variant: Option<&str>) -> Option<Vec<&ClubSpec>> {
        let own: &[ClubSpec] = match variant {
            None => &[],
            Some(id) => &self.variant(id)?.clubs,
        };
        let mut clubs: Vec<&ClubSpec> = self
            .clubs
            .iter()
            .filter(|base| own.iter().all(|spec| spec.club != base.club))
            .chain(own)
            .collect();
        clubs.sort_by_key(|spec| spec.club);
        Some(clubs)
    }

    /// The look of one variant: the finding's appearance with each field the variant gives laid
    /// over it. `None` is the base look, and `None` back means no variant has that id.
    pub fn appearance_for(&self, variant: Option<&str>) -> Option<Appearance> {
        let Some(id) = variant else {
            return Some(self.appearance.clone());
        };
        let overlay = &self.variant(id)?.appearance;
        let mut merged = match serde_json::to_value(&self.appearance) {
            Ok(Value::Object(map)) => map,
            _ => serde_json::Map::new(),
        };
        if let Ok(Value::Object(fields)) = serde_json::to_value(overlay) {
            merged.extend(fields);
        }
        serde_json::from_value(Value::Object(merged)).ok()
    }

    /// Every value this finding holds, by path (the module doc's table), in the order the file
    /// holds them, which is the order a refusal names the first unsourced one in.
    pub fn value_paths(&self) -> Vec<String> {
        let mut paths = Vec::new();
        club_paths("clubs", &self.clubs, &mut paths);
        if let Some(bag) = &self.bag {
            field_paths("bag", bag, &mut paths);
        }
        if let Some(ball) = &self.ball {
            field_paths("ball", ball, &mut paths);
        }
        field_paths("appearance", &self.appearance, &mut paths);
        for variant in &self.variants {
            let at = format!("variants.{}", variant.id);
            paths.push(at.clone());
            club_paths(&format!("{at}.clubs"), &variant.clubs, &mut paths);
            field_paths(&format!("{at}.appearance"), &variant.appearance, &mut paths);
        }
        paths
    }

    /// The sources that support the value at `path` (the module doc's table), in the finding's
    /// order, each listing it exactly or through a slot's `*`. Empty for a path no source lists,
    /// which in a finding that passes its check is a path that names no value. [M45 P25]
    ///
    /// What the club view's left drawer cites beside each value, so a value is shown with the
    /// pages that said it by the one rule the check holds them to.
    pub fn sources_for(&self, path: &str) -> Vec<&Source> {
        self.sources
            .iter()
            .filter(|source| source.fields.iter().any(|listed| covers(listed, path)))
            .collect()
    }

    fn check_identity(&self) -> Result<(), ContractError> {
        for (name, value) in [("make", &self.make), ("model", &self.model)] {
            if gear_slug(value).is_empty() {
                return Err(ContractError {
                    field: format!("Finding.{name}"),
                    problem: format!("{value:?} has no letter or digit to name the {name} by"),
                });
            }
        }
        let id = finding_id(self.kind, &self.make, &self.model, self.model_year);
        if self.finding_id != id {
            return Err(ContractError {
                field: "Finding.finding_id".to_string(),
                problem: format!(
                    "{:?} is not the slug of its kind, make, model and year (expected {id:?})",
                    self.finding_id
                ),
            });
        }
        let raw = format!("raw/{id}");
        if self.raw_dir != raw {
            return Err(ContractError {
                field: "Finding.raw_dir".to_string(),
                problem: format!("{:?} is not {raw:?}", self.raw_dir),
            });
        }
        Ok(())
    }

    /// `kind` matches which of `clubs`, `bag` and `ball` is filled, and every appearance field is
    /// the kind's.
    fn check_kind(&self) -> Result<(), ContractError> {
        let has_clubs = !self.clubs.is_empty() || self.variants.iter().any(|v| !v.clubs.is_empty());
        let filled = [
            (GearKind::ClubSet, "clubs", has_clubs),
            (GearKind::Bag, "bag", self.bag.is_some()),
            (GearKind::Ball, "ball", self.ball.is_some()),
        ];
        for (kind, field, is_filled) in filled {
            if is_filled != (kind == self.kind) {
                let problem = if is_filled {
                    format!("a {} finding holds no {field}", self.kind)
                } else {
                    format!("a {kind} finding holds its {field}")
                };
                return Err(ContractError {
                    field: format!("Finding.{field}"),
                    problem,
                });
            }
        }
        let looks = std::iter::once(("Finding.appearance".to_string(), &self.appearance)).chain(
            self.variants.iter().map(|variant| {
                (
                    format!("Finding.variants[{}].appearance", variant.id),
                    &variant.appearance,
                )
            }),
        );
        for (field, appearance) in looks {
            if let Some(key) = appearance.misplaced_for(self.kind) {
                return Err(ContractError {
                    field,
                    problem: format!("{key} is not a {} finding's", self.kind),
                });
            }
        }
        Ok(())
    }

    /// Each spec is the finding's model, and no slot appears twice in the base set or in one
    /// variant. A variant naming a base slot replaces it, which is not a repeat.
    fn check_clubs(&self) -> Result<(), ContractError> {
        let lists = std::iter::once(("Finding.clubs".to_string(), &self.clubs)).chain(
            self.variants.iter().map(|variant| {
                (
                    format!("Finding.variants[{}].clubs", variant.id),
                    &variant.clubs,
                )
            }),
        );
        for (field, specs) in lists {
            each(&field, specs)?;
            let mut seen = BTreeSet::new();
            for spec in specs {
                if !seen.insert(spec.club) {
                    return Err(ContractError {
                        field,
                        problem: format!("{} appears twice", spec.club),
                    });
                }
                if spec.make != self.make
                    || spec.model != self.model
                    || spec.model_year != self.model_year
                {
                    return Err(ContractError {
                        field: format!("{field}[{}]", spec.club),
                        problem: format!(
                            "names {:?} {:?} {:?}, not the finding's {:?} {:?} {:?}",
                            spec.make,
                            spec.model,
                            spec.model_year,
                            self.make,
                            self.model,
                            self.model_year
                        ),
                    });
                }
            }
        }
        Ok(())
    }

    fn check_variants(&self) -> Result<(), ContractError> {
        each("Finding.variants", &self.variants)?;
        let mut seen = BTreeSet::new();
        for variant in &self.variants {
            if !seen.insert(variant.id.as_str()) {
                return Err(ContractError {
                    field: "Finding.variants".to_string(),
                    problem: format!("{:?} appears twice", variant.id),
                });
            }
        }
        Ok(())
    }

    /// Every value has a source, every path a source lists names a value, and a web method's
    /// sources are pages.
    fn check_sources(&self) -> Result<(), ContractError> {
        let values = self.value_paths();
        if values.is_empty() {
            return Err(ContractError {
                field: "Finding".to_string(),
                problem: "holds no value, so it is a note and not a finding (ADR-026 §6)"
                    .to_string(),
            });
        }
        each("Finding.sources", &self.sources)?;
        for (i, source) in self.sources.iter().enumerate() {
            if self.method.kind.reads_the_web() && source.url.is_none() {
                return Err(ContractError {
                    field: format!("Finding.sources[{i}].url"),
                    problem: format!(
                        "an {} finding cites pages, and this source has no url",
                        self.method.kind.as_str()
                    ),
                });
            }
            for listed in &source.fields {
                if !wildcard_is_a_slot(listed) {
                    return Err(ContractError {
                        field: format!("Finding.sources[{i}].fields"),
                        problem: format!("{listed:?}: `*` stands only for a slot, after `clubs.`"),
                    });
                }
                if !values.iter().any(|value| covers(listed, value)) {
                    return Err(ContractError {
                        field: format!("Finding.sources[{i}].fields"),
                        problem: format!("{listed:?} names no value this finding holds"),
                    });
                }
            }
        }
        let listed: Vec<&String> = self.sources.iter().flat_map(|s| &s.fields).collect();
        match values
            .iter()
            .find(|value| !listed.iter().any(|path| covers(path, value)))
        {
            Some(unsourced) => Err(ContractError {
                field: "Finding.sources".to_string(),
                problem: format!("no source supports {unsourced:?}"),
            }),
            None => Ok(()),
        }
    }
}

/// The rules in the order a reader would fix them: what the finding is, what kind, its clubs, its
/// variants, its other specs, then whether every value has a source.
impl Validate for Finding {
    fn validate(&self) -> Result<(), ContractError> {
        self.check_identity()?;
        nested("Finding.method", Some(&self.method))?;
        self.check_kind()?;
        self.check_clubs()?;
        self.check_variants()?;
        nested("Finding.bag", self.bag.as_ref())?;
        nested("Finding.ball", self.ball.as_ref())?;
        self.check_sources()
    }
}

/// A bag entry's name in the gear file: its slot and the instant it was declared (the module doc's
/// *The player's gear*). Never written as one value: [`SlotLink`] and [`Scan`] each hold the two
/// fields flat, as `BagEntry` does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntryKey {
    pub club: ClubId,
    pub recorded_at: Timestamp,
}

impl fmt::Display for EntryKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the {} declared at {}", self.club, self.recorded_at)
    }
}

/// The bag the golfer carries (D1): a bag finding and its colourway.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct BagChoice {
    pub finding_id: String,
    /// A [`Variant::id`] of that finding, the colourway, or `None` for the finding's base look.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    pub chosen_at: Timestamp,
}

crate::validated!(BagChoice);

impl Validate for BagChoice {
    fn validate(&self) -> Result<(), ContractError> {
        finding_of("BagChoice.finding_id", &self.finding_id, GearKind::Bag)?;
        variant_slug("BagChoice.variant", self.variant.as_deref())
    }
}

/// One ball played over `[from, to)` (D13), `to` `None` while it is the ball in play.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct BallStint {
    pub finding_id: String,
    /// A [`Variant::id`] of that finding, the ball's colour, or `None` for the base.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    pub from: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Timestamp>,
}

crate::validated!(BallStint);

/// A stint ending at the instant it began is kept: it is a choice the golfer made and replaced, and
/// its window credits no shot. One ending before it began is a clock gone wrong, not history.
impl Validate for BallStint {
    fn validate(&self) -> Result<(), ContractError> {
        finding_of("BallStint.finding_id", &self.finding_id, GearKind::Ball)?;
        variant_slug("BallStint.variant", self.variant.as_deref())?;
        match self.to {
            Some(to) if to < self.from => Err(ContractError {
                field: "BallStint.to".to_string(),
                problem: format!("{to} is before the stint began, at {}", self.from),
            }),
            _ => Ok(()),
        }
    }
}

/// Which finding, and which of its variants, one bag entry was chosen from (C7: the entry holds the
/// spec, and this holds where it came from and everything the spec has no field for).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct SlotLink {
    pub club: ClubId,
    /// The entry's `BagEntry.recorded_at`, which with `club` names it.
    pub recorded_at: Timestamp,
    pub finding_id: String,
    /// A [`Variant::id`] of that finding, a loft or a loft spec, or `None` for the base set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// The `recorded_at` of this slot's earlier entry that this one is the same physical club as,
    /// when the golfer said so (the module doc's *one physical club can be two entries*), or `None`
    /// for a club of its own. [M45 P21]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continues: Option<Timestamp>,
}

crate::validated!(SlotLink);

impl SlotLink {
    pub fn key(&self) -> EntryKey {
        EntryKey {
            club: self.club,
            recorded_at: self.recorded_at,
        }
    }
}

/// An entry continues one declared before it: a link to itself or to a later entry is a mixed-up
/// file, and refusing it is what keeps a chain of links from closing into a loop.
impl Validate for SlotLink {
    fn validate(&self) -> Result<(), ContractError> {
        finding_of("SlotLink.finding_id", &self.finding_id, GearKind::ClubSet)?;
        variant_slug("SlotLink.variant", self.variant.as_deref())?;
        match self.continues {
            Some(earlier) if earlier >= self.recorded_at => Err(ContractError {
                field: "SlotLink.continues".to_string(),
                problem: format!(
                    "{earlier} is not before this entry was declared, at {}: an entry continues \
                     one declared before it",
                    self.recorded_at
                ),
            }),
            _ => Ok(()),
        }
    }
}

/// How far a fit's rotation may be from a unit quaternion and still be one. Swift writes an `f32`
/// `simd_quatf`, whose normalized length is off by about 1e-7, so this admits every rotation Swift
/// makes and refuses what is not a rotation at all: zeros, or three Euler angles and a stray `1.0`.
/// Ours (M45 P3), and revised only if a fit Swift saved is refused.
pub const UNIT_QUATERNION_TOLERANCE: f64 = 1e-3;

/// Where a scanned head sits on the drawn shaft (C15): the transform Swift's automatic fit set and
/// the golfer's nudges moved, saved whole so the head is drawn the same way every time.
///
/// RealityKit's and SceneKit's own parts, a uniform scale, a rotation as a quaternion and a
/// translation, so Swift applies it as it stands. The golfer's "three rotations and a slide" are
/// Swift's controls and are composed into it, never stored apart: three Euler angles would need an
/// order agreed on both sides of the wire, and a quaternion needs none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct Fit {
    /// From the scan's units to the drawn head's: first set so the scan's heel-to-toe length is the
    /// drawn head's (Rust's number, C15).
    pub scale: f64,
    /// A unit quaternion, `[x, y, z, w]` as `simd_quatf` holds it.
    pub rotation: [f64; 4],
    /// Millimetres, in the drawn head's face frame (C10).
    pub translation_mm: [f64; 3],
}

crate::validated!(Fit);

/// Every number finite, the scale positive, and the rotation a rotation. `serde_json` carries no
/// infinity or NaN, so a non-finite number reaches here only assembled in code, from the facade.
impl Validate for Fit {
    fn validate(&self) -> Result<(), ContractError> {
        let numbers = std::iter::once(("scale", self.scale))
            .chain(self.rotation.iter().map(|v| ("rotation", *v)))
            .chain(self.translation_mm.iter().map(|v| ("translation_mm", *v)));
        for (name, value) in numbers {
            if !value.is_finite() {
                return Err(ContractError {
                    field: format!("Fit.{name}"),
                    problem: format!("{value} is not a finite number"),
                });
            }
        }
        gt("Fit.scale", self.scale, 0.0)?;
        let length = self.rotation.iter().map(|v| v * v).sum::<f64>().sqrt();
        if (length - 1.0).abs() > UNIT_QUATERNION_TOLERANCE {
            return Err(ContractError {
                field: "Fit.rotation".to_string(),
                problem: format!(
                    "{:?} has length {length}, and a rotation is a unit quaternion",
                    self.rotation
                ),
            });
        }
        Ok(())
    }
}

/// One scan of one bag entry's head (D3, C14): its model, the images it was built from, and how it
/// is fitted onto the drawn shaft.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct Scan {
    pub scan_id: String,
    pub club: ClubId,
    /// The entry's `BagEntry.recorded_at`, which with `club` names it.
    pub recorded_at: Timestamp,
    /// The model, relative to the data root: always [`Scan::usdz_path`] of the id (C14).
    pub usdz: String,
    /// Every capture image, relative to the data root: always [`Scan::images_path`] of the id for a
    /// scan captured on the phone, and `None` for a USDZ imported through the document picker,
    /// which arrived with no images (C14).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images_dir: Option<String>,
    /// When it was captured, or imported.
    pub captured_at: Timestamp,
    /// `None` until Swift's automatic fit has run (C15).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit: Option<Fit>,
}

crate::validated!(Scan);

impl Scan {
    /// Where a scan's model is kept under the data root (C14).
    pub fn usdz_path(scan_id: &str) -> String {
        format!("gear/scans/{scan_id}.usdz")
    }

    /// Where a scan's capture images are kept under the data root (C14), beside the drill originals
    /// in `.app/`, which the export carries the same way (C17).
    pub fn images_path(scan_id: &str) -> String {
        format!(".app/scans/{scan_id}/images")
    }

    pub fn key(&self) -> EntryKey {
        EntryKey {
            club: self.club,
            recorded_at: self.recorded_at,
        }
    }
}

/// The paths are derived from the id, as a finding's `raw_dir` is, so a gear file cannot point a
/// scan at a file outside its own folders.
impl Validate for Scan {
    fn validate(&self) -> Result<(), ContractError> {
        slug("Scan.scan_id", &self.scan_id)?;
        let usdz = Scan::usdz_path(&self.scan_id);
        if self.usdz != usdz {
            return Err(ContractError {
                field: "Scan.usdz".to_string(),
                problem: format!("{:?} is not {usdz:?}", self.usdz),
            });
        }
        if let Some(dir) = &self.images_dir {
            let images = Scan::images_path(&self.scan_id);
            if *dir != images {
                return Err(ContractError {
                    field: "Scan.images_dir".to_string(),
                    problem: format!("{dir:?} is not {images:?}"),
                });
            }
        }
        nested("Scan.fit", self.fit.as_ref())
    }
}

/// `PlayerGear.handedness` when a file does not name one: right, so a gear file written before
/// the field still parses, and a player who has not chosen is drawn right-handed (M45 P45b).
fn right_handed() -> Handedness {
    Handedness::Right
}

fn is_right_handed(hand: &Handedness) -> bool {
    *hand == Handedness::Right
}

/// One golfer's gear file, `golfers/<player>.gear.json` (ADR-039 clause 4). The module doc says
/// what it holds and why.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct PlayerGear {
    /// The golfer's `player_id`, which names the file.
    pub player_id: String,
    /// Which hand this player plays. The clubs are drawn for that hand, the same finding mirrored
    /// rather than a second one (M45 P45b): handedness is the player's, not the club's. Absent on
    /// a file written before the field, which reads as right.
    #[serde(default = "right_handed", skip_serializing_if = "is_right_handed")]
    pub handedness: Handedness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bag: Option<BagChoice>,
    /// Oldest first, none overlapping, only the last open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub balls: Vec<BallStint>,
    /// At most one per entry. An entry with none was declared by hand and not chosen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slots: Vec<SlotLink>,
    /// Every scan ever made or imported, kept when it is not drawn (C15).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scans: Vec<Scan>,
    /// The scans drawn in place of their entry's head, by id: fitted, and at most one per entry.
    /// Ids rather than a flag on each scan or a map by entry, so "use the drawn head" removes one id
    /// and touches no scan, and no second copy of an entry's name can disagree with the scan's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub active_scans: Vec<String>,
    /// When the store last wrote the file, as `Bag.updated_at` is, and the instant an import
    /// compares two copies by (P23).
    pub updated_at: Timestamp,
}

crate::validated!(PlayerGear);

impl PlayerGear {
    /// A golfer's gear before anything is chosen.
    pub fn new(player_id: &str, now: Timestamp) -> PlayerGear {
        PlayerGear {
            player_id: player_id.to_string(),
            handedness: Handedness::Right,
            bag: None,
            balls: Vec::new(),
            slots: Vec::new(),
            scans: Vec::new(),
            active_scans: Vec::new(),
            updated_at: now,
        }
    }

    /// The ball in play: the open stint, which can only be the last.
    pub fn ball_in_play(&self) -> Option<&BallStint> {
        self.balls.last().filter(|stint| stint.to.is_none())
    }

    /// Which finding an entry was chosen from, if it was chosen.
    pub fn link_for(&self, key: EntryKey) -> Option<&SlotLink> {
        self.slots.iter().find(|link| link.key() == key)
    }

    /// The scan drawn in place of an entry's head, if one is.
    pub fn active_scan_for(&self, key: EntryKey) -> Option<&Scan> {
        self.active_scans
            .iter()
            .filter_map(|id| self.scans.iter().find(|scan| scan.scan_id == *id))
            .find(|scan| scan.key() == key)
    }

    fn check_balls(&self) -> Result<(), ContractError> {
        each("PlayerGear.balls", &self.balls)?;
        for (i, pair) in self.balls.windows(2).enumerate() {
            let (earlier, later) = (&pair[0], &pair[1]);
            let (a, b) = (i, i + 1);
            let problem = if later.from < earlier.from {
                format!(
                    "balls[{b}] began at {}, before balls[{a}] did, at {}: the timeline is \
                     oldest first",
                    later.from, earlier.from
                )
            } else {
                match earlier.to {
                    None => format!(
                        "balls[{a}] is still open and balls[{b}] began after it: only the last \
                         ball is in play"
                    ),
                    Some(to) if later.from < to => format!(
                        "balls[{a}] and balls[{b}] overlap: balls[{b}] began at {}, before \
                         balls[{a}] ended at {to}, so a shot between would be both balls'",
                        later.from
                    ),
                    Some(_) => continue,
                }
            };
            return Err(ContractError {
                field: "PlayerGear.balls".to_string(),
                problem,
            });
        }
        Ok(())
    }

    fn check_slots(&self) -> Result<(), ContractError> {
        each("PlayerGear.slots", &self.slots)?;
        let mut seen = BTreeSet::new();
        for link in &self.slots {
            if !seen.insert(link.key()) {
                return Err(ContractError {
                    field: "PlayerGear.slots".to_string(),
                    problem: format!(
                        "{} is linked twice, and an entry is chosen once",
                        link.key()
                    ),
                });
            }
        }
        Ok(())
    }

    fn check_scans(&self) -> Result<(), ContractError> {
        each("PlayerGear.scans", &self.scans)?;
        let mut ids = BTreeSet::new();
        for scan in &self.scans {
            if !ids.insert(scan.scan_id.as_str()) {
                return Err(ContractError {
                    field: "PlayerGear.scans".to_string(),
                    problem: format!("{:?} appears twice", scan.scan_id),
                });
            }
        }
        let mut drawn = BTreeSet::new();
        for id in &self.active_scans {
            let field = "PlayerGear.active_scans".to_string();
            let Some(scan) = self.scans.iter().find(|scan| scan.scan_id == *id) else {
                return Err(ContractError {
                    field,
                    problem: format!("{id:?} names no scan this file holds"),
                });
            };
            if scan.fit.is_none() {
                return Err(ContractError {
                    field,
                    problem: format!(
                        "{id:?} has no fit, and only a fitted scan replaces the drawn head (C15)"
                    ),
                });
            }
            if !drawn.insert(scan.key()) {
                return Err(ContractError {
                    field,
                    problem: format!(
                        "{} has two heads drawn: {id:?} and another, and is drawn with one",
                        scan.key()
                    ),
                });
            }
        }
        Ok(())
    }
}

/// The player first, then the file in its order: the bag, the balls, the links, the scans.
impl Validate for PlayerGear {
    fn validate(&self) -> Result<(), ContractError> {
        check_player_id("PlayerGear", &self.player_id)?;
        nested("PlayerGear.bag", self.bag.as_ref())?;
        self.check_balls()?;
        self.check_slots()?;
        self.check_scans()
    }
}

/// What a golfer asked the lab to find (D6), and the finding that answered it. The module doc's *A
/// request* says how it travels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct GearRequest {
    /// Minted by the request store (P4), and the file's name.
    pub request_id: String,
    pub player_id: String,
    pub kind: GearKind,
    /// The golfer's words, as typed: what the lab searches for, not a value it found.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub make: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_year: Option<i64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// A photo of the thing, by file name beside the request: `<request_id>.<extension>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    pub requested_at: Timestamp,
    /// The finding the lab answered with, of the request's kind. `None` while it is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered_by: Option<String>,
}

crate::validated!(GearRequest);

impl GearRequest {
    fn check_photo(&self) -> Result<(), ContractError> {
        let Some(photo) = &self.photo else {
            return Ok(());
        };
        let extension = photo
            .strip_prefix(self.request_id.as_str())
            .and_then(|rest| rest.strip_prefix('.'))
            .unwrap_or("");
        if extension.is_empty() || !extension.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(ContractError {
                field: "GearRequest.photo".to_string(),
                problem: format!(
                    "{photo:?} is not the request's own name and an extension, {:?}",
                    format!("{}.jpg", self.request_id)
                ),
            });
        }
        Ok(())
    }
}

/// The ids first, then that it asks for something, then its photo and its answer.
impl Validate for GearRequest {
    fn validate(&self) -> Result<(), ContractError> {
        slug("GearRequest.request_id", &self.request_id)?;
        check_player_id("GearRequest", &self.player_id)?;
        let says_something = [&self.make, &self.model]
            .iter()
            .any(|text| !gear_slug(text).is_empty())
            || !self.notes.trim().is_empty()
            || self.photo.is_some();
        if !says_something {
            return Err(ContractError {
                field: "GearRequest".to_string(),
                problem: "names no make, model, words or photo, so it asks the lab for nothing"
                    .to_string(),
            });
        }
        self.check_photo()?;
        match &self.answered_by {
            Some(id) => finding_of("GearRequest.answered_by", id, self.kind),
            None => Ok(()),
        }
    }
}

/// Lowercase ASCII letters and digits, every run of anything else one hyphen, none at either end.
/// The module doc says why ASCII and what that costs.
pub fn gear_slug(text: &str) -> String {
    let mut slug = String::with_capacity(text.len());
    let mut separated = true;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            separated = false;
        } else if !separated {
            slug.push('-');
            separated = true;
        }
    }
    if slug.ends_with('-') {
        slug.pop();
    }
    slug
}

/// A finding's id: the slug of its kind, make, model and year, the year left out when nobody
/// established it. `club-set-titleist-t150-2023`, `ball-titleist-pro-v1-2025`.
pub fn finding_id(kind: GearKind, make: &str, model: &str, model_year: Option<i64>) -> String {
    let year = model_year.map(|year| year.to_string()).unwrap_or_default();
    gear_slug(&format!("{} {make} {model} {year}", kind.as_str()))
}

/// An id the gear file or a request holds is [`gear_slug`]'s fixed point: nothing it would change,
/// and not empty.
fn slug(field: &str, id: &str) -> Result<(), ContractError> {
    if !id.is_empty() && gear_slug(id) == id {
        return Ok(());
    }
    Err(ContractError {
        field: field.to_string(),
        problem: format!(
            "{id:?} is not a slug (lowercase ASCII letters and digits, single hyphens, expected \
             {:?})",
            gear_slug(id)
        ),
    })
}

/// A finding's id, as the gear file or a request names one, and of the kind its place holds.
fn finding_of(field: &str, id: &str, kind: GearKind) -> Result<(), ContractError> {
    slug(field, id)?;
    if id.starts_with(kind.id_prefix()) {
        return Ok(());
    }
    Err(ContractError {
        field: field.to_string(),
        problem: format!(
            "{id:?} is not a {kind} finding's id, which begins {:?}",
            kind.id_prefix()
        ),
    })
}

/// A variant is named by its [`Variant::id`], which is a slug, or not at all.
fn variant_slug(field: &str, variant: Option<&str>) -> Result<(), ContractError> {
    match variant {
        Some(id) => slug(field, id),
        None => Ok(()),
    }
}

/// Does the listed path `listed` support the value at `value`? Equal, or equal but for a `*` in a
/// slot's place.
fn covers(listed: &str, value: &str) -> bool {
    let listed: Vec<&str> = listed.split('.').collect();
    let value: Vec<&str> = value.split('.').collect();
    listed.len() == value.len()
        && listed
            .iter()
            .zip(&value)
            .enumerate()
            .all(|(i, (l, v))| l == v || (*l == "*" && i > 0 && listed[i - 1] == "clubs"))
}

/// A `*` anywhere but right after `clubs.` is refused rather than read as matching nothing, so the
/// refusal says what is wrong.
fn wildcard_is_a_slot(path: &str) -> bool {
    let parts: Vec<&str> = path.split('.').collect();
    parts
        .iter()
        .enumerate()
        .all(|(i, part)| *part != "*" || (i > 0 && parts[i - 1] == "clubs"))
}

/// The paths of a list of specs: each slot, then each of its non-blank fields but its identity.
fn club_paths(at: &str, specs: &[ClubSpec], out: &mut Vec<String>) {
    const IDENTITY: [&str; 4] = ["club", "make", "model", "model_year"];
    for spec in specs {
        let slot = format!("{at}.{}", spec.club);
        out.push(slot.clone());
        for (key, value) in ordered_entries(spec) {
            if !IDENTITY.contains(&key.as_str()) && !is_blank(&value) {
                out.push(format!("{slot}.{key}"));
            }
        }
    }
}

/// The paths of a shape that writes only what it holds.
fn field_paths<T: Serialize>(at: &str, shape: &T, out: &mut Vec<String>) {
    for (key, value) in ordered_entries(shape) {
        if !is_blank(&value) {
            out.push(format!("{at}.{key}"));
        }
    }
}

/// `ClubSpec`'s blank: `None` is `null` and an unknown string is `""` (its module doc).
fn is_blank(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.is_empty(),
        _ => false,
    }
}

/// `Field(gt=0)` and finite. `gt` refuses NaN, and this refuses an infinity, which `serde_json`
/// cannot carry, so one arriving here was assembled in code.
fn positive(field: &str, value: Option<f64>) -> Result<(), ContractError> {
    gt(field, value, 0.0)?;
    match value {
        Some(v) if !v.is_finite() => Err(ContractError {
            field: field.to_string(),
            problem: format!("{v} is not a finite number"),
        }),
        _ => Ok(()),
    }
}

/// A shape's serialized keys and values **in the order its `Serialize` wrote them**.
///
/// `serde_json::Value`'s map sorts its keys unless the `preserve_order` feature is on, and nothing in
/// this workspace turns it on. Reading the written text back through a visitor that keeps the order
/// gives declaration order without the feature, so a finding's specs read `club, make, model, …,
/// loft_deg, lie_deg` as a maker's table does, and a refusal names the first unsourced field in that
/// order, whatever some other crate's features are.
fn ordered_entries<T: Serialize>(shape: &T) -> Vec<(String, Value)> {
    struct Entries(Vec<(String, Value)>);

    impl<'de> Deserialize<'de> for Entries {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct InOrder;
            impl<'de> Visitor<'de> for InOrder {
                type Value = Entries;

                fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str("an object")
                }

                fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Entries, A::Error> {
                    let mut entries = Vec::new();
                    while let Some(entry) = map.next_entry::<String, Value>()? {
                        entries.push(entry);
                    }
                    Ok(Entries(entries))
                }
            }
            deserializer.deserialize_map(InOrder)
        }
    }

    serde_json::to_string(shape)
        .ok()
        .and_then(|text| serde_json::from_str::<Entries>(&text).ok())
        .map(|entries| entries.0)
        .unwrap_or_default()
}

/// A finding's specs on the wire: each without its blanks, and a key `ClubSpec` does not have
/// refused (the module doc's *The wire*).
mod compact_specs {
    use super::*;

    struct Compact(Vec<(String, Value)>);

    impl Serialize for Compact {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            let mut map = serializer.serialize_map(Some(self.0.len()))?;
            for (key, value) in &self.0 {
                map.serialize_entry(key, value)?;
            }
            map.end()
        }
    }

    pub fn serialize<S: Serializer>(specs: &[ClubSpec], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(specs.iter().map(|spec| {
            Compact(
                ordered_entries(spec)
                    .into_iter()
                    .filter(|(_, value)| !is_blank(value))
                    .collect(),
            )
        }))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<ClubSpec>, D::Error> {
        let known: Vec<String> = ordered_entries(&ClubSpec::blank(ClubId::Driver))
            .into_iter()
            .map(|(key, _)| key)
            .collect();
        let values = Vec::<Value>::deserialize(deserializer)?;
        values
            .into_iter()
            .enumerate()
            .map(|(i, value)| {
                if let Value::Object(map) = &value {
                    if let Some(key) = map.keys().find(|key| !known.contains(key)) {
                        return Err(de::Error::custom(format!(
                            "clubs[{i}]: {key:?} is not a ClubSpec field"
                        )));
                    }
                }
                serde_json::from_value(value).map_err(de::Error::custom)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_appearance_field() -> Appearance {
        let colour = || Colour::parse("#112233").unwrap();
        Appearance {
            head_shape: Some(HeadShape::Blade),
            finish: Some(Finish::Chrome),
            head_colours: vec![colour()],
            badge_text: "T".into(),
            ferrule_colour: Some(colour()),
            shaft_colour: Some(colour()),
            grip_colours: vec![colour()],
            panel_colours: vec![colour()],
            cover_colour: Some(colour()),
            print_text: "P".into(),
            print_colours: vec![colour()],
        }
    }

    /// A field added to `Appearance` and not to the table would be on no kind, so every finding
    /// holding it would be refused. This fails first, naming it.
    #[test]
    fn every_appearance_field_belongs_to_one_kind() {
        let written: Vec<String> = ordered_entries(&every_appearance_field())
            .into_iter()
            .map(|(key, _)| key)
            .collect();
        let placed: Vec<String> = APPEARANCE_FIELDS
            .iter()
            .map(|(key, _)| key.to_string())
            .collect();
        assert_eq!(written, placed);
    }

    #[test]
    fn ordered_entries_keep_declaration_order_not_the_alphabet() {
        let keys: Vec<String> = ordered_entries(&ClubSpec::blank(ClubId::SevenIron))
            .into_iter()
            .map(|(key, _)| key)
            .collect();
        assert_eq!(
            &keys[..5],
            ["club", "make", "model", "model_year", "head_type"]
        );
        assert_eq!(keys.len(), 28);
    }

    #[test]
    fn a_wildcard_covers_a_slot_and_nothing_else() {
        assert!(covers("clubs.*.loft_deg", "clubs.7i.loft_deg"));
        assert!(covers("clubs.*", "clubs.7i"));
        assert!(covers(
            "variants.power.clubs.*.loft_deg",
            "variants.power.clubs.7i.loft_deg"
        ));
        assert!(!covers("clubs.*", "clubs.7i.loft_deg"));
        assert!(!covers("bag.*", "bag.dividers"));
        assert!(!wildcard_is_a_slot("bag.*"));
        assert!(!wildcard_is_a_slot("*.7i"));
        assert!(wildcard_is_a_slot("variants.power.clubs.*.lie_deg"));
    }

    #[test]
    fn a_refusal_spells_the_method_as_the_wire_does() {
        for kind in [
            MethodKind::Api,
            MethodKind::Agent,
            MethodKind::Typed,
            MethodKind::Catalogue,
        ] {
            assert_eq!(
                serde_json::to_value(kind).unwrap(),
                Value::from(kind.as_str())
            );
        }
    }
}
