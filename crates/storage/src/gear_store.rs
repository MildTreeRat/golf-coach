//! One golfer's gear file, `golfers/<player_id>.gear.json`, beside the golfer and the bag.
//! [M45 P4]
//!
//! ADR-039 clause 4 and the M45 plan's C7: `ClubSpec`, `BagEntry` and `Bag` keep their fields, so
//! what the typed spec has no field for lives here, a [`PlayerGear`]: the bag carried and its
//! colourway, the balls played and when, each bag entry's finding, and the scans of its head. The
//! suffix keeps it apart from its neighbours, as the bag's does: the golfer store lists
//! `*.golfer.json`, and this store lists nothing. **No Python twin**, as `contracts::gear` has none.
//!
//! # Every write is held to what it names
//!
//! The contract holds the file to itself (P3), and cannot see the bag or the findings. This store
//! can, so it holds each write to them, which is why each mutator takes a [`Finding`] and not its
//! id:
//!
//! - **a variant is one the finding sells** ([`Finding::variant`], P2's finding 2), and **a slot is
//!   one the set sells** in that variant ([`Finding::clubs_for`]), since choosing a finding for a
//!   slot writes that slot's spec into the bag (C7);
//! - **a finding is of the kind its place holds**, said here in the store's words before the
//!   contract says it in its own;
//! - **an entry named by `(club, recorded_at)` is one the bag holds**, live or retired, read through
//!   [`BagStore`] from this store's own root, because both files sit in `golfers/`. A link names
//!   the instant the bag recorded, which is not the caller's `now` when `BagStore::set_entry` reads
//!   the choice as the club already there and keeps its `recorded_at` (P3's finding 5).
//!
//! # Nothing changed, nothing written
//!
//! A write that leaves the file as it was (the same bag chosen again, the ball in play started
//! again, a link that is already there) answers the file as loaded and writes nothing, as
//! `BagStore::set_entry` answers the same club: `updated_at` is the instant P23's import compares
//! two copies by, and moving it for nothing would hand the phone's copy a win it did not earn. A
//! golfer with no gear file gets one on their first change, not on a read.
//!
//! # A file it cannot read is never written over
//!
//! [`GearStore::get`] reads an unreadable file as absent, as every tolerant reader here does. The
//! writers do not: a file this build cannot read may be one a newer build wrote, and the contract
//! refuses its unknown keys precisely so that an older build's rewrite cannot drop them. So every
//! write reads through [`GearStore::read`], and a file there that does not read, or holds another
//! golfer's gear, is refused with nothing written.
//!
//! # The lock
//!
//! Every write is a read, a change and a rewrite of one file, so two writes at once would lose one.
//! A static lock makes each one step in this process, as `drill_store`'s does and for its reason
//! (the facade opens a store per call). Reads take no lock: a write is renamed into place, so a
//! reader sees the file before or after it.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use contracts::club::ClubId;
use contracts::gear::{
    BagChoice, BallStint, EntryKey, Finding, Fit, GearKind, PlayerGear, Scan, SlotLink,
};
use contracts::golfer::Handedness;
use contracts::{Timestamp, Validate};

use crate::bag_store::BagStore;
use crate::StoreError;

/// The gear file's suffix, beside `golfer_store::SUFFIX` and `bag_store::SUFFIX`.
pub const SUFFIX: &str = ".gear.json";

/// One write here at a time, in this process (the module doc's "The lock").
static WRITING: Mutex<()> = Mutex::new(());

fn one_at_a_time() -> MutexGuard<'static, ()> {
    WRITING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A directory of gear files, one per golfer: `golfers/`, which the golfer and bag stores share.
#[derive(Debug, Clone)]
pub struct GearStore {
    root: PathBuf,
}

impl GearStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        GearStore { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `<root>/<player_id>.gear.json`, the id taken as given. A writer never makes a path of an id
    /// the contract refuses, because it validates before it writes.
    pub fn path_for(&self, player_id: &str) -> PathBuf {
        self.root.join(format!("{player_id}{SUFFIX}"))
    }

    /// One golfer's gear, or `None` if they have chosen nothing, or the file does not read.
    /// Tolerant, as `BagStore::get` is, for the screen; the writers use [`Self::read`].
    pub fn get(&self, player_id: &str) -> Option<PlayerGear> {
        self.read(player_id).ok().flatten()
    }

    /// One golfer's gear, telling "none yet" (`Ok(None)`) from a file that does not read
    /// ([`StoreError::Unreadable`], with serde's reason, which carries the contract's).
    pub fn read(&self, player_id: &str) -> Result<Option<PlayerGear>, StoreError> {
        let path = self.path_for(player_id);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| StoreError::Unreadable {
                path,
                reason: error.to_string(),
            })
    }

    /// Write the gear as given, atomically, stamping nothing: `updated_at` is whoever assembled it,
    /// as `BagStore::save` leaves it. Validated first, so a file every reader would refuse is never
    /// written. **It does not guard what it replaces**, as `BagStore::save` does not: its caller
    /// decided the whole file (P23's import, newer wins), where the mutators below each change one
    /// thing and read first.
    pub fn put(&self, gear: &PlayerGear) -> Result<(), StoreError> {
        let _one = one_at_a_time();
        self.save(gear)
    }

    /// Which hand the player plays, so the clubs are drawn for that hand (M45 P45b). A file with
    /// none reads as right, and setting right again on a right-handed file writes nothing.
    pub fn set_handedness(
        &self,
        player_id: &str,
        handedness: Handedness,
        now: Timestamp,
    ) -> Result<PlayerGear, StoreError> {
        self.update(player_id, now, |gear| {
            gear.handedness = handedness;
            Ok(())
        })
    }

    /// Choose the bag carried (D1): a bag finding, and a colourway it sells or `None` for its base
    /// look, `chosen_at` now. Another bag replaces it, since a bag credits no shot (P3).
    pub fn choose_bag(
        &self,
        player_id: &str,
        finding: &Finding,
        variant: Option<&str>,
        now: Timestamp,
    ) -> Result<PlayerGear, StoreError> {
        of_kind(finding, GearKind::Bag, "the bag carried")?;
        sold_in(finding, variant)?;
        self.update(player_id, now, |gear| {
            let same = gear.bag.as_ref().is_some_and(|bag| {
                bag.finding_id == finding.finding_id && bag.variant.as_deref() == variant
            });
            if !same {
                gear.bag = Some(BagChoice {
                    finding_id: finding.finding_id.clone(),
                    variant: variant.map(str::to_string),
                    chosen_at: now,
                });
            }
            Ok(())
        })
    }

    /// Link one bag entry, live or retired, to the club set it was chosen from (C7). `key` is the
    /// entry as the bag holds it **after** `BagStore::set_entry` (the module doc). A second link for
    /// the same entry replaces the first, since an entry is chosen once, **and keeps its
    /// `continues`**: which finding an entry was chosen from and which earlier entry it is the same
    /// club as are two facts, and choosing again answers only the first. [M45 P21]
    pub fn link_slot(
        &self,
        player_id: &str,
        key: EntryKey,
        finding: &Finding,
        variant: Option<&str>,
        now: Timestamp,
    ) -> Result<PlayerGear, StoreError> {
        of_kind(finding, GearKind::ClubSet, "a bag entry")?;
        sold_in(finding, variant)?;
        let sells = finding
            .clubs_for(variant)
            .is_some_and(|clubs| clubs.iter().any(|spec| spec.club == key.club));
        if !sells {
            let within = variant.map_or_else(String::new, |id| format!(" in {id:?}"));
            return Err(StoreError::Refused(format!(
                "{:?} sells no {}{within}, so it cannot be the finding {} was chosen from",
                finding.finding_id, key.club, key
            )));
        }
        self.in_bag(player_id, key)?;
        self.update(player_id, now, |gear| {
            let held = gear.slots.iter_mut().find(|held| held.key() == key);
            let link = SlotLink {
                club: key.club,
                recorded_at: key.recorded_at,
                finding_id: finding.finding_id.clone(),
                variant: variant.map(str::to_string),
                continues: held.as_ref().and_then(|held| held.continues),
            };
            match held {
                Some(held) => *held = link,
                None => gear.slots.push(link),
            }
            Ok(())
        })
    }

    /// Say that one entry is the same physical club as an earlier entry of its slot, or with `None`
    /// that it is a club of its own: the write half of the user's decision of 2026-11-24, which
    /// `analysis::gear` joins stints by (`contracts::gear`'s *one physical club can be two
    /// entries*). [M45 P22]
    ///
    /// **Only a chosen entry can continue one.** `continues` is a field of the entry's
    /// [`SlotLink`], and an entry declared by hand has none, so it is refused, saying so, rather
    /// than given a link to no finding: making `SlotLink.finding_id` optional would change the
    /// contract, and that is the user's call (the M45 plan's P21 finding 6). Both entries must be
    /// in the bag, live or retired, by the instants the bag recorded, and the earlier one must be
    /// earlier, which the contract holds when the file is saved. The same answer again writes
    /// nothing.
    pub fn set_continues(
        &self,
        player_id: &str,
        key: EntryKey,
        earlier: Option<Timestamp>,
        now: Timestamp,
    ) -> Result<PlayerGear, StoreError> {
        self.in_bag(player_id, key)?;
        if let Some(earlier) = earlier {
            let earlier = EntryKey {
                club: key.club,
                recorded_at: earlier,
            };
            self.in_bag(player_id, earlier)?;
        }
        self.update(player_id, now, |gear| {
            let Some(link) = gear.slots.iter_mut().find(|held| held.key() == key) else {
                return Err(StoreError::Refused(format!(
                    "{key} was declared by hand and chosen from no finding, so nothing can say \
                     it is the same club as an earlier one"
                )));
            };
            link.continues = earlier;
            Ok(())
        })
    }

    /// Put a ball in play from `now` (D13): the ball in play, if another, ends at `now`, so one
    /// ball's window ends at the instant the next begins and no shot is credited to two. The ball
    /// already in play, started again, is answered and not written.
    ///
    /// **A clock gone back is refused**, not clamped: a `now` before the ball in play began would
    /// end that ball before it started, and an instant the store made up would credit shots to a
    /// ball on no one's word (P3's finding 5 left it the store's call).
    pub fn start_ball(
        &self,
        player_id: &str,
        finding: &Finding,
        variant: Option<&str>,
        now: Timestamp,
    ) -> Result<PlayerGear, StoreError> {
        of_kind(finding, GearKind::Ball, "a ball played")?;
        sold_in(finding, variant)?;
        self.update(player_id, now, |gear| {
            if let Some(open) = gear.balls.last_mut().filter(|stint| stint.to.is_none()) {
                if open.finding_id == finding.finding_id && open.variant.as_deref() == variant {
                    return Ok(());
                }
                if now < open.from {
                    return Err(StoreError::Refused(format!(
                        "{now} is before the ball in play began, at {}: the clock has gone \
                         back, and the ball cannot end before it began",
                        open.from
                    )));
                }
                open.to = Some(now);
            }
            gear.balls.push(BallStint {
                finding_id: finding.finding_id.clone(),
                variant: variant.map(str::to_string),
                from: now,
                to: None,
            });
            Ok(())
        })
    }

    /// An id for a scan of one entry's head, unique in the golfer's gear file:
    /// `<YYYYMMDD>-<HHMMSS>-<player>-<club>` (the crate's `minted_id`).
    ///
    /// **Minted before the scan is added**, because the capture writes its images and its model to
    /// folders named by the id ([`Scan::images_path`], [`Scan::usdz_path`]) before there is a scan
    /// to record. Files first and the record second means a capture cut off leaves files no record
    /// names, never a record naming no file.
    pub fn mint_scan_id(&self, player_id: &str, club: ClubId, now: Timestamp) -> String {
        let held: BTreeSet<String> = self
            .get(player_id)
            .map(|gear| gear.scans.into_iter().map(|scan| scan.scan_id).collect())
            .unwrap_or_default();
        crate::minted_id(now, &format!("{player_id} {club}"), |id| held.contains(id))
    }

    /// Record a scan of one entry's head (C14), its files where its id puts them: the model at
    /// [`Scan::usdz_path`], and the capture images at [`Scan::images_path`] when `with_images`
    /// (a USDZ imported through the document picker came with none). Not fitted, and so not drawn
    /// (C15).
    pub fn add_scan(
        &self,
        player_id: &str,
        key: EntryKey,
        scan_id: &str,
        with_images: bool,
        captured_at: Timestamp,
        now: Timestamp,
    ) -> Result<PlayerGear, StoreError> {
        self.in_bag(player_id, key)?;
        self.update(player_id, now, |gear| {
            if gear.scans.iter().any(|scan| scan.scan_id == scan_id) {
                return Err(StoreError::Refused(format!(
                    "{scan_id:?} is already one of {player_id:?}'s scans, and a scan is added once"
                )));
            }
            gear.scans.push(Scan {
                scan_id: scan_id.to_string(),
                club: key.club,
                recorded_at: key.recorded_at,
                usdz: Scan::usdz_path(scan_id),
                images_dir: with_images.then(|| Scan::images_path(scan_id)),
                captured_at,
                fit: None,
            });
            Ok(())
        })
    }

    /// Set where a scan sits on the drawn shaft (C15): Swift's automatic fit, or the golfer's
    /// nudges composed into it. A fit the contract refuses (a number not finite, a rotation that is
    /// not one) is refused, and the file is left as it was.
    pub fn set_fit(
        &self,
        player_id: &str,
        scan_id: &str,
        fit: Fit,
        now: Timestamp,
    ) -> Result<PlayerGear, StoreError> {
        self.update(player_id, now, |gear| {
            let scan = gear
                .scans
                .iter_mut()
                .find(|scan| scan.scan_id == scan_id)
                .ok_or_else(|| no_scan(player_id, scan_id))?;
            scan.fit = Some(fit);
            Ok(())
        })
    }

    /// Draw this scan in place of the entry's head, or with `None` draw the head Rust generates
    /// ("Use the drawn head", C15). Either way any other scan drawn for the entry stops being drawn,
    /// and no scan is deleted. The scan must be of this entry, and fitted (the contract's rule).
    pub fn set_active_scan(
        &self,
        player_id: &str,
        key: EntryKey,
        scan_id: Option<&str>,
        now: Timestamp,
    ) -> Result<PlayerGear, StoreError> {
        self.update(player_id, now, |gear| {
            if let Some(id) = scan_id {
                let scan = gear
                    .scans
                    .iter()
                    .find(|scan| scan.scan_id == id)
                    .ok_or_else(|| no_scan(player_id, id))?;
                if scan.key() != key {
                    return Err(StoreError::Refused(format!(
                        "{id:?} is a scan of {}, not of {key}",
                        scan.key()
                    )));
                }
                if gear.active_scans.iter().any(|active| active == id) {
                    return Ok(());
                }
            }
            let PlayerGear {
                scans,
                active_scans,
                ..
            } = gear;
            active_scans.retain(|active| {
                !scans
                    .iter()
                    .any(|scan| scan.scan_id == *active && scan.key() == key)
            });
            active_scans.extend(scan_id.map(str::to_string));
            Ok(())
        })
    }

    /// Read, change, and write if anything changed, stamped `now`, under the lock. A golfer with
    /// no file starts from [`PlayerGear::new`], and a change that changes nothing writes nothing
    /// (the module doc's two sections on writing).
    fn update(
        &self,
        player_id: &str,
        now: Timestamp,
        change: impl FnOnce(&mut PlayerGear) -> Result<(), StoreError>,
    ) -> Result<PlayerGear, StoreError> {
        let _one = one_at_a_time();
        let before = match self.read(player_id)? {
            Some(gear) if gear.player_id != player_id => {
                return Err(StoreError::Refused(format!(
                    "{} holds {:?}'s gear, not {player_id:?}'s; refusing to overwrite it",
                    self.path_for(player_id).display(),
                    gear.player_id
                )))
            }
            Some(gear) => gear,
            None => PlayerGear::new(player_id, now),
        };
        let mut after = before.clone();
        change(&mut after)?;
        if after == before {
            return Ok(before);
        }
        after.updated_at = now;
        self.save(&after)?;
        Ok(after)
    }

    fn save(&self, gear: &PlayerGear) -> Result<(), StoreError> {
        gear.validate().map_err(StoreError::Invalid)?;
        let path = self.path_for(&gear.player_id);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        crate::write_atomically(gear, &path)?;
        Ok(())
    }

    /// The entry is in the golfer's bag, live or on the shelf.
    fn in_bag(&self, player_id: &str, key: EntryKey) -> Result<(), StoreError> {
        let held = BagStore::new(&self.root).get(player_id).is_some_and(|bag| {
            bag.entries
                .values()
                .chain(&bag.retired)
                .any(|entry| entry.spec.club == key.club && entry.recorded_at == key.recorded_at)
        });
        if held {
            return Ok(());
        }
        Err(StoreError::Refused(format!(
            "{key} is not in {player_id:?}'s bag, live or retired"
        )))
    }
}

fn of_kind(finding: &Finding, kind: GearKind, place: &str) -> Result<(), StoreError> {
    if finding.kind == kind {
        return Ok(());
    }
    Err(StoreError::Refused(format!(
        "{:?} is a {} finding, and {place} is chosen from a {kind} finding",
        finding.finding_id, finding.kind
    )))
}

fn sold_in(finding: &Finding, variant: Option<&str>) -> Result<(), StoreError> {
    match variant {
        Some(id) if finding.variant(id).is_none() => Err(StoreError::Refused(format!(
            "{:?} is sold in no variant {id:?}",
            finding.finding_id
        ))),
        _ => Ok(()),
    }
}

fn no_scan(player_id: &str, scan_id: &str) -> StoreError {
    StoreError::Refused(format!("{player_id:?} has no scan {scan_id:?}"))
}
