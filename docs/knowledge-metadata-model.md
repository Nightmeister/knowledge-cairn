---
description: Why Knowledge Cairn's durable-knowledge frontmatter is shaped as it is — the two behavioral spines, the type / source_of_truth model, the field-vs-prose test, and the naive-reader calibration method.
tags: [knowledge-cairn, methodology, frontmatter, metadata, taxonomy, rationale]
load_when: Revisiting the frontmatter/metadata design, choosing or adding a `type` value, deciding whether a new axis should be a field, or calibrating a new mnemonic.
---

# Knowledge Metadata Model — Rationale

Cairn's durable-knowledge files carry two treatment fields: `type` and `source_of_truth`.
This document explains the model and why each choice is made.
The normative convention (the "what") is in `../system/ai-context/methodology/frontmatter.md`; this is the reasoning.

## Design Premise: The Reader Is an AI

Cairn's primary consumer is an AI agent.
A metadata token therefore has to **fire the intended behavior on sight**, without the agent first reading a definition.
A name that needs a doc to explain it fails for the case that matters most — the agent that loads the file mid-task and acts on it.
Every choice below is made against that test and checked with the calibration method described at the end.

There is a human/AI split worth stating: the human is onboarded **once** and can adapt to an unusual term; the AI arrives **fresh every session** and cannot be pre-agreed-with.
So cold-firing is optimized for the AI, under a hard constraint that a token must never contradict accepted human meaning — and those rarely conflict, because a token that trades on a quirk of meaning fires *worse*, not better.

## The Two Behavioral Spines

Durable knowledge is organized by two ordinal spines.
What routes an agent's behavior is the **rung**, not the human genre label:
- **Normative — interrupt level (how hard to stop):** `invariant` (stop if you can't meet it) > `rule` (hold unless well justified) > `decision` (revisable standing convention).
- **Descriptive — confidence (how readily to overturn):** observed (`here`) > stated (`external`) ≈ inferred > assumption.

Two consequences:
- **`decision` is the softest normative rung, and it is live.** As a current convention, a decision is kept current; git holds the superseded ones.
  So decisions need no supersession tags.
  On the spines, the one record/snapshot genre is raw `evidence` (the extended `log` is the other record genre — rare, and off the spines).
- **The confidence spine's top two rungs *are* `source_of_truth`** (observed = `here`, stated = `external`); the lower rungs (inferred, assumption) are prose markers.

Off the spines sit the **reference genres** — `explanation`, `guide`, `glossary`, `map` — whose signal is *use* (understand / follow / define / navigate), not a level.

## When an Axis Is a Field vs. Prose

The central design question is when a behavioral axis earns a frontmatter field rather than living in prose.
The rule:

> **An axis earns a field only if it (a) is not reliably recoverable from the content, (b) feeds a process that must query it without re-reading, and (c) can be assigned consistently by an AI author.**

- **Origin is a field (`source_of_truth`).** It passes all three: origin is often not stated in the content; it feeds freshness re-verification (find all `external`, re-check at the source); and `here`/`external` is a clean binary.
  Origin also cannot fold into `type` — a single genre noun cannot carry origin without distorting force or modality — so it is orthogonal to `type` and gets its own field.
- **Force stays on the type-ladder plus prose.** An explicit force level fails all three: content and genre already carry force (an explicit level changes no reader action), and different authors assign the level inconsistently.
  So force rides `invariant`/`rule`/`decision`, with a prose clause when a file's force departs from its genre default.
- **Confidence is the same shape:** its firm end is `source_of_truth`; its tentative end (inference, assumption) is a transient state that should *resolve*, so it lives in prose.

## The `type` Palette

Open vocabulary; the auditor warns on unknown values, never rejects.
The core, extended, and not-recommended sets are in `../system/ai-context/methodology/frontmatter.md`.
The non-obvious calls:
- **`requirement` is not a durable type.** A durable requirement is a standing norm — a `rule`/`invariant` (live, same maintenance, force prose-recoverable).
  The one-time "build X, then done" sense is a **task-brief deliverable**.
  So `requirement` lives in the task/brief vocabulary; durable norms use `rule`/`invariant`.
  A word per tier, rather than a false choice inside one file.
- **`decision` is the softest normative rung, and live** (see spines).
- **`log` is extended, not core:** logs live mostly in operational `../system/ai-context/operational/task-progress.md` and the un-typed `../system/ai-context/archive/`; a durable `log` is rare (a standing decision/incident log).
- **`map` is the orientation/routing token** — "start here," points to the real owners, holds no authoritative detail.
  `overview` drifts into `explanation` and `orientation` is a near-synonym, so `map` is the token to use.
  A big-picture *understanding* of an area is a short `explanation`.
- **`finding` is not recommended:** a conclusion is `evidence` + a prose *inference* marker, and stabilizes into `explanation`/`rule`.
- **`goal` is not recommended:** it under-binds (reads optional).
  Use `rule`, or `objective` for a genuinely soft target.

## Homogeneity Is a Retrieval Safeguard

One `type` per file — but the point is *retrieval*, not tidiness.
Context loads at file granularity by aboutness; a grab-bag file has fuzzy aboutness, so an agent won't reach for it when it should (the knowledge goes dark) and, when it does, the extra purposes pollute context.
The inability to assign a single `type` is therefore a *decomposition signal*: split by (topic × purpose) into coherent retrieval units, and prefer a new coherent file over appending to a mismatched one.
Intentional hubs (`map`) are exempt — their aboutness stays predictive.

## Alternatives Cairn Does Not Use

- **Origin baked into `type`** (e.g. one word for "external requirement") — a genre noun distorts under the load: a normative word flips to obey, a sourcing word collapses to a pointer.
  Origin stays a separate field.
- **A force or confidence level field** — behaviorally redundant with content and assigned inconsistently by different authors.
- **`superseded_by` / `status`, `owner`** — git and `../system/ai-context/archive/` hold history; precise code references rot under AI churn.

## Calibrating the Vocabulary

The words and the field-vs-prose calls are settled with a naive-reader test, and the same test extends the system: reuse it for any new `type` value, field, or directory name.
Spawn fresh agents that have not read Cairn (kept away from the repo); show each one candidate in isolation; ask open-ended what it makes them expect and *do*.
Two shapes:
- **Cold-read (naming):** "what does this token fire?" — measures the mnemonic, not the docs.
  Replicate the load-bearing candidates; run within-subjects distinctness probes for adjacency claims.
- **Behavioral A/B (field vs. prose):** give a task plus a knowledge snippet under competing representations (type-only / prose / field) and measure the *action* taken.
  If the action is the same, the extra structure is inert.

Use a between-subjects design to avoid cross-priming.
Caveat: same-generation readers calibrate for current models; the strongest signal is convergence across *different* candidate words onto one concept.

What the calibration shows:
- The `type` words fire their intended behavior cold; `explanation` and `decision` separate cleanly ("illuminate" vs. "commit"); `map` reads as a router.
- Origin does not ride on a genre noun, so it is its own field, named for the re-verify action (`source_of_truth`).
- `type` predicts a live-vs-record maintenance split; `decision` reads live as a standing convention.
- A force-level field changes no reader action and is assigned inconsistently, so force stays on the type-ladder plus prose.
