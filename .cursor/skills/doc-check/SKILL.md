---
name: doc-check
description: Reconcile the docs with the code, starting from tests/test_docs_truth.py. Use when the user types /doc-check.
disable-model-invocation: true
---

# Doc check

Use the Task tool with `subagent_type: doc-keeper` to reconcile this repo's documentation with its
code. Wait for it. Do not set `run_in_background`. Do not pass `model`.

Extra context from the user (may be empty — if so, run the standard pass): the rest of the user's
message.

Pass the agent this instruction:

> Run the doc-truth oracle first, work only from its failures, auto-fix mechanical claims, and
> report anything needing a sentence rewritten. Return the two-table contract and the final pytest
> line. `verdict: clean` is a correct and expected result — do not manufacture findings.

Relay both tables to the user verbatim. Do not apply anything from the `NEEDS YOU` table yourself;
those are the user's to word.
