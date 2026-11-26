//! `golf-lab gear-check` and `golf-lab gear-bundle`: the findings tree held to its contract, and
//! the phone's copy made of it [M45 P5]. `golf-lab gear-lookup`: the prod method's finding, held to
//! the same check before it reaches the tree [M45 P9]. `golf-lab gear-requests`: what golfers asked
//! the lab for, and the answer recorded [M45 P23].
//!
//! **No Python twin**: the gear was asked for after the pivot (ADR-034, ADR-039 clause 3). Both
//! verbs read the committed tree, `gear/findings/<kind>/<finding_id>.json` (the M45 plan's C5),
//! through `storage::findings`, and add the one thing that store leaves to them: **a finding's raw
//! folder** (D11, every lookup's whole raw answer kept beside it) must be there and hold a file.
//! The contract cannot see a folder and the store reads one file at a time, so this is the first
//! reader that knows a tree's root and can look.
//!
//! # `gear-check`: one line per file
//!
//! [`check`] takes files and trees. A tree is the folder holding `findings/` (`gear/`), and every
//! `*.json` under its `findings/` is checked in path order, as `storage::findings::check_tree` reads
//! them. A file is checked as `storage::findings::read_finding` reads it, against its own name and
//! its kind's folder, and must also sit in a `findings/` folder, since that is what names the tree
//! its raw folder is under. Each file is one line, `ok` or `refused` with the reason, the
//! contract's own words (`no source supports "clubs.7i.lie_deg"`), and a count closes the report.
//!
//! **A tree's `sweep.json`, when it has one, is one more line** after its findings ([`check_sweep`],
//! M45 P11): the sweep's list held to the rules its hand-editing writers keep, its `ok` line saying
//! how many items are in each state, so a sweep phase's closing check also catches a slipped edit.
//!
//! **So is each of a tree's answered requests**, `requests/<request_id>.json` ([`check_requests`],
//! M45 P23), after the sweep: read as the request store reads it, answered, by a finding of the kind
//! it asked for that this same check passed, and with its photo beside it if it names one. The
//! committed tree keeps only what the lab answered (C5), so one with no answer is refused, and a
//! refusal is the contract's own words, which name the shape and not the route (P3's finding 6).
//!
//! **A path that is not there is refused before any file is read, and so is a folder with no
//! `findings/` in it.** The store reads a missing `findings/` as an empty database, rightly for the
//! tree before P6 seeds it, but a checker handed the wrong folder (`gear/findings` itself, say)
//! would then pass nothing and say so cheerfully (P4's finding 3).
//!
//! # `gear-bundle`: the tree as the phone carries it
//!
//! [`bundle_of_tree`] makes `crates/app/gear_db.json` of the tree: every finding as `gear-check`
//! passes it, sorted by id, with the raw folders left out (the finding keeps its `raw_dir`, so a
//! reader at the lab can still find them), in a [`GearDatabase`] whose **revision is raised by one
//! only when the findings changed** (C6). A tree holding exactly the previous bundle's findings
//! keeps its revision, so a run that changes nothing writes nothing, and the phone's newer-wins
//! rule never sees a revision raised for no new fact. The previous bundle is the one at the path
//! being written, and one that does not read is never written over, because its revision is what
//! the next one must exceed.
//!
//! **The text is fixed here, once** (P4's finding 3): `serde_json`'s pretty form, two spaces, and a
//! final newline, so a sweep's commit diffs the bundle a finding at a time as it does the tree.
//! [`bundle_text`] is that form, and `crates/app/tests/gear_bundle.rs` pins that the committed
//! bundle is exactly what this module makes of the committed tree, so the two cannot drift.
//!
//! # `gear-lookup`: the prod method, and nothing reaches the tree unchecked [M45 P9]
//!
//! ADR-039 clause 1's prod method is `find_gear` in `src/golf_coach/clubs/lookup.py`, Claude with
//! the API's web tools (the plan's C11), because Python is where the LLM stays (ADR-035 clause 1).
//! [`gear_lookup`] spawns its entry, `python -m golf_coach.clubs.lookup`, as [`crate::coach`]
//! spawns the paragraph's, in the checkout's `.venv` and the repository's root, and reads the one
//! JSON object it prints ([`answer_from`]): a finding, a note with its kind, or a dry run's request.
//! The key is the entry's to read, so a run is a paid call and the user's (the plan's rule 5).
//!
//! **What comes back is a draft until `gear-check` passes it.** The entry writes its raw answer into
//! a draft folder under `target/gear-drafts/` (git-ignored, as the dev skill's drafts are), and this
//! module reads the finding through the contract, lays it out there as a tree, and checks that tree
//! with [`check_tree`], the raw folder included. Only a draft that passes moves into the tree, raw
//! folder first, so the tree never holds a refused file or a finding without its raw answer, and
//! the file is written in the bundle's form ([`finding_text`]). A refused draft stays where it is,
//! with what the contract said.
//!
//! **It writes over no finding**, the dev skill's rule: an item whose finding is in the tree (its
//! id, or for an item with no year any dated one, [`already_found`]) is not looked up, and a finding
//! whose id turns out to be in the tree after the lookup is refused and left in its draft. **A
//! not-found or empty answer keeps its raw folder in the tree** under the item's own id, which is
//! what `evals.club_spec --findings` grades as an abstention (the plan's P8 finding 10); every other
//! note (a refusal, a truncation, an error) leaves it in the draft, since a lookup that failed is
//! not an answer.
//!
//! An item is given by its make, model and year, or read from a golfer's request
//! ([`request_item`], through `storage::request_store`) or from the sweep's list ([`sweep_item`]).
//! A request is answered by the finding and left as it is: recording the answer is `golf-lab
//! gear-requests`' (P23), as the dev skill leaves it.
//!
//! # `gear-requests`: what golfers asked for, and the answer kept [M45 P23]
//!
//! D6: a golfer who cannot find something asks from the phone, `golf-lab import-export` merges the
//! request into the lab's folder (`data/processed/gear/requests/`), and the lab answers it there.
//! [`gear_requests`] **lists the open ones** (and with `--all` the answered too), each with what it
//! asked and, where the tree holds the id as asked already ([`already_found`]), the call that answers
//! it now. The foot names the two ways to find one: `/gear-lookup request ID`, the dev method on the
//! subscription and the usual way, or `golf-lab gear-lookup --method api --request ID`, the prod
//! method, a paid call never yet run on a real lookup (the plan's P10 finding 4).
//!
//! **`--answer REQUEST_ID FINDING_ID` records the answer**: the finding is read from the tree's
//! folder for the request's kind and held to `gear-check` ([`check_file`], its raw folder
//! included), the lab's copy is answered through `RequestStore::answer` (the same answer again writes
//! nothing, and another replaces it, so a wrong answer is corrected by answering again), and the
//! answered request is **kept in the tree**, `requests/` beside `findings/` (C5), photo first and the
//! request last as the store writes them, so the answer is committed with the finding it names. The
//! photo is committed with it, since a request reads the same in every folder (P3's finding 4) and the
//! dev method reads it there. The phone's own copy is not touched: it learns of the answer from the
//! database it reads (`crate::gear` in `crates/app`).
//!
//! # `gear-push`: the bundle onto the phone, and nothing else [M45 P35]
//!
//! D4: the database is bundled into each build **and can be pushed over the cable**, and the phone
//! reads whichever is newer (C6). [`gear_push`] copies a bundle (`crates/app/gear_db.json` unless
//! another is named) to the pushed copy's place, `storage::findings::PUSHED_FILE` below the phone's
//! data root (P22's finding 2): below a data root on this Mac (`--root`), the Simulator's app
//! container (`--simulator`, through `xcrun simctl get_app_container`), or a phone's
//! (`--device`, through `xcrun devicectl device copy to`). The container's data root is
//! [`CONTAINER_DATA_ROOT`], the folder Dart hands every facade call, and the app is found by
//! [`APP_BUNDLE_ID`], which `tests/gear.rs` holds to the Xcode project. **It never installs,
//! uninstalls or touches another file** (C16): one file is written, beside its own temporary name.
//!
//! **A bundle the phone would pass over is not pushed**: one that does not read as this build reads
//! it, since `storage::findings::newer` would keep the bundled copy over it. Nor is one older than
//! the copy already pushed, which would take the phone back to a database it had moved past; the
//! revision only rises at the lab (`gear-bundle`), so an older one is a push from the wrong checkout.
//! The same bytes again write nothing. Whether the phone then reads the push is its own rule: only a
//! copy newer than the one built into it, which the verb cannot see from here, so its line says
//! what it pushed and what it replaced, and the database's summary on the phone says which is read.
//!
//! **The device path is built and has never run** (D17): `devicectl`'s copy is the one
//! `app/tool/device_restore.sh` uses, which has, but not for one file into a folder the app may not
//! have made yet, and the copy already there is not read first, so the two refusals above are the
//! Simulator's and a root's only. `app/tool/gear_push.sh` is the Simulator's check: a bundle with
//! one more finding pushed between two launches of the app, and found by the second.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use contracts::gear::{finding_id, gear_slug, Finding, GearKind, GearRequest, MethodKind};
use contracts::Timestamp;
use serde_json::Value;
use storage::findings::{self, GearDatabase, FINDINGS_DIR};
use storage::request_store::RequestStore;
use storage::StoreError;

/// The tree's folder at the repository's root (C5).
pub const TREE_DIR: &str = "gear";

/// The bundle's path from the repository's root (C5): `crates/app` reads it by `include_str!`.
pub const BUNDLE_FILE: &str = "crates/app/gear_db.json";

/// The committed tree, found from this crate's source as the models are, from any directory.
pub fn default_tree() -> PathBuf {
    crate::repo_root().join(TREE_DIR)
}

/// The committed bundle.
pub fn default_bundle() -> PathBuf {
    crate::repo_root().join(BUNDLE_FILE)
}

/// One file checked: the finding it holds, or why it holds none, in the contract's words.
#[derive(Debug)]
pub struct Checked {
    pub path: PathBuf,
    pub outcome: Result<Finding, String>,
}

/// What a path given to `gear-check` or `gear-bundle` is, found before any file is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Given {
    /// A folder holding `findings/`.
    Tree,
    /// A file, checked alone.
    File,
}

/// Whether `path` can be checked, and as what. The `Err` is the usage error's sentence: the path is
/// not there, or it is a folder with no `findings/` in it.
pub fn given(path: &Path) -> Result<Given, String> {
    if path.is_file() {
        Ok(Given::File)
    } else if path.is_dir() {
        if path.join(FINDINGS_DIR).is_dir() {
            Ok(Given::Tree)
        } else {
            Err(format!(
                "{} holds no {FINDINGS_DIR}/ folder, so it is not a gear tree: give the tree's \
                 root (gear/) or a finding's file",
                path.display()
            ))
        }
    } else {
        Err(format!("{} not found", path.display()))
    }
}

/// Every finding file in the tree at `root`, in path order, each held to the contract, to its place
/// and to its raw folder. A tree with no `findings/` folder is no files (the store's rule, which
/// [`given`] keeps the verbs from relying on). A folder that cannot be listed is the error.
pub fn check_tree(root: &Path) -> Result<Vec<Checked>, StoreError> {
    Ok(findings::check_tree(root)?
        .into_iter()
        .map(|file| Checked {
            outcome: file
                .outcome
                .map_err(|error| reason(&error))
                .and_then(|finding| with_raw(root, finding)),
            path: file.path,
        })
        .collect())
}

/// One finding's file, checked alone: the contract, its name and its kind's folder, the
/// `findings/` folder above that, and the raw folder in the tree that folder names.
pub fn check_file(path: &Path) -> Checked {
    let outcome = findings::read_finding(path)
        .map_err(|error| reason(&error))
        .and_then(|finding| {
            let root = fs::canonicalize(path)
                .ok()
                .and_then(|file| tree_of(&file))
                .ok_or_else(|| {
                    format!(
                        "it is not in a {FINDINGS_DIR}/ folder, so no tree holds its raw folder: \
                         a finding's file is <tree>/{FINDINGS_DIR}/{}",
                        findings::file_for(&finding).display()
                    )
                })?;
            with_raw(&root, finding)
        });
    Checked {
        path: path.to_path_buf(),
        outcome,
    }
}

/// `gear-check`: every path checked as [`given`] found it, one line per file on `out`, then the
/// count. Exit 0 when every file passed and 1 when any was refused; the paths must already have
/// passed [`given`], whose refusals are the verb's usage errors (2).
pub fn check(paths: &[PathBuf], out: &mut impl Write) -> io::Result<u8> {
    let (mut passed, mut refused) = (0usize, 0usize);
    for path in paths {
        let (checked, sweep, requests) = match given(path) {
            Ok(Given::File) => (vec![check_file(path)], None, Vec::new()),
            Ok(Given::Tree) => match check_tree(path) {
                Ok(checked) => {
                    let sweep = check_sweep(path, &checked);
                    let requests = check_requests(path, &checked);
                    (checked, sweep, requests)
                }
                Err(error) => (
                    vec![Checked {
                        path: path.clone(),
                        outcome: Err(format!("could not be listed: {error}")),
                    }],
                    None,
                    Vec::new(),
                ),
            },
            Err(why) => (
                vec![Checked {
                    path: path.clone(),
                    outcome: Err(why),
                }],
                None,
                Vec::new(),
            ),
        };
        for file in checked {
            match &file.outcome {
                Ok(_) => {
                    passed += 1;
                    writeln!(out, "ok       {}", file.path.display())?;
                }
                Err(why) => {
                    refused += 1;
                    writeln!(out, "refused  {}: {why}", file.path.display())?;
                }
            }
        }
        // The sweep's list is one more file, after the findings it names (M45 P11).
        let sweep_path = path.join(SWEEP_FILE);
        match sweep {
            None => {}
            Some(Ok(summary)) => {
                passed += 1;
                writeln!(out, "ok       {}: {summary}", sweep_path.display())?;
            }
            Some(Err(why)) => {
                refused += 1;
                writeln!(out, "refused  {}: {why}", sweep_path.display())?;
            }
        }
        // Each answered request is one more file, after the findings it names (M45 P23).
        for (request, outcome) in requests {
            match outcome {
                Ok(summary) => {
                    passed += 1;
                    writeln!(out, "ok       {}: {summary}", request.display())?;
                }
                Err(why) => {
                    refused += 1;
                    writeln!(out, "refused  {}: {why}", request.display())?;
                }
            }
        }
    }
    writeln!(
        out,
        "{} checked: {passed} ok, {refused} refused",
        plural(passed + refused, "file")
    )?;
    Ok(u8::from(refused > 0))
}

/// Every finding in the tree at `root`, sorted by id, or every refusal in it, one per line. What
/// `gear-bundle` builds from and the pin reads, so a tree `gear-check` refuses is never bundled.
pub fn read_checked_tree(root: &Path) -> Result<Vec<Finding>, String> {
    let checked = check_tree(root).map_err(|error| format!("{}: {error}", root.display()))?;
    let total = checked.len();
    let (passed, refused): (Vec<_>, Vec<_>) =
        checked.into_iter().partition(|file| file.outcome.is_ok());
    if !refused.is_empty() {
        let lines: Vec<String> = refused
            .iter()
            .map(|file| {
                let why = file.outcome.as_ref().err().map_or("", String::as_str);
                format!("refused  {}: {why}", file.path.display())
            })
            .collect();
        return Err(format!(
            "{} of {} refused, so no bundle is made of the tree:\n{}",
            refused.len(),
            plural(total, "finding file"),
            lines.join("\n")
        ));
    }
    Ok(passed
        .into_iter()
        .filter_map(|file| file.outcome.ok())
        .collect())
}

/// The bundle's text: [`GearDatabase`] in `serde_json`'s pretty form with a final newline (the
/// module doc). The one spelling the verb writes and the pin compares.
pub fn bundle_text(database: &GearDatabase) -> String {
    let mut text = serde_json::to_string_pretty(database).expect("the gear database serializes");
    text.push('\n');
    text
}

/// What [`bundle_of_tree`] made, and how it stands against the bundle it would replace.
#[derive(Debug)]
pub struct Bundle {
    pub database: GearDatabase,
    /// [`bundle_text`] of `database`.
    pub text: String,
    /// The previous bundle's revision and its number of findings, `None` when there was none.
    pub previous: Option<(u64, usize)>,
    /// Whether the text differs from the previous bundle's, so that the file is to be written.
    /// Only a change of findings raises the revision; a reformatted copy of the same findings is
    /// rewritten at its own revision.
    pub write: bool,
}

/// The tree at `root` as a bundle, against `previous`, the text of the bundle it would replace
/// (`None` when there is none). No previous bundle stands for revision 0 with no findings, so an
/// empty tree's first bundle is revision 0 and a tree with findings starts at 1.
///
/// Refused when any file in the tree is ([`read_checked_tree`]), or when `previous` does not read,
/// since its revision is the one the new bundle must exceed and the phone compares by it (C6).
pub fn bundle_of_tree(root: &Path, previous: Option<&str>) -> Result<Bundle, String> {
    let found = read_checked_tree(root)?;
    let before = match previous {
        None => None,
        Some(text) => Some(findings::read_bundle(text).map_err(|error| {
            format!(
                "the bundle it would replace does not read, so its revision is unknown and it is \
                 not written over: {error}"
            )
        })?),
    };
    let (revision, findings_before) = before
        .as_ref()
        .map_or((0, &[][..]), |db| (db.revision, &db.findings[..]));
    let mut database = GearDatabase::new(revision, found).map_err(|error| error.to_string())?;
    if database.findings != findings_before {
        database.revision += 1;
    }
    let text = bundle_text(&database);
    Ok(Bundle {
        write: previous != Some(text.as_str()),
        previous: before.map(|db| (db.revision, db.findings.len())),
        database,
        text,
    })
}

/// `gear-bundle`'s request: the tree, the bundle written, and whether to write it.
#[derive(Debug, Clone)]
pub struct BundleRequest {
    pub tree: PathBuf,
    pub out: PathBuf,
    pub dry_run: bool,
}

/// `gear-bundle`: the tree made into a bundle and written over `out` when it differs, with one line
/// on `out_stream` saying what was done. Exit 0 written or already the tree, and 1 refused, with
/// every refusal on `err`. The tree must already have passed [`given`] as a tree.
pub fn gear_bundle(
    request: &BundleRequest,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    let previous = match fs::read_to_string(&request.out) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => {
            writeln!(err, "{}: {error}", request.out.display())?;
            return Ok(1);
        }
    };
    let bundle = match bundle_of_tree(&request.tree, previous.as_deref()) {
        Ok(bundle) => bundle,
        Err(why) => {
            writeln!(err, "{why}")?;
            return Ok(1);
        }
    };
    let now = format!(
        "revision {}, {}",
        bundle.database.revision,
        plural(bundle.database.findings.len(), "finding")
    );
    let was = bundle
        .previous
        .map_or("there was none".to_string(), |(revision, count)| {
            format!("was revision {revision}, {}", plural(count, "finding"))
        });
    let out_path = request.out.display();
    if !bundle.write {
        writeln!(
            out,
            "{out_path} is already the tree: {now}, and nothing was written"
        )?;
    } else if request.dry_run {
        writeln!(out, "would write {out_path}: {now} ({was})")?;
    } else {
        write_replacing(&request.out, bundle.text.as_bytes())?;
        writeln!(out, "wrote {out_path}: {now} ({was})")?;
    }
    Ok(0)
}

/// The tree a finding's file sits in: the folder above `findings/<kind>/`, or `None` when the file
/// is not in a `findings/` folder.
fn tree_of(file: &Path) -> Option<PathBuf> {
    let findings = file.parent()?.parent()?;
    if findings.file_name()? != FINDINGS_DIR {
        return None;
    }
    findings.parent().map(Path::to_path_buf)
}

/// The finding, if its raw folder under `root` is there and holds a file (D11). The folder's name
/// is the contract's (`raw/<finding_id>`, always), so only its presence is checked here.
fn with_raw(root: &Path, finding: Finding) -> Result<Finding, String> {
    let raw = root.join(&finding.raw_dir);
    if !raw.is_dir() {
        return Err(format!(
            "its raw folder {} is not there, and every finding keeps its raw answer beside it (D11)",
            finding.raw_dir
        ));
    }
    match holds_a_file(&raw) {
        Ok(true) => Ok(finding),
        Ok(false) => Err(format!(
            "its raw folder {} holds no file, and every finding keeps its raw answer beside it \
             (D11)",
            finding.raw_dir
        )),
        Err(error) => Err(format!(
            "its raw folder {} could not be listed: {error}",
            finding.raw_dir
        )),
    }
}

/// Whether a file that is not a dotfile is anywhere under `dir`: Finder's `.DS_Store` is no raw
/// answer.
fn holds_a_file(dir: &Path) -> io::Result<bool> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_file() || (path.is_dir() && holds_a_file(&path)?) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The refusal without the path the line already names: the store's `Unreadable` repeats it.
fn reason(error: &StoreError) -> String {
    match error {
        StoreError::Unreadable { reason, .. } => reason.clone(),
        other => other.to_string(),
    }
}

fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

/// Written beside `path` and renamed over it, so the build never reads half a bundle, as the
/// stores write theirs (`storage`'s `write_bytes_atomically`, which that crate keeps to itself).
fn write_replacing(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

/// A finding as the tree and the bundle write it: `serde_json`'s pretty form and a final newline,
/// which is the bundle's form for one finding (`gear/README.md`'s step 3, the dev skill's §5).
pub fn finding_text(finding: &Finding) -> String {
    let mut text = serde_json::to_string_pretty(finding).expect("a finding serializes");
    text.push('\n');
    text
}

// ------------------------------------------------------------------------- gear-lookup [M45 P9]

/// The prod method's entry, as `python -m` names it.
pub const LOOKUP_MODULE: &str = "golf_coach.clubs.lookup";

/// Where each lookup's draft is made, from the repository's root: git-ignored, as the dev skill's
/// `target/gear-drafts/<id>/` are.
pub const DRAFTS_DIR: &str = "target/gear-drafts";

/// The sweep's list in a tree (C5): M45 P11 writes it, and [`sweep_item`] reads one item of it.
pub const SWEEP_FILE: &str = "sweep.json";

/// The kinds of note whose raw answer is an abstention, kept in the tree under the item's id.
const ABSTENTIONS: [&str; 2] = ["not_found", "empty"];

/// One thing to look up: what the method is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub kind: GearKind,
    pub make: String,
    pub model: String,
    pub model_year: Option<i64>,
    /// The golfer's words, from a request. Empty otherwise.
    pub notes: String,
    /// The request this item came from, which the finding answers.
    pub request_id: Option<String>,
    /// The request's photo. Named and not sent: the prod method sends words (the module doc).
    pub photo: Option<PathBuf>,
}

impl Item {
    /// An item given by its make, model and year.
    pub fn given(kind: GearKind, make: &str, model: &str, model_year: Option<i64>) -> Item {
        Item {
            kind,
            make: make.to_string(),
            model: model.to_string(),
            model_year,
            notes: String::new(),
            request_id: None,
            photo: None,
        }
    }

    /// The id as asked: the finding's when the lookup names the model as it was asked, and the raw
    /// folder a not-found answer is kept under (the plan's P8 finding 10).
    pub fn id(&self) -> String {
        finding_id(self.kind, &self.make, &self.model, self.model_year)
    }
}

/// The finding already in the tree for `item`, if there is one: the file of its id, or for an item
/// with no year a dated one (`<id>-<yyyy>.json`), the earliest by name. The dev skill's §2 rule: a
/// lookup that dates an undated item writes that id, so the dated file is the same model.
pub fn already_found(tree: &Path, item: &Item) -> Option<PathBuf> {
    let folder = tree.join(FINDINGS_DIR).join(item.kind.as_str());
    let id = item.id();
    let exact = folder.join(format!("{id}.json"));
    if exact.is_file() {
        return Some(exact);
    }
    if item.model_year.is_some() {
        return None;
    }
    let mut dated: Vec<PathBuf> = fs::read_dir(&folder)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            let year = path
                .extension()
                .filter(|extension| *extension == "json")
                .and_then(|_| path.file_stem()?.to_str()?.strip_prefix(id.as_str()))
                .and_then(|rest| rest.strip_prefix('-'));
            year.is_some_and(|year| year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit()))
        })
        .collect();
    dated.sort();
    dated.into_iter().next()
}

/// Whether `path` can be `gear-lookup`'s tree: a folder holding `findings/`, an empty folder, or
/// none yet (made on the first write, as P10's `target/gear-prod/` is). A file, or a folder holding
/// other things and no `findings/` (`gear/findings` itself, say), is refused: the error is the
/// usage error's sentence.
pub fn lookup_tree(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    if !path.is_dir() {
        return Err(format!(
            "{} is a file, and a tree is a folder",
            path.display()
        ));
    }
    let empty = fs::read_dir(path)
        .map_err(|error| format!("{}: {error}", path.display()))?
        .next()
        .is_none();
    if empty || path.join(FINDINGS_DIR).is_dir() {
        Ok(())
    } else {
        Err(format!(
            "{} holds no {FINDINGS_DIR}/ folder and is not empty, so it is not a gear tree: give \
             the tree's root (gear/) or a folder to start one in",
            path.display()
        ))
    }
}

/// A golfer's request as an item, read from the first of `dirs` that holds it, through the request
/// store. A request that names no make or no model is refused: its id, and so whether it is already
/// found, cannot be known, and the dev method can read its words and photo instead.
pub fn request_item(dirs: &[PathBuf], request_id: &str) -> Result<Item, String> {
    for dir in dirs {
        let store = RequestStore::new(dir);
        let request = match store.read(request_id) {
            Ok(Some(request)) => request,
            Ok(None) => continue,
            Err(error) => return Err(error.to_string()),
        };
        return item_of_request(&store, &request);
    }
    let looked: Vec<String> = dirs.iter().map(|dir| dir.display().to_string()).collect();
    Err(format!(
        "no request {request_id:?} in {}",
        looked.join(" or ")
    ))
}

fn item_of_request(store: &RequestStore, request: &GearRequest) -> Result<Item, String> {
    for (name, value) in [("make", &request.make), ("model", &request.model)] {
        if contracts::gear::gear_slug(value).is_empty() {
            return Err(format!(
                "request {} names no {name}, so the api method cannot look it up: the dev method \
                 (/gear-lookup request {}) reads its words and photo",
                request.request_id, request.request_id
            ));
        }
    }
    Ok(Item {
        notes: request.notes.clone(),
        request_id: Some(request.request_id.clone()),
        photo: store.photo_path(request),
        ..Item::given(
            request.kind,
            &request.make,
            &request.model,
            request.model_year,
        )
    })
}

/// One item of the sweep's list, `<tree>/sweep.json`, by its id.
///
/// P11 writes that file, so this reads the least it can: `{"items": [{"id", "kind", "make",
/// "model", "model_year", "state"}]}`, the four states the dev skill reads (`todo`, `found`,
/// `not_found`, `seeded`), and only a `todo` item is looked up. An item without a `state` is `todo`.
pub fn sweep_item(tree: &Path, item_id: &str) -> Result<Item, String> {
    let path = tree.join(SWEEP_FILE);
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let sweep: Value = serde_json::from_str(&text)
        .map_err(|error| format!("{} does not read: {error}", path.display()))?;
    let item = sweep
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{} holds no \"items\" list", path.display()))?
        .iter()
        .find(|item| item.get("id").and_then(Value::as_str) == Some(item_id))
        .ok_or_else(|| format!("{} has no item {item_id:?}", path.display()))?;
    let state = item.get("state").and_then(Value::as_str).unwrap_or("todo");
    if state != "todo" {
        return Err(format!(
            "sweep item {item_id:?} is {state}, and only a todo item is looked up"
        ));
    }
    let text_of = |key: &str| {
        item.get(key)
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .ok_or_else(|| format!("sweep item {item_id:?} names no {key}"))
    };
    let kind: GearKind = serde_json::from_value(Value::String(text_of("kind")?.to_string()))
        .map_err(|_| format!("sweep item {item_id:?} is of no kind a finding has"))?;
    let model_year = match item.get("model_year") {
        None | Some(Value::Null) => None,
        Some(year) => Some(
            year.as_i64()
                .ok_or_else(|| format!("sweep item {item_id:?}'s model_year is not a year"))?,
        ),
    };
    Ok(Item::given(
        kind,
        text_of("make")?,
        text_of("model")?,
        model_year,
    ))
}

/// The states a sweep item is in, as the dev skill reads and writes them (its §1 and §5). An item
/// with no `state` is `todo`, as [`sweep_item`] reads it.
pub const SWEEP_STATES: [&str; 4] = ["todo", "found", "not_found", "seeded"];

/// How many of a refused sweep's broken rules its one line names before counting the rest.
const SWEEP_REFUSALS_SHOWN: usize = 10;

/// `<root>/sweep.json` held to the rules its writers keep, given the findings the same run checked:
/// `None` when the tree has no sweep (every scratch tree, and `gear/` before M45 P11), else its
/// summary (how many items in each state) or every rule it breaks, in one line.
///
/// **Why a check at all** (P5's finding 5 left it to P11): seven sweep phases (P39 to P45) set
/// hundreds of states by hand, between batches, and the skill runs `gear-check gear/` at each
/// close, so a slip in a hand edit is caught in the session that made it. The rules:
///
/// - every item names a `maker` (the sweep group the skill's `sweep <maker>` selects by), a `kind`
///   a finding has, a `make` and a `model`, and a `model_year` that is a year or null;
/// - its `id` is [`finding_id`] of those, the id as asked, so `gear-lookup --item` and the skill's
///   already-found rule ([`already_found`]) reach the same file, and no id is listed twice (two
///   models folding to one id would be one finding, P4's finding 2);
/// - its `state` is one of [`SWEEP_STATES`]: `found` and `seeded` name a `finding_id` this run
///   passed, of the item's kind, found by a web method and seeded by none (P6's finding 4);
///   `not_found` gives its `why` and names no finding; `todo` names no finding.
///
/// A `found` item's `finding_id` may differ from its `id`: a lookup that dates an undated item or
/// spells the model as the maker does writes the finding's own (the skill's §2). Other keys
/// (`type`, `source`, `note`) are the list's reading aids and are not held to anything here.
pub fn check_sweep(root: &Path, checked: &[Checked]) -> Option<Result<String, String>> {
    let path = root.join(SWEEP_FILE);
    if !path.exists() {
        return None;
    }
    Some(sweep_summary(&path, checked))
}

fn sweep_summary(path: &Path, checked: &[Checked]) -> Result<String, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("could not be read: {error}"))?;
    let sweep: Value =
        serde_json::from_str(&text).map_err(|error| format!("does not read: {error}"))?;
    let items = sweep
        .get("items")
        .and_then(Value::as_array)
        .ok_or("holds no \"items\" list")?;
    let passed: Vec<&Finding> = checked
        .iter()
        .filter_map(|file| file.outcome.as_ref().ok())
        .collect();
    let mut broken: Vec<String> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    let mut counts = [0usize; SWEEP_STATES.len()];
    for (index, item) in items.iter().enumerate() {
        let id = item.get("id").and_then(Value::as_str).unwrap_or("");
        let name = if id.is_empty() {
            format!("item {}", index + 1)
        } else {
            format!("item {id:?}")
        };
        if id.is_empty() {
            broken.push(format!("{name} names no id"));
        } else if seen.contains(&id) {
            broken.push(format!("{name} is listed twice"));
        } else {
            seen.push(id);
        }
        let text_of = |key: &str| {
            item.get(key)
                .and_then(Value::as_str)
                .filter(|text| !text.trim().is_empty())
        };
        for key in ["maker", "make", "model"] {
            if text_of(key).is_none() {
                broken.push(format!("{name} names no {key}"));
            }
        }
        let kind: Option<GearKind> = text_of("kind")
            .and_then(|kind| serde_json::from_value(Value::String(kind.to_string())).ok());
        if kind.is_none() {
            broken.push(format!("{name} is of no kind a finding has"));
        }
        let model_year = match item.get("model_year") {
            None | Some(Value::Null) => Some(None),
            Some(year) => year.as_i64().map(Some),
        };
        if model_year.is_none() {
            broken.push(format!("{name}'s model_year is not a year"));
        }
        if let (Some(kind), Some(make), Some(model), Some(model_year)) =
            (kind, text_of("make"), text_of("model"), model_year)
        {
            let asked = finding_id(kind, make, model, model_year);
            if !id.is_empty() && id != asked {
                broken.push(format!(
                    "{name} is not the id of its kind, make, model and year, which is {asked:?}"
                ));
            }
        }
        let state = match item.get("state") {
            None => "todo",
            Some(state) => state.as_str().unwrap_or(""),
        };
        let Some(at) = SWEEP_STATES.iter().position(|known| *known == state) else {
            broken.push(format!(
                "{name}'s state {state:?} is none of {}",
                SWEEP_STATES.join(", ")
            ));
            continue;
        };
        counts[at] += 1;
        let named = item.get("finding_id").and_then(Value::as_str);
        match state {
            "found" | "seeded" => match named {
                None => broken.push(format!("{name} is {state} and names no finding_id")),
                Some(finding) => {
                    let held = passed.iter().find(|held| held.finding_id == finding);
                    match held {
                        None => broken.push(format!(
                            "{name} is {state} as {finding:?}, which is no finding this check \
                             passed"
                        )),
                        Some(held) if Some(held.kind) != kind => broken.push(format!(
                            "{name} is {state} as {finding:?}, which is a {} finding",
                            held.kind.as_str()
                        )),
                        Some(held) if held.method.kind.reads_the_web() != (state == "found") => {
                            broken.push(format!(
                                "{name} is {state} as {finding:?}, whose method is {}: found is \
                                 a web method's finding and seeded is a seed's",
                                serde_json::to_string(&held.method.kind)
                                    .expect("a method kind serializes")
                            ))
                        }
                        Some(_) => {}
                    }
                }
            },
            _ => {
                if named.is_some() {
                    broken.push(format!("{name} is {state} and names a finding_id"));
                }
                let why = item
                    .get("why")
                    .and_then(Value::as_str)
                    .filter(|why| !why.trim().is_empty());
                if state == "not_found" && why.is_none() {
                    broken.push(format!("{name} is not_found and gives no why"));
                }
            }
        }
    }
    if !broken.is_empty() {
        let more = broken.len().saturating_sub(SWEEP_REFUSALS_SHOWN);
        broken.truncate(SWEEP_REFUSALS_SHOWN);
        let mut line = broken.join("; ");
        if more > 0 {
            line.push_str(&format!("; and {more} more"));
        }
        return Err(line);
    }
    let states: Vec<String> = SWEEP_STATES
        .iter()
        .zip(counts)
        .map(|(state, count)| format!("{count} {state}"))
        .collect();
    Ok(format!(
        "{} ({})",
        plural(items.len(), "item"),
        states.join(", ")
    ))
}

/// What `find_gear`'s entry answered.
#[derive(Debug, Clone, PartialEq)]
pub enum LookupAnswer {
    /// A finding, as the entry printed it, before the contract has read it.
    Found(Value),
    /// No finding: the note, and its kind (`not_found`, `refusal`, ..., or `failed` when the entry
    /// answered nothing readable).
    Note { note: String, outcome: String },
    /// `--dry-run`'s first request, sent nowhere.
    DryRun(Value),
}

/// Whatever looks an item up. [`ApiEntry`] in a run; a test answers for it, so no case spawns
/// Python or spends a call.
pub trait GearLookup {
    /// Look `item` up, with its raw answer written under `raw_dir`.
    fn look_up(&mut self, item: &Item, raw_dir: &Path) -> LookupAnswer;
}

/// The entry's choices that are the caller's: the model, C11's two-pass fallback, and a dry run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApiOptions {
    /// `None` is the entry's own, `GEAR_MODEL`.
    pub llm_model: Option<String>,
    pub two_pass: bool,
    pub dry_run: bool,
}

/// `find_gear`'s entry, run in the checkout's `.venv` ([`crate::coach`]'s module doc says why that
/// interpreter and only that one).
#[derive(Debug, Clone)]
pub struct ApiEntry {
    python: PathBuf,
    root: PathBuf,
    options: ApiOptions,
    calls: u64,
}

impl ApiEntry {
    /// The entry under the repository this crate was built from.
    pub fn configured(options: ApiOptions) -> Self {
        let root = crate::repo_root();
        Self::new(crate::coach::venv_python(&root), root, options)
    }

    pub fn new(python: impl Into<PathBuf>, root: impl Into<PathBuf>, options: ApiOptions) -> Self {
        ApiEntry {
            python: python.into(),
            root: root.into(),
            options,
            calls: 0,
        }
    }

    /// How many times the entry was started.
    pub fn calls(&self) -> u64 {
        self.calls
    }

    /// The command for one item: the entry's flags, and none it defaults itself.
    pub fn command(&self, item: &Item, raw_dir: &Path) -> Command {
        let mut command = Command::new(&self.python);
        command
            .arg("-m")
            .arg(LOOKUP_MODULE)
            .arg("--kind")
            .arg(item.kind.as_str())
            .arg("--make")
            .arg(&item.make)
            .arg("--model")
            .arg(&item.model);
        if let Some(year) = item.model_year {
            command.arg("--year").arg(year.to_string());
        }
        if !item.notes.trim().is_empty() {
            command.arg("--notes").arg(&item.notes);
        }
        command.arg("--raw-dir").arg(raw_dir);
        if let Some(model) = &self.options.llm_model {
            command.arg("--llm-model").arg(model);
        }
        if self.options.two_pass {
            command.arg("--two-pass");
        }
        if self.options.dry_run {
            command.arg("--dry-run");
        }
        command.current_dir(&self.root).stdin(Stdio::null());
        command
    }
}

impl GearLookup for ApiEntry {
    fn look_up(&mut self, item: &Item, raw_dir: &Path) -> LookupAnswer {
        if !self.python.is_file() {
            return LookupAnswer::Note {
                note: format!(
                    "no gear looked up: there is no Python interpreter at {}, where the lookup's \
                     entry runs (the checkout's .venv)",
                    self.python.display()
                ),
                outcome: "failed".to_string(),
            };
        }
        self.calls += 1;
        match self.command(item, raw_dir).output() {
            Ok(output) => answer_from(output.status.code(), &output.stdout, &output.stderr),
            Err(error) => failed(&format!(
                "{} would not start: {error}",
                self.python.display()
            )),
        }
    }
}

/// One run of the entry, its exit code, stdout and stderr, as an answer: `{"finding"}` or
/// `{"dry_run"}` with exit 0, `{"note", "outcome"}` with exit 2, and anything else a failure, as
/// [`crate::coach::answer_from`] reads the paragraph's entry.
pub fn answer_from(code: Option<i32>, stdout: &[u8], stderr: &[u8]) -> LookupAnswer {
    let parsed: Option<Value> = std::str::from_utf8(stdout)
        .ok()
        .and_then(|text| serde_json::from_str(text.trim()).ok());
    if let Some(Value::Object(answer)) = &parsed {
        match (code, answer.get("finding"), answer.get("dry_run")) {
            (Some(0), Some(finding @ Value::Object(_)), None) => {
                return LookupAnswer::Found(finding.clone())
            }
            (Some(0), None, Some(request @ Value::Object(_))) => {
                return LookupAnswer::DryRun(request.clone())
            }
            _ => {}
        }
        if let (Some(2), Some(Value::String(note)), Some(Value::String(outcome))) =
            (code, answer.get("note"), answer.get("outcome"))
        {
            return LookupAnswer::Note {
                note: note.clone(),
                outcome: outcome.clone(),
            };
        }
    }
    let code = code.map_or_else(|| "no exit code".to_string(), |code| format!("exit {code}"));
    let why = String::from_utf8_lossy(stderr)
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .map(str::to_string);
    failed(&match (parsed.is_some(), why) {
        (true, Some(why)) => format!("{code}, an answer that is not its JSON; {why}"),
        (true, None) => format!("{code}, an answer that is not its JSON"),
        (false, Some(why)) => format!("{code}: {why}"),
        (false, None) => format!("{code}, with nothing on stdout or stderr"),
    })
}

fn failed(why: &str) -> LookupAnswer {
    LookupAnswer::Note {
        note: format!("no gear looked up: the lookup's entry could not be used ({why})"),
        outcome: "failed".to_string(),
    }
}

/// `gear-lookup`'s request: the item, the tree a finding goes into, where drafts are made, and the
/// time that names this one's draft.
#[derive(Debug, Clone)]
pub struct LookupRequest {
    pub item: Item,
    pub tree: PathBuf,
    pub drafts: PathBuf,
    pub now: Timestamp,
}

/// `gear-lookup`: `item` looked up by `lookup`, and its finding written into the tree only after
/// `gear-check` passed its draft (the module doc), with what was done on `out`. Exit 0 a finding
/// written or a dry run printed, and 1 no finding: already in the tree, a note, or refused.
pub fn gear_lookup(
    request: &LookupRequest,
    lookup: &mut impl GearLookup,
    out: &mut impl Write,
) -> io::Result<u8> {
    let item = &request.item;
    let id = item.id();
    if let Some(path) = already_found(&request.tree, item) {
        let was = match findings::read_finding(&path) {
            Ok(finding) if !finding.method.kind.reads_the_web() => "seeded",
            _ => "already found",
        };
        writeln!(
            out,
            "{id}: {was}, as {}, so it was not looked up (gear-lookup writes over no finding)",
            path.display()
        )?;
        return Ok(1);
    }
    if let Some(photo) = &item.photo {
        writeln!(
            out,
            "note: the request's photo {} is not sent, since the api method sends words; the dev \
             method reads it",
            photo.display()
        )?;
    }
    let draft = draft_dir(&request.drafts, &id, request.now);
    let answer_dir = draft.join("answer");
    match lookup.look_up(item, &answer_dir) {
        LookupAnswer::DryRun(sent) => {
            let text = serde_json::to_string_pretty(&sent).expect("a request serializes");
            writeln!(out, "{text}")?;
            Ok(0)
        }
        LookupAnswer::Note { note, outcome } => {
            noted(request, &id, &draft, &answer_dir, &note, &outcome, out)
        }
        LookupAnswer::Found(value) => found(request, &draft, &answer_dir, value, out),
    }
}

/// `<drafts>/api-<id>-<UTC stamp>`, with `-2` and on when that one is taken.
fn draft_dir(drafts: &Path, id: &str, now: Timestamp) -> PathBuf {
    let stamp: String = now
        .to_string()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    let base = drafts.join(format!("api-{id}-{stamp}"));
    if !base.exists() {
        return base;
    }
    (2..)
        .map(|n| drafts.join(format!("api-{id}-{stamp}-{n}")))
        .find(|candidate| !candidate.exists())
        .expect("some suffix is free")
}

/// No finding: the note, and where its raw answer is kept (the module doc).
fn noted(
    request: &LookupRequest,
    id: &str,
    draft: &Path,
    answer_dir: &Path,
    note: &str,
    outcome: &str,
    out: &mut impl Write,
) -> io::Result<u8> {
    let has_raw = answer_dir.is_dir() && holds_a_file(answer_dir).unwrap_or(false);
    if has_raw && ABSTENTIONS.contains(&outcome) {
        let kept = request.tree.join("raw").join(id);
        if kept.exists() {
            writeln!(out, "not found {id}: {note}")?;
            writeln!(
                out,
                "  its raw answer is kept at {}, since {} is already in the tree",
                answer_dir.display(),
                kept.display()
            )?;
            return Ok(1);
        }
        fs::create_dir_all(request.tree.join("raw"))?;
        fs::rename(answer_dir, &kept)?;
        let _ = fs::remove_dir(draft);
        writeln!(out, "not found {id}: {note}")?;
        writeln!(
            out,
            "  its raw answer is {}, which `evals.club_spec --findings` grades as an abstention",
            kept.display()
        )?;
        return Ok(1);
    }
    writeln!(out, "no finding for {id} ({outcome}): {note}")?;
    if has_raw {
        writeln!(out, "  its raw answer is kept at {}", answer_dir.display())?;
    }
    Ok(1)
}

/// A finding: read by the contract, laid out as a draft tree, checked as `gear-check` checks a
/// tree, and only then moved in, raw folder first (the module doc).
fn found(
    request: &LookupRequest,
    draft: &Path,
    answer_dir: &Path,
    value: Value,
    out: &mut impl Write,
) -> io::Result<u8> {
    let refuse = |why: String, out: &mut dyn Write| -> io::Result<u8> {
        fs::create_dir_all(draft)?;
        let text = serde_json::to_string_pretty(&value).expect("a value serializes");
        fs::write(draft.join("refused.json"), format!("{text}\n"))?;
        writeln!(out, "refused {}: {why}", request.item.id())?;
        writeln!(out, "  the draft is kept at {}", draft.display())?;
        Ok(1)
    };
    let finding: Finding = match serde_json::from_value(value.clone()) {
        Ok(finding) => finding,
        Err(error) => return refuse(format!("the answer is not a finding: {error}"), out),
    };
    if finding.method.kind != MethodKind::Api {
        return refuse(
            format!(
                "the api method answered with a finding made by {}",
                finding.method.provenance_source()
            ),
            out,
        );
    }
    let id = finding.finding_id.clone();
    let in_tree = findings::path_in_tree(&request.tree, &finding);
    if in_tree.exists() || request.tree.join(&finding.raw_dir).exists() {
        return refuse(
            format!(
                "{id} is already in the tree ({} or its raw folder), and gear-lookup writes over no \
                 finding",
                in_tree.display()
            ),
            out,
        );
    }

    let draft_raw = draft.join(&finding.raw_dir);
    let draft_file = findings::path_in_tree(draft, &finding);
    fs::create_dir_all(draft_raw.parent().expect("raw/<id> has a parent"))?;
    if answer_dir.is_dir() {
        fs::rename(answer_dir, &draft_raw)?;
    }
    fs::create_dir_all(draft_file.parent().expect("a finding's file has a folder"))?;
    fs::write(&draft_file, finding_text(&finding))?;
    match check_tree(draft) {
        Ok(checked) if checked.len() == 1 && checked[0].outcome.is_ok() => {}
        Ok(checked) => {
            let why: Vec<String> = checked
                .iter()
                .filter_map(|file| file.outcome.as_ref().err().cloned())
                .collect();
            writeln!(out, "refused {id}: {}", why.join("; "))?;
            writeln!(out, "  the draft is kept at {}", draft.display())?;
            return Ok(1);
        }
        Err(error) => {
            writeln!(out, "refused {id}: the draft could not be listed: {error}")?;
            writeln!(out, "  the draft is kept at {}", draft.display())?;
            return Ok(1);
        }
    }

    let raw = request.tree.join(&finding.raw_dir);
    fs::create_dir_all(raw.parent().expect("raw/<id> has a parent"))?;
    fs::rename(&draft_raw, &raw)?;
    fs::create_dir_all(in_tree.parent().expect("a finding's file has a folder"))?;
    fs::rename(&draft_file, &in_tree)?;
    for folder in [
        draft_file.parent().map(Path::to_path_buf),
        Some(draft.join(FINDINGS_DIR)),
        draft_raw.parent().map(Path::to_path_buf),
        Some(draft.to_path_buf()),
    ]
    .into_iter()
    .flatten()
    {
        let _ = fs::remove_dir(folder);
    }
    writeln!(
        out,
        "found {id}: {} ({}, {}), checked as gear-check checks it",
        in_tree.display(),
        plural(finding.value_paths().len(), "value"),
        plural(finding.sources.len(), "page")
    )?;
    if let Some(request_id) = &request.item.request_id {
        writeln!(
            out,
            "  it answers request {request_id}, which is left as it was: golf-lab gear-requests \
             records the answer (M45 P23)"
        )?;
    }
    Ok(0)
}

// ---------------------------------------------------------------------- gear-requests [M45 P23]

/// The requests' folder below a gear tree: the committed tree's answered requests (C5), and below
/// the lab's `data/processed/gear/` every request `import-export` merged.
pub const REQUESTS_FOLDER: &str = "requests";

/// Every answered request a tree keeps, `<root>/requests/*.json` in name order, each with its `ok`
/// summary or why it is refused (the module doc's `gear-check`). A tree with no `requests/` keeps
/// none. `checked` is the tree's findings as this same check judged them, so an answer must name a
/// finding that passed, which is the kind the request asked for.
pub fn check_requests(root: &Path, checked: &[Checked]) -> Vec<(PathBuf, Result<String, String>)> {
    let dir = root.join(REQUESTS_FOLDER);
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut ids: Vec<String> = entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .filter_map(|name| name.strip_suffix(".json").map(str::to_string))
        .collect();
    ids.sort();
    let store = RequestStore::new(&dir);
    let passed: Vec<&Finding> = checked
        .iter()
        .filter_map(|file| file.outcome.as_ref().ok())
        .collect();
    ids.into_iter()
        .map(|id| {
            let outcome = store
                .read(&id)
                .map_err(|error| reason(&error))
                .and_then(|request| request.ok_or_else(|| "it is no longer there".to_string()))
                .and_then(|request| answered_in_tree(&store, &request, &passed));
            (store.path_for(&id), outcome)
        })
        .collect()
}

fn answered_in_tree(
    store: &RequestStore,
    request: &GearRequest,
    passed: &[&Finding],
) -> Result<String, String> {
    let Some(answer) = &request.answered_by else {
        return Err(
            "it is not answered, and a tree keeps only the requests the lab answered (golf-lab \
             gear-requests --answer)"
                .to_string(),
        );
    };
    if !passed
        .iter()
        .any(|finding| finding.finding_id == *answer && finding.kind == request.kind)
    {
        return Err(format!(
            "it is answered by {answer}, which is no {} finding this check passed in the tree",
            request.kind
        ));
    }
    if let (Some(photo), Some(path)) = (&request.photo, store.photo_path(request)) {
        if !path.is_file() {
            return Err(format!(
                "it names its photo {photo}, which is not beside it"
            ));
        }
    }
    Ok(format!("answered by {answer}"))
}

/// What `gear-requests` does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestsAction {
    /// The open requests, and with `all` the answered ones too.
    List { all: bool },
    /// Record that the finding answers the request.
    Answer {
        request_id: String,
        finding_id: String,
    },
}

/// One `gear-requests` run, its directories resolved by the binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestsRequest {
    /// The lab's requests, where `import-export` merges them.
    pub requests_dir: PathBuf,
    /// The findings tree an answer is read from and its answered request kept in.
    pub tree: PathBuf,
    pub action: RequestsAction,
}

/// Run `gear-requests` (the module doc), the report to `out` and every refusal to `err`, and answer
/// its exit code: 0 listed or answered, 1 an answer refused. An `Err` is a report or a copy into
/// the tree that could not be written.
pub fn gear_requests(
    request: &RequestsRequest,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    match &request.action {
        RequestsAction::List { all } => list_requests(request, *all, out),
        RequestsAction::Answer {
            request_id,
            finding_id,
        } => answer_request(request, request_id, finding_id, out, err),
    }
}

fn list_requests(request: &RequestsRequest, all: bool, out: &mut impl Write) -> io::Result<u8> {
    let store = RequestStore::new(&request.requests_dir);
    let requests = store.list_all();
    writeln!(out, "Requests in {}", request.requests_dir.display())?;
    let (mut open, mut answered) = (0usize, 0usize);
    for asked in &requests {
        let what = asked_words(asked);
        match &asked.answered_by {
            Some(finding_id) => {
                answered += 1;
                if all {
                    writeln!(
                        out,
                        "  answered  {}: {what}, by {finding_id}",
                        asked.request_id
                    )?;
                }
            }
            None => {
                open += 1;
                writeln!(out, "  open      {}: {what}", asked.request_id)?;
                if let Some(photo) = store.photo_path(asked) {
                    writeln!(out, "            photo {}", photo.display())?;
                }
                let found = (!gear_slug(&asked.make).is_empty()
                    && !gear_slug(&asked.model).is_empty())
                .then(|| {
                    let item = Item::given(asked.kind, &asked.make, &asked.model, asked.model_year);
                    already_found(&request.tree, &item)
                })
                .flatten();
                if let Some(file) = found.as_deref().and_then(Path::file_stem) {
                    let finding_id = file.to_string_lossy();
                    writeln!(
                        out,
                        "            the tree holds {finding_id} already: golf-lab gear-requests \
                         --answer {} {finding_id}",
                        asked.request_id
                    )?;
                }
            }
        }
    }
    writeln!(out, "{open} open, {answered} answered")?;
    if open > 0 {
        writeln!(
            out,
            "To answer one, find it with /gear-lookup request ID (the dev method, on the \
             subscription, and the usual way) or golf-lab gear-lookup --method api --request ID (the \
             prod method, a paid call never yet run on a real lookup: add --two-pass if it answers \
             400), then record it with golf-lab gear-requests --answer ID FINDING_ID."
        )?;
    }
    Ok(0)
}

/// What a request asked for, in a line: its kind, and the golfer's words.
fn asked_words(request: &GearRequest) -> String {
    let named: Vec<&str> = [request.make.trim(), request.model.trim()]
        .into_iter()
        .filter(|word| !word.is_empty())
        .collect();
    let mut what = if named.is_empty() {
        format!("{}, no maker or model named", request.kind)
    } else {
        format!("{}, {}", request.kind, named.join(" "))
    };
    if let Some(year) = request.model_year {
        what.push_str(&format!(" ({year})"));
    }
    if !request.notes.trim().is_empty() {
        what.push_str(&format!(", {:?}", request.notes.trim()));
    }
    what
}

fn answer_request(
    request: &RequestsRequest,
    request_id: &str,
    finding_id: &str,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    const VERB: &str = "golf-lab gear-requests";
    let lab = RequestStore::new(&request.requests_dir);
    let asked = match lab.read(request_id) {
        Ok(Some(asked)) => asked,
        Ok(None) => {
            writeln!(
                err,
                "{VERB}: there is no request {request_id:?} in {}, so nothing was answered",
                request.requests_dir.display()
            )?;
            return Ok(1);
        }
        Err(error) => {
            writeln!(err, "{VERB}: {error}, so nothing was answered")?;
            return Ok(1);
        }
    };
    let photo = lab.photo_path(&asked);
    if let Some(photo) = photo.as_ref().filter(|photo| !photo.is_file()) {
        writeln!(
            err,
            "{VERB}: request {request_id} names its photo {}, which is not there, so nothing was \
             answered",
            photo.display()
        )?;
        return Ok(1);
    }
    let path = request
        .tree
        .join(FINDINGS_DIR)
        .join(asked.kind.as_str())
        .join(format!("{finding_id}.json"));
    if !path.is_file() {
        writeln!(
            err,
            "{VERB}: the tree holds no {} finding {finding_id} ({} is not there), and request \
             {request_id} asks for a {}, so nothing was answered",
            asked.kind,
            path.display(),
            asked.kind
        )?;
        return Ok(1);
    }
    let finding = match check_file(&path).outcome {
        Ok(finding) => finding,
        Err(why) => {
            writeln!(
                err,
                "{VERB}: refused  {}: {why}, so nothing was answered",
                path.display()
            )?;
            return Ok(1);
        }
    };
    let answered = match lab.answer(request_id, &finding) {
        Ok(answered) => answered,
        Err(error) => {
            writeln!(err, "{VERB}: {error}, so nothing was answered")?;
            return Ok(1);
        }
    };
    let title = match finding.model_year {
        Some(year) => format!("{} {} ({year})", finding.make, finding.model),
        None => format!("{} {}", finding.make, finding.model),
    };
    match asked.answered_by.as_deref() {
        Some(earlier) if earlier == finding_id => writeln!(
            out,
            "answered  {request_id} by {finding_id} ({title}) already"
        )?,
        Some(earlier) => writeln!(
            out,
            "answered  {request_id} by {finding_id} ({title}), which replaces {earlier}"
        )?,
        None => writeln!(out, "answered  {request_id} by {finding_id} ({title})")?,
    }

    // Into the tree, the photo before the request, as the store writes them.
    let kept = RequestStore::new(request.tree.join(REQUESTS_FOLDER));
    fs::create_dir_all(kept.dir())?;
    let mut copied = Vec::new();
    if let (Some(from), Some(to)) = (photo, kept.photo_path(&answered)) {
        if copy_unless_same(&from, &to)? {
            copied.push(to);
        }
    }
    let to = kept.path_for(request_id);
    if copy_unless_same(&lab.path_for(request_id), &to)? {
        copied.push(to);
    }
    if copied.is_empty() {
        writeln!(
            out,
            "kept      {} already, with nothing to write",
            kept.path_for(request_id).display()
        )?;
    } else {
        for path in &copied {
            writeln!(out, "kept      {}", path.display())?;
        }
        writeln!(
            out,
            "Commit {} with the finding it names.",
            kept.dir().display()
        )?;
    }
    Ok(0)
}

/// Copy `from` over `to` unless `to` holds its bytes already, and say whether it wrote.
fn copy_unless_same(from: &Path, to: &Path) -> io::Result<bool> {
    let bytes = fs::read(from)?;
    if fs::read(to).is_ok_and(|held| held == bytes) {
        return Ok(false);
    }
    write_replacing(to, &bytes)?;
    Ok(true)
}

// --------------------------------------------------------------------------- gear-push [M45 P35]

/// The app's bundle identifier, the Runner's `PRODUCT_BUNDLE_IDENTIFIER` in
/// `app/ios/Runner.xcodeproj/project.pbxproj`, by which `simctl` and `devicectl` find its data
/// container. `tests/gear.rs` holds it to the project file, so a renamed app fails a test here
/// rather than a push that finds nothing.
pub const APP_BUNDLE_ID: &str = "dev.golfcoach.lab";

/// The phone's data root inside the app's data container: `<Documents>/processed`, the root
/// `AppModel` (`app/lib/src/state/app_model.dart`) hands every facade call (the M38 plan's C7).
/// The pushed copy is `storage::findings::PUSHED_FILE` below it.
pub const CONTAINER_DATA_ROOT: &str = "Documents/processed";

/// Where `gear-push` copies the bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushTarget {
    /// A data root on this Mac, the folder a facade call is handed: the scratch roots the tests
    /// push into.
    Root(PathBuf),
    /// The app on a Simulator, the booted one when no device is named.
    Simulator(Option<String>),
    /// The app on a phone over the cable, by its identifier, name or UDID as `devicectl` takes it.
    /// Built and never yet run (the module doc).
    Device(String),
}

/// `gear-push`'s request: the bundle, where it goes, and whether to write it.
#[derive(Debug, Clone)]
pub struct PushRequest {
    pub bundle: PathBuf,
    pub target: PushTarget,
    pub dry_run: bool,
}

/// `xcrun`'s arguments asking for the app's data container on a Simulator, `booted` when `device`
/// is `None`.
pub fn simctl_container_args(device: Option<&str>) -> Vec<String> {
    [
        "simctl",
        "get_app_container",
        device.unwrap_or("booted"),
        APP_BUNDLE_ID,
        "data",
    ]
    .map(String::from)
    .to_vec()
}

/// The pushed copy's place inside the app's data container, as `devicectl` names a destination.
pub fn container_destination() -> String {
    format!("{CONTAINER_DATA_ROOT}/{}", findings::PUSHED_FILE)
}

/// `xcrun`'s arguments copying `bundle` over the pushed copy in the app's container on `device`.
/// The flags are `app/tool/device_restore.sh`'s, which copies a whole `Documents/` this way.
pub fn devicectl_copy_args(device: &str, bundle: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = ["devicectl", "device", "copy", "to", "--device", device]
        .map(OsString::from)
        .to_vec();
    args.push("--source".into());
    args.push(bundle.as_os_str().to_owned());
    for arg in [
        "--destination",
        &container_destination(),
        "--domain-type",
        "appDataContainer",
        "--domain-identifier",
        APP_BUNDLE_ID,
        "--quiet",
    ] {
        args.push(arg.into());
    }
    args
}

/// `gear-push`: the bundle checked and copied to the pushed copy's place (the module doc), with one
/// line on `out` saying what was done. Exit 0 pushed, held already, or a dry run said, and 1
/// refused, with every refusal on `err`.
pub fn gear_push(
    request: &PushRequest,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    let shown = request.bundle.display();
    let text = match fs::read_to_string(&request.bundle) {
        Ok(text) => text,
        Err(error) => {
            writeln!(err, "{shown}: {error}, so nothing was pushed")?;
            return Ok(1);
        }
    };
    let database = match findings::read_bundle(&text) {
        Ok(database) => database,
        Err(error) => {
            writeln!(
                err,
                "{shown} does not read as the phone reads a pushed copy, which would pass it \
                 over, so nothing was pushed: {error}"
            )?;
            return Ok(1);
        }
    };
    let what = format!(
        "revision {}, {}",
        database.revision,
        plural(database.findings.len(), "finding")
    );
    let root = match &request.target {
        PushTarget::Root(root) => root.clone(),
        PushTarget::Simulator(device) => match simulator_root(device.as_deref()) {
            Ok(root) => root,
            Err(why) => {
                writeln!(err, "{why}")?;
                return Ok(1);
            }
        },
        PushTarget::Device(device) => {
            return push_to_device(device, &request.bundle, &what, request.dry_run, out, err)
        }
    };
    let to = root.join(findings::PUSHED_FILE);
    let shown_to = to.display();
    let held = match fs::read(&to) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => {
            writeln!(err, "{shown_to}: {error}, so nothing was pushed")?;
            return Ok(1);
        }
    };
    let was = match held {
        None => "where there was none".to_string(),
        Some(bytes) if bytes == text.as_bytes() => {
            writeln!(
                out,
                "{shown_to} holds this bundle already: {what}, and nothing was written"
            )?;
            return Ok(0);
        }
        Some(bytes) => match String::from_utf8(bytes)
            .ok()
            .and_then(|held| findings::read_bundle(&held).ok())
        {
            Some(held) if held.revision > database.revision => {
                writeln!(
                    err,
                    "{shown_to} is revision {}, newer than {shown}'s revision {}, and pushing it \
                     would take the phone back to an older database, so nothing was pushed",
                    held.revision, database.revision
                )?;
                return Ok(1);
            }
            Some(held) => format!(
                "replacing revision {}, {}",
                held.revision,
                plural(held.findings.len(), "finding")
            ),
            None => "replacing a copy this build does not read".to_string(),
        },
    };
    if request.dry_run {
        writeln!(out, "would push {what} to {shown_to} ({was})")?;
        return Ok(0);
    }
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    write_replacing(&to, text.as_bytes())?;
    writeln!(out, "pushed {what} to {shown_to} ({was})")?;
    Ok(0)
}

/// The data root in the app's data container on a Simulator, from `simctl`, or why there is none.
fn simulator_root(device: Option<&str>) -> Result<PathBuf, String> {
    let which = device.map_or_else(
        || "the booted Simulator".to_string(),
        |device| format!("the Simulator {device}"),
    );
    let output = Command::new("xcrun")
        .args(simctl_container_args(device))
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("xcrun could not be run ({error}), so nothing was pushed"))?;
    if !output.status.success() {
        return Err(format!(
            "{which} has no data container for {APP_BUNDLE_ID} ({}): install the app there and \
             open it once, then push again. Nothing was pushed",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let container = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if container.is_empty() {
        return Err(format!(
            "simctl named no data container for {APP_BUNDLE_ID} on {which}, so nothing was pushed"
        ));
    }
    Ok(PathBuf::from(container).join(CONTAINER_DATA_ROOT))
}

/// The bundle onto a phone through `devicectl` (the module doc's *never run*).
fn push_to_device(
    device: &str,
    bundle: &Path,
    what: &str,
    dry_run: bool,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    let args = devicectl_copy_args(device, bundle);
    let place = format!("{APP_BUNDLE_ID}'s {} on {device}", container_destination());
    if dry_run {
        let spelled: Vec<String> = args
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        writeln!(
            out,
            "would push {what} to {place}, by xcrun {}",
            spelled.join(" ")
        )?;
        return Ok(0);
    }
    let output = match Command::new("xcrun")
        .args(&args)
        .stdin(Stdio::null())
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            writeln!(
                err,
                "xcrun could not be run ({error}), so nothing was pushed"
            )?;
            return Ok(1);
        }
    };
    if !output.status.success() {
        writeln!(
            err,
            "devicectl did not copy {} to {place}, so the phone holds what it held: {}",
            bundle.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        )?;
        return Ok(1);
    }
    writeln!(out, "pushed {what} to {place}")?;
    Ok(0)
}
