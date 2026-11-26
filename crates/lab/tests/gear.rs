//! `golf-lab gear-check` and `golf-lab gear-bundle` on scratch trees. [M45 P5]
//!
//! **No vector and no Python twin** (`golf_lab::gear`'s module doc), so this is both verbs' gate,
//! run through the binary as a user runs them. It pins what the M45 plan's P5 asks for and what
//! P4's finding 3 left to it:
//!
//! - **`gear-check`**: one line a file and a count, `ok` or `refused` with the contract's words; a
//!   file in the wrong place refused by name; a finding whose raw folder is missing or empty
//!   refused (D11); a file checked alone, in its tree and out of one; and a path that is not there,
//!   or a folder holding no `findings/`, refused before any file is read; and a tree's
//!   `sweep.json` as one more line, its states counted or every broken rule named [M45 P11];
//! - **`gear-bundle`**: an empty tree's first bundle at revision 0 and a tree with findings at 1,
//!   sorted by id with the raw folders left out; the same tree again writing nothing; a change of
//!   findings raising the revision by one, and only that; a tree `gear-check` refuses, or a bundle
//!   that does not read, refused with nothing written; and `--dry-run` writing nothing;
//! - **`gear-requests`** [M45 P23]: the open requests listed with what each asked and the call that
//!   answers one the tree holds already; `--answer` recording the answer in the lab's folder and
//!   keeping the request and its photo in the tree, a second run writing nothing; every answer it
//!   cannot make refused with nothing written; and `gear-check` holding a tree's `requests/` to
//!   answered requests whose finding it passed and whose photo is beside them;
//! - **`gear-push`** [M45 P35]: a bundle laid where the phone reads a pushed copy, below a data root,
//!   and read there as the phone reads one; the same bytes again writing nothing; an older copy
//!   replaced and a newer one kept, with nothing written; a bundle the phone would pass over
//!   refused; `--dry-run` writing nothing; the flags it refuses; the Simulator's and the phone's
//!   commands, spelled; and the app's bundle identifier held to the Xcode project. The Simulator's
//!   own push is `app/tool/gear_push.sh`'s, since no test here can boot one.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use contracts::club::ClubId;
use contracts::club_spec::ClubSpec;
use contracts::gear::{
    finding_id, Appearance, Finding, GearKind, LookupMethod, MethodKind, Source,
};
use contracts::Timestamp;
use serde_json::{json, Value};
use storage::findings::{newer, path_in_tree, read_bundle, GearDatabase, PUSHED_FILE};
use storage::request_store::{NewRequest, RequestStore};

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

// --- gear-check: the sweep's list [M45 P11] -------------------------------------------------

/// A sweep item as P11 writes one, its id the id as asked.
fn item(kind: GearKind, model: &str, year: Option<i64>, state: &str) -> Value {
    json!({
        "id": finding_id(kind, "Titleist", model, year),
        "maker": "Titleist",
        "kind": kind.as_str(),
        "make": "Titleist",
        "model": model,
        "model_year": year,
        "state": state,
    })
}

/// `item`, in a state that names its finding.
fn item_as(kind: GearKind, model: &str, year: Option<i64>, state: &str, finding: &str) -> Value {
    let mut value = item(kind, model, year, state);
    value["finding_id"] = finding.into();
    value
}

fn put_sweep(root: &Path, items: Vec<Value>) -> PathBuf {
    let path = root.join("sweep.json");
    let text = serde_json::to_string_pretty(&json!({"items": items})).unwrap();
    fs::write(&path, text).unwrap();
    path
}

/// `finding` as a seed: the golfer typed it, so its source is their word and has no page.
fn typed(mut finding: Finding) -> Finding {
    finding.method = LookupMethod {
        kind: MethodKind::Typed,
        tool: "golf-coach".into(),
        model: String::new(),
    };
    for source in &mut finding.sources {
        source.url = None;
    }
    finding
}

#[test]
fn gear_check_counts_a_trees_sweep_as_one_more_file_after_its_findings() {
    let root = tree();
    let found = put(root.path(), &t150());
    let seed = put(root.path(), &typed(t250()));
    let mut not_found = item(GearKind::ClubSet, "T275", None, "not_found");
    not_found["why"] = "no page shows a Titleist T275 exists".into();
    let mut stateless = item(GearKind::Ball, "AVX", Some(2024), "todo");
    stateless.as_object_mut().unwrap().remove("state");
    let sweep = put_sweep(
        root.path(),
        vec![
            // Asked with no year, and dated by its lookup: the finding's id is its own.
            item_as(
                GearKind::ClubSet,
                "T150",
                None,
                "found",
                "club-set-titleist-t150-2023",
            ),
            item_as(
                GearKind::ClubSet,
                "T250",
                Some(2025),
                "seeded",
                "club-set-titleist-t250-2025",
            ),
            not_found,
            item(GearKind::Ball, "Pro V1", Some(2025), "todo"),
            stateless,
        ],
    );
    let out = golf_lab(&["gear-check", arg(root.path())]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));
    assert_eq!(
        text(&out.stdout),
        format!(
            "ok       {}\nok       {}\nok       {}: 5 items (2 todo, 1 found, 1 not_found, 1 \
             seeded)\n3 files checked: 3 ok, 0 refused\n",
            found.display(),
            seed.display(),
            sweep.display()
        )
    );
}

#[test]
fn gear_check_refuses_a_sweep_whose_items_break_its_rules_and_names_each() {
    let root = tree();
    put(root.path(), &t150());
    let mut wrong_id = item(GearKind::ClubSet, "T100", Some(2025), "todo");
    wrong_id["id"] = "club-set-titleist-t100".into();
    let twice = item(GearKind::Ball, "Pro V1", Some(2025), "todo");
    let mut no_maker = item(GearKind::Bag, "Players 4", None, "todo");
    no_maker.as_object_mut().unwrap().remove("maker");
    let mut no_year = item(GearKind::Bag, "Players 5", None, "todo");
    no_year["model_year"] = "2024".into();
    let sweep = put_sweep(
        root.path(),
        vec![
            wrong_id,
            twice.clone(),
            twice,
            no_maker,
            no_year,
            item(GearKind::ClubSet, "T275", None, "not_found"),
            item_as(
                GearKind::ClubSet,
                "T150",
                Some(2023),
                "seeded",
                "club-set-titleist-t150-2023",
            ),
            item_as(
                GearKind::ClubSet,
                "T350",
                Some(2025),
                "found",
                "club-set-titleist-t350-2025",
            ),
            item_as(
                GearKind::Ball,
                "AVX",
                Some(2024),
                "found",
                "club-set-titleist-t150-2023",
            ),
            item_as(GearKind::ClubSet, "T200", Some(2023), "todo", "x"),
            item(GearKind::ClubSet, "U505", Some(2025), "done"),
        ],
    );

    let out = golf_lab(&["gear-check", arg(root.path())]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = text(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 3, "{stdout}");
    assert!(lines[0].starts_with("ok       "), "{stdout}");
    let refused = lines[1]
        .strip_prefix(&format!("refused  {}: ", sweep.display()))
        .unwrap_or_else(|| panic!("{stdout}"));
    let each: Vec<&str> = refused.split("; ").collect();
    assert_eq!(
        each,
        [
            "item \"club-set-titleist-t100\" is not the id of its kind, make, model and year, \
             which is \"club-set-titleist-t100-2025\"",
            "item \"ball-titleist-pro-v1-2025\" is listed twice",
            "item \"bag-titleist-players-4\" names no maker",
            "item \"bag-titleist-players-5\"'s model_year is not a year",
            "item \"club-set-titleist-t275\" is not_found and gives no why",
            "item \"club-set-titleist-t150-2023\" is seeded as \"club-set-titleist-t150-2023\", \
             whose method is \"agent\": found is a web method's finding and seeded is a seed's",
            "item \"club-set-titleist-t350-2025\" is found as \"club-set-titleist-t350-2025\", \
             which is no finding this check passed",
            "item \"ball-titleist-avx-2024\" is found as \"club-set-titleist-t150-2023\", which \
             is a club_set finding",
            "item \"club-set-titleist-t200-2023\" is todo and names a finding_id",
            "item \"club-set-titleist-u505-2025\"'s state \"done\" is none of todo, found, \
             not_found, seeded",
        ],
        "{stdout}"
    );
    assert_eq!(lines[2], "2 files checked: 1 ok, 1 refused");
}

#[test]
fn gear_check_refuses_a_sweep_it_cannot_read_and_counts_what_it_does_not_show() {
    let root = tree();
    let sweep = root.path().join("sweep.json");
    for (text_of_sweep, why) in [
        ("{\"items\": [", "does not read: "),
        ("{\"models\": []}", "holds no \"items\" list"),
    ] {
        fs::write(&sweep, text_of_sweep).unwrap();
        let out = golf_lab(&["gear-check", arg(root.path())]);
        assert_eq!(out.status.code(), Some(1));
        assert!(
            text(&out.stdout).starts_with(&format!("refused  {}: {why}", sweep.display())),
            "{}",
            text(&out.stdout)
        );
    }
    // Twelve items with no id: ten named, and the other two counted.
    put_sweep(
        root.path(),
        vec![
            json!({"maker": "Titleist", "kind": "ball", "make": "Titleist",
        "model": "Pro V1", "model_year": 2025});
            12
        ],
    );
    let out = golf_lab(&["gear-check", arg(root.path())]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = text(&out.stdout);
    assert!(
        stdout.contains("item 1 names no id; item 2 names no id"),
        "{stdout}"
    );
    assert!(
        stdout.contains("item 10 names no id; and 2 more\n"),
        "{stdout}"
    );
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

// --- gear-requests [M45 P23] --------------------------------------------------------------------

const ASKED_AT: &str = "2026-11-24T18:00:00Z";
const ASKED_LATER: &str = "2026-11-24T18:05:00Z";

fn asking(make: &str, model: &str, model_year: Option<i64>, notes: &str) -> NewRequest {
    NewRequest {
        player_id: "aaron".into(),
        kind: GearKind::ClubSet,
        make: make.into(),
        model: model.into(),
        model_year,
        notes: notes.into(),
    }
}

/// A lab's requests folder holding the two a phone sent: the T150 by name, and a photo alone.
fn lab_requests(lab: &Path) -> (PathBuf, String, String) {
    let dir = lab.join("requests");
    let store = RequestStore::new(&dir);
    let named = store
        .submit(
            &asking("Titleist", "T150", Some(2023), "the one in my bag"),
            None,
            Timestamp::parse(ASKED_AT).unwrap(),
        )
        .unwrap();
    let photo = lab.join("picked.JPG");
    fs::write(&photo, b"a photo of the badge").unwrap();
    let pictured = store
        .submit(
            &asking("", "", None, "blue badge"),
            Some(&photo),
            Timestamp::parse(ASKED_LATER).unwrap(),
        )
        .unwrap();
    (dir, named.request_id, pictured.request_id)
}

fn requests_verb(dir: &Path, tree: &Path, extra: &[&str]) -> Output {
    let mut args = vec![
        "gear-requests",
        "--requests-dir",
        arg(dir),
        "--tree",
        arg(tree),
    ];
    args.extend_from_slice(extra);
    golf_lab(&args)
}

#[test]
fn gear_requests_lists_the_open_ones_and_the_call_answering_one_the_tree_holds() {
    let lab = tempfile::tempdir().unwrap();
    let (dir, named, pictured) = lab_requests(lab.path());
    assert_eq!(
        (named.as_str(), pictured.as_str()),
        ("20261124-180000-aaron", "20261124-180500-aaron"),
        "minted in UTC, oldest first by name"
    );
    let root = tree();
    put(root.path(), &t150());

    let out = requests_verb(&dir, root.path(), &[]);

    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let shown = text(&out.stdout);
    assert_eq!(
        shown,
        format!(
            "Requests in {dir}\n  \
             open      {named}: club_set, Titleist T150 (2023), \"the one in my bag\"\n            \
             the tree holds club-set-titleist-t150-2023 already: golf-lab gear-requests --answer \
             {named} club-set-titleist-t150-2023\n  \
             open      {pictured}: club_set, no maker or model named, \"blue badge\"\n            \
             photo {photo}\n\
             2 open, 0 answered\n\
             To answer one, find it with /gear-lookup request ID (the dev method, on the \
             subscription, and the usual way) or golf-lab gear-lookup --method api --request ID \
             (the prod method, a paid call never yet run on a real lookup: add --two-pass if it \
             answers 400), then record it with golf-lab gear-requests --answer ID FINDING_ID.\n",
            dir = dir.display(),
            photo = dir.join(format!("{pictured}.jpg")).display(),
        )
    );
    assert!(out.stderr.is_empty());
}

#[test]
fn gear_requests_answer_records_it_keeps_it_in_the_tree_and_a_second_run_writes_nothing() {
    let lab = tempfile::tempdir().unwrap();
    let (dir, named, pictured) = lab_requests(lab.path());
    let root = tree();
    put(root.path(), &t150());
    put(root.path(), &t250());
    let kept = root.path().join("requests");

    let out = requests_verb(
        &dir,
        root.path(),
        &["--answer", &named, "club-set-titleist-t150-2023"],
    );

    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        format!(
            "answered  {named} by club-set-titleist-t150-2023 (Titleist T150 (2023))\n\
             kept      {request}\nCommit {kept} with the finding it names.\n",
            request = kept.join(format!("{named}.json")).display(),
            kept = kept.display(),
        )
    );
    let store = RequestStore::new(&dir);
    assert_eq!(
        store.get(&named).unwrap().answered_by.as_deref(),
        Some("club-set-titleist-t150-2023")
    );
    assert_eq!(
        fs::read(kept.join(format!("{named}.json"))).unwrap(),
        fs::read(store.path_for(&named)).unwrap(),
        "the tree's copy is the lab's, answered"
    );

    let again = requests_verb(
        &dir,
        root.path(),
        &["--answer", &named, "club-set-titleist-t150-2023"],
    );
    assert_eq!(again.status.code(), Some(0), "{}", text(&again.stderr));
    assert_eq!(
        text(&again.stdout),
        format!(
            "answered  {named} by club-set-titleist-t150-2023 (Titleist T150 (2023)) already\n\
             kept      {} already, with nothing to write\n",
            kept.join(format!("{named}.json")).display()
        )
    );

    // The photo goes with its request, first, and the tree checks clean with both answered.
    let photo = requests_verb(
        &dir,
        root.path(),
        &["--answer", &pictured, "club-set-titleist-t250-2025"],
    );
    assert_eq!(photo.status.code(), Some(0), "{}", text(&photo.stderr));
    assert!(text(&photo.stdout).contains(&format!(
        "\nkept      {}\nkept      {}\n",
        kept.join(format!("{pictured}.jpg")).display(),
        kept.join(format!("{pictured}.json")).display()
    )));
    assert_eq!(
        fs::read(kept.join(format!("{pictured}.jpg"))).unwrap(),
        b"a photo of the badge"
    );
    let checked = golf_lab(&["gear-check", arg(root.path())]);
    assert_eq!(checked.status.code(), Some(0), "{}", text(&checked.stdout));
    let checked = text(&checked.stdout);
    for (id, finding) in [
        (&named, "club-set-titleist-t150-2023"),
        (&pictured, "club-set-titleist-t250-2025"),
    ] {
        assert!(
            checked.contains(&format!(
                "ok       {}: answered by {finding}\n",
                kept.join(format!("{id}.json")).display()
            )),
            "{checked}"
        );
    }
    assert!(
        checked.ends_with("4 files checked: 4 ok, 0 refused\n"),
        "{checked}"
    );

    // Answered, a request leaves the list, and `--all` shows it with its answer.
    let listed = text(&requests_verb(&dir, root.path(), &[]).stdout);
    assert!(listed.ends_with("\n0 open, 2 answered\n"), "{listed}");
    let all = text(&requests_verb(&dir, root.path(), &["--all"]).stdout);
    assert!(
        all.contains(&format!(
            "\n  answered  {named}: club_set, Titleist T150 (2023), \"the one in my bag\", by \
             club-set-titleist-t150-2023\n"
        )),
        "{all}"
    );

    // Answering again with another finding corrects the answer, in both folders.
    let corrected = requests_verb(
        &dir,
        root.path(),
        &["--answer", &named, "club-set-titleist-t250-2025"],
    );
    assert_eq!(corrected.status.code(), Some(0));
    assert!(text(&corrected.stdout).starts_with(&format!(
        "answered  {named} by club-set-titleist-t250-2025 (Titleist T250 (2025)), which replaces \
         club-set-titleist-t150-2023\n"
    )));
    assert_eq!(
        fs::read(kept.join(format!("{named}.json"))).unwrap(),
        fs::read(store.path_for(&named)).unwrap()
    );
}

#[test]
fn gear_requests_answer_refuses_what_cannot_answer_and_writes_nothing() {
    let lab = tempfile::tempdir().unwrap();
    let (dir, named, pictured) = lab_requests(lab.path());
    let root = tree();
    put_bare(root.path(), &t150());
    let before = fs::read(RequestStore::new(&dir).path_for(&named)).unwrap();
    fs::remove_file(dir.join(format!("{pictured}.jpg"))).unwrap();

    for (request, finding, says) in [
        (
            "20991231-000000-aaron",
            "club-set-titleist-t150-2023",
            "there is no request \"20991231-000000-aaron\" in ".to_string(),
        ),
        (
            named.as_str(),
            "club-set-titleist-t250-2025",
            "the tree holds no club_set finding club-set-titleist-t250-2025 (".to_string(),
        ),
        (
            named.as_str(),
            "club-set-titleist-t150-2023",
            "refused  ".to_string(),
        ),
        (
            pictured.as_str(),
            "club-set-titleist-t150-2023",
            format!("request {pictured} names its photo "),
        ),
    ] {
        let out = requests_verb(&dir, root.path(), &["--answer", request, finding]);
        assert_eq!(out.status.code(), Some(1), "{request} {finding}");
        let err = text(&out.stderr);
        assert!(
            err.starts_with(&format!("golf-lab gear-requests: {says}")),
            "{err}"
        );
        assert!(err.ends_with(", so nothing was answered\n"), "{err}");
        assert!(out.stdout.is_empty());
    }
    assert!(
        !root.path().join("requests").exists(),
        "nothing kept in the tree"
    );
    assert_eq!(
        fs::read(RequestStore::new(&dir).path_for(&named)).unwrap(),
        before,
        "the lab's request is unanswered"
    );

    for (args, says) in [
        (
            vec!["--answer", "only-one"],
            "argument --answer: expected 2 arguments",
        ),
        (
            vec!["--all", "--answer", "a", "b"],
            "argument --all: goes with the list, not with --answer",
        ),
    ] {
        let out = requests_verb(&dir, root.path(), &args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(text(&out.stderr).contains(says), "{}", text(&out.stderr));
    }
}

#[test]
fn gear_check_refuses_a_trees_request_unanswered_answered_by_no_finding_or_without_its_photo() {
    let root = tree();
    put(root.path(), &t150());
    let store = RequestStore::new(root.path().join("requests"));
    let at = |text: &str| Timestamp::parse(text).unwrap();
    let open = store
        .submit(&asking("Titleist", "T100", None, ""), None, at(ASKED_AT))
        .unwrap();
    let elsewhere = store
        .submit(&asking("Titleist", "T250", None, ""), None, at(ASKED_LATER))
        .unwrap();
    store.answer(&elsewhere.request_id, &t250()).unwrap();
    let photo = root.path().join("picked.jpg");
    fs::write(&photo, b"a photo").unwrap();
    let unpictured = store
        .submit(
            &asking("Titleist", "T150", Some(2023), ""),
            Some(&photo),
            at("2026-11-24T18:10:00Z"),
        )
        .unwrap();
    store.answer(&unpictured.request_id, &t150()).unwrap();
    fs::remove_file(store.photo_path(&unpictured).unwrap()).unwrap();
    fs::write(store.dir().join("torn.json"), "{\"request_id\": ").unwrap();

    let out = golf_lab(&["gear-check", arg(root.path())]);

    assert_eq!(out.status.code(), Some(1));
    let shown = text(&out.stdout);
    let line =
        |id: &str, why: &str| format!("\nrefused  {}: {why}\n", store.path_for(id).display());
    for expected in [
        line(
            &open.request_id,
            "it is not answered, and a tree keeps only the requests the lab answered (golf-lab \
             gear-requests --answer)",
        ),
        line(
            &elsewhere.request_id,
            "it is answered by club-set-titleist-t250-2025, which is no club_set finding this \
             check passed in the tree",
        ),
        line(
            &unpictured.request_id,
            &format!(
                "it names its photo {}.jpg, which is not beside it",
                unpictured.request_id
            ),
        ),
    ] {
        assert!(shown.contains(&expected), "no {expected:?} in:\n{shown}");
    }
    assert!(
        shown.contains(&format!(
            "\nrefused  {}: ",
            store.path_for("torn").display()
        )),
        "{shown}"
    );
    assert!(
        shown.ends_with("5 files checked: 1 ok, 4 refused\n"),
        "{shown}"
    );
}

// --- gear-push [M45 P35] ------------------------------------------------------------------------

/// A bundle of `findings` at `revision`, in the bundle's own text, written to a scratch file.
fn bundle_file(dir: &Path, name: &str, revision: u64, findings: Vec<Finding>) -> PathBuf {
    let path = dir.join(name);
    let database = GearDatabase::new(revision, findings).unwrap();
    fs::write(&path, golf_lab::gear::bundle_text(&database)).unwrap();
    path
}

fn push(bundle: &Path, root: &Path, extra: &[&str]) -> Output {
    let mut args = vec!["gear-push", "--bundle", arg(bundle), "--root", arg(root)];
    args.extend_from_slice(extra);
    golf_lab(&args)
}

/// C16 onto a data root: the bundle's bytes at `PUSHED_FILE`, the folders made, read there as the
/// phone reads a pushed copy (newer than the bundled one, so read), and the same push again
/// writing nothing.
#[test]
fn gear_push_lays_the_bundle_where_the_phone_reads_it_and_a_second_push_writes_nothing() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().join("processed");
    fs::create_dir(&root).unwrap();
    let bundle = bundle_file(scratch.path(), "gear_db.json", 4, vec![t150(), t250()]);
    let to = root.join(PUSHED_FILE);

    let out = push(&bundle, &root, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        format!(
            "pushed revision 4, 2 findings to {} (where there was none)\n",
            to.display()
        )
    );
    assert_eq!(fs::read(&to).unwrap(), fs::read(&bundle).unwrap());
    let built_in = golf_lab::gear::bundle_text(&GearDatabase::new(3, vec![t150()]).unwrap());
    let read = newer(&built_in, &to).unwrap();
    assert_eq!(read.origin, storage::findings::Origin::Pushed);
    assert_eq!(read.database.findings, vec![t150(), t250()]);
    let in_gear: Vec<_> = fs::read_dir(to.parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(
        in_gear,
        ["findings.json"],
        "one file, and no temporary left"
    );

    let out = push(&bundle, &root, &[]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        text(&out.stdout),
        format!(
            "{} holds this bundle already: revision 4, 2 findings, and nothing was written\n",
            to.display()
        )
    );
}

/// The revision only rises at the lab, so a push replaces an older copy, and refuses to take the
/// phone back to an older database than the one pushed to it, writing nothing.
#[test]
fn gear_push_replaces_an_older_copy_and_keeps_a_newer_one() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().join("processed");
    fs::create_dir(&root).unwrap();
    let older = bundle_file(scratch.path(), "older.json", 4, vec![t150()]);
    let later = bundle_file(scratch.path(), "later.json", 5, vec![t150(), t250()]);
    let to = root.join(PUSHED_FILE);

    assert_eq!(push(&older, &root, &[]).status.code(), Some(0));
    let out = push(&later, &root, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        format!(
            "pushed revision 5, 2 findings to {} (replacing revision 4, 1 finding)\n",
            to.display()
        )
    );

    let out = push(&older, &root, &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(
        text(&out.stderr),
        format!(
            "{} is revision 5, newer than {}'s revision 4, and pushing it would take the phone \
             back to an older database, so nothing was pushed\n",
            to.display(),
            older.display()
        )
    );
    assert_eq!(fs::read(&to).unwrap(), fs::read(&later).unwrap());

    // A copy there that this build cannot read is replaced, as the phone would pass it over.
    fs::write(&to, "not json").unwrap();
    let out = push(&older, &root, &[]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stdout).ends_with("(replacing a copy this build does not read)\n"));
}

/// A bundle the phone would pass over is not pushed: one that is not JSON, one of a schema this
/// build does not read, and one that is not there. Nothing is written for any of them.
#[test]
fn gear_push_refuses_a_bundle_the_phone_would_pass_over_and_writes_nothing() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().join("processed");
    fs::create_dir(&root).unwrap();
    let not_json = scratch.path().join("not_json.json");
    fs::write(&not_json, "not json").unwrap();
    let newer_schema = scratch.path().join("newer_schema.json");
    fs::write(
        &newer_schema,
        "{\"schema_version\": 2, \"revision\": 9, \"findings\": []}",
    )
    .unwrap();
    let gone = scratch.path().join("gone.json");
    for (bundle, problem) in [
        (&not_json, "the gear database is not JSON"),
        (
            &newer_schema,
            "the gear database's schema_version is 2, and this build reads 1",
        ),
    ] {
        let out = push(bundle, &root, &[]);
        assert_eq!(out.status.code(), Some(1), "{}", bundle.display());
        let stderr = text(&out.stderr);
        assert!(
            stderr.starts_with(&format!(
                "{} does not read as the phone reads a pushed copy, which would pass it over, so \
                 nothing was pushed: {problem}",
                bundle.display()
            )),
            "{stderr}"
        );
    }
    let out = push(&gone, &root, &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).ends_with(", so nothing was pushed\n"));
    assert!(!root.join("gear").exists(), "nothing was written");
}

/// `--dry-run` says what it would push and writes nothing, and with no `--bundle` the bundle is the
/// committed one, which the phone's build carries.
#[test]
fn gear_push_dry_run_writes_nothing_and_the_bundle_is_the_committed_one_by_default() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().join("processed");
    fs::create_dir(&root).unwrap();
    let committed = read_bundle(
        &fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/gear_db.json"))
            .unwrap(),
    )
    .unwrap();
    let out = golf_lab(&["gear-push", "--root", arg(&root), "--dry-run"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let findings = committed.findings.len();
    assert_eq!(
        text(&out.stdout),
        format!(
            "would push revision {}, {findings} finding{} to {} (where there was none)\n",
            committed.revision,
            if findings == 1 { "" } else { "s" },
            root.join(PUSHED_FILE).display()
        )
    );
    assert!(!root.join("gear").exists());
}

#[test]
fn gear_push_refuses_what_it_cannot_push_to() {
    let scratch = tempfile::tempdir().unwrap();
    let gone = scratch.path().join("gone");
    let root = arg(scratch.path());
    for (args, problem) in [
        (
            vec!["gear-push"],
            "golf-lab: gear-push: one of the arguments --simulator --device --root is required"
                .to_string(),
        ),
        (
            vec!["gear-push", "--root", root, "--simulator"],
            "golf-lab: gear-push: argument --simulator: not allowed with argument --root".into(),
        ),
        (
            vec!["gear-push", "--simulator", "--device", "phone"],
            "golf-lab: gear-push: argument --device: not allowed with argument --simulator".into(),
        ),
        (
            vec!["gear-push", "--device"],
            "golf-lab: gear-push: argument --device: expected one argument".into(),
        ),
        (
            vec!["gear-push", "--root", arg(&gone)],
            format!(
                "golf-lab: gear-push: {} is not a folder, and --root names a data root that is \
                 there, so nothing was pushed",
                gone.display()
            ),
        ),
        (
            vec!["gear-push", "--root", root, "extra"],
            "golf-lab: gear-push: unrecognized arguments: extra".into(),
        ),
        (
            vec!["gear-push", "--root", root, "--dry-run=yes"],
            "golf-lab: gear-push: argument --dry-run: ignored explicit argument \"yes\"".into(),
        ),
    ] {
        let out = golf_lab(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let stderr = text(&out.stderr);
        assert!(stderr.starts_with(&problem), "{args:?}: {stderr}");
    }
}

/// What `--simulator` and `--device` hand `xcrun`: the app's data container by its bundle
/// identifier on the booted Simulator or the one named, and the pushed copy's place inside the
/// container on a phone, which is the data root Dart hands the facade with `PUSHED_FILE` below it.
#[test]
fn gear_push_asks_simctl_and_devicectl_for_the_apps_own_container() {
    use golf_lab::gear::{
        container_destination, devicectl_copy_args, simctl_container_args, APP_BUNDLE_ID,
    };
    assert_eq!(
        simctl_container_args(None),
        [
            "simctl",
            "get_app_container",
            "booted",
            APP_BUNDLE_ID,
            "data"
        ]
    );
    assert_eq!(simctl_container_args(Some("UDID-1"))[2], "UDID-1");
    assert_eq!(
        container_destination(),
        "Documents/processed/gear/findings.json"
    );
    let args: Vec<String> = devicectl_copy_args("iPhone", Path::new("/lab/gear_db.json"))
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        args.join(" "),
        format!(
            "devicectl device copy to --device iPhone --source /lab/gear_db.json --destination \
             Documents/processed/gear/findings.json --domain-type appDataContainer \
             --domain-identifier {APP_BUNDLE_ID} --quiet"
        )
    );
}

/// The app `gear-push` looks for is the one the Xcode project builds: every
/// `PRODUCT_BUNDLE_IDENTIFIER` of the Runner (its tests' targets aside) is `APP_BUNDLE_ID`.
#[test]
fn the_bundle_identifier_gear_push_finds_the_app_by_is_the_runners() {
    let project = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../app/ios/Runner.xcodeproj/project.pbxproj");
    let project = fs::read_to_string(&project).unwrap();
    let runner: Vec<&str> = project
        .lines()
        .filter_map(|line| line.trim().strip_prefix("PRODUCT_BUNDLE_IDENTIFIER = "))
        .map(|id| id.trim_end_matches(';'))
        .filter(|id| !id.ends_with(".RunnerTests"))
        .collect();
    assert!(!runner.is_empty(), "the project names the Runner's id");
    for id in runner {
        assert_eq!(id, golf_lab::gear::APP_BUNDLE_ID);
    }
}
