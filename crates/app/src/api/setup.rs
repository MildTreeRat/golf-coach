//! What first-run setup needs: who is swinging, what is in their bag, and the app's own settings.
//! [M38 P5]
//!
//! Thin calls to `GolferStore` and `BagStore`, the files the lab reads, so an export needs no
//! translating and each store's rules stand without a second copy here: a name's slug, a known
//! golfer's handedness winning, and a club leaving the bag being shelved and not lost. A refusal
//! reaches Dart as the store's or the contract's own words, the one exception being a loft that is
//! not a number at all, which neither of them asks about ([`set_bag_slot`] says why).
//!
//! **A bag here is slots and an optional loft** (D7): the picker lists these clubs and a flight borrows
//! the loft. No shaft and no catalogue, so every other field of the entry stays blank, which
//! `contracts::club_spec` says means nobody has said.
//!
//! **The enums are declared here rather than taken from `contracts`**, because the codegen binds only
//! what `app::api` holds (C1). `crate::state` holds the conversions both ways, each an exhaustive
//! `match`, so a variant added to either side stops the build until someone says what it means.

use std::collections::HashSet;
use std::path::Path;

use contracts::bag::{Bag, BagEntry};
use contracts::club::ClubId;
use contracts::club_spec::ClubSpec;
use contracts::gear::EntryKey;
use contracts::golfer::Golfer;
use serde::{Deserialize, Serialize};
use storage::bag_store::BagStore;
use storage::gear_store::GearStore;
use storage::golfer_store::GolferStore;

use crate::api::profile::NamedWindow;
use crate::{club_id, parse_now, state, time_window, Dirs};

/// Which side a golfer swings from, as `contracts::golfer::Handedness` spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Handedness {
    Right,
    Left,
}

/// What a shot is practised as, as `contracts::intent::PracticeMode` spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PracticeMode {
    Fundamentals,
    ShotShaping,
    Performance,
    Drill,
}

/// A declared ball flight, as `contracts::intent::TargetShape` spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetShape {
    Straight,
    Draw,
    Fade,
}

/// The app's look (D13), in the order the setting offers them. The app's own, with no contract
/// behind it: it decides nothing about a shot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    Dark,
    System,
    Light,
}

/// The settings `.app/state.json` holds (C7). What the phone stamps on a shot lives here and not in
/// a `session.json`, which is what stops changing clubs conflicting at the lab (C8).
///
/// `club` is `ClubId`'s spelling and `last_export_at` RFC 3339 with an offset (C2), and [`set_state`]
/// refuses either otherwise. Whether `mode` and `target_shape` agree is not asked here, since a change
/// sheet passes through `shot_shaping` with no shape yet: C15's rule is for a shot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    /// `None` until [`init_state`], the one writer of it. Names every session this phone makes.
    pub install_id: Option<String>,
    pub player_id: Option<String>,
    pub club: Option<String>,
    pub mode: PracticeMode,
    pub target_shape: Option<TargetShape>,
    pub challenge: bool,
    pub challenge_shapes: Vec<TargetShape>,
    pub appearance: Appearance,
    pub last_export_at: Option<String>,
    pub last_export_shots: Option<i64>,
}

/// One golfer, as the setup and Settings screens list them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GolferView {
    pub player_id: String,
    pub display_name: String,
    pub handedness: Handedness,
}

/// One club in a bag.
#[derive(Debug, Clone, PartialEq)]
pub struct BagSlot {
    /// `ClubId`'s spelling.
    pub club: String,
    /// `None` is a loft nobody has said, never 0 (ADR-010 §2).
    pub loft_deg: Option<f64>,
    /// What the screen shows, since Dart formats no value (rule 8). `None` with `loft_deg`.
    pub loft_display: Option<String>,
}

fn golfers_at(root: &str) -> GolferStore {
    GolferStore::new(Dirs::of(root).golfers)
}

/// `GolferStore` and `BagStore` share a directory by design: the suffix keeps them apart.
fn bags_at(root: &str) -> BagStore {
    BagStore::new(Dirs::of(root).golfers)
}

fn golfer_view(golfer: Golfer) -> GolferView {
    GolferView {
        player_id: golfer.player_id,
        display_name: golfer.display_name,
        handedness: golfer.handedness.into(),
    }
}

fn slots_of(bag: &Bag) -> Vec<BagSlot> {
    bag.club_ids()
        .into_iter()
        .map(|club| {
            let loft_deg = bag.entries[&club].spec.loft_deg;
            BagSlot {
                club: club.as_str().to_string(),
                loft_deg,
                loft_display: loft_deg.map(|loft| format!("{loft}°")),
            }
        })
        .collect()
}

/// The first run's call, and every launch's: stores `install_id` if the phone has none, and answers
/// the settings. An id already stored stands, so Dart may mint a fresh one on every launch.
pub fn init_state(root: String, install_id: String) -> Result<AppState, String> {
    state::init(Path::new(&root), &install_id)
}

/// The settings, or the defaults if there are none or they cannot be read.
pub fn get_state(root: String) -> AppState {
    state::read(Path::new(&root))
}

/// Store the settings, and answer what was stored. The stored `install_id` stands whatever `state`
/// says, since [`init_state`] is its one writer.
pub fn set_state(root: String, state: AppState) -> Result<AppState, String> {
    if let Some(club) = &state.club {
        club_id(club)?;
    }
    if let Some(at) = &state.last_export_at {
        parse_now(at)?;
    }
    state::replace(Path::new(&root), state)
}

/// Every known golfer, by display name.
pub fn list_golfers(root: String) -> Vec<GolferView> {
    golfers_at(&root)
        .list_all()
        .into_iter()
        .map(golfer_view)
        .collect()
}

/// The golfer this name folds to, created only if new. **A known golfer's handedness wins over the
/// one given**, and the answer says which it is, so a screen shows what was stored.
pub fn create_golfer(
    root: String,
    name: String,
    handedness: Handedness,
    now: String,
) -> Result<GolferView, String> {
    let now = parse_now(&now)?;
    golfers_at(&root)
        .get_or_create(&name, handedness.into(), now)
        .map(golfer_view)
        .map_err(|refused| refused.to_string())
}

/// Every club a bag can hold, in bag order and `ClubId`'s spelling.
pub fn all_clubs() -> Vec<String> {
    ClubId::ALL
        .into_iter()
        .map(|club| club.as_str().to_string())
        .collect()
}

/// A golfer's bag in bag order, empty if none is declared or it cannot be read.
///
/// A live 6-iron that already came back as a new entry is repaired on this read (D13). A live
/// club whose link names an entry of a different loft is rejoined to the shelved entry of its
/// own loft, which is where that club's strikes sit. A 7-iron loft edit stays its own entry.
pub fn bag_slots(root: String, player_id: String) -> Vec<BagSlot> {
    let bags = bags_at(&root);
    if let Some(bag) = bags.get(&player_id) {
        repair_returned_six_iron(&root, &player_id, &bag);
    }
    // After the 6-iron repair, which may have just written a link. A live club
    // whose link names a blank of a different loft is the same club as the
    // shelved entry of its own loft, and the strikes are on that one.
    if let Some(bag) = bags.get(&player_id) {
        rejoin_same_loft(&root, &player_id, &bag);
    }
    bags.get(&player_id)
        .map(|bag| slots_of(&bag))
        .unwrap_or_default()
}

/// The 6-iron that left and was declared again into the empty slot, before [`BagStore::put_back`]
/// existed.
///
/// A loft edit and a swap retire the old entry at the same instant the new one is declared, so
/// the new `recorded_at` is not after the old `retired_at`. Coming back is. A hand-typed return
/// has no finding link: it is dropped, not shelved, and `put_back` returns the shelved entry
/// under its own `recorded_at`. Shelving it first would make it the latest same loft, and
/// `put_back` would return it. A return chosen from a finding keeps the live entry and sets
/// `continues` at the shelved one. A link that already continues is done. This read is handed no
/// clock, and the repair is not a new declaration, so a hand-typed return keeps the bag's
/// `updated_at` and a linked one stamps the later of the bag and the gear file, never an earlier
/// instant and never one made up here. A second read finds the repair already done and writes
/// nothing.
fn repair_returned_six_iron(root: &str, player_id: &str, bag: &Bag) {
    let club = ClubId::SixIron;
    let Some(live) = bag.entries.get(&club).cloned() else {
        return;
    };
    let Some(previous) = bag.retired_for(club).last().cloned() else {
        return;
    };
    let Some(left_at) = previous.retired_at else {
        return;
    };
    if live.recorded_at <= left_at {
        return;
    }

    let gears = GearStore::new(Dirs::of(root).golfers);
    let gear = gears.get(player_id);
    let key = EntryKey {
        club,
        recorded_at: live.recorded_at,
    };
    let continues = gear
        .as_ref()
        .and_then(|held| held.link_for(key))
        .map(|link| link.continues);
    if continues.is_some_and(|earlier| earlier.is_some()) {
        return;
    }

    if continues.is_some() {
        if previous.recorded_at >= live.recorded_at {
            return;
        }
        let now = gear
            .as_ref()
            .map(|held| held.updated_at.max(bag.updated_at))
            .unwrap_or(bag.updated_at);
        let _ = gears.set_continues(player_id, key, Some(previous.recorded_at), now);
        return;
    }

    // A different loft into an empty slot is a new install (`set_bag_slot`), not this club back.
    if live.spec.loft_deg != previous.spec.loft_deg {
        return;
    }
    let mut entries = bag.entries.clone();
    entries.remove(&club);
    let emptied = Bag {
        player_id: bag.player_id.clone(),
        entries,
        retired: bag.retired.clone(),
        updated_at: bag.updated_at,
    };
    let bags = bags_at(root);
    if bags.save(&emptied).is_err() {
        return;
    }
    let probe = BagEntry {
        spec: ClubSpec {
            loft_deg: previous.spec.loft_deg,
            ..ClubSpec::blank(club)
        },
        recorded_at: bag.updated_at,
        retired_at: None,
        provenance: None,
    };
    if bags
        .put_back(player_id, &probe, bag.updated_at)
        .ok()
        .flatten()
        .is_none()
    {
        let _ = bags.save(bag);
    }
}

/// A live club linked to an entry of a different loft is rejoined to the shelved
/// entry of its own loft, the one whose own link reaches furthest back.
///
/// Putting a club back through a hand-typed blank leaves the strikes on the
/// earlier entry and the live link pointing at the blank, so the club view has
/// no face map. The 4-iron never went through that blank. A link that already
/// names the same loft is left alone, and a live club with no same-loft entry
/// on the shelf is too. A second read finds them joined and writes nothing.
fn rejoin_same_loft(root: &str, player_id: &str, bag: &Bag) {
    let gears = GearStore::new(Dirs::of(root).golfers);
    let Some(gear) = gears.get(player_id) else {
        return;
    };
    for (club, live) in &bag.entries {
        let Some(loft) = live.spec.loft_deg else {
            continue;
        };
        let key = EntryKey {
            club: *club,
            recorded_at: live.recorded_at,
        };
        let Some(link) = gear.link_for(EntryKey {
            club: *club,
            recorded_at: live.recorded_at,
        }) else {
            continue;
        };
        let Some(target) = link.continues else {
            continue;
        };
        let target_loft = bag
            .retired_for(*club)
            .into_iter()
            .find(|entry| entry.recorded_at == target)
            .and_then(|entry| entry.spec.loft_deg);
        if target_loft == Some(loft) {
            continue;
        }
        let same: Vec<_> = bag
            .retired_for(*club)
            .into_iter()
            .filter(|entry| {
                entry.spec.loft_deg == Some(loft) && entry.recorded_at < live.recorded_at
            })
            .collect();
        let Some(anchor) = same.into_iter().min_by_key(|entry| {
            gear.link_for(EntryKey {
                club: *club,
                recorded_at: entry.recorded_at,
            })
            .and_then(|link| link.continues)
            .unwrap_or(entry.recorded_at)
        }) else {
            continue;
        };
        if joined(&gear, *club, live.recorded_at, anchor.recorded_at) {
            continue;
        }
        let now = gear.updated_at.max(bag.updated_at);
        let _ = gears.set_continues(player_id, key, Some(anchor.recorded_at), now);
    }
}

/// Whether `from` and `to` are one club, following `continues` in either direction.
fn joined(
    gear: &contracts::gear::PlayerGear,
    club: ClubId,
    from: contracts::time::Timestamp,
    to: contracts::time::Timestamp,
) -> bool {
    let links: Vec<_> = gear.slots.iter().filter(|link| link.club == club).collect();
    let mut seen = HashSet::new();
    let mut stack = vec![from];
    while let Some(at) = stack.pop() {
        if !seen.insert(at) {
            continue;
        }
        if at == to {
            return true;
        }
        for link in &links {
            if link.recorded_at == at {
                if let Some(earlier) = link.continues {
                    stack.push(earlier);
                }
            }
            if link.continues == Some(at) {
                stack.push(link.recorded_at);
            }
        }
    }
    false
}

/// Refuse a loft JSON cannot hold. Stored, it would say `NaN°` to the screen and `null` in the file,
/// and declaring it again would shelve a phantom, since the file reread holds no loft and the new entry
/// holds one.
fn refuse_a_loft_that_is_not_finite(loft_deg: Option<f64>) -> Result<(), String> {
    match loft_deg {
        Some(loft) if !loft.is_finite() => Err(format!(
            "a loft has to be a real number of degrees, and {loft} is not"
        )),
        _ => Ok(()),
    }
}

/// Declare a slot and its loft if known, and answer the bag.
///
/// An empty slot whose shelf holds this club at this loft gets that entry back
/// (`BagStore::put_back`): its own `recorded_at` and its spec, so the club view's numbers and both
/// drills are the ones from before it left. That answer is the bag. It does not also go through
/// `set_entry`, which would mint a new stretch, and a hand-typed re-tick has no finding link, so
/// this does not go through `set_continues`.
///
/// Anything else is `set_entry`. Changing a loft while the club is in the bag is a different club
/// as far as the store can see, so the old value goes to the shelf and a new entry starts. A loft
/// the shelf does not hold is a new install. The same loft again, while the club is in the bag,
/// writes nothing. An occupied slot never takes the put-back path.
///
/// **Finite is the only thing asked of a loft, which is the user's call on the M38 plan's P5**: `340`,
/// `-5` and `3.4` all stand. No contract bounds a loft, here or in frozen Python, and a bound there
/// would change what every reader accepts. A range here would be the only one anywhere, and it would
/// miss what it was for: the flight only asks if a loft is below 13°, so `340` flies as any iron does,
/// and `3.4`, a typo for 34, leaves the spin unscored and flies no wrong number.
pub fn set_bag_slot(
    root: String,
    player_id: String,
    club: String,
    loft_deg: Option<f64>,
    now: String,
) -> Result<Vec<BagSlot>, String> {
    let club = club_id(&club)?;
    let now = parse_now(&now)?;
    refuse_a_loft_that_is_not_finite(loft_deg)?;
    let entry = BagEntry {
        spec: ClubSpec {
            loft_deg,
            ..ClubSpec::blank(club)
        },
        // Discarded either way. `put_back` keeps the shelved entry's instant; `set_entry` stamps
        // `now`.
        recorded_at: now,
        retired_at: None,
        provenance: None,
    };
    let bags = bags_at(&root);
    match bags.put_back(&player_id, &entry, now) {
        Ok(Some(bag)) => Ok(slots_of(&bag)),
        Ok(None) => bags
            .set_entry(&player_id, &entry, now)
            .map(|bag| slots_of(&bag))
            .map_err(|refused| refused.to_string()),
        Err(refused) => Err(refused.to_string()),
    }
}

/// Take a club out of the bag, and answer the bag. The club is shelved rather than lost, and an empty
/// slot is no refusal: it is already what was asked for.
pub fn remove_bag_slot(
    root: String,
    player_id: String,
    club: String,
    now: String,
) -> Result<Vec<BagSlot>, String> {
    let club = club_id(&club)?;
    let now = parse_now(&now)?;
    let bags = bags_at(&root);
    match bags.remove_entry(&player_id, club, now) {
        Ok(Some(bag)) => Ok(slots_of(&bag)),
        Ok(None) => Ok(bag_slots(root, player_id)),
        Err(refused) => Err(refused.to_string()),
    }
}

/// One of the four windows Settings offers, with the title Rust spells. [M55 P12]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeWindowChoice {
    pub window: NamedWindow,
    /// "All time", "This day", "Last week" or "Last month".
    pub title: String,
}

/// The phone's default window, as Settings shows it. [M55 P12]
///
/// The heading, the hint and each title are Rust's (C4). [`window`] is the stored default, or
/// All time when the file is absent (D6, C3). A visit pick on another screen does not write
/// this file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeWindowView {
    pub heading: String,
    pub hint: String,
    pub window: NamedWindow,
    pub choices: Vec<TimeWindowChoice>,
}

/// The stored default, or All time when `.app/time_window.json` is absent. A file that is
/// there and is not one of the four windows is refused, and the file is left as it was.
pub fn get_time_window(root: String) -> Result<TimeWindowView, String> {
    time_window::read(Path::new(&root)).map(|window| view_of(api_window(window)))
}

/// Store `window` as the phone's default and answer what Settings now shows. A visit pick
/// on another screen does not call this.
pub fn set_time_window(root: String, window: NamedWindow) -> Result<TimeWindowView, String> {
    time_window::write(Path::new(&root), core_window(window))
        .map(|stored| view_of(api_window(stored)))
}

fn view_of(window: NamedWindow) -> TimeWindowView {
    TimeWindowView {
        heading: "Time window".to_string(),
        hint: "Each screen opens at this window. A change on a screen lasts for that visit."
            .to_string(),
        window,
        choices: [
            NamedWindow::AllTime,
            NamedWindow::ThisDay,
            NamedWindow::LastWeek,
            NamedWindow::LastMonth,
        ]
        .into_iter()
        .map(|choice| TimeWindowChoice {
            window: choice,
            title: time_window::title(core_window(choice)).to_string(),
        })
        .collect(),
    }
}

/// The facade's window as the store holds it. Exhaustive, so a fifth variant stops the build.
fn core_window(window: NamedWindow) -> golf_core::window::NamedWindow {
    match window {
        NamedWindow::AllTime => golf_core::window::NamedWindow::AllTime,
        NamedWindow::ThisDay => golf_core::window::NamedWindow::ThisDay,
        NamedWindow::LastWeek => golf_core::window::NamedWindow::LastWeek,
        NamedWindow::LastMonth => golf_core::window::NamedWindow::LastMonth,
    }
}

/// The store's window as the facade spells it. Exhaustive, so a fifth variant stops the build.
fn api_window(window: golf_core::window::NamedWindow) -> NamedWindow {
    match window {
        golf_core::window::NamedWindow::AllTime => NamedWindow::AllTime,
        golf_core::window::NamedWindow::ThisDay => NamedWindow::ThisDay,
        golf_core::window::NamedWindow::LastWeek => NamedWindow::LastWeek,
        golf_core::window::NamedWindow::LastMonth => NamedWindow::LastMonth,
    }
}
