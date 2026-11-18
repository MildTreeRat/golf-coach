//! `golf-lab gear-check` and `golf-lab gear-bundle` on scratch trees. [M45 P5]
//!
//! **No vector and no Python twin** (`golf_lab::gear`'s module doc), so this is both verbs' gate,
//! run through the binary as a user runs them. It pins what the M45 plan's P5 asks for and what
//! P4's finding 3 left to it:
//!
//! - **`gear-check`**: one line a file and a count, `ok` or `refused` with the contract's words; a
//!   file in the wrong place refused by name; a finding whose raw folder is missing or empty
//!   refused (D11); a file checked alone, in its tree and out of one; and a path that is not there,
//!   or a folder holding no `findings/`, refused before any file is read;
//! - **`gear-bundle`**: an empty tree's first bundle at revision 0 and a tree with findings at 1,
//!   sorted by id with the raw folders left out; the same tree again writing nothing; a change of
//!   findings raising the revision by one, and only that; a tree `gear-check` refuses, or a bundle
//!   that does not read, refused with nothing written; and `--dry-run` writing nothing.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use contracts::club::ClubId;
use contracts::club_spec::ClubSpec;
use contracts::gear::{Appearance, Finding, GearKind, LookupMethod, MethodKind, Source};
use contracts::Timestamp;
use serde_json::Value;
use storage::findings::{path_in_tree, read_bundle};

fn golf_lab(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_golf-lab"))
        .args(args)
        .output()
        .expect("golf-lab runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn arg(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// A Titleist iron set of these slots and lofts, every loft on one page's table, as
/// `crates/storage/tests/gear.rs` builds it.
fn club_set(model: &str, year: i64, lofts: &[(ClubId, f64)]) -> Finding {
    let finding_id = contracts::gear::finding_id(GearKind::ClubSet, "Titleist", model, Some(year));
    let at = Timestamp::parse("2026-11-18T12:00:00Z").unwrap();
    Finding {
        raw_dir: format!("raw/{finding_id}"),
        finding_id,
        kind: GearKind::ClubSet,
        make: "Titleist".into(),
        model: model.into(),
        model_year: Some(year),
        variants: vec![],
        clubs: lofts
            .iter()
            .map(|&(club, loft)| ClubSpec {
                make: "Titleist".into(),
                model: model.into(),
                model_year: Some(year),
                loft_deg: Some(loft),
                ..ClubSpec::blank(club)
            })
            .collect(),
        bag: None,
        ball: None,
        appearance: Appearance::default(),
        sources: vec![Source {
            url: Some("https://www.titleist.com/golf-clubs".into()),
            title: "Specifications".into(),
            retrieved_at: at,
            fields: vec!["clubs.*".into(), "clubs.*.loft_deg".into()],
        }],
        method: LookupMethod {
            kind: MethodKind::Agent,
            tool: "claude-code".into(),
            model: "claude-opus-5-5".into(),
        },
        retrieved_at: at,
        notes: String::new(),
    }
}

fn t150() -> Finding {
    club_set(
        "T150",
        2023,
        &[(ClubId::SevenIron, 33.0), (ClubId::EightIron, 37.0)],
    )
}

fn t250() -> Finding {
    club_set("T250", 2025, &[(ClubId::SevenIron, 30.0)])
}

/// A scratch tree with an empty `findings/` folder: what `gear/` is once a sweep has removed its
/// last finding, and the tree the verbs accept where the store reads a missing folder as empty too.
fn tree() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("findings")).unwrap();
    dir
}

/// Writes `finding` where the tree keeps it, with a raw answer beside it, and answers its path.
fn put(root: &Path, finding: &Finding) -> PathBuf {
    let raw = root.join(&finding.raw_dir);
    fs::create_dir_all(&raw).unwrap();
    fs::write(raw.join("answer.json"), "{\"raw\": \"RAW-ANSWER-TEXT\"}").unwrap();
    put_bare(root, finding)
}

/// Writes `finding` alone, with no raw folder.
fn put_bare(root: &Path, finding: &Finding) -> PathBuf {
    let path = path_in_tree(root, finding);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, serde_json::to_string_pretty(finding).unwrap()).unwrap();
    path
}

// --- gear-check -------------------------------------------------------------------------------

#[test]
fn gear_check_prints_one_line_a_file_and_the_count() {
    let root = tree();
    let first = put(root.path(), &t150());
    let second = put(root.path(), &t250());
    let out = golf_lab(&["gear-check", arg(root.path())]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        format!(
            "ok       {}\nok       {}\n2 files checked: 2 ok, 0 refused\n",
            first.display(),
            second.display()
        )
    );
    assert!(out.stderr.is_empty());
}

#[test]
fn gear_check_refuses_a_file_in_the_contracts_words_and_still_checks_the_rest() {
    let root = tree();
    put(root.path(), &t250());
    // A lie the one source never listed: the contract's refusal names the path that lacks one.
    let path = put(root.path(), &t150());
    let mut value: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    value["clubs"][0]["lie_deg"] = Value::from(62.5);
    fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();

    let out = golf_lab(&["gear-check", arg(root.path())]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = text(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 3, "{stdout}");
    assert!(
        lines[0].starts_with(&format!("refused  {}: ", path.display())),
        "{stdout}"
    );
    assert!(
        lines[0].contains("no source supports \"clubs.7i.lie_deg\""),
        "{stdout}"
    );
    assert!(lines[1].starts_with("ok       "), "{stdout}");
    assert_eq!(lines[2], "2 files checked: 1 ok, 1 refused");
}

#[test]
fn gear_check_refuses_a_file_kept_under_another_name() {
    let root = tree();
    let right = put(root.path(), &t150());
    let wrong = right.with_file_name("draft.json");
    fs::rename(&right, &wrong).unwrap();
    let out = golf_lab(&["gear-check", arg(root.path())]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = text(&out.stdout);
    assert!(
        stdout.starts_with(&format!("refused  {}: ", wrong.display())),
        "{stdout}"
    );
    assert!(
        stdout.contains("whose file is findings/club_set/club-set-titleist-t150-2023.json"),
        "{stdout}"
    );
}

/// D11: every finding keeps its raw answer beside it, so a finding with no raw folder, or one
/// holding nothing but Finder's dotfile, is refused.
#[test]
fn gear_check_refuses_a_finding_whose_raw_folder_is_missing_or_empty() {
    let root = tree();
    let missing = put_bare(root.path(), &t150());
    let empty = put_bare(root.path(), &t250());
    let raw = root.path().join(&t250().raw_dir);
    fs::create_dir_all(raw.join("pages")).unwrap();
    fs::write(raw.join(".DS_Store"), "").unwrap();

    let out = golf_lab(&["gear-check", arg(root.path())]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stdout),
        format!(
            "refused  {}: its raw folder raw/club-set-titleist-t150-2023 is not there, and every \
             finding keeps its raw answer beside it (D11)\n\
             refused  {}: its raw folder raw/club-set-titleist-t250-2025 holds no file, and every \
             finding keeps its raw answer beside it (D11)\n\
             2 files checked: 0 ok, 2 refused\n",
            missing.display(),
            empty.display()
        )
    );

    // A file one folder down is a raw answer as well as one at the top.
    fs::write(raw.join("pages").join("specs.html"), "<table/>").unwrap();
    let out = golf_lab(&["gear-check", arg(root.path())]);
    assert!(text(&out.stdout).ends_with("2 files checked: 1 ok, 1 refused\n"));
}

/// A finding's file given alone is checked in the tree its `findings/` folder names, raw folder
/// included, and one that is in no `findings/` folder is refused, since no tree holds its raw.
#[test]
fn gear_check_checks_a_file_alone_in_its_tree() {
    let root = tree();
    let file = put(root.path(), &t150());
    let out = golf_lab(&["gear-check", arg(&file)]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));
    assert_eq!(
        text(&out.stdout),
        format!(
            "ok       {}\n1 file checked: 1 ok, 0 refused\n",
            file.display()
        )
    );

    fs::remove_dir_all(root.path().join(t150().raw_dir)).unwrap();
    let out = golf_lab(&["gear-check", arg(&file)]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stdout).contains("its raw folder raw/club-set-titleist-t150-2023 is not there")
    );

    let elsewhere = tempfile::tempdir().unwrap();
    let loose = elsewhere.path().join("club_set");
    fs::create_dir(&loose).unwrap();
    let loose = loose.join("club-set-titleist-t150-2023.json");
    fs::copy(&file, &loose).unwrap();
    let out = golf_lab(&["gear-check", arg(&loose)]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stdout).contains(
            "it is not in a findings/ folder, so no tree holds its raw folder: a finding's file \
             is <tree>/findings/club_set/club-set-titleist-t150-2023.json"
        ),
        "{}",
        text(&out.stdout)
    );
}

/// Each refusal exits 2 before any file is read: nothing is printed on stdout.
#[test]
fn gear_check_refuses_what_it_cannot_check() {
    let root = tree();
    put(root.path(), &t150());
    let findings = root.path().join("findings");
    let gone = root.path().join("gone");
    for (args, problem) in [
        (
            vec!["gear-check".to_string()],
            "golf-lab: gear-check: the following arguments are required: PATH".to_string(),
        ),
        (
            vec!["gear-check".into(), "--all".into()],
            "golf-lab: gear-check: unrecognized arguments: --all".into(),
        ),
        (
            vec![
                "gear-check".into(),
                arg(root.path()).into(),
                arg(&gone).into(),
            ],
            format!(
                "golf-lab: gear-check: {} not found, so no file was checked",
                gone.display()
            ),
        ),
        (
            vec!["gear-check".into(), arg(&findings).into()],
            format!(
                "golf-lab: gear-check: {} holds no findings/ folder, so it is not a gear tree: \
                 give the tree's root (gear/) or a finding's file, so no file was checked",
                findings.display()
            ),
        ),
    ] {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = golf_lab(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let stderr = text(&out.stderr);
        assert!(stderr.starts_with(&problem), "{args:?}: {stderr}");
    }
}

#[test]
fn gear_check_passes_an_empty_tree_with_a_count_of_none() {
    let root = tree();
    let out = golf_lab(&["gear-check", arg(root.path())]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out.stdout), "0 files checked: 0 ok, 0 refused\n");
}

// --- gear-bundle ------------------------------------------------------------------------------

fn bundle(root: &Path, out: &Path, extra: &[&str]) -> Output {
    let mut args = vec!["gear-bundle", arg(root), "--out", arg(out)];
    args.extend_from_slice(extra);
    golf_lab(&args)
}

/// The revision moves with the findings and nothing else: 0 for the empty tree's first bundle, one
/// up for each change of findings, and the same tree again writing nothing.
#[test]
fn gear_bundle_raises_the_revision_only_when_the_findings_change() {
    let root = tree();
    let scratch = tempfile::tempdir().unwrap();
    let out_path = scratch.path().join("gear_db.json");
    let shown = out_path.display();

    let out = bundle(root.path(), &out_path, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        format!("wrote {shown}: revision 0, 0 findings (there was none)\n")
    );
    assert_eq!(
        fs::read_to_string(&out_path).unwrap(),
        "{\n  \"schema_version\": 1,\n  \"revision\": 0,\n  \"findings\": []\n}\n"
    );

    put(root.path(), &t250());
    put(root.path(), &t150());
    let out = bundle(root.path(), &out_path, &[]);
    assert_eq!(
        text(&out.stdout),
        format!("wrote {shown}: revision 1, 2 findings (was revision 0, 0 findings)\n")
    );
    let written = fs::read_to_string(&out_path).unwrap();
    let database = read_bundle(&written).unwrap();
    assert_eq!(database.revision, 1);
    assert_eq!(database.findings, vec![t150(), t250()], "sorted by id");
    assert!(written.ends_with("}\n"), "one final newline");
    assert!(
        !written.contains("RAW-ANSWER-TEXT"),
        "the raw folders are left out"
    );
    assert!(written.contains("\"raw_dir\": \"raw/club-set-titleist-t150-2023\""));

    let out = bundle(root.path(), &out_path, &[]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        text(&out.stdout),
        format!("{shown} is already the tree: revision 1, 2 findings, and nothing was written\n")
    );
    assert_eq!(fs::read_to_string(&out_path).unwrap(), written);

    // A changed value is a change of findings, as an added or removed one is.
    let mut lofted = t250();
    lofted.clubs[0].loft_deg = Some(30.5);
    put(root.path(), &lofted);
    let out = bundle(root.path(), &out_path, &[]);
    assert_eq!(
        text(&out.stdout),
        format!("wrote {shown}: revision 2, 2 findings (was revision 1, 2 findings)\n")
    );

    fs::remove_file(path_in_tree(root.path(), &t150())).unwrap();
    let out = bundle(root.path(), &out_path, &[]);
    assert_eq!(
        text(&out.stdout),
        format!("wrote {shown}: revision 3, 1 finding (was revision 2, 2 findings)\n")
    );
    let database = read_bundle(&fs::read_to_string(&out_path).unwrap()).unwrap();
    assert_eq!(database.findings, vec![lofted]);
}

/// A tree's first bundle with findings in it starts at revision 1, so that any copy a phone could
/// hold from the empty database is older.
#[test]
fn gear_bundle_starts_a_tree_with_findings_at_revision_one() {
    let root = tree();
    put(root.path(), &t150());
    let scratch = tempfile::tempdir().unwrap();
    let out_path = scratch.path().join("gear_db.json");
    let out = bundle(root.path(), &out_path, &[]);
    assert_eq!(out.status.code(), Some(0));
    let database = read_bundle(&fs::read_to_string(&out_path).unwrap()).unwrap();
    assert_eq!(database.revision, 1);
}

/// The same findings in another layout are rewritten at their own revision: only a change of
/// findings is a new revision for the phone.
#[test]
fn gear_bundle_rewrites_a_reformatted_bundle_at_its_own_revision() {
    let root = tree();
    put(root.path(), &t150());
    let scratch = tempfile::tempdir().unwrap();
    let out_path = scratch.path().join("gear_db.json");
    bundle(root.path(), &out_path, &[]);
    let made = fs::read_to_string(&out_path).unwrap();
    let compact: Value = serde_json::from_str(&made).unwrap();
    fs::write(&out_path, compact.to_string()).unwrap();

    let out = bundle(root.path(), &out_path, &[]);
    assert_eq!(
        text(&out.stdout),
        format!(
            "wrote {}: revision 1, 1 finding (was revision 1, 1 finding)\n",
            out_path.display()
        )
    );
    assert_eq!(fs::read_to_string(&out_path).unwrap(), made);
}

#[test]
fn gear_bundle_dry_run_writes_nothing() {
    let root = tree();
    put(root.path(), &t150());
    let scratch = tempfile::tempdir().unwrap();
    let out_path = scratch.path().join("gear_db.json");
    let out = bundle(root.path(), &out_path, &["--dry-run"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        text(&out.stdout),
        format!(
            "would write {}: revision 1, 1 finding (there was none)\n",
            out_path.display()
        )
    );
    assert!(!out_path.exists());
}

/// A tree `gear-check` refuses is never bundled, and every refusal is named on stderr.
#[test]
fn gear_bundle_refuses_a_tree_gear_check_refuses_and_writes_nothing() {
    let root = tree();
    put(root.path(), &t250());
    let bare = put_bare(root.path(), &t150());
    let scratch = tempfile::tempdir().unwrap();
    let out_path = scratch.path().join("gear_db.json");
    fs::write(&out_path, "kept").unwrap();
    let out = bundle(root.path(), &out_path, &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with("1 of 2 finding files refused, so no bundle is made of the tree:\n"),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!(
            "refused  {}: its raw folder raw/club-set-titleist-t150-2023 is not there",
            bare.display()
        )),
        "{stderr}"
    );
    assert_eq!(fs::read_to_string(&out_path).unwrap(), "kept");
}

/// The revision a new bundle must exceed is the old one's, so an old one that does not read is
/// never written over.
#[test]
fn gear_bundle_refuses_to_write_over_a_bundle_it_cannot_read() {
    let root = tree();
    let scratch = tempfile::tempdir().unwrap();
    let out_path = scratch.path().join("gear_db.json");
    let newer = "{\"schema_version\": 2, \"revision\": 9, \"findings\": []}";
    fs::write(&out_path, newer).unwrap();
    let out = bundle(root.path(), &out_path, &[]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        "the bundle it would replace does not read, so its revision is unknown and it is not \
         written over: the gear database's schema_version is 2, and this build reads 1\n"
    );
    assert_eq!(fs::read_to_string(&out_path).unwrap(), newer);
}

#[test]
fn gear_bundle_refuses_what_is_not_a_tree() {
    let root = tree();
    let file = put(root.path(), &t150());
    let findings = root.path().join("findings");
    let gone = root.path().join("gone");
    for (args, problem) in [
        (
            vec!["gear-bundle".to_string(), arg(&gone).into()],
            format!(
                "golf-lab: gear-bundle: {} not found, so no bundle was made",
                gone.display()
            ),
        ),
        (
            vec!["gear-bundle".into(), arg(&findings).into()],
            format!(
                "golf-lab: gear-bundle: {} holds no findings/ folder",
                findings.display()
            ),
        ),
        (
            vec!["gear-bundle".into(), arg(&file).into()],
            format!(
                "golf-lab: gear-bundle: {} is a file, and a bundle is made of a tree",
                file.display()
            ),
        ),
        (
            vec![
                "gear-bundle".into(),
                arg(root.path()).into(),
                "--out".into(),
            ],
            "golf-lab: gear-bundle: argument --out: expected one argument".into(),
        ),
        (
            vec![
                "gear-bundle".into(),
                arg(root.path()).into(),
                "extra".into(),
            ],
            "golf-lab: gear-bundle: unrecognized arguments: extra".into(),
        ),
    ] {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = golf_lab(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let stderr = text(&out.stderr);
        assert!(stderr.starts_with(&problem), "{args:?}: {stderr}");
    }
}
