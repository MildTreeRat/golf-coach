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
| `sweep.json` | The sweep's list of models and each item's state, including the ones not found and why (below). | M45 P11 wrote the list; the sweep phases (P39 to P45) set the states, through the `/gear-lookup` skill. |
| `requests/<request_id>.json` | Requests a golfer made from the phone and the lab answered, each naming its finding in `answered_by`, with its photo beside it as `<request_id>.<ext>` when it came with one. A request not yet answered is not here: it waits in the lab's `data/processed/gear/requests/`, where `golf-lab import-export` merges the phone's. `gear-check` refuses one here that is unanswered, answered by a finding it did not pass, or missing its photo. | `golf-lab gear-requests --answer REQUEST_ID FINDING_ID` (M45 P23), once the finding is in `findings/`; committed with it. |
| `README.md` | This page. | By hand. |

**The phone's copy is `crates/app/gear_db.json`**, not a file in this folder: every finding, sorted by id,
with no raw folder, written by `golf-lab gear-bundle` and never by hand. Its `revision` rises by one each time
the findings change, which is how a copy pushed to the phone wins over the bundled one (C6): `golf-lab
gear-push --simulator` (or `--device ID`) copies it into the app's container, where the phone reads it in
place of the one its build carries while its revision is higher (M45 P35). The pin
`the_committed_bundle_is_what_gear_bundle_makes_of_the_tree` (`crates/app/tests/gear_bundle.rs`) fails when
the two differ, so **a change under `findings/` is committed with the bundle it makes**.

## The sweep's list, `sweep.json` (M45 P11)

The models the sweep looks up (the plan's D15): the eleven makers' club sets, bags and balls of model
years 2022 to 2026, **one item per model**, a model's lofts, heads, colourways or colours being one
finding's variants (C22). It is `{"scope": ..., "items": [...], "left_out": [...]}`, items in sweep order
(maker group, then kind, then type, year and model), and the skill's `sweep <maker>` takes a group's `todo`
items in that order. An item's keys:

| Key | What it is |
|---|---|
| `id` | The id as asked, `finding_id(kind, make, model, model_year)`: what `golf-lab gear-lookup --item` reads and the skill's already-found rule looks for. |
| `maker` | The sweep group, one of the eleven. A maker's own putter brand is the maker's (C22): Scotty Cameron's items are `Titleist`'s, Odyssey's and Toulon Design's are `Callaway`'s. |
| `kind`, `make`, `model`, `model_year` | The item as the lookup is asked it. `make` is the brand it is sold under, `model` the maker's spelling, `model_year` the year it first went on sale (null where no page dated it). |
| `type` | For a club set, which club it is (`driver`, `fairway`, `hybrid`, `utility`, `irons`, `wedge`, `putter`, `complete_set`). A reading aid. |
| `source` | One page that showed the model and its year, where the lookup can start. Never a value's source. |
| `note` | Anything a looker-up should know (a putter line's heads, a year in doubt). |
| `state` | `todo`, `found` (with `finding_id`, the finding's own id, which may be dated where the item is not), `not_found` (with `why`), or `seeded` (with `finding_id`, a seed's: never looked up, the user's decision of 2026-11-18). A `todo` whose year is not 2026 stays `todo` and is not looked up, except PXG and Takomo, which keep every year (the user's decision of 2026-11-30, the plan's P39 to P45). |

`gear-check gear/` reads it as one more file after the findings, and refuses it when an id is not its
item's, an id is listed twice, a state is unknown, a `found` or `seeded` item names no finding of its kind
that passed (or a seed as found, or a web finding as seeded), or a `not_found` item gives no why. Its `ok`
line counts the items in each state. Models left out of the list on purpose (limited editions, tour-only
and Japan-only models, junior sets, chippers, models first sold before 2022) are named by class in
`scope`, and each one a listing session saw is in the file's own `left_out`, with why (D11: kept, though
nothing reads it). A kind a maker sells none of in those years (Takomo's bags, say) is a line in
`scope.absent` saying why, so no kind is missing silently. `gear-check` reads neither.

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
