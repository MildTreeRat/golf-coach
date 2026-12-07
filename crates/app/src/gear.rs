//! How the gear picker's answers are filled, and how a choice is written. [M45 P22]
//!
//! Outside `api` because the codegen binds what is `pub` there (rule 7). It adds no store and no
//! rule of its own: the database is `storage::findings`', each write is `BagStore`'s or
//! `GearStore`'s, and what this holds is the wording, the search and the order the writes go in.
//!
//! # Which database
//!
//! The copy built into the app is `crates/app/gear_db.json`, the file `tests/gear_bundle.rs` pins to
//! be what `golf-lab gear-bundle` makes of `gear/`, read by `include_str!` so the two are one file.
//! The copy pushed from the lab (`golf-lab gear-push`, the plan's C16) is
//! `storage::findings::PUSHED_FILE` under the data root, and `storage::findings::newer` chooses
//! between them, so a push is read on the next call with nothing to restart.
//!
//! **The copy chosen is kept, beside the pushed file's bytes** [M45 P35]. P22 parsed both copies on
//! every call and measured a search at 6 ms in release and 31 ms in debug with the bundle at 134 KB
//! and 15 findings, nearly all of it reading the findings through the contract (the JSON alone is
//! 0.2 ms of the 6). P35 measured the sweep's size, 690 findings in a 6 MB pushed copy, at 17 ms in
//! release and 125 ms in debug, and every gear screen's call reads the database. So [`database`]
//! reads the pushed file's bytes, which costs next to nothing beside that, and answers the copy it
//! chose last time when they are the bytes it chose from: 0.2 ms and 1.2 ms a search with the 15.
//! **Not its length and modified time**, which P22 proposed: a modified time is as coarse as the
//! file system's clock (a few milliseconds on Linux, more on Windows), and two pushes of one length
//! inside one tick would keep the first. `tests/gear_choose.rs`'s C6 pin writes two copies of one
//! length in a row, which is that case. The bundled copy is part of the build, so only the pushed
//! file can change under it. One root is kept, the phone's one data root; another root is read
//! afresh and kept in its place, which is what the tests' many scratch roots do.
//!
//! # A club chosen is two writes, in one order
//!
//! `BagStore::set_entry` first, then `GearStore::link_slot` with the `recorded_at` the bag answered,
//! which is not `now` when the store reads the choice as the club already there (the plan's P3
//! finding 5). Everything the gear store would refuse but the bag's entry (the finding's kind, the
//! variant, the slot) is checked here before the bag is touched, and so is the gear file reading,
//! so a refused choice writes neither file. The pair is held under `crate::record::one_writer()`,
//! which the export walks under, so an export never carries a bag whose new entry the gear file
//! has not linked yet.
//!
//! # The question a retirement asks
//!
//! A choice that retired the entry in its slot (the bag's shelf for that slot grew) asks whether the
//! new club is the same physical club (the user's decision of 2026-11-24). One that `same_club_as`
//! read as the club already there asks nothing, since nothing retired and there is nothing to join,
//! and nor does one declared at the very instant the earlier was, which `analysis::gear` already
//! counts as one club. The question names the earlier entry by its finding where it had one, and
//! by its loft where it was typed, so the golfer can tell which club is meant.
//!
//! # A request, and what answers it [M45 P23]
//!
//! A request is `storage::request_store`'s, kept under the data root's `REQUESTS_DIR` with a copy of
//! its photo, under `one_writer()` so an export never walks a photo half-copied. **The phone learns
//! that a request was answered only from the database it reads**, since a push carries the bundle and
//! nothing else (C16). So [`requests_of`] says what that database holds for each request: the finding
//! a request names as its answer, where a request read here names one (none does yet: the lab
//! answers its own copy), else the finding of the id as asked, `contracts::gear::finding_id` of the
//! golfer's kind, maker, model and year, and for a request with no year every dated finding of that
//! id. That is the lab's `golf_lab::gear::already_found` rule over the database rather than a tree,
//! save that the lab takes the earliest dated file and the phone names them all, since which year
//! the golfer owns is theirs to say. **Each is a finding of the model the golfer named, not a guess
//! at what they meant**, so a request that names no maker or model, a photo and words alone, waits
//! until something can say what answered it, and so does one whose words fold to another id
//! (`T-150` is not `T150`), which the search would find.
//!
//! The scans' two folders are named here, for the export now and P36's capture later:
//! [`SCANS_DIR`] below the data root, and [`SCAN_IMAGES_DIR`] below the app's own directory, each
//! held to the contract's paths by this module's tests.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use contracts::bag::{Bag, BagEntry};
use contracts::club::ClubId;
use contracts::club_spec::SpecProvenance;
use contracts::gear::{
    finding_id, gear_slug, BagType, EntryKey, Finding, GearKind as Kind, GearRequest, PlayerGear,
};
use contracts::Timestamp;
use storage::bag_store::BagStore;
use storage::findings::{newer, GearDatabase, Newer, Origin, PUSHED_FILE};
use storage::gear_store::GearStore;
use storage::request_store::{NewRequest, RequestStore, REQUESTS_DIR};

use crate::api::gear::{
    ChosenClub, ChosenView, GearAsk, GearChoices, GearDatabaseView, GearFindingView, GearHit,
    GearKind, GearRequestView, GearVariantView, SameClubQuestion,
};
use crate::history::clock_of;
use crate::record::one_writer;
use crate::{club_id, parse_now, Dirs};

/// Where the scanned heads' models are kept below the data root, the folder of
/// `contracts::gear::Scan::usdz_path`, which the export walks by name (C17).
pub(crate) const SCANS_DIR: &str = "gear/scans";

/// Where each scan's capture images are kept below the app's own directory, the folder of
/// `contracts::gear::Scan::images_path`, which the export carries as it carries the drill
/// originals (C14, C17).
pub(crate) const SCAN_IMAGES_DIR: &str = "scans";

/// The database built into the app (the module doc's *Which database*).
const BUNDLED: &str = include_str!("../gear_db.json");

impl From<GearKind> for Kind {
    fn from(kind: GearKind) -> Kind {
        match kind {
            GearKind::ClubSet => Kind::ClubSet,
            GearKind::Bag => Kind::Bag,
            GearKind::Ball => Kind::Ball,
        }
    }
}

impl From<Kind> for GearKind {
    fn from(kind: Kind) -> GearKind {
        match kind {
            Kind::ClubSet => GearKind::ClubSet,
            Kind::Bag => GearKind::Bag,
            Kind::Ball => GearKind::Ball,
        }
    }
}

/// The copy [`database`] chose last, and what it chose from (the module doc's *Which database*).
struct Chosen {
    pushed: PathBuf,
    /// The pushed file's bytes when it was read, `None` when there was no file.
    bytes: Option<Vec<u8>>,
    newer: Arc<Newer>,
}

static CHOSEN: Mutex<Option<Chosen>> = Mutex::new(None);

/// The copy the phone reads under `root`, newer wins (C6), kept while the pushed file is unchanged.
pub(crate) fn database(root: &str) -> Result<Read, String> {
    database_kept_in(&CHOSEN, root)
}

/// [`database`] over the slot `kept`, so that a test can hold a slot no other test reads through.
///
/// The bytes are read before `newer` reads the file again, so a push landing between the two is
/// kept under the older bytes and read afresh on the next call, never kept as current when it is
/// not. A pushed file that cannot be read for any reason but its absence is not kept at all, and
/// `newer` says why it lost on every call, as it did before anything was kept.
fn database_kept_in(kept: &Mutex<Option<Chosen>>, root: &str) -> Result<Read, String> {
    let pushed = Path::new(root).join(PUSHED_FILE);
    let chose = || {
        newer(BUNDLED, &pushed)
            .map(Arc::new)
            .map_err(|refused| refused.to_string())
    };
    let bytes = match fs::read(&pushed) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(_) => return chose().map(Read),
    };
    let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(chosen) = kept.as_ref() {
        if chosen.pushed == pushed && chosen.bytes == bytes {
            return Ok(Read(Arc::clone(&chosen.newer)));
        }
    }
    let newer = chose()?;
    *kept = Some(Chosen {
        pushed,
        bytes,
        newer: Arc::clone(&newer),
    });
    Ok(Read(newer))
}

/// What [`database`] answers: the copy chosen, shared with the one kept, and read as the
/// [`GearDatabase`] itself by every caller but [`database_view`], which also says which copy it is.
pub(crate) struct Read(Arc<Newer>);

impl Deref for Read {
    type Target = GearDatabase;

    fn deref(&self) -> &GearDatabase {
        &self.0.database
    }
}

pub(crate) fn database_view(root: &str) -> Result<GearDatabaseView, String> {
    let read = database(root)?;
    let Newer {
        database,
        origin,
        passed_over,
    } = &*read.0;
    let pushed = *origin == Origin::Pushed;
    let whose = if pushed {
        "pushed from the lab"
    } else {
        "built into the app"
    };
    let count = database.findings.len();
    Ok(GearDatabaseView {
        revision: i64::try_from(database.revision).unwrap_or(i64::MAX),
        pushed,
        findings: i64::try_from(count).unwrap_or(i64::MAX),
        summary: format!(
            "Gear database revision {}, {}, {whose}",
            database.revision,
            counted(count, "finding", "findings")
        ),
        passed_over: passed_over.clone(),
    })
}

pub(crate) fn search(root: &str, kind: GearKind, query: &str) -> Result<Vec<GearHit>, String> {
    let database = database(root)?;
    let words = words_of(query);
    let kind = Kind::from(kind);
    let mut hits: Vec<&Finding> = database
        .findings
        .iter()
        .filter(|finding| finding.kind == kind && says_every(finding, &words))
        .collect();
    hits.sort_by(|a, b| {
        (gear_slug(&a.make), gear_slug(&a.model))
            .cmp(&(gear_slug(&b.make), gear_slug(&b.model)))
            .then_with(|| b.model_year.cmp(&a.model_year))
            .then_with(|| a.finding_id.cmp(&b.finding_id))
    });
    Ok(hits
        .into_iter()
        .map(|finding| GearHit {
            finding_id: finding.finding_id.clone(),
            kind: finding.kind.into(),
            title: title(finding),
            detail: detail(finding),
        })
        .collect())
}

/// A query's words, folded as a finding's id is (`gear_slug`, ASCII), so `T150`, `t150` and `t-150`
/// each find the T150.
fn words_of(text: &str) -> Vec<String> {
    gear_slug(text)
        .split('-')
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// Every word is part of a word the finding's make, model, year or a variant's name says. A word
/// holds no `-`, so it never matches across two of them.
fn says_every(finding: &Finding, words: &[String]) -> bool {
    let year = finding
        .model_year
        .map(|year| year.to_string())
        .unwrap_or_default();
    let mut said = vec![finding.make.as_str(), finding.model.as_str(), year.as_str()];
    said.extend(finding.variants.iter().map(|variant| variant.name.as_str()));
    let said = gear_slug(&said.join(" "));
    words.iter().all(|word| said.contains(word.as_str()))
}

pub(crate) fn title(finding: &Finding) -> String {
    match finding.model_year {
        Some(year) => format!("{} {} ({year})", finding.make, finding.model),
        None => format!("{} {}", finding.make, finding.model),
    }
}

fn detail(finding: &Finding) -> Option<String> {
    let mut parts = Vec::new();
    match finding.kind {
        Kind::ClubSet => {
            let clubs = clubs_sold(finding);
            if !clubs.is_empty() {
                let names: Vec<&str> = clubs.iter().map(|club| club.as_str()).collect();
                parts.push(format!(
                    "{}: {}",
                    counted(clubs.len(), "club", "clubs"),
                    names.join(", ")
                ));
            }
        }
        Kind::Bag => {
            if let Some(bag_type) = finding.bag.as_ref().and_then(|bag| bag.bag_type) {
                parts.push(bag_type_words(bag_type).to_string());
            }
        }
        Kind::Ball => {
            if let Some(ball) = &finding.ball {
                let mut build = Vec::new();
                if let Some(pieces) = ball.pieces {
                    build.push(format!("{pieces}-piece"));
                }
                if !ball.cover.is_empty() {
                    build.push(ball.cover.clone());
                }
                if !build.is_empty() {
                    parts.push(build.join(", "));
                }
            }
        }
    }
    let variants = finding.variants.len();
    if variants > 0 {
        let (one, many) = match finding.kind {
            Kind::ClubSet => ("variant", "variants"),
            Kind::Bag => ("colourway", "colourways"),
            Kind::Ball => ("colour", "colours"),
        };
        parts.push(format!("in {}", counted(variants, one, many)));
    }
    (!parts.is_empty()).then(|| parts.join("; "))
}

/// Every slot the set sells in any variant or with none, in bag order.
fn clubs_sold(finding: &Finding) -> Vec<ClubId> {
    let mut clubs: BTreeSet<ClubId> = finding.clubs.iter().map(|spec| spec.club).collect();
    for variant in &finding.variants {
        clubs.extend(variant.clubs.iter().map(|spec| spec.club));
    }
    clubs.into_iter().collect()
}

/// `BagType`'s own definitions, in a reader's words.
pub(crate) fn bag_type_words(bag_type: BagType) -> &'static str {
    match bag_type {
        BagType::Stand => "stand bag",
        BagType::Cart => "cart bag",
        BagType::Carry => "carry bag",
        BagType::TourStaff => "tour staff bag",
    }
}

fn counted(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

fn slot_names(clubs: Option<Vec<&contracts::club_spec::ClubSpec>>) -> Vec<String> {
    clubs
        .unwrap_or_default()
        .into_iter()
        .map(|spec| spec.club.as_str().to_string())
        .collect()
}

pub(crate) fn finding_view(root: &str, finding_id: &str) -> Result<GearFindingView, String> {
    let database = database(root)?;
    let finding = held(&database, finding_id)?;
    Ok(GearFindingView {
        finding_id: finding.finding_id.clone(),
        kind: finding.kind.into(),
        title: title(finding),
        make: finding.make.clone(),
        model: finding.model.clone(),
        model_year: finding.model_year,
        clubs: slot_names(finding.clubs_for(None)),
        variants: finding
            .variants
            .iter()
            .map(|variant| GearVariantView {
                id: variant.id.clone(),
                name: variant.name.clone(),
                clubs: slot_names(finding.clubs_for(Some(&variant.id))),
            })
            .collect(),
    })
}

fn held<'a>(database: &'a GearDatabase, finding_id: &str) -> Result<&'a Finding, String> {
    database
        .get(finding_id)
        .ok_or_else(|| format!("the gear database holds no finding {finding_id:?}"))
}

pub(crate) fn stores(root: &str) -> (BagStore, GearStore) {
    let golfers = Dirs::of(root).golfers;
    (BagStore::new(&golfers), GearStore::new(&golfers))
}

pub(crate) fn choices_now(root: &str, player_id: &str) -> Result<GearChoices, String> {
    let database = database(root)?;
    Ok(choices(root, player_id, &database, Vec::new()))
}

/// Which hand the clubs are drawn for (M45 P45b). The store writes the gear file, and only when
/// the hand changes.
pub(crate) fn set_handedness(
    root: &str,
    player_id: &str,
    handedness: crate::api::setup::Handedness,
    now: &str,
) -> Result<(), String> {
    let now = crate::parse_now(now)?;
    stores(root)
        .1
        .set_handedness(player_id, handedness.into(), now)
        .map(|_| ())
        .map_err(|refused| refused.to_string())
}

pub(crate) fn choose_bag(
    root: &str,
    player_id: &str,
    finding_id: &str,
    variant: Option<&str>,
    now: &str,
) -> Result<GearChoices, String> {
    let now = parse_now(now)?;
    let database = database(root)?;
    let finding = held(&database, finding_id)?;
    stores(root)
        .1
        .choose_bag(player_id, finding, variant, now)
        .map_err(|refused| refused.to_string())?;
    Ok(choices(root, player_id, &database, Vec::new()))
}

pub(crate) fn choose_ball(
    root: &str,
    player_id: &str,
    finding_id: &str,
    variant: Option<&str>,
    now: &str,
) -> Result<GearChoices, String> {
    let now = parse_now(now)?;
    let database = database(root)?;
    let finding = held(&database, finding_id)?;
    stores(root)
        .1
        .start_ball(player_id, finding, variant, now)
        .map_err(|refused| refused.to_string())?;
    Ok(choices(root, player_id, &database, Vec::new()))
}

/// The module doc's *A club chosen is two writes*: every club is checked first, then each is
/// written to the bag and linked, in bag order.
pub(crate) fn choose_clubs(
    root: &str,
    player_id: &str,
    finding_id: &str,
    variant: Option<&str>,
    clubs: &[String],
    now: &str,
) -> Result<GearChoices, String> {
    let now = parse_now(now)?;
    let mut wanted = BTreeSet::new();
    for club in clubs {
        wanted.insert(club_id(club)?);
    }
    if wanted.is_empty() {
        return Err("choose at least one club of the set".to_string());
    }
    let database = database(root)?;
    let finding = held(&database, finding_id)?;
    let entries = wanted
        .into_iter()
        .map(|club| entry_from(finding, variant, club, now))
        .collect::<Result<Vec<_>, _>>()?;

    let (bags, gear) = stores(root);
    let _one_at_a_time = one_writer();
    gear.read(player_id)
        .map_err(|refused| refused.to_string())?;
    let mut retired = Vec::new();
    for entry in &entries {
        let club = entry.spec.club;
        let shelved = |bag: &Bag| bag.retired_for(club).len();
        let before = bags.get(player_id).as_ref().map_or(0, shelved);
        let bag = bags
            .set_entry(player_id, entry, now)
            .map_err(|refused| refused.to_string())?;
        let key = EntryKey {
            club,
            recorded_at: bag.entries[&club].recorded_at,
        };
        gear.link_slot(player_id, key, finding, variant, now)
            .map_err(|refused| refused.to_string())?;
        let earlier = bag.retired_for(club).last().map(|entry| entry.recorded_at);
        if let Some(earlier) = earlier.filter(|at| shelved(&bag) > before && *at < key.recorded_at)
        {
            retired.push(EntryKey {
                club,
                recorded_at: earlier,
            });
        }
    }
    let gear_file = gear.get(player_id);
    let bag = bags.get(player_id);
    let ask = retired
        .into_iter()
        .map(|earlier| {
            question(
                &database,
                bag.as_ref(),
                gear_file.as_ref(),
                finding,
                earlier,
            )
        })
        .collect();
    Ok(choices(root, player_id, &database, ask))
}

/// The bag entry choosing `club` of `finding` writes (C7), or why the finding cannot give it: each
/// of `GearStore::link_slot`'s refusals but the bag's, said before the bag is touched.
fn entry_from(
    finding: &Finding,
    variant: Option<&str>,
    club: ClubId,
    now: Timestamp,
) -> Result<BagEntry, String> {
    if finding.kind != Kind::ClubSet {
        return Err(format!(
            "{:?} is a {} finding, and a club is chosen from a {} finding",
            finding.finding_id,
            finding.kind,
            Kind::ClubSet
        ));
    }
    let clubs = finding.clubs_for(variant).ok_or_else(|| {
        format!(
            "{:?} is sold in no variant {:?}",
            finding.finding_id,
            variant.unwrap_or_default()
        )
    })?;
    let spec = clubs
        .into_iter()
        .find(|spec| spec.club == club)
        .ok_or_else(|| {
            let within = variant.map_or_else(String::new, |id| format!(" in {id:?}"));
            format!("{:?} sells no {club}{within}", finding.finding_id)
        })?;
    let notes = match variant {
        None => format!("gear finding {}", finding.finding_id),
        Some(id) => format!("gear finding {}, variant {id}", finding.finding_id),
    };
    Ok(BagEntry {
        spec: spec.clone(),
        // The store stamps it, as setup's `set_bag_slot` says.
        recorded_at: now,
        retired_at: None,
        provenance: Some(SpecProvenance {
            source: finding.method.provenance_source(),
            retrieved_at: finding.retrieved_at,
            notes,
        }),
    })
}

/// The module doc's *The question a retirement asks*, about the entry declared at `earlier`.
fn question(
    database: &GearDatabase,
    bag: Option<&Bag>,
    gear: Option<&PlayerGear>,
    chosen: &Finding,
    earlier: EntryKey,
) -> SameClubQuestion {
    let club = earlier.club.as_str();
    let linked = gear
        .and_then(|gear| gear.link_for(earlier))
        .map(|link| chosen_view(database, &link.finding_id, link.variant.as_deref()).title);
    let loft = bag
        .into_iter()
        .flat_map(|bag| bag.retired_for(earlier.club))
        .filter(|entry| entry.recorded_at == earlier.recorded_at)
        .find_map(|entry| entry.spec.loft_deg);
    let was = match (linked, loft) {
        (Some(title), _) => format!(", the {title}"),
        (None, Some(loft)) => format!(", the one at {loft}°"),
        (None, None) => String::new(),
    };
    SameClubQuestion {
        club: club.to_string(),
        earlier: earlier.recorded_at.to_string(),
        question: format!(
            "Is this {} the {club} that was already in your bag{was}?",
            title(chosen)
        ),
        explanation: format!(
            "Yes keeps that {club}'s shots and strikes with this one, as one club. No puts it on \
             the past-clubs shelf with its own."
        ),
        yes: "Yes, the same club".to_string(),
        no: "No, a different club".to_string(),
    }
}

pub(crate) fn confirm_same_club(
    root: &str,
    player_id: &str,
    club: &str,
    earlier: &str,
    now: &str,
) -> Result<GearChoices, String> {
    let club = club_id(club)?;
    let earlier = parse_now(earlier)?;
    let now = parse_now(now)?;
    let database = database(root)?;
    let (bags, gear) = stores(root);
    let live = bags
        .get(player_id)
        .and_then(|bag| bag.entries.get(&club).map(|entry| entry.recorded_at))
        .ok_or_else(|| format!("{player_id:?}'s bag holds no {club}"))?;
    let key = EntryKey {
        club,
        recorded_at: live,
    };
    gear.set_continues(player_id, key, Some(earlier), now)
        .map_err(|refused| refused.to_string())?;
    Ok(choices(root, player_id, &database, Vec::new()))
}

pub(crate) fn chosen_view(
    database: &GearDatabase,
    finding_id: &str,
    variant: Option<&str>,
) -> ChosenView {
    let finding = database.get(finding_id);
    ChosenView {
        finding_id: finding_id.to_string(),
        variant: variant.map(str::to_string),
        title: finding.map_or_else(
            || format!("{finding_id}, which this gear database does not hold"),
            title,
        ),
        variant_name: variant.map(|id| {
            finding
                .and_then(|finding| finding.variant(id))
                .map_or_else(|| id.to_string(), |variant| variant.name.clone())
        }),
    }
}

/// What the golfer has chosen, read back from the two stores (tolerant reads, as every screen's).
fn choices(
    root: &str,
    player_id: &str,
    database: &GearDatabase,
    ask: Vec<SameClubQuestion>,
) -> GearChoices {
    let (bags, gear) = stores(root);
    let gear = gear.get(player_id);
    let bag = bags.get(player_id);
    let clubs = bag
        .iter()
        .flat_map(|bag| {
            bag.club_ids().into_iter().map(|club| EntryKey {
                club,
                recorded_at: bag.entries[&club].recorded_at,
            })
        })
        .map(|key| ChosenClub {
            club: key.club.as_str().to_string(),
            chosen: gear
                .as_ref()
                .and_then(|gear| gear.link_for(key))
                .map(|link| chosen_view(database, &link.finding_id, link.variant.as_deref())),
        })
        .collect();
    GearChoices {
        player_id: player_id.to_string(),
        bag: gear
            .as_ref()
            .and_then(|gear| gear.bag.as_ref())
            .map(|bag| chosen_view(database, &bag.finding_id, bag.variant.as_deref())),
        ball: gear
            .as_ref()
            .and_then(PlayerGear::ball_in_play)
            .map(|ball| chosen_view(database, &ball.finding_id, ball.variant.as_deref())),
        clubs,
        ask,
    }
}

// ------------------------------------------------------------------------ requests [M45 P23]

fn request_store(root: &str) -> RequestStore {
    RequestStore::new(Path::new(root).join(REQUESTS_DIR))
}

/// `request_gear`'s body (the module doc's *A request*).
pub(crate) fn request(ask: &GearAsk) -> Result<GearRequestView, String> {
    let now = parse_now(&ask.now)?;
    let database = database(&ask.root)?;
    let store = request_store(&ask.root);
    let asked = NewRequest {
        player_id: ask.player_id.clone(),
        kind: ask.kind.into(),
        make: ask.make.clone(),
        model: ask.model.clone(),
        model_year: ask.model_year,
        notes: ask.notes.clone(),
    };
    let request = {
        let _one_at_a_time = one_writer();
        store
            .submit(&asked, ask.photo.as_deref().map(Path::new), now)
            .map_err(|refused| refused.to_string())?
    };
    Ok(request_view(&store, &database, &request))
}

/// `gear_requests`' body: the store's list, oldest first, turned round.
pub(crate) fn requests_of(root: &str, player_id: &str) -> Result<Vec<GearRequestView>, String> {
    let database = database(root)?;
    let store = request_store(root);
    Ok(store
        .list_all()
        .iter()
        .rev()
        .filter(|request| request.player_id == player_id)
        .map(|request| request_view(&store, &database, request))
        .collect())
}

fn request_view(
    store: &RequestStore,
    database: &GearDatabase,
    request: &GearRequest,
) -> GearRequestView {
    let found = found_for(database, request);
    let titles = || {
        found
            .iter()
            .map(|finding| title(finding))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let status = match (&request.answered_by, found.len()) {
        (Some(_), 1) => format!("Answered by the lab: {}", titles()),
        (Some(id), _) => format!(
            "Answered by the lab with {id}, which this gear database does not hold yet: it comes \
             with the app's next update from the lab"
        ),
        (None, 0) => format!(
            "Asked {} {}, waiting for the lab",
            request.requested_at.date_ymd(),
            clock_of(request.requested_at)
        ),
        (None, 1) => format!("In the gear database now: {}", titles()),
        (None, n) => format!(
            "In the gear database now, {n} models by that name: {}",
            titles()
        ),
    };
    GearRequestView {
        request_id: request.request_id.clone(),
        kind: request.kind.into(),
        title: asked_title(request),
        notes: request.notes.clone(),
        photo: store
            .photo_path(request)
            .map(|path| path.display().to_string()),
        requested_at: request.requested_at.to_string(),
        status,
        found: found
            .into_iter()
            .map(|finding| GearHit {
                finding_id: finding.finding_id.clone(),
                kind: finding.kind.into(),
                title: title(finding),
                detail: detail(finding),
            })
            .collect(),
    }
}

/// What the database holds for a request (the module doc's *A request*), by id.
fn found_for<'a>(database: &'a GearDatabase, request: &GearRequest) -> Vec<&'a Finding> {
    if let Some(id) = &request.answered_by {
        return database.get(id).into_iter().collect();
    }
    if gear_slug(&request.make).is_empty() || gear_slug(&request.model).is_empty() {
        return Vec::new();
    }
    let id = finding_id(
        request.kind,
        &request.make,
        &request.model,
        request.model_year,
    );
    if let Some(finding) = database.get(&id) {
        return vec![finding];
    }
    if request.model_year.is_some() {
        return Vec::new();
    }
    let dated = |finding: &&Finding| {
        finding
            .finding_id
            .strip_prefix(id.as_str())
            .and_then(|rest| rest.strip_prefix('-'))
            .is_some_and(|year| year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit()))
    };
    let mut found: Vec<&Finding> = database
        .findings
        .iter()
        .filter(|finding| finding.kind == request.kind)
        .filter(dated)
        .collect();
    found.sort_by(|a, b| a.finding_id.cmp(&b.finding_id));
    found
}

/// The request in the golfer's own words, or what it was asked from when they named nothing.
fn asked_title(request: &GearRequest) -> String {
    let words: Vec<&str> = [request.make.trim(), request.model.trim()]
        .into_iter()
        .filter(|word| !word.is_empty())
        .collect();
    let named = if words.is_empty() {
        let what = match request.kind {
            Kind::ClubSet => "A club set",
            Kind::Bag => "A bag",
            Kind::Ball => "A ball",
        };
        let from = if request.photo.is_some() {
            "your photo"
        } else {
            "your notes"
        };
        format!("{what}, from {from}")
    } else {
        words.join(" ")
    };
    match request.model_year {
        Some(year) => format!("{named} ({year})"),
        None => named,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contracts::gear::Scan;

    /// The export walks the gear tree's folders by name and the lab's import places them below its
    /// own gear folder, so every path the stores and the contract keep below the data root must
    /// start in [`Dirs::gear`], and a scan's two in the folders this module names.
    #[test]
    fn every_gear_path_below_the_root_starts_in_the_gear_tree() {
        let root = Path::new("/phone/processed");
        let dirs = Dirs::of(root);
        for path in [REQUESTS_DIR, PUSHED_FILE, SCANS_DIR] {
            assert!(root.join(path).starts_with(&dirs.gear), "{path}");
        }
        assert_eq!(
            root.join(Scan::usdz_path("20261124-183200-aaron-7i"))
                .parent(),
            Some(root.join(SCANS_DIR).as_path())
        );
        assert!(root
            .join(Scan::images_path("20261124-183200-aaron-7i"))
            .starts_with(dirs.app.join(SCAN_IMAGES_DIR)));
    }

    /// The bundled database pushed at the next revision, with `model` as the 2025 Pro V1's model, as
    /// `golf-lab gear-push` lays it under the data root.
    fn push_renamed(root: &Path, model: &str) -> PathBuf {
        let bundled = storage::findings::read_bundle(BUNDLED).expect("the bundled database");
        let findings = bundled
            .findings
            .iter()
            .cloned()
            .map(|mut finding| {
                if finding.finding_id == "ball-titleist-pro-v1-2025" {
                    finding.model = model.to_string();
                    finding.finding_id =
                        finding_id(finding.kind, &finding.make, model, finding.model_year);
                    finding.raw_dir = format!("raw/{}", finding.finding_id);
                }
                finding
            })
            .collect();
        let database = GearDatabase::new(bundled.revision + 1, findings).unwrap();
        let path = root.join(PUSHED_FILE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, serde_json::to_string_pretty(&database).unwrap()).unwrap();
        path
    }

    fn holds(read: &Read, model: &str) -> bool {
        read.findings.iter().any(|finding| finding.model == model)
    }

    /// The module doc's *kept beside the pushed file's bytes* [M45 P35]: the same copy is answered
    /// while the bytes stand, and a push is read on the next call, **even one of the same length
    /// given the same modified time**, which a cache keyed on those two would keep. A push taken
    /// away is the bundled copy again. A slot of its own, since the facade's is shared by every
    /// test in this binary that reads the database.
    #[test]
    fn the_copy_chosen_is_kept_while_the_pushed_bytes_stand_and_a_push_is_read_next() {
        let kept = Mutex::new(None);
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("processed");
        let at = root.to_str().unwrap();

        let first = database_kept_in(&kept, at).unwrap();
        assert_eq!(first.0.origin, Origin::Bundled);
        assert!(Arc::ptr_eq(
            &first.0,
            &database_kept_in(&kept, at).unwrap().0
        ));

        let path = push_renamed(&root, "Pro V8");
        let pushed = database_kept_in(&kept, at).unwrap();
        assert_eq!(pushed.0.origin, Origin::Pushed);
        assert!(holds(&pushed, "Pro V8"));
        assert!(Arc::ptr_eq(
            &pushed.0,
            &database_kept_in(&kept, at).unwrap().0
        ));

        let modified = fs::metadata(&path).unwrap().modified().unwrap();
        let length = fs::metadata(&path).unwrap().len();
        push_renamed(&root, "Pro V9");
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(modified)
            .unwrap();
        assert_eq!(fs::metadata(&path).unwrap().len(), length);
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), modified);
        let again = database_kept_in(&kept, at).unwrap();
        assert!(!Arc::ptr_eq(&pushed.0, &again.0));
        assert!(holds(&again, "Pro V9") && !holds(&again, "Pro V8"));

        fs::remove_file(&path).unwrap();
        let bundled = database_kept_in(&kept, at).unwrap();
        assert_eq!(bundled.0.origin, Origin::Bundled);
        assert!(!holds(&bundled, "Pro V8") && !holds(&bundled, "Pro V9"));
    }
}
