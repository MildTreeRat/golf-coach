//! The player's gear database: every [`Finding`] the lab has made, as the committed tree keeps them
//! and as the phone carries them, and which of the phone's two copies it reads. [M45 P4]
//!
//! ADR-039 clause 3, the M45 plan's C5 and C6. One reader per place a finding is kept:
//!
//! - [`read_tree`] — the tree the lab commits, `gear/findings/<kind>/<finding_id>.json`: one file
//!   per finding, so a sweep's diffs stay readable and two sessions never edit one file. Its
//!   per-file twin, [`check_tree`], is what `golf-lab gear-check` prints a line for each file from;
//! - [`read_bundle`] — the phone's copy, one [`GearDatabase`] that `golf-lab gear-bundle` makes of
//!   the tree (P5), bundled into each build and pushed over the cable (C16);
//! - [`newer`] — which of those two the phone reads.
//!
//! **No Python twin**: the gear was asked for after the pivot (ADR-034). Every finding read here
//! has met `contracts::gear`'s check on the way in, because its `Deserialize` validates.
//!
//! # A finding's file is where its id puts it
//!
//! `findings/<kind>/<finding_id>.json`, and a file anywhere else, or holding another id, is refused
//! by name: in another kind's folder, at the top, a folder deeper, or saved under a draft's name.
//! The plan's P4 asked for "a duplicate id" to be refused too, and in a tree **placement makes one
//! impossible**: two files holding one id would be one path. So the duplicate refusal is the
//! bundle's ([`GearDatabase::new`], [`read_bundle`]), where a list can hold one, and the tree's
//! danger is the other way round: two models whose names fold to one id (`contracts::gear`'s *The
//! id is derived*) are one file, the second written over the first. No reader can see that, so a
//! writer must look before it writes ([`path_in_tree`] says where).
//!
//! A file that is not `*.json`, or whose name starts with a dot, is not a finding and is passed
//! over: Finder leaves `.DS_Store` in every folder it opens. A tree with no `findings/` folder is an
//! empty database, which is what the tree is before P6 seeds it, since git keeps no empty folder.
//!
//! # Newer wins, and a copy that does not read loses
//!
//! C6: the phone reads the pushed copy only when its revision is higher than the bundled one's,
//! and the bundled copy otherwise, a tie included (the build carries it, so it is the one known to
//! match the build). **A pushed copy this build cannot read loses as an older one does** (P2's
//! finding 6): every shape in a finding refuses a key it does not know, so a database pushed by a
//! newer lab is refused here, and the golfer keeps the bundled database rather than none.
//! [`Newer::passed_over`] says why a pushed copy lost, for the screen that shows which is read.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use contracts::gear::Finding;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::StoreError;

/// The folder under the tree's root (`gear/`) that holds the findings, one folder per kind.
pub const FINDINGS_DIR: &str = "findings";

/// Where the pushed copy sits under the phone's data root (`<Documents>/processed/`), relative to
/// it: `gear/findings.json`, beside `request_store::REQUESTS_DIR` and C14's `gear/scans/`, so one
/// folder under one root holds every gear file the phone keeps, and the facade, which is handed
/// that root and nothing above it, finds the copy without reaching outside it. C16 wrote
/// `Documents/gear/findings.json`, beside the data root, and P4's finding 5 left the choice to P22,
/// which made it. `golf-lab gear-push` (P35) copies here. [M45 P22]
pub const PUSHED_FILE: &str = "gear/findings.json";

/// The bundle's `schema_version` (C6): the shape of [`GearDatabase`] itself. A finding's own shape
/// has no version; a newer one is refused by its unknown keys (the module doc).
pub const SCHEMA_VERSION: u32 = 1;

/// The phone's copy of the findings (C5, C6): the bundled `crates/app/gear_db.json` and the pushed
/// `findings.json` are both this.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearDatabase {
    /// [`SCHEMA_VERSION`].
    pub schema_version: u32,
    /// Raised by one by each `gear-bundle` run that changes the bundle (C6), and what [`newer`]
    /// compares.
    pub revision: u64,
    /// By `finding_id`, each once.
    pub findings: Vec<Finding>,
}

impl GearDatabase {
    /// A database at this revision, its findings sorted by id. Refused if two share an id.
    pub fn new(revision: u64, mut findings: Vec<Finding>) -> Result<GearDatabase, StoreError> {
        sort_by_id(&mut findings);
        refuse_duplicates(&findings)?;
        Ok(GearDatabase {
            schema_version: SCHEMA_VERSION,
            revision,
            findings,
        })
    }

    /// The finding with this id.
    pub fn get(&self, finding_id: &str) -> Option<&Finding> {
        self.findings
            .iter()
            .find(|finding| finding.finding_id == finding_id)
    }
}

/// Where a finding's file is kept, relative to [`FINDINGS_DIR`]: `<kind>/<finding_id>.json`.
pub fn file_for(finding: &Finding) -> PathBuf {
    Path::new(finding.kind.as_str()).join(format!("{}.json", finding.finding_id))
}

/// Where a finding's file is kept in the tree at `root` (`gear/`). A writer looks here before it
/// writes, because a file already there with another make or model is two models folding to one id
/// (the module doc), which no reader can see once the second is written.
pub fn path_in_tree(root: &Path, finding: &Finding) -> PathBuf {
    root.join(FINDINGS_DIR).join(file_for(finding))
}

/// One finding file, held to the contract and to its name: the file must be `<kind>/<id>.json` of
/// the finding it holds. Read alone, so the folder above `<kind>/` is not checked (a tree's walk
/// checks it).
///
/// A file that does not parse, or that the contract refuses, is [`StoreError::Unreadable`] with
/// serde's message, which carries the contract's (the path that lacks a source, say).
pub fn read_finding(path: &Path) -> Result<Finding, StoreError> {
    let bytes = fs::read(path)?;
    let finding: Finding =
        serde_json::from_slice(&bytes).map_err(|error| StoreError::Unreadable {
            path: path.to_path_buf(),
            reason: error.to_string(),
        })?;
    let file = file_for(&finding);
    if !path.ends_with(&file) {
        return Err(misplaced(path, &finding, &file));
    }
    Ok(finding)
}

/// One file under `findings/`, and the finding it holds or why it holds none.
#[derive(Debug)]
pub struct FileCheck {
    pub path: PathBuf,
    pub outcome: Result<Finding, StoreError>,
}

/// Every `*.json` under `root/findings/`, by path, each read by [`read_finding`] and held to its
/// place in this tree: `findings/<kind>/<finding_id>.json` exactly. One outcome per file, so a
/// caller can say which files fail and which pass; [`read_tree`] is the all-or-nothing read.
///
/// No `findings/` folder is no files. A folder that cannot be listed is an error.
pub fn check_tree(root: &Path) -> Result<Vec<FileCheck>, StoreError> {
    let findings = root.join(FINDINGS_DIR);
    let mut files = Vec::new();
    collect_json(&findings, &mut files)?;
    files.sort();
    Ok(files
        .into_iter()
        .map(|path| {
            let outcome = read_finding(&path).and_then(|finding| {
                let file = file_for(&finding);
                match path.strip_prefix(&findings) {
                    Ok(relative) if relative == file => Ok(finding),
                    _ => Err(misplaced(&path, &finding, &file)),
                }
            });
            FileCheck { path, outcome }
        })
        .collect())
}

/// Every finding in the tree at `root` (`gear/`), sorted by id, or the first file's refusal.
pub fn read_tree(root: &Path) -> Result<Vec<Finding>, StoreError> {
    let mut findings = check_tree(root)?
        .into_iter()
        .map(|check| check.outcome)
        .collect::<Result<Vec<_>, _>>()?;
    sort_by_id(&mut findings);
    refuse_duplicates(&findings)?;
    Ok(findings)
}

/// A bundle's text as a [`GearDatabase`]: its schema version first, so a newer one is refused by
/// its version rather than by whichever unknown key serde meets first, then every finding through
/// the contract, then each id once.
pub fn read_bundle(text: &str) -> Result<GearDatabase, StoreError> {
    let value: Value = serde_json::from_str(text)
        .map_err(|error| StoreError::Refused(format!("the gear database is not JSON: {error}")))?;
    let version = value.get("schema_version").and_then(Value::as_u64);
    if version != Some(u64::from(SCHEMA_VERSION)) {
        return Err(StoreError::Refused(format!(
            "the gear database's schema_version is {}, and this build reads {SCHEMA_VERSION}",
            value
                .get("schema_version")
                .map_or_else(|| "missing".to_string(), Value::to_string)
        )));
    }
    let database: GearDatabase = serde_json::from_value(value).map_err(|error| {
        StoreError::Refused(format!("the gear database does not read: {error}"))
    })?;
    refuse_duplicates(&database.findings)?;
    Ok(database)
}

/// Which copy [`newer`] chose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// The copy built into the app.
    Bundled,
    /// The copy `golf-lab gear-push` copied onto the phone (C16).
    Pushed,
}

/// The database the phone reads, where it came from, and why a pushed copy lost if one did.
#[derive(Debug, Clone, PartialEq)]
pub struct Newer {
    pub database: GearDatabase,
    pub origin: Origin,
    /// Why a pushed copy that exists was not read: no newer than the bundled one, or not one this
    /// build reads. `None` when the pushed copy won, or there was none.
    pub passed_over: Option<String>,
}

/// C6: the pushed copy at `pushed` when it reads and its revision is higher than `bundled`'s, and
/// the bundled copy otherwise (the module doc's *Newer wins*). A missing pushed file is the normal
/// case before the first push and passes nothing over.
///
/// The only error is a bundled copy that does not read, which `crates/app`'s pin (P5) keeps from
/// ever shipping.
pub fn newer(bundled: &str, pushed: &Path) -> Result<Newer, StoreError> {
    let bundled = read_bundle(bundled)?;
    let lost = |database: GearDatabase, why: String| -> Result<Newer, StoreError> {
        Ok(Newer {
            database,
            origin: Origin::Bundled,
            passed_over: Some(why),
        })
    };
    let text = match fs::read_to_string(pushed) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(Newer {
                database: bundled,
                origin: Origin::Bundled,
                passed_over: None,
            })
        }
        Err(error) => return lost(bundled, format!("{}: {error}", pushed.display())),
    };
    match read_bundle(&text) {
        Ok(copy) if copy.revision > bundled.revision => Ok(Newer {
            database: copy,
            origin: Origin::Pushed,
            passed_over: None,
        }),
        Ok(copy) => {
            let why = format!(
                "the pushed copy is revision {}, no newer than the bundled revision {}",
                copy.revision, bundled.revision
            );
            lost(bundled, why)
        }
        Err(error) => lost(bundled, format!("{}: {error}", pushed.display())),
    }
}

fn sort_by_id(findings: &mut [Finding]) {
    findings.sort_by(|a, b| a.finding_id.cmp(&b.finding_id));
}

fn refuse_duplicates(findings: &[Finding]) -> Result<(), StoreError> {
    let mut seen = BTreeSet::new();
    match findings
        .iter()
        .find(|finding| !seen.insert(finding.finding_id.as_str()))
    {
        Some(twice) => Err(StoreError::Refused(format!(
            "{:?} appears twice, and the database holds a finding once",
            twice.finding_id
        ))),
        None => Ok(()),
    }
}

fn misplaced(path: &Path, finding: &Finding, file: &Path) -> StoreError {
    StoreError::Refused(format!(
        "{} holds {:?}, a {} finding, whose file is {}/{}",
        path.display(),
        finding.finding_id,
        finding.kind,
        FINDINGS_DIR,
        file.display()
    ))
}

/// Every `*.json` under `dir`, at any depth, but for names starting with a dot. A missing `dir` is
/// none.
fn collect_json(dir: &Path, into: &mut Vec<PathBuf>) -> Result<(), StoreError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    for entry in entries {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            collect_json(&path, into)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            into.push(path);
        }
    }
    Ok(())
}
