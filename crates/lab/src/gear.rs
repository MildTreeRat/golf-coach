//! `golf-lab gear-check` and `golf-lab gear-bundle`: the findings tree held to its contract, and
//! the phone's copy made of it. [M45 P5]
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

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use contracts::gear::Finding;
use storage::findings::{self, GearDatabase, FINDINGS_DIR};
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
        let checked = match given(path) {
            Ok(Given::File) => vec![check_file(path)],
            Ok(Given::Tree) => match check_tree(path) {
                Ok(checked) => checked,
                Err(error) => vec![Checked {
                    path: path.clone(),
                    outcome: Err(format!("could not be listed: {error}")),
                }],
            },
            Err(why) => vec![Checked {
                path: path.clone(),
                outcome: Err(why),
            }],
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
