# AI Context Organization

## Purpose

This directory is the knowledge system.
It supports collaboration between AI and human contributors and lives at the repository root because it is operational AI context, not ordinary project documentation.

The goal is to minimize context-loading overhead while keeping enough project knowledge for high-quality planning and execution.
Load the minimum context needed for each task.

## Sections

### Operational — Operational State

Location: `operational/`

Compact last-finalized operational state plus active-work overlays: the finalized state brief and context router (`operational/baseline.md`), advisory candidates (`operational/candidates.md`), accepted task scope (`operational/task-brief.md`), execution notes (`operational/task-progress.md`), and the durable-change package (`operational/task-knowledge-promotion.md`, with payload under `operational/payload/`).
Always load the Operational files the task needs; `operational/README.md` routes among them, and lifecycle policy and mechanics are in `task-lifecycle.md`.

Operational answers: *What are we doing right now?*

### General — Broad, Always-or-Often Loaded

Location: `general/`

Durable knowledge a task needs regardless of which slice it is — broadly applicable, of any kind (rules, boundaries, terminology, invariants, broadly-binding requirements).
The breadth, not the kind, is what makes it General.
The highest-priority tier, selected by relevance — when in doubt, load it.
Use `general/README.md` as the General index, inclusion guide, and promotion guide.

General answers: *How does this project work?*

### Situational — Slice-Specific, Loaded On Demand

Location: `situational/`

Durable knowledge relevant only to particular tasks — of any kind (requirements, rules, decisions, mappings, schema notes, investigations, open questions).
The load policy (situational, not broad), not the kind, is what makes it Situational; include only when relevant.
Use `situational/index.md` as the Situational catalog (what to load); use `situational/README.md` for the inclusion, maintenance, and promotion doctrine.
A section splits its catalog into a separate `index.md` once the listing earns it: Situational and `archive/` have; General (small and doctrine-heavy) keeps its catalog in `general/README.md`.
That asymmetry is intentional — do not "reconcile" it by re-fusing Situational or splitting General without cause.

Situational answers: *What does this particular task need?*

## Context Loading

Default context for the active agent:

```text
Operational (the files the task needs)
+
Required General
+
Required Situational
```

Planning should load the Operational files the task needs plus relevant General and selected Situational.
Implementation should load the Operational files the task needs plus the General and Situational files required by the accepted task.

Do not automatically load all Situational documents.
Select General and Situational files based on the task brief.
`archive/` is not loaded by default and is consulted only when investigating why prior work was done a certain way.

## Task Lifecycle

The four-phase task lifecycle (Selection → Definition → Execution → Finalization), durable-knowledge promotion, and the chat gates — policy and mechanics — are defined in `task-lifecycle.md`.
`operational/README.md` indexes the Operational files.
Review is an optional adversarial-review gate within Execution.

This file owns the knowledge-tier model the lifecycle moves work across (the Sections and Context Loading above) and the cross-tier promotion semantics below.

## Promotion Summary

Information may move between sections as the project evolves: active operational state belongs in Operational; broadly applicable knowledge of any kind in General; knowledge relevant only to specific slices in Situational; finalized task-progress evidence in `archive/` when a task is finalized.
Detailed promotion and maintenance rules live in each section README.

When a completed task produces durable knowledge, promote both the resulting rule/finding and the minimum necessary rationale to the appropriate durable section: General carries the stable rule with brief rationale (1–3 sentences, or a short `Rationale:` paragraph) where the reason affects future planning or implementation; Situational carries the detailed evidence, mappings, alternatives considered, and fuller reasoning; archive carries task chronology and forensic context.
A rationale belongs beside the rule or finding when omitting it would make future agents likely to reverse, rediscover, or misapply it.
Do not require reading `archive/` to understand ordinary current General or Situational, and keep current implementation detail code-owned — durable docs explain the reason, decision, boundary, or interpretation the code alone does not preserve.
