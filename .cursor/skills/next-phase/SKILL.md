---
name: next-phase
description: Resume a phased plan from docs/plans/ in a fresh session and complete exactly one phase, then stop. Use when the user types /next-phase.
disable-model-invocation: true
---

# Next Phase

Plan (optional): the rest of the user's message.

1. Open the plan in `docs/plans/` (the one named above, or the one with unfinished phases; ask if
   several) — **by its map, not end to end** (*Reading the plan*, below). A plan whose status
   checklist says **Archived** is not unfinished work. Skip it unless the user named that plan.
2. Find the first unchecked phase: any State that is not ✅ (in an older `- [ ]` list, any `[ ]`).
   **Mark it started before any other work** — set its State cell to `🔄 Started <YYYY-MM-DD HH:MM>`
   (in a `- [ ]` list, append it to the row). The time is the machine's local time, from
   `Get-Date -Format 'yyyy-MM-dd HH:mm'` on PowerShell or `date '+%Y-%m-%d %H:%M'` on bash, batched
   with the map.    If the row already reads 🔄, a previous attempt was cut off: leave the marker as it
   is and follow *Resuming*, below.
   When the phase is **P0**, the started marker comes first, then the Obsidian board
   (*Obsidian board*, below): create the card if this milestone has none, then move it to
   In progress. A resumed P0 does the same when the card is not already there.
3. Read only the context that phase needs. Complete that one phase. Run its Verify command. The
   tick requires exit 0. If the phase names no command, stop and ask — a sentence cannot pass.
   A precondition only the user can meet is `BLOCKED` when nobody is here to meet it, and a
   question to ask when they are.
4. Check it off in the plan doc (✅ replaces the 🔄) and append what the phase found to the plan's
   findings. Address anything a later phase must know **to that phase by number** — "**For P12**:
   …" — because that is how the later phase finds it without reading every finding.
   If the plan says this phase commits partial work and leaves its row 🔄, look up about four
   items, commit, and leave the row. That stop is a checkpoint, not done. An orchestrator launches
   the next batch; a hand-run `/next-phase` stops here.
   When the row you just set to ✅ is the last phase and every checklist row is ✅, move
   that milestone's card to Done (*Obsidian board*). A 🔄 checkpoint does not move it.
5. **Stop.** Do not start the next phase. Reply briefly: what was done, what's next, and suggest a
   fresh chat then `/next-phase`.

If something in the plan turns out wrong, stop and ask instead of improvising.

## Obsidian board

The Golf coach board lives in the Aaron Vault on **this machine**. The golf-coach repo does not
store that path. Resolve the vault, then edit the markdown. Do not commit the vault unless the
phase's plan says to.

- **macOS:** `/Users/aaron/Documents/Aaron Vault`
- **Windows:** `$env:USERPROFILE\Documents\Aaron Vault`

If that folder is not there, read Obsidian's vault list and use the vault named `Aaron Vault`:

- **macOS:** `~/Library/Application Support/obsidian/obsidian.json` (`vaults`, each entry's `path`)
- **Windows:** `$env:APPDATA\obsidian\obsidian.json`

Board: `<vault>/projects/Golf coach/Task Board.md`. Card notes:
`<vault>/projects/Golf coach/cards/`. The card standard is
`<vault>/projects/Golf coach/Card standard.md`. Read it before creating a card.

The milestone id is the `m<digits>` in the plan filename, written `M<digits>` (`m38-iphone-app.md`
→ `M38`). A plan with no milestone number uses its short title and no M prefix. A card exists
when a board line contains `M<digits> -` or `[[M<digits> -`. Match the number, not the blurb.

**Create, when none exists.** The blurb is a few words from the plan title (`M38 - iPhone app`).
Write `cards/<title>.md` with a `# <title>` and a `## Details` list, one line per checklist
phase (`- P0 <what>`). Add `- [ ] [[<title>]]` under `## To-do`. Leave the `%% kanban:settings`
block alone. If the note already exists, do not rewrite it.

**Move.** Cut that one checkbox line from whichever column holds it and place it at the bottom
of the target column. `## In progress` at P0. `## Done` when the last phase is ticked ✅.
Already in the target column: leave it. Never add a second line for the same milestone.

## Reading the plan

Plans can run past 1,500 lines and grow by a findings entry every phase. Read whole, the plan alone
was a sixth of every phase's input tokens in one measured run, and close to a third by P10. Map it
first with the Grep tool, pattern `^## |^### `, on that file only. Do not read the file first.

Then read:

- **everything above `## Phases`** — the checklist, the rules, the verify commands, the decisions
  and calls. It is the contract, and it does not grow.
- **your own `### Pn` section.**
- **from `## Phase findings`, only**: the entries your section's Read line names; every line
  addressed to your phase (Grep `\bP<n>\b` below the findings heading, then read the items it
  lands in); and lines naming the files your section lists. A finding that contradicts the plan
  wins, so these greps are not optional — they are the cheap way to be sure none is missed.

A plan without that `## Phases` / `## Phase findings` split is read whole.

## Spending context

Every tool call re-sends your whole context: at 200k, one extra call costs what reading 200k tokens
does, and a phase can make 45–95 calls. So:

- Batch independent reads — several tool calls in one message — rather than one probe per turn.
- Read a file once, whole or in the ranges you need, and do not re-read what has not changed.
- Pipe build and test output through `Select-Object -Last` on PowerShell, or `tail` on bash, or
  Grep the output for the failures.

## Resuming

A 🔄 row means a session started this phase and was cut off — usually by a usage limit, mid-phase —
so its partial work may be in the tree. Before writing anything, list what changed after the
marker's time:

```
git status --short
git log --oneline --since="<marker time>"
```

Then the files newer than the marker, skipping `.git`, `node_modules`, `target`, `.next`, `.venv`
and `venv`. On PowerShell:

```
Get-ChildItem -Recurse -File -ErrorAction SilentlyContinue |
  Where-Object { $_.LastWriteTime -gt [datetime]'<marker time>' -and $_.FullName -notmatch '\\(\.git|node_modules|target|\.next|\.venv|venv)\\' } |
  Select-Object -ExpandProperty FullName
```

On bash:

```
find . -type f -newermt '<marker time>' -not -path './.git/*' -not -path '*/node_modules/*' -not -path '*/target/*' -not -path '*/.next/*' -not -path '*/.venv/*' -not -path '*/venv/*'
```

Read what that lists against your section's Files line: keep what is correct, finish what is not,
and say in the findings that the phase was resumed. Restarting from nothing pays for the same phase
twice.
