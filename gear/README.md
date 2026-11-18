# `gear/` — the findings database

**Tier: REFERENCE.** What each folder here holds, who writes it, and the rules a writer keeps. Read the
design and not the inventory: the tree grows with every lookup, so this page names no count. The decision is
[ADR-039](../docs/decisions/039-the-players-gear.md) clause 3, and the build is
[the M45 plan](../docs/plans/m45-players-gear.md)'s phase findings.

A **finding** is one model of a club set, a bag or a ball as one lookup found it, every value tied to the
source that said it. It is a proposal: nothing here writes into any golfer's bag. Choosing a finding on the
phone is the declaration (ADR-039 clause 2, ADR-026's two acts). The shape, and every rule a finding is held
to, is `contracts::gear`'s module doc (`crates/contracts/src/gear.rs`); this page does not repeat them.

## What is here

| Path | What it holds | Who writes it |
|---|---|---|
| `findings/<kind>/<finding_id>.json` | One finding per file (`club_set`, `bag`, `ball`), its name its id. | A lookup method (below), never by hand. |
| `raw/<finding_id>/` | Everything the lookup was given or answered, kept whole and read or not (D11): the raw answer, the cited pages' excerpts, the URLs, or for an import the rows it came from. Plain JSON. | The same writer, before the finding. |
| `sweep.json` | The sweep's list of models and each item's state, including the ones not found and why. | The sweep phases (M45 P11, P39 to P45). Not here yet. |
| `requests/` | Requests a golfer made from the phone and the lab answered, each naming its finding. | `golf-lab gear-requests` (M45 P23). Not here yet. |
| `README.md` | This page. | By hand. |

**The phone's copy is `crates/app/gear_db.json`**, not a file in this folder: every finding, sorted by id,
with no raw folder, written by `golf-lab gear-bundle` and never by hand. Its `revision` rises by one each time
the findings change, which is how a copy pushed to the phone wins over the bundled one (C6). The pin
`the_committed_bundle_is_what_gear_bundle_makes_of_the_tree` (`crates/app/tests/gear_bundle.rs`) fails when
the two differ, so **a change under `findings/` is committed with the bundle it makes**.

## The methods that write a finding

Each method writes the same contract and is checked by the same command (ADR-039 clause 1).

| `method.kind` | What it is | Its sources |
|---|---|---|
| `agent` | The dev method: the `/gear-lookup` skill, a Claude Code session on the subscription (M45 P7). | Pages, each with a `url`. |
| `api` | The prod method: `find_gear`, Claude with web search on the API key, through `golf-lab gear-lookup --method api` (M45 P9). A paid call, run only on the user's yes. | Pages, each with a `url`. |
| `catalogue` | A row of ADR-026's `src/golf_coach/clubs/club_catalogue.json`, imported as it stands. | The row, with no page. |
| `typed` | A club the golfer typed in. | The golfer's word, with no page. |

## Writing a finding

1. **Look first.** `storage::findings::path_in_tree` is where the finding's file goes. If a file is there
   and names another make or model, stop: two models whose names fold to one id would be one file, the second
   written over the first, and no reader could tell (the plan's P4 finding 2).
2. **Write the raw folder**, `raw/<finding_id>/`, with at least one file in it. `gear-check` refuses a finding
   whose raw folder is missing or holds only dotfiles.
3. **Write the finding** in the bundle's form: `serde_json`'s pretty print, two spaces, one final newline,
   each spec without its blank fields. A file in that form is byte-identical to its entry in the bundle.
4. **Check it**, then bundle:

```bash
cargo run -q --bin golf-lab -- gear-check gear/            # one line per file, then a count; exit 1 on any refusal
cargo run -q --bin golf-lab -- gear-bundle                 # gear/ into crates/app/gear_db.json, revision + 1 if changed
cargo test -p app --test gear_bundle                       # the bundle is the tree
```

`gear-check` also takes one finding's file, so long as it sits in `<tree>/findings/<kind>/`. A refusal names
the exact path that lacks a source, for example `no source supports "clubs.7i.lie_deg"`.

## The seed: the catalogue's rows (M45 P6)

The tree began as the rows of `club_catalogue.json`, which stays where it is and does not change (ADR-039
clause 3). Each row's spec became one slot of a finding unchanged, and each row, spec and provenance, is kept
whole in the finding's `raw/<finding_id>/catalogue_rows.json` with the commit it was read at.

- **The Titleist T150 (2023) set is one finding, method `catalogue`**, with two sources: the six rows whose
  provenance is `llm:claude-opus-5`, and the 7 iron's row, whose provenance is `typed`. Each lists only its
  own slots' values. The set lookup's note, which says why its lofts are blank, is the finding's `notes`
  verbatim.
- **The Titleist T250 (2025) 7 iron is its own finding, method `typed`**, a set of one, because the user said
  at M15 that it was the 7 iron in the bag. Its row's note is the finding's `notes` verbatim. Both Titleist
  models have since left the bag: the M43 answer key's notes (`evals/club_spec/cases.md`) record them retired
  on 2026-11-10, when the user confirmed the Takomo 201 MKII set as the bag. Their findings are what a retired
  entry links to, on the past-clubs shelf.
- **A seeded finding's `retrieved_at` is its newest source's**, not the day of the import, so an import does
  not make old knowledge look new.
- **Nothing was added that the rows did not hold.** The catalogue has no appearance, so neither seed has a
  head shape, colours or lettering, even where a row's `head_type` words name the shape: a value no source
  gave is absent (the plan's rule 6), and a blank appearance field is drawn from a default.
