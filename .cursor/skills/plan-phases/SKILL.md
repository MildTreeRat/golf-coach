---
name: plan-phases
description: Deep phased planning. Interviews the user thoroughly, then produces a plan split into small, low-context phases, documents it, and stops after every phase. Use when the user types /plan-phases or asks to plan a feature, refactor, or project.
disable-model-invocation: true
---

# Phased Planning

Task to plan: the rest of the user's message.

## 1. Research first (no edits)
Explore the relevant code, docs, and existing plans in `docs/plans/` before asking anything. Don't ask what you can find yourself.

## 2. Interview until ambiguity is gone
- Ask in the chat, in rounds (up to 4 questions per round). There is NO cap on rounds. Number the questions. Offer a recommended option in each one and mark it `(recommended)`. Then stop the turn and wait.
- Cover: goals, scope/non-goals, constraints, edge cases, data/API shapes, UX, testing, rollout, and anything the code research surfaced.
- After each round, reassess. Simple tasks may need 1 round; complex ones may need 5+.
- Before any phase is drafted, list every decision that would change the plan. One row each: the decision, the options, the user's answer. A row with no answer is still open — ask it, at most four this round, then stop and wait.
- Do not write phases while any row is blank. The table is the check. Your confidence is not.

Pin once with Alt+Enter (Windows) or Option+Enter (Mac) and these rules stay on for the chat.

A plain `/plan-phases` attaches to one message. If you do not pin, start each reply with `/plan-phases`. Same chat, the earlier rounds are in the transcript: continue from the first blank row. Do not restart, and do not re-ask a row that already has the user's answer.

## 3. Write the plan
Break the work into phases P0, P1, P2...
- Each phase must be small in scope and completable by a fresh session with minimal context.
- If a phase fails that test, split it until it passes.
- **One phase, one gate.** A phase's cost grows with the square of its length, because every tool call re-sends everything before it. In one measured plan, the three costliest phases each had a title joined by "and" over parts with their own done criteria. They peaked past 300k context and cost 17–25M input tokens each, against 7–11M for the rest. If a title needs an "and" and each half could go green on its own, make it two phases. The same split applies to a Done line with two checks that could pass separately, and to two verify commands that could go green on their own.
- Aim for a phase that finishes under ~250k context. That figure is an aim, not a measurement. You cannot know the cost before the phase runs, so do not estimate tokens.
- For each phase list: goal, **what to read** (files, plus the earlier phases' findings it depends on, by phase number), files likely touched, done criteria, the verify command.
- **Verify is a command** the phase runs, and exit 0 is the gate. Name it (`cargo test …`, `.venv/Scripts/python.exe -m pytest …`). A sentence cannot fail a build. The only prose allowed is a precondition only the user can meet, and an unattended run reports `BLOCKED` there. A phase with no command is not a phase yet.
- **Lay the plan out for `/next-phase`'s map.** It reads everything above `## Phases` and the phase's own section, and greps the findings. So keep what every phase must know above `## Phases`: status checklist, rules, verify commands, decisions. Phases go under `## Phases` as `### Pn — title`. Findings go last, under `## Phase findings`, as `### Pn (date)`, and anything a later phase must know is addressed to it by number (`**For P12**: …`).
- **The status checklist is what `/orchestrate` reads, and all it reads.** Put it under `## Status checklist`, end that section with a `---` line, and make it a table `| Phase | What | State |`, one row per phase: `| **P3** | <title> | ⬜ |`. State is `⬜`, `🔄 Started <YYYY-MM-DD HH:MM>`, or `✅ Done *(YYYY-MM-DD)*`.
- Anything only the user can do (install, sign in, approve, answer) belongs in the phase that needs it, stated as a precondition, so an unattended phase run stops and asks instead of guessing.
- **P0 is always:** write this plan to `docs/plans/<short-name>.md` with a status checklist, so other sessions can see where things stand. Then put the milestone on the Obsidian board: read *Obsidian board* in `.cursor/skills/next-phase/SKILL.md` and do it. Create the card when that milestone has none, then move it to In progress.
- The plan must state: **stop after every phase. Every time.** Update the checklist in the plan doc when a phase is done.
- The plan itself can be verbose.

## 4. After approval
Do P0 only, then stop. P0 includes the plan file and the board move in the next-phase skill's *Obsidian board* section. Tell the user to start a fresh chat and run `/next-phase` to continue one phase at a time, or `/orchestrate` to run the remaining phases back to back in fresh subagents.

## Communication
Keep all messages to the user brief and concise. Only the plan document may be long.
