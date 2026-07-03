# Knowledge Promotion — [task name]

This package is the single capture surface for durable knowledge: append a raw candidate line the moment a durable-looking discovery, decision, or standing risk lands, and mature raw candidates into Changes entries (or strike them with a one-line reason) before a task-scoped commit, before review dispatch, and at finalization-readiness.
If there is no durable knowledge to promote, do not add filler just to touch this file; the explicit "No durable knowledge to promote." line is required only when Finalization or finalization-readiness is on the table.

## Candidates (captured, not yet packaged)

- <one line per durable-looking discovery, decision, or standing risk — appended when it lands; promoted into Changes or struck with a one-line reason at packaging moments; never applied raw.
  Volatile ids are allowed here and generalized at packaging.>

## Summary

[The story: what durable knowledge this task produced and why it matters.
2–6 sentences.
This is what gets read; everything below is detail.]

## Changes
*(Add entries under a group as the task produces that kind of change.)*

### New files — in payload
- `payload/<section>/<file>.md` — [what it documents]

### Replacements / substantial edits — in payload
- `payload/<section>/<file>.md` → replaces `<section>/<file>.md` — [what changed]

### Inline edits — to be applied directly
- `<section>/<file>.md` — [precise instruction]
- `../AGENTS.md` (the router) — [a rail, grant, or identity distillation to keep in sync with its durable owner]

### Baseline Delta

Use this shape for every proposed `baseline.md` update.
Write "no baseline change" only when the task has no finalized operational-state consequence.
Do not paste proposed prompt text, task history, command output, field-level mappings, or source evidence into this section.

- Required baseline change: [compact operational consequence, or "no change"]
- Existing entry to replace/consolidate: [`baseline.md` heading/bullet, or "none"]
- Owner General/Situational doc for detail: [`general/<file>.md`, `situational/<file>.md`, or "not needed — compact operational state only"]
- Characters added / removed: [+N / -N, measured as characters in `baseline.md`]
- Budget confirmation: [each budget in `baseline-charter.md` confirmed against the measured post-delta sizes, or the violation that must be consolidated before the update is accepted]

## Reconciliation
- Superseded / removed: [existing knowledge retired or replaced, or "none"]
- Deferred as standing items: [open question / risk emitted, or "none"]
- Open reconciliations resolved: [conflicts/tensions this knowledge-promotion package closes, or "none"]
