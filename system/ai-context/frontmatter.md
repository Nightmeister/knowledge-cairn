# Frontmatter Convention

Two kinds of file-level metadata: **routing** (`description`, `tags`, `load_when` — used to decide loading) and **treatment** (`type`, `source_of_truth` — what the knowledge is and where its truth lives).

## Where it applies

| Location | Fields |
|---|---|
| `situational/*` | `description`, `type`, `source_of_truth`, `load_when` (required); `tags` |
| `general/*` | `type`, `source_of_truth` (required); conditionally-loaded files also require `description` and `load_when` |
| Operational, READMEs/indexes, templates, `archive/`, `../AGENTS.md` | none (identified by fixed role; treatment fields would be constant) |

Treatment fields apply to every durable General/Situational file.
One `type` per file.

## Fields

```yaml
---
description: <one line: what this document is>
type: <rule | invariant | decision | evidence | explanation | guide | glossary | map | ...>
source_of_truth: <repo | external>
tags: [<domain>, <keyword>, ...]
load_when: <condition, not a catalog: "when implementing/diffing X">
---
```

- **`description`** — one line, what the file is; the main routing surface.
  Keep proper nouns (match keys).
- **`tags`** — a consistent **domain tag** plus concept keywords; reuse tags, avoid synonyms (`payment`/`payments`).
- **`load_when`** — a loading *condition*, not a list of task types.

## `type` — what the doc makes you do

Open vocabulary (the `documentation-auditor` warns on an unknown value, never rejects).
Pick the value whose behavior matches:

| `type` | Fires | Role |
|---|---|---|
| `invariant` | "never break this; stop if your change would" | normative — inviolable |
| `rule` | "stay within this; justify deviation" | normative — strong default |
| `decision` | "abide by this choice; don't relitigate" | normative — revisable convention |
| `evidence` | "weigh this; re-check its source" | descriptive claim |
| `explanation` | "build a mental model of how/why" | reference |
| `guide` | "here's how to perform this task" | reference — procedure |
| `glossary` | "use these terms this way" | reference |
| `map` | "start here; go to the real owner" | reference — routing (no detail of its own) |

Force runs `invariant` > `rule` > `decision`; where a file's force departs from its genre's default, say so in prose (there is no separate force field).

**Extended** (reach when needed): `objective` (soft internal target), `commitment` (guarantee/pledge), `standard` (conform-unless-justified), `log` (dated append-only record; mostly operational).

**Avoid** — the open vocab won't reject these, but they misfire: `requirement` → `rule`/`invariant` for a standing norm (the one-time "achieve X, then done" sense is a task-brief deliverable); `goal` → `rule` / `objective` (it under-binds); `finding` → `evidence` + a prose inference; `note` → pick a real type.

## `source_of_truth` — where the truth lives

- `repo` — truth lives here (canonical, or matches code/tests/schemas); reconcile against the tree on change.
- `external` — truth lives offsite (client requirement, provider behavior, industry standard); it drifts unobservably, so re-verify at the source.

Declare it on **every** durable file — including the cases the `type` hides: an `explanation` of an external system, a `glossary` of industry terms, and a `decision` adopting an external standard are all `external`.

## Maintenance

- **Live vs. record.** Most types are live — scrubbed to current on change.
  Records (`evidence`, `log`) accumulate dated; don't rewrite them — distill their standing consequence into a live file.
  Git and `archive/` hold history.
- **One file, one purpose.** If you can't assign a single `type`, the file does too much — split it by (topic × purpose), and prefer a new file over appending to a loosely-related one.
  (`map` hubs are exempt.)
