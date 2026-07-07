# Frontmatter Convention

Two kinds of file-level metadata: **routing** (`description`, `tags`, `load_when` — used to decide loading) and **treatment** (`type`, `source_of_truth` — what the knowledge is and where its truth lives).

## Where It Applies

| Location | Fields |
|---|---|
| `../situational/*` | `description`, `type`, `source_of_truth`, `load_when` (required); `tags` |
| `../general/*` | `description`, `type`, `source_of_truth` (required) |
| `templates/general/*` | as `../general/*` — a General template is a valid General file, generic until instantiated, and carries the frontmatter its instantiated copy keeps |
| Operational, READMEs/indexes, task templates, Archive, `../../AGENTS.md` | none (identified by fixed role; treatment fields would be constant) |

Every durable General/Situational file must carry the treatment fields.
Each file must carry exactly one `type`.

## Fields

```yaml
---
description: <one line: what this document is>
type: <rule | invariant | decision | evidence | explanation | guide | glossary | map | ...>
source_of_truth: <here | code | external>
tags: [<domain>, <keyword>, ...]
load_when: <condition, not a list: "when implementing/diffing X">
---
```

- **`description`** — one line, what the file is; the main routing surface.
  Keep proper nouns (match keys).
- **`tags`** — a consistent **domain tag** plus concept keywords; reuse tags, avoid synonyms (`payment`/`payments`).
- **`load_when`** — a loading *condition*, not a list of task types.

## `type` — What the Doc Makes You Do

Open vocabulary (the `documentation-auditor` warns on an unknown value, never rejects).
Pick the value whose behavior matches:

| `type` | Fires | Role |
|---|---|---|
| `invariant` | "never break this; stop if your change would" | normative — inviolable by the agent; only the user waives, at a boundary stop |
| `rule` | "stay within this; justify deviation" | normative — strong default |
| `decision` | "abide by this choice; don't relitigate" | normative — revisable convention |
| `evidence` | "weigh this; re-check its source" | descriptive claim |
| `explanation` | "build a mental model of how/why" | reference |
| `guide` | "here's how to perform this task" | reference — procedure |
| `glossary` | "use these terms this way" | reference |
| `map` | "start here; go to the real owner" | reference — routing (no authoritative detail of its own) |

Force runs `invariant` > `rule` > `decision`; where a file's force departs from its genre's default, say so in prose (there is no separate force field).

**Extended** (reach when needed): `objective` (soft internal target), `commitment` (guarantee/pledge), `standard` (conform-unless-justified), `log` (dated append-only record; mostly operational).

**Avoid** — the open vocab won't reject these, but they misfire: `requirement` → `rule`/`invariant` for a standing norm (the one-time "achieve X, then done" sense is a task-brief deliverable); `goal` → `rule` / `objective` (it under-binds); `finding` → `evidence` + a prose inference; `note` → pick a real type.

## `source_of_truth` — Where the Truth Lives

- `here` — truth lives in this file, canonically: trusted as-is, no re-verification.
- `code` — the code owns the truth and this file mirrors it, so an agent holds it without re-deriving it.
  The tree wins on every disagreement, so bringing the file level with the code is a **refresh, not a knowledge change**: overwrite it as soon as you notice it lag, with no digest, no proposal, and no approval.
  A lagging cache is a cache miss, not an error in the knowledge base.
  A cache carries no reasons: anything true because someone decided it goes in a `here` file, never in a cache — a reason overwritten by a refresh is gone, and the refresh cannot tell it from a stale fact.
- `external` — truth lives offsite (client requirement, provider behavior, industry standard); it drifts unobservably, so re-verify at the source.

Declare it on **every** durable file — including the cases the `type` hides: an `explanation` of an external system, a `glossary` of industry terms, and a `decision` adopting an external standard are all `external`.

## Maintenance

Keeping these files current, stable, and single-purpose over their life is `authoring.md`'s discipline (Maintaining Durable Docs), not this file's.
