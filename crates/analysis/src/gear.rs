//! Which club and which ball hit each shot: stints and ball windows, derived by time and never
//! stored. [M45 P21]
//!
//! [ADR-039](../../../docs/decisions/039-the-players-gear.md) clause 5 is the decision (the M45
//! plan's D12, D13 and C8): a shot or a drill strike belongs to the bag entry of its slot, current or
//! retired, whose `[recorded_at, retired_at)` holds its time, and one before the slot's first entry
//! is **unattributed**, shown under no club (ADR-010 §2). A ball window is the same rule over the
//! gear file's ball timeline. Nothing here writes: the club view cuts the corpus and the drill
//! records to a stint with [`corpus_of`] and [`hits_of`], and a drill's judged blocks with
//! [`blocks_of`] (since M45 P26), and hands them to the builders that already exist, so no
//! existing view's output changes.
//!
//! **No Python twin**, as with [`crate::strike`]: gear was asked for after the pivot (ADR-034), and
//! frozen Python never gains it (ADR-035 clause 4). Like the career half, this reads shapes it is
//! handed and never `storage`.
//!
//! # A stint is one physical club, and may be several entries
//!
//! `BagStore` retires an entry whenever its specification changes, so one physical club can be
//! several entries: a 7 iron typed with only its loft, then picked from the database, or a club put
//! back from the shelf under a fresh `recorded_at`. When the golfer says the new entry is the club
//! already in the slot, the gear file's [`SlotLink::continues`](contracts::gear::SlotLink::continues)
//! names the earlier one, and [`stints`] joins every entry so linked into one [`Stint`]: a shot
//! under the earlier entry stays with the club after the link, and the past-clubs shelf
//! ([`past_clubs`]) leaves the earlier entry out. That is the user's decision of 2026-11-24
//! (ADR-039's Consequences), over keeping every entry its own stint, which put a club the golfer
//! never took out of the bag on the shelf, and over `BagStore` amending an entry in place, which
//! would move the store's rule and the storage vectors with it.
//!
//! A link joins only entries the bag holds, live or retired, of the link's own slot. One naming an
//! entry the bag does not hold joins nothing: the gear store writes no such link, so a dangling one
//! is a file edited by hand or half imported, and the bag's own reading is the honest one. Two
//! entries the gear file cannot tell apart, one slot and one `recorded_at`, are one stint, since
//! everything the gear file says of one it says of the other ([`EntryKey`]).
//!
//! # An instant two clubs hold is credited to neither
//!
//! `BagStore` ends an entry at the instant the next begins, so a slot's windows never overlap in
//! use. A clock gone back between removing a club and declaring the next can make two overlap, and
//! a shot in the overlap was hit with one of two clubs that nothing tells apart. It is credited to
//! neither (ADR-010 §2's rule, applied to attribution), and each stint carries the overlap as
//! [`Stint::contested`], so [`Stint::credits`] and [`stint_of`] agree by construction. The ball
//! timeline needs no such rule: `PlayerGear` refuses two balls that overlap.

use std::collections::{BTreeMap, BTreeSet};

use contracts::bag::Bag;
use contracts::career::{CareerCorpus, CorpusSwing};
use contracts::club::ClubId;
use contracts::drill::{DrillRecord, LevelEntry, TapeStrike};
use contracts::gear::{BallStint, EntryKey, PlayerGear};
use contracts::powder::PowderStrike;
use contracts::Timestamp;

/// A half-open span of time, `[from, to)`, with `to` `None` while it is still open: a bag entry's
/// `[recorded_at, retired_at)`, or a ball's `[from, to)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub from: Timestamp,
    pub to: Option<Timestamp>,
}

impl Window {
    /// The instant it began holds and the instant it ended does not, so a club retired as the next
    /// was declared credits that instant to the next, and a window ending as it began holds nothing.
    pub fn holds(&self, at: Timestamp) -> bool {
        self.from <= at && self.to.is_none_or(|to| at < to)
    }

    /// The instants both hold, if any.
    fn overlap(&self, other: &Window) -> Option<Window> {
        let from = self.from.max(other.from);
        let to = match (self.to, other.to) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        to.is_none_or(|to| from < to).then_some(Window { from, to })
    }
}

/// One physical club's time in a slot (D12): every bag entry the gear file links as that club,
/// and the instants it shares with another club of the slot. Built only by [`stints`], so it always
/// holds an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stint {
    club: ClubId,
    entries: Vec<Window>,
    contested: Vec<Window>,
}

impl Stint {
    /// The slot.
    pub fn club(&self) -> ClubId {
        self.club
    }

    /// Each joined entry's `[recorded_at, retired_at)`, oldest declared first.
    pub fn entries(&self) -> &[Window] {
        &self.entries
    }

    /// Where another club of the slot holds the same instants (the module doc's second section),
    /// oldest first. Empty in every bag `BagStore` wrote on a clock that never went back.
    pub fn contested(&self) -> &[Window] {
        &self.contested
    }

    /// The entry that stands for the club: the one in the bag, or for a club that has left, the
    /// last declared. Its link, its scan and its drawing are the club's.
    pub fn key(&self) -> EntryKey {
        let entry = self
            .entries
            .iter()
            .find(|entry| entry.to.is_none())
            .or(self.entries.last())
            .expect("a stint is built with an entry");
        EntryKey {
            club: self.club,
            recorded_at: entry.from,
        }
    }

    /// Every entry joined into the club, by name, oldest declared first.
    pub fn keys(&self) -> Vec<EntryKey> {
        self.entries
            .iter()
            .map(|entry| EntryKey {
                club: self.club,
                recorded_at: entry.from,
            })
            .collect()
    }

    /// Is the club in the bag now? An entry of it still is.
    pub fn in_bag(&self) -> bool {
        self.entries.iter().any(|entry| entry.to.is_none())
    }

    /// Does a hit with this slot at `at` belong to this club?
    fn holds(&self, at: Timestamp) -> bool {
        self.entries.iter().any(|entry| entry.holds(at))
            && !self.contested.iter().any(|shared| shared.holds(at))
    }
}

/// Something hit with a club at an instant, which a stint or a ball credits: a corpus entry, or a
/// strike of either drill.
pub trait Hit {
    /// The slot it was hit with. `None` for a swing no club was tagged on, which no stint credits,
    /// as no club narrowing keeps it (`CareerCorpus::narrowed_to`).
    fn hit_with(&self) -> Option<ClubId>;
    /// When: a corpus entry's `captured_at` (its earliest arrival), or a strike's.
    fn hit_at(&self) -> Timestamp;
}

impl Hit for CorpusSwing {
    fn hit_with(&self) -> Option<ClubId> {
        self.club
    }

    fn hit_at(&self) -> Timestamp {
        self.captured_at
    }
}

impl Hit for TapeStrike {
    fn hit_with(&self) -> Option<ClubId> {
        Some(self.club)
    }

    fn hit_at(&self) -> Timestamp {
        self.captured_at
    }
}

impl Hit for PowderStrike {
    fn hit_with(&self) -> Option<ClubId> {
        Some(self.club)
    }

    fn hit_at(&self) -> Timestamp {
        self.captured_at
    }
}

/// What a hit is credited to: a club's stint, by its slot and its time, or a ball, by its time
/// alone, since every shot is hit with the ball in play whatever the club.
pub trait Credits {
    fn credits<H: Hit + ?Sized>(&self, hit: &H) -> bool;
}

impl Credits for Stint {
    fn credits<H: Hit + ?Sized>(&self, hit: &H) -> bool {
        hit.hit_with() == Some(self.club) && self.holds(hit.hit_at())
    }
}

impl Credits for BallStint {
    fn credits<H: Hit + ?Sized>(&self, hit: &H) -> bool {
        ball_window(self).holds(hit.hit_at())
    }
}

/// Every club one slot has held, oldest first: the bag's live entry and its shelf, joined where the
/// gear file links two entries as one club (the module doc's first section). A golfer with no gear
/// file has no links, and each entry is a club of its own.
pub fn stints(bag: &Bag, gear: Option<&PlayerGear>, club: ClubId) -> Vec<Stint> {
    let windows: Vec<Window> = bag
        .retired_for(club)
        .into_iter()
        .chain(bag.entries.get(&club))
        .map(|entry| Window {
            from: entry.recorded_at,
            to: entry.retired_at,
        })
        .collect();

    // Each name points at the earliest name it is joined to, so a group's root is its oldest entry
    // and the groups come out oldest first.
    let names: BTreeSet<Timestamp> = windows.iter().map(|entry| entry.from).collect();
    let mut root: BTreeMap<Timestamp, Timestamp> = names.iter().map(|&at| (at, at)).collect();
    let links = gear.into_iter().flat_map(|gear| &gear.slots);
    for link in links.filter(|link| link.club == club) {
        let Some(earlier) = link.continues else {
            continue;
        };
        if names.contains(&earlier) && names.contains(&link.recorded_at) {
            let (a, b) = (root_of(&root, earlier), root_of(&root, link.recorded_at));
            root.insert(a.max(b), a.min(b));
        }
    }

    let mut groups: BTreeMap<Timestamp, Vec<Window>> = BTreeMap::new();
    for entry in windows {
        groups
            .entry(root_of(&root, entry.from))
            .or_default()
            .push(entry);
    }
    let mut stints: Vec<Stint> = groups
        .into_values()
        .map(|mut entries| {
            entries.sort_by_key(|entry| (entry.from, entry.to.is_none(), entry.to));
            Stint {
                club,
                entries,
                contested: Vec::new(),
            }
        })
        .collect();

    for i in 0..stints.len() {
        for j in i + 1..stints.len() {
            let shared: Vec<Window> = stints[i]
                .entries
                .iter()
                .flat_map(|a| stints[j].entries.iter().filter_map(|b| a.overlap(b)))
                .collect();
            stints[i].contested.extend(&shared);
            stints[j].contested.extend(&shared);
        }
    }
    for stint in &mut stints {
        stint
            .contested
            .sort_by_key(|shared| (shared.from, shared.to.is_none(), shared.to));
    }
    stints
}

fn root_of(root: &BTreeMap<Timestamp, Timestamp>, mut at: Timestamp) -> Timestamp {
    while root[&at] != at {
        at = root[&at];
    }
    at
}

/// The club a hit with `club` at `at` belongs to, or `None`, **unattributed**: before the slot's
/// first entry, while the slot was empty, or at an instant two of its clubs hold.
pub fn stint_of(
    bag: &Bag,
    gear: Option<&PlayerGear>,
    club: ClubId,
    at: Timestamp,
) -> Option<Stint> {
    stints(bag, gear, club)
        .into_iter()
        .find(|stint| stint.holds(at))
}

/// The past-clubs shelf (D14): every club that has left the bag, in bag order and oldest first
/// within a slot. A club none of whose entries is in the bag, so an entry linked to the club in the
/// bag is not on it.
pub fn past_clubs(bag: &Bag, gear: Option<&PlayerGear>) -> Vec<Stint> {
    ClubId::ALL
        .into_iter()
        .flat_map(|club| stints(bag, gear, club))
        .filter(|stint| !stint.in_bag())
        .collect()
}

/// The ball a shot at `at` was hit with (D13), or `None`: before the first ball, or while none was
/// in play. A ball whose window ended as it began is never the answer.
pub fn ball_of(gear: &PlayerGear, at: Timestamp) -> Option<&BallStint> {
    gear.balls.iter().find(|ball| ball_window(ball).holds(at))
}

/// A ball's `[from, to)`.
pub fn ball_window(ball: &BallStint) -> Window {
    Window {
        from: ball.from,
        to: ball.to,
    }
}

/// The hits a stint or a ball is credited with, in their order: one club's or one ball's drill
/// strikes, for the drill builders that take a list.
pub fn hits_of<R: Hit + Clone>(hits: &[R], to: &impl Credits) -> Vec<R> {
    hits.iter()
        .filter(|hit| to.credits(*hit))
        .cloned()
        .collect()
}

/// The corpus cut to what a stint or a ball is credited with, counts recomputed
/// ([`CareerCorpus::retained`]), for the profile builder that takes a corpus.
pub fn corpus_of(corpus: &CareerCorpus, to: &impl Credits) -> CareerCorpus {
    corpus.retained(|swing| to.credits(swing))
}

/// The judged blocks of a drill's history that one stint is credited with, in their order: each
/// entry whose strikes, of those `strikes` holds, are all the stint's, with at least one held. A
/// stint's level is the one the last of these left it at. [M45 P26]
///
/// A drill's `state.json` keeps each slot's level and history, not each club's, since the drill
/// steps whichever club is in the slot (M45 P21's finding 7). So a block is a club's by the strikes
/// it judged, which carry their times. **A block judged across a change of club is neither
/// club's**, its strikes some one's and some the other's, as an instant two clubs hold is
/// neither's (the module doc's second section). Nor is one none of whose strikes the record holds,
/// since nothing then says which club hit it. A level only ever moves with an entry pushed, so a
/// slot that never changed club answers its whole history, and its level is the state's.
pub fn blocks_of<R: Hit + DrillRecord>(
    history: &[LevelEntry],
    strikes: &[R],
    stint: &Stint,
) -> Vec<LevelEntry> {
    let held: BTreeMap<&str, &R> = strikes
        .iter()
        .map(|strike| (strike.strike_id(), strike))
        .collect();
    history
        .iter()
        .filter(|entry| {
            let mut found = entry
                .block
                .iter()
                .filter_map(|id| held.get(id.as_str()))
                .peekable();
            found.peek().is_some() && found.all(|strike| stint.credits(*strike))
        })
        .cloned()
        .collect()
}
