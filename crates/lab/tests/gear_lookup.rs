//! `golf-lab gear-lookup` on scratch trees, with a lookup that answers in the test. [M45 P9]
//!
//! **No call is made here** (the plan's rule 5): [`GearLookup`] is answered by [`Fake`], which
//! writes a raw answer where the entry would and returns what the entry would have printed. The
//! finding it returns is `gear_lookup/found.json`'s, which `tests/clubs/test_lookup_find_gear.py`
//! regenerates from `find_gear` itself, so this file holds Python's real output to `gear-check`.
//! What it pins, from `golf_lab::gear`'s module doc:
//!
//! - a finding reaches the tree only after its draft passed `gear-check`, raw folder first, in the
//!   bundle's form, and a refused one stays in its draft with what the contract said;
//! - an item already in the tree is not looked up, and no finding is written over;
//! - a not-found or empty answer keeps its raw folder in the tree under the item's id, and every
//!   other note leaves it in the draft;
//! - the entry's printed shapes, its flags, and the items read from a request and the sweep.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use contracts::gear::{Finding, GearKind};
use contracts::Timestamp;
use golf_lab::gear::{
    answer_from, check_tree, finding_text, gear_lookup, lookup_tree, request_item, sweep_item,
    ApiEntry, ApiOptions, GearLookup, Item, LookupAnswer, LookupRequest, LOOKUP_MODULE,
};
use serde_json::{json, Value};

const PING_ID: &str = "club-set-ping-i230-2022";

/// The finding `find_gear` made of the recorded answer (`gear_lookup/found.json`).
fn recorded() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gear_lookup/found.json");
    let fixture: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    fixture["finding"].clone()
}

/// Answers every item with `answer`, writing `raw` into the raw folder first when there is one,
/// as the entry writes its `lookup.json`.
struct Fake {
    answer: LookupAnswer,
    raw: bool,
    asked: Vec<(Item, PathBuf)>,
}

impl Fake {
    fn new(answer: LookupAnswer) -> Fake {
        Fake {
            answer,
            raw: true,
            asked: Vec::new(),
        }
    }
}

impl GearLookup for Fake {
    fn look_up(&mut self, item: &Item, raw_dir: &Path) -> LookupAnswer {
        self.asked.push((item.clone(), raw_dir.to_path_buf()));
        if self.raw {
            fs::create_dir_all(raw_dir).unwrap();
            fs::write(
                raw_dir.join("lookup.json"),
                "{\"asked\": \"in the test\"}\n",
            )
            .unwrap();
        }
        self.answer.clone()
    }
}

fn now() -> Timestamp {
    Timestamp::parse("2026-11-19T12:00:00Z").unwrap()
}

fn i230() -> Item {
    Item::given(GearKind::ClubSet, "PING", "i230", None)
}

/// Runs `gear-lookup` on `item` into `tree`, with drafts under `drafts`: its exit code and output.
fn run(item: Item, tree: &Path, drafts: &Path, fake: &mut Fake) -> (u8, String) {
    let request = LookupRequest {
        item,
        tree: tree.to_path_buf(),
        drafts: drafts.to_path_buf(),
        now: now(),
    };
    let mut out = Vec::new();
    let code = gear_lookup(&request, fake, &mut out).unwrap();
    (code, String::from_utf8(out).unwrap())
}

/// Every file under `dir`, relative to it, sorted.
fn files(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(folder) = stack.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                found.push(path.strip_prefix(dir).unwrap().display().to_string());
            }
        }
    }
    found.sort();
    found
}

// ------------------------------------------------------------------------------- a finding

#[test]
fn a_found_finding_moves_into_the_tree_raw_folder_first_and_in_the_bundles_form() {
    let scratch = tempfile::tempdir().unwrap();
    let (tree, drafts) = (scratch.path().join("gear"), scratch.path().join("drafts"));
    let mut fake = Fake::new(LookupAnswer::Found(recorded()));

    let (code, out) = run(i230(), &tree, &drafts, &mut fake);

    assert_eq!(code, 0, "{out}");
    let file = tree.join(format!("findings/club_set/{PING_ID}.json"));
    assert_eq!(
        out,
        format!(
            "found {PING_ID}: {} (15 values, 2 pages), checked as gear-check checks it\n",
            file.display()
        )
    );
    assert_eq!(
        files(&tree),
        [
            format!("findings/club_set/{PING_ID}.json"),
            format!("raw/{PING_ID}/lookup.json")
        ]
    );
    let finding: Finding = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        finding_text(&finding),
        "written in the bundle's form"
    );
    assert!(check_tree(&tree).unwrap().iter().all(|f| f.outcome.is_ok()));
    // The draft was made under the item's id and the time, and nothing of it is left.
    let [(asked, raw_dir)] = &fake.asked[..] else {
        panic!("looked up {} times", fake.asked.len())
    };
    assert_eq!(asked, &i230());
    assert_eq!(
        raw_dir,
        &drafts.join("api-club-set-ping-i230-20261119T120000Z/answer")
    );
    assert!(files(&drafts).is_empty(), "{:?}", files(&drafts));
}

#[test]
fn a_finding_the_contract_refuses_writes_nothing_into_the_tree() {
    let scratch = tempfile::tempdir().unwrap();
    let (tree, drafts) = (scratch.path().join("gear"), scratch.path().join("drafts"));
    let mut finding = recorded();
    // The PING page no longer lists the 7 iron's lie: a value no source supports.
    let fields = finding["sources"][0]["fields"].as_array_mut().unwrap();
    fields.retain(|path| path != "clubs.7i.lie_deg");
    let mut fake = Fake::new(LookupAnswer::Found(finding));

    let (code, out) = run(i230(), &tree, &drafts, &mut fake);

    assert_eq!(code, 1);
    assert!(
        out.starts_with("refused club-set-ping-i230: the answer is not a finding: ")
            && out.contains("no source supports \"clubs.7i.lie_deg\""),
        "{out}"
    );
    assert!(!tree.exists(), "nothing reached the tree");
    let draft = "api-club-set-ping-i230-20261119T120000Z";
    assert_eq!(
        files(&drafts),
        [
            format!("{draft}/answer/lookup.json"),
            format!("{draft}/refused.json")
        ]
    );
}

#[test]
fn a_finding_with_no_raw_answer_is_refused_by_gear_checks_own_rule() {
    let scratch = tempfile::tempdir().unwrap();
    let (tree, drafts) = (scratch.path().join("gear"), scratch.path().join("drafts"));
    let mut fake = Fake::new(LookupAnswer::Found(recorded()));
    fake.raw = false;

    let (code, out) = run(i230(), &tree, &drafts, &mut fake);

    assert_eq!(code, 1);
    assert!(
        out.starts_with(&format!("refused {PING_ID}: its raw folder raw/{PING_ID}")),
        "{out}"
    );
    assert!(!tree.exists());
}

#[test]
fn a_finding_another_method_made_is_refused() {
    let scratch = tempfile::tempdir().unwrap();
    let (tree, drafts) = (scratch.path().join("gear"), scratch.path().join("drafts"));
    let mut finding = recorded();
    finding["method"] = json!({"kind": "agent", "tool": "claude-code", "model": "claude-opus-5-5"});
    let mut fake = Fake::new(LookupAnswer::Found(finding));

    let (code, out) = run(i230(), &tree, &drafts, &mut fake);

    assert_eq!(code, 1);
    assert!(
        out.starts_with(
            "refused club-set-ping-i230: the api method answered with a finding made by \
             agent:claude-code"
        ),
        "{out}"
    );
    assert!(!tree.exists());
}

// ------------------------------------------------------------------------- written over nothing

/// Puts the recorded finding in `tree` under `method`, with its raw folder.
fn seed(tree: &Path, method: Value) {
    let mut value = recorded();
    value["method"] = method;
    let finding: Finding = serde_json::from_value(value).unwrap();
    fs::create_dir_all(tree.join("findings/club_set")).unwrap();
    fs::write(
        tree.join(format!("findings/club_set/{PING_ID}.json")),
        finding_text(&finding),
    )
    .unwrap();
    fs::create_dir_all(tree.join(&finding.raw_dir)).unwrap();
    fs::write(tree.join(&finding.raw_dir).join("lookup.json"), "{}").unwrap();
}

#[test]
fn an_item_already_in_the_tree_is_not_looked_up() {
    let scratch = tempfile::tempdir().unwrap();
    let (tree, drafts) = (scratch.path().join("gear"), scratch.path().join("drafts"));
    seed(
        &tree,
        json!({"kind": "agent", "tool": "claude-code", "model": "claude-opus-5-5"}),
    );
    let mut fake = Fake::new(LookupAnswer::Found(recorded()));
    let file = tree.join(format!("findings/club_set/{PING_ID}.json"));

    // Undated, the item matches the dated finding; dated alike, its own file.
    for item in [
        i230(),
        Item::given(GearKind::ClubSet, "Ping", "I230", Some(2022)),
    ] {
        let (code, out) = run(item, &tree, &drafts, &mut fake);
        assert_eq!(code, 1);
        assert!(
            out.contains(&format!("already found, as {}", file.display())),
            "{out}"
        );
    }
    assert!(fake.asked.is_empty(), "nothing was looked up");

    // Another year is another model.
    let (code, out) = run(
        Item::given(GearKind::ClubSet, "PING", "i230", Some(2023)),
        &tree,
        &drafts,
        &mut fake,
    );
    assert_eq!(fake.asked.len(), 1);
    assert_eq!(
        code, 1,
        "the 2022 finding the fake answers with is in the tree"
    );
    assert!(
        out.contains("is already in the tree") && out.contains("writes over no finding"),
        "{out}"
    );
}

#[test]
fn a_seed_is_named_as_one() {
    let scratch = tempfile::tempdir().unwrap();
    let tree = scratch.path().join("gear");
    seed(&tree, json!({"kind": "typed"}));
    let mut fake = Fake::new(LookupAnswer::Found(recorded()));
    let (code, out) = run(i230(), &tree, &scratch.path().join("d"), &mut fake);
    assert_eq!(code, 1);
    assert!(out.starts_with("club-set-ping-i230: seeded, as "), "{out}");
}

// ------------------------------------------------------------------------------- a note

#[test]
fn a_not_found_answer_keeps_its_raw_folder_under_the_items_id() {
    let scratch = tempfile::tempdir().unwrap();
    let (tree, drafts) = (scratch.path().join("gear"), scratch.path().join("drafts"));
    for outcome in ["not_found", "empty"] {
        let item = Item::given(GearKind::ClubSet, "Titleist", outcome, None);
        let mut fake = Fake::new(LookupAnswer::Note {
            note: "not found: no such set".into(),
            outcome: outcome.into(),
        });
        let (code, out) = run(item.clone(), &tree, &drafts, &mut fake);
        assert_eq!(code, 1);
        let kept = tree.join("raw").join(item.id());
        assert_eq!(
            out,
            format!(
                "not found {}: not found: no such set\n  its raw answer is {}, which \
                 `evals.club_spec --findings` grades as an abstention\n",
                item.id(),
                kept.display()
            )
        );
        assert!(kept.join("lookup.json").is_file());
    }
    assert!(files(&drafts).is_empty());
    assert!(!tree.join("findings").exists(), "no finding");
    assert!(
        check_tree(&tree).unwrap().is_empty(),
        "gear-check passes over a raw folder no finding names"
    );
}

#[test]
fn any_other_note_leaves_its_raw_answer_in_the_draft() {
    let scratch = tempfile::tempdir().unwrap();
    let (tree, drafts) = (scratch.path().join("gear"), scratch.path().join("drafts"));
    let mut fake = Fake::new(LookupAnswer::Note {
        note: "no gear looked up: the model declined, and so did the fallback model.".into(),
        outcome: "refusal".into(),
    });

    let (code, out) = run(i230(), &tree, &drafts, &mut fake);

    assert_eq!(code, 1);
    let answer = drafts.join("api-club-set-ping-i230-20261119T120000Z/answer");
    assert_eq!(
        out,
        format!(
            "no finding for club-set-ping-i230 (refusal): no gear looked up: the model declined, \
             and so did the fallback model.\n  its raw answer is kept at {}\n",
            answer.display()
        )
    );
    assert!(!tree.exists());
    assert!(answer.join("lookup.json").is_file());
}

#[test]
fn a_dry_run_prints_the_request_and_writes_nothing() {
    let scratch = tempfile::tempdir().unwrap();
    let (tree, drafts) = (scratch.path().join("gear"), scratch.path().join("drafts"));
    let mut fake = Fake::new(LookupAnswer::DryRun(json!({"model": "claude-opus-5-5"})));
    fake.raw = false;
    let (code, out) = run(i230(), &tree, &drafts, &mut fake);
    assert_eq!(code, 0);
    assert_eq!(out, "{\n  \"model\": \"claude-opus-5-5\"\n}\n");
    assert!(!tree.exists() && !drafts.exists());
}

// ------------------------------------------------------------------------------- the entry

#[test]
fn the_entrys_three_shapes_are_read_with_their_exit_codes() {
    let found = br#"{"finding": {"finding_id": "x"}, "raw": "/d/answer"}"#;
    assert_eq!(
        answer_from(Some(0), found, b""),
        LookupAnswer::Found(json!({"finding_id": "x"}))
    );
    let note = br#"{"note": "not found: none", "outcome": "not_found", "raw": null}"#;
    assert_eq!(
        answer_from(Some(2), note, b""),
        LookupAnswer::Note {
            note: "not found: none".into(),
            outcome: "not_found".into()
        }
    );
    let dry = br#"{"dry_run": {"model": "m"}}"#;
    assert_eq!(
        answer_from(Some(0), dry, b""),
        LookupAnswer::DryRun(json!({"model": "m"}))
    );
}

#[test]
fn anything_else_the_entry_prints_is_a_failure_note() {
    let failure = |answer: LookupAnswer| match answer {
        LookupAnswer::Note { note, outcome } if outcome == "failed" => note,
        other => panic!("read as {other:?}"),
    };
    let traceback = b"Traceback (most recent call last):\nModuleNotFoundError: x\n";
    assert_eq!(
        failure(answer_from(Some(1), b"", traceback)),
        "no gear looked up: the lookup's entry could not be used (exit 1: ModuleNotFoundError: x)"
    );
    let usage = b"usage: python -m golf_coach.clubs.lookup [-h] --kind {club_set,bag,ball}\n";
    assert!(failure(answer_from(Some(2), b"", usage)).contains("(exit 2: usage:"));
    let found = br#"{"finding": {"finding_id": "x"}}"#;
    assert!(failure(answer_from(Some(2), found, b"")).contains("not its JSON"));
    let note = br#"{"note": "x", "outcome": "refusal"}"#;
    assert!(failure(answer_from(Some(0), note, b"")).contains("not its JSON"));
    assert!(failure(answer_from(Some(2), br#"{"note": "x"}"#, b"")).contains("not its JSON"));
    assert!(failure(answer_from(None, b"", b"")).contains("(no exit code, with nothing"));
}

#[test]
fn the_command_is_the_entrys_flags() {
    let options = ApiOptions {
        llm_model: Some("claude-sonnet-5-5".into()),
        two_pass: true,
        dry_run: true,
    };
    let entry = ApiEntry::new("/venv/python", "/repo", options);
    let mut item = Item::given(GearKind::Bag, "PING", "Hoofer 14", Some(2025));
    item.notes = "the black one".into();
    let command = entry.command(&item, Path::new("/drafts/x/answer"));
    let args: Vec<_> = command
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        args,
        [
            "-m",
            LOOKUP_MODULE,
            "--kind",
            "bag",
            "--make",
            "PING",
            "--model",
            "Hoofer 14",
            "--year",
            "2025",
            "--notes",
            "the black one",
            "--raw-dir",
            "/drafts/x/answer",
            "--llm-model",
            "claude-sonnet-5-5",
            "--two-pass",
            "--dry-run"
        ]
    );
    assert_eq!(command.get_current_dir(), Some(Path::new("/repo")));

    let plain = ApiEntry::new("/venv/python", "/repo", ApiOptions::default());
    let args: Vec<_> = plain
        .command(&i230(), Path::new("/a"))
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        args,
        [
            "-m",
            LOOKUP_MODULE,
            "--kind",
            "club_set",
            "--make",
            "PING",
            "--model",
            "i230",
            "--raw-dir",
            "/a"
        ],
        "no year, no words and no model: the entry's own defaults"
    );
}

#[test]
fn a_missing_interpreter_is_a_note_and_starts_nothing() {
    let mut entry = ApiEntry::new("/no/such/python", "/repo", ApiOptions::default());
    let LookupAnswer::Note { note, outcome } = entry.look_up(&i230(), Path::new("/a")) else {
        panic!("looked up with no interpreter");
    };
    assert_eq!(outcome, "failed");
    assert!(note.starts_with("no gear looked up: there is no Python interpreter at "));
    assert_eq!(entry.calls(), 0);
}

// ------------------------------------------------------------------------------- the item

#[test]
fn a_request_is_read_as_an_item_and_one_naming_no_model_is_refused() {
    let scratch = tempfile::tempdir().unwrap();
    let (first, second) = (scratch.path().join("a"), scratch.path().join("b"));
    fs::create_dir_all(&second).unwrap();
    let request = json!({
        "request_id": "20261119-120000-aaron",
        "player_id": "aaron",
        "kind": "club_set",
        "make": "PING",
        "model": "i230",
        "notes": "blue badge",
        "photo": "20261119-120000-aaron.jpg",
        "requested_at": "2026-11-19T12:00:00Z"
    });
    fs::write(
        second.join("20261119-120000-aaron.json"),
        request.to_string(),
    )
    .unwrap();

    let item = request_item(&[first.clone(), second.clone()], "20261119-120000-aaron").unwrap();
    assert_eq!(
        (item.kind, &item.make[..], &item.model[..], item.model_year),
        (GearKind::ClubSet, "PING", "i230", None)
    );
    assert_eq!(item.notes, "blue badge");
    assert_eq!(item.request_id.as_deref(), Some("20261119-120000-aaron"));
    assert_eq!(item.photo, Some(second.join("20261119-120000-aaron.jpg")));

    let words_only = json!({
        "request_id": "20261119-120001-aaron",
        "player_id": "aaron",
        "kind": "bag",
        "notes": "a red stand bag",
        "requested_at": "2026-11-19T12:00:01Z"
    });
    fs::write(
        second.join("20261119-120001-aaron.json"),
        words_only.to_string(),
    )
    .unwrap();
    let refused = request_item(std::slice::from_ref(&second), "20261119-120001-aaron").unwrap_err();
    assert!(refused.contains("names no make"), "{refused}");
    assert!(refused.contains("/gear-lookup request 20261119-120001-aaron"));

    let missing = request_item(&[first, second], "nope").unwrap_err();
    assert!(missing.starts_with("no request \"nope\" in "), "{missing}");
}

#[test]
fn a_photo_is_named_and_not_sent() {
    let scratch = tempfile::tempdir().unwrap();
    let mut item = i230();
    item.photo = Some(PathBuf::from("/requests/r.jpg"));
    let mut fake = Fake::new(LookupAnswer::DryRun(json!({})));
    let (_, out) = run(item, &scratch.path().join("g"), scratch.path(), &mut fake);
    assert!(
        out.starts_with("note: the request's photo /requests/r.jpg is not sent"),
        "{out}"
    );
}

#[test]
fn a_sweep_item_is_read_and_only_a_todo_one_is_looked_up() {
    let scratch = tempfile::tempdir().unwrap();
    let tree = scratch.path();
    fs::write(
        tree.join("sweep.json"),
        json!({"items": [
            {"id": "club-set-ping-i240", "kind": "club_set", "make": "PING", "model": "i240",
             "model_year": 2024, "state": "todo"},
            {"id": "ball-titleist-pro-v1", "kind": "ball", "make": "Titleist", "model": "Pro V1"},
            {"id": "club-set-titleist-t150", "kind": "club_set", "make": "Titleist",
             "model": "T150", "state": "seeded"},
            {"id": "bad", "kind": "putter", "make": "x", "model": "y"}
        ]})
        .to_string(),
    )
    .unwrap();
    assert_eq!(
        sweep_item(tree, "club-set-ping-i240").unwrap(),
        Item::given(GearKind::ClubSet, "PING", "i240", Some(2024))
    );
    assert_eq!(
        sweep_item(tree, "ball-titleist-pro-v1").unwrap(),
        Item::given(GearKind::Ball, "Titleist", "Pro V1", None),
        "no state is todo"
    );
    assert_eq!(
        sweep_item(tree, "club-set-titleist-t150").unwrap_err(),
        "sweep item \"club-set-titleist-t150\" is seeded, and only a todo item is looked up"
    );
    assert!(sweep_item(tree, "bad")
        .unwrap_err()
        .contains("no kind a finding has"));
    assert!(sweep_item(tree, "absent")
        .unwrap_err()
        .contains("has no item \"absent\""));
}

#[test]
fn a_tree_to_write_is_one_a_new_empty_or_holding_findings() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    assert_eq!(lookup_tree(&root.join("new")), Ok(()));
    assert_eq!(lookup_tree(root), Ok(()), "empty");
    fs::create_dir(root.join("findings")).unwrap();
    assert_eq!(lookup_tree(root), Ok(()));
    assert_eq!(
        lookup_tree(&root.join("findings")),
        Ok(()),
        "an empty findings/ is an empty folder"
    );
    fs::create_dir(root.join("findings/club_set")).unwrap();
    assert!(lookup_tree(&root.join("findings"))
        .unwrap_err()
        .contains("holds no findings/ folder and is not empty"));
    fs::write(root.join("file"), "").unwrap();
    assert!(lookup_tree(&root.join("file"))
        .unwrap_err()
        .contains("is a file"));
}

// ------------------------------------------------------------------------------- the verb

fn golf_lab(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_golf-lab"))
        .args(args)
        .output()
        .expect("golf-lab runs")
}

#[test]
fn the_verb_takes_one_method_and_one_item() {
    for (args, problem) in [
        (
            &["--kind", "bag", "--make", "a", "--model", "b"][..],
            "the following arguments are required: --method",
        ),
        (
            &[
                "--method", "agent", "--kind", "bag", "--make", "a", "--model", "b",
            ][..],
            "invalid choice: 'agent' (choose from 'api'; the dev method is the /gear-lookup skill)",
        ),
        (
            &["--method", "api"][..],
            "one of --request, --item or --kind",
        ),
        (
            &["--method", "api", "--kind", "bag", "--make", "a"][..],
            "only --kind and --make were given",
        ),
        (
            &["--method", "api", "--request", "r", "--item", "i"][..],
            "three ways to name one item: give one",
        ),
        (
            &["--method", "api", "--item", "i", "--notes", "n"][..],
            "argument --notes: goes with --kind",
        ),
        (
            &[
                "--method", "api", "--kind", "putter", "--make", "a", "--model", "b",
            ][..],
            "argument --kind: invalid choice: 'putter'",
        ),
        (
            &[
                "--method", "api", "--kind", "bag", "--make", "a", "--model", "b", "--year", "x",
            ][..],
            "argument --year: invalid int value: 'x'",
        ),
    ] {
        let out = golf_lab(&[&["gear-lookup"][..], args].concat());
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.contains(problem), "{args:?}: {stderr}");
    }
}

#[test]
fn the_verb_reads_no_request_that_is_not_there() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path().display().to_string();
    let out = golf_lab(&[
        "gear-lookup",
        "--method",
        "api",
        "--request",
        "nope",
        "--requests-dir",
        &dir,
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        format!("golf-lab gear-lookup: no request \"nope\" in {dir}, so nothing was looked up\n")
    );
}
