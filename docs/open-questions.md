---
description: Candidate Knowledge Cairn additions awaiting field validation of their need, each with a revisit trigger.
tags: [knowledge-cairn, methodology, open-questions]
load_when: Weighing a candidate methodology addition, or acting on learnings after running Cairn on a real project.
---

# Knowledge Cairn — Open Questions

Candidate additions to the methodology: designs that look worth building, held back because "looks worth building" is not evidence.
Each entry records the sketched design and the field signal that would prove the need real — or show it never was.
An entry graduates when its trigger fires on a real project; an entry whose trigger never fires simply never gets built.
Read nothing here as commitment, and no absence of implementation as rejection.

This file is methodology meta, not project task context — it is never loaded for ordinary tasks.

## Candidate additions

Sketched but unbuilt; the open question in each is whether real usage will demonstrate the need at all.

### Knowledge-integrity layer (checker + optional gate)

A mechanical integrity layer: a canonical invariants list (orphan files, index↔frontmatter↔files coverage, archive-ledger coverage, unknown `type` values, invalid `source_of_truth` values), exposed as (a) zero-config `documentation-auditor` checks and (b) an optional `knowledge-check` validation-gate role a project binds to a real script/CI.
A reference checker/generator ships as an opt-in extension (runtime TBD — Python or Node); its `generate` mode would make `../system/ai-context/situational/index.md` and the `../system/ai-context/archive/index.md` ledger *generated* rather than hand-kept.

The baseline character-budget invariant is already carved out of this and handled by construction: `../system/ai-context/operational/baseline-charter.md` requires an exact count command (for example `wc -c`), never estimation, so that one invariant does not wait on this extension.
The remaining scope is the rest of the invariants list above plus the generator tooling.

- **Revisit when:** the hand-maintained indexes/ledger start drifting, or a project wants CI-enforced integrity.
- **Why deferred:** thresholds and the runtime choice want real usage; the hand-maintained form is fine at small scale.

### Freshness signal for external knowledge

Drift detection for `source_of_truth: external` knowledge (which drifts unobservably).
The free baseline is **git last-commit date** (NOT filesystem mtime — clobbered by clone), surfaced by the integrity checker as "not reviewed in N months."
A manual `as_of` attestation is the only signal for "re-verified against the source without editing" — but it is a re-verify *prompt*, not a guarantee, and risks becoming rubber-stamp theater.

- **Revisit when:** a real project shows external facts going stale without the git-date baseline catching it.
- **Why deferred:** the threshold N is per-domain and uncalibratable a priori; a manual `as_of` earns its cost only once that gap is demonstrated.

### Situational subdirectories (scaling the flat tier)

When `../system/ai-context/situational/` outgrows a comfortable flat index scan, partition it by **domain** (not by kind — kind is the `type` field).
Open sub-problem: a file carries several `tags`, so *which* tag graduates into a directory is unresolved — do **not** auto-promote.

- **Revisit when:** the flat `situational/index.md` becomes hard to scan (tens of files).
- **Why deferred:** the graduation rule needs a real corpus; premature nesting is worse than a flat list.

### Archive directory partitioning

When the flat `../system/ai-context/archive/` directory becomes unwieldy, time-partition it (`archive/<year>/` or `archive/<year>-Q<n>/`).
The archive ledger already makes entries findable in the meantime.

- **Revisit when:** the flat archive directory is unwieldy to browse.

### `type` vocabulary: open vs controlled

`type` is an open/extensible vocabulary today (`rule`, `invariant`, `decision`, `evidence`, `explanation`, `map`, …; the auditor warns on unknown values, never rejects).
A controlled enum plus per-type invariants (e.g. "a `schema-map` must name its owner") is possible later.

- **Revisit when:** real files reveal a stable set of genres and a felt need for type-specific checks.
- **Why deferred:** a vocabulary designed before the corpus exists mis-fits it.

### Internal-drift detection (no automatic signal)

With no `owner` field, internal knowledge that drifts when code changes is caught only by human-prompted reconciliation (the rich-prompt `documentation-auditor`) — there is no automatic worklist.
Open whether a lightweight, checkable "reconciled-as-of" marker (the commit/date a doc was last checked against the code it explains) is worth adding later.

- **Revisit when:** guided reconciliation proves to miss real internal drift in practice.
- **Why deferred:** precise code references rot under AI churn; a coarse marker may not pull its weight.

## Shipped, under field watch

Built and in the payload; the open question is whether it holds up under real use.

### Always-current lifecycle, validated under churn

The always-current discipline (scrub-to-current on change; no supersession tags) is designed but unproven under real external-requirement churn.
Watch whether the change-task scrub plus the `documentation-auditor` actually keep the base coherent when requirements come and go frequently.

- **Revisit when:** running a discovery-heavy / agile project where external requirements churn; if scrub-completeness slips, reconsider tooling support (the integrity checker's stale-reference check).
