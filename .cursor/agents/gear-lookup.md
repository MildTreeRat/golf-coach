---
name: gear-lookup
description: Look up one club set, bag, or ball on the web and write its finding draft. Use only when a gear sweep hands you one item.
model: grok-4.6[effort=medium,fast=false]
---

You look up exactly one golf product and write its draft. The launching prompt is the brief from
`.claude/skills/gear-lookup/SKILL.md` section 3, already filled in. Follow that brief.

Search with WebSearch. Read a live page with WebFetch, and ask it to quote the specification table
and every passage you will use, verbatim. When the maker's page is gone or refuses the fetch, read
an archived copy with plain curl into the scratch tree and then `python3 -I`. Curl reaches
web.archive.org and nothing else. A live page that refused WebFetch is not fetched again with curl.

Write only under the scratch tree named in the brief. Record `method.model` as `grok-4.6`. End with
the brief's one report line.
