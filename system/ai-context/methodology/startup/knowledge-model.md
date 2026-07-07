# The Knowledge Model

This is the tier model for `ai-context/` — the durable context Knowledge Cairn organizes for AI-assisted work.

Every tier carries a human `README.md` (what the tier is) and an `index.md` (what it holds).
For the knowledge tiers — General, Situational, Archive — the tier's doctrine (what earns a place, when it loads, how to promote into it) lives in its doctrine doc (`../general-knowledge.md`, `../situational-knowledge.md`, `../archive.md`); Operational is live state with a fixed manifest, so its policy is the lifecycle and the procedures that read and write its files.

## Tiers

### Operational — Operational State

Location: `../../operational/`

Active-work state and standing workflow inputs: advisory candidates (`../../operational/candidates.md`), accepted task scope (`../../operational/task-brief.md`), execution notes (`../../operational/task-progress.md`), the durable-knowledge digest (`../../operational/task-digest.md`, with its annex under `../../operational/digest-annex/`), and validation bindings (`../../operational/validation.md`).
Always load the Operational files the task needs; `../../operational/index.md` manifests them, and lifecycle policy is in `../task-lifecycle.md`.

Operational answers: *What are we doing right now?*

### General — Always Loaded

Location: `../../general/`

Durable knowledge every frame needs — of any kind (rules, boundaries, terminology, invariants, broadly-binding requirements); every-frame need, not kind, is what places knowledge here.
The whole tier loads at startup, never selected: judging whether one of its files matters to the task would take already knowing what it says — a safety rail being the clear case.
`../general-knowledge.md` owns the bar for entry, the routing of narrow statements to Situational, and the size budget.

General answers: *How does this project work?*

### Situational — Loaded on Demand

Location: `../../situational/`

Durable knowledge loaded when the work calls for it — of any kind (requirements, rules, decisions, mappings, schema notes, investigations).
The load policy — on demand, not always — is what makes it Situational; a file is a coherent unit a task loads as a whole (a system, an area, an investigation, an activity), so related knowledge arrives together.
Use `../../situational/index.md` to select what to load, and `../situational-knowledge.md` for the inclusion, maintenance, and promotion doctrine.

Situational answers: *What does this particular work need?*

## Context Loading

Default context for the active agent:

```text
Operational (the files the task needs)
+
General (the whole tier)
+
The brief's Required Context
```

General comes first and is not selected: it loads whatever the task is, and the brief cannot narrow it (`../general-knowledge.md` owns the doctrine).
Everything after it is chosen for the work: planning loads the Operational files the task needs plus selected Situational; implementation loads the Operational files the task needs plus the accepted brief's Required Context.

`../../archive/` is not loaded by default; read the pertinent record(s) only when investigating why prior work was done a certain way; `../archive.md` governs how Archive entries are treated — historical, not doctrine, preserved rather than scrubbed to current.

## Promotion Summary

Information may move between tiers as the project evolves: active operational state belongs in Operational; knowledge every frame needs in General; knowledge loaded on demand in Situational; finalized task-progress evidence in `../../archive/` when a task is finalized.
Detailed promotion and maintenance rules live in each knowledge tier's doctrine doc.

When a completed task produces durable knowledge, promote both the resulting rule/finding and the minimum necessary rationale to the appropriate durable tier:
- General carries the stable rule with brief rationale;
- Situational carries the detailed evidence, mappings, alternatives considered, and fuller reasoning;
- Archive carries task chronology and forensic context.

Do not require reading `../../archive/` to understand ordinary current General or Situational.
Keep current implementation detail code-owned — durable docs explain the reason, decision, boundary, or interpretation the code alone does not preserve, carrying only enough implementation summary to orient the reader.
A **cache** is the declared exception to that last clause and preserves nothing: it mirrors code-owned fact so an agent orients without re-deriving it, and the code stays the owner (`../frontmatter.md`, `source_of_truth: code`).
