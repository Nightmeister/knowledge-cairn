# Situational Knowledge

## Purpose

This directory holds slice-specific durable knowledge — loaded on demand, not by default.
A Situational file can be any kind (a requirement, rule, decision, finding, or evidence); what makes it Situational is its **load policy** — relevant only to particular tasks — not its kind.

A Situational file captures a stable, slice-relevant knowledge area.
It is not a per-task run log, triage trail, or chronological findings dump — those stay in `../operational/task-progress.md` and the archive.

Situational may also preserve reasonably verbose rationale behind durable findings when the reasoning depends on detailed evidence, mappings, experiments, rejected interpretations, or implementation-specific caveats.

When a Situational item becomes broadly relevant to most tasks, promote the concise rule and brief rationale into General, leaving detailed evidence and fuller reasoning in Situational.

Situational files are not loaded by default.
They are selected based on the task brief.
Use the catalog in `index.md` to decide which Situational files to include in a planning or implementation session.

## When a file is warranted

A Situational file earns its place by being a coherent slice a task would load as a unit — a system, an area, an investigation — with its own Use When.
A passing mention or a lone durable line is not a slice: fold it into the relevant General or existing Situational file, or skip it — do not give it a stub of its own.
One coherent slice is one file (per `../frontmatter.md`, one file one purpose); resist both a grab-bag that mixes unrelated slices and a scatter of near-empty stubs.

## Usage Rule

Include a Situational file when:

- `../operational/task-brief.md` references it;
- the task brief depends on the system, schema, area, or behavior described by the file;
- a planning or implementation question cannot be answered from Operational and General alone.

Do not include all Situational files by default.

## Index

The file catalog — one row per Situational file, with Purpose and Use When — lives in `index.md`.
Keep it current as part of any Situational change.

## Maintenance Rule

Each Situational file declares its `type` and `source_of_truth` in frontmatter — `source_of_truth: repo|external` records whether the file's truth lives in the repo or offsite (re-verify `external` at its source).
Within the prose, still distinguish derived mappings from raw evidence and accepted choices from open gaps, note fragility as risk, and mark a reasoned conclusion as an inference rather than an observed fact.

Situational may include source traces, mappings, and implementation rationale when those details are evidence or interpretation, but exact current implementation inventory and mechanics are owned by source files, tests, schemas, scripts, and runtime observations.
Prefer pointing to those owners over restating code-readable detail.

Situational files must carry frontmatter per `../frontmatter.md`: `description`, `type`, `source_of_truth`, and `load_when` (all required — without a `load_when`, a file has no Use When on the selection surface and is never picked), plus `tags` where useful.
`index.md` mirrors each file's frontmatter — `description` as Purpose and `load_when` as Use When.
Frontmatter is the per-file source of truth; `index.md` is the selection surface.

Keep `index.md` current whenever Situational changes.
When adding, renaming, deleting, or materially repurposing a Situational file, update `index.md` in the same change with the file name, a one-line purpose, and when to use it.
Do not leave orphan Situational files that are not listed in `index.md` unless they are intentionally local-only and ignored by git.

When a Situational file becomes broadly applicable General, move the durable rule into General and leave the detailed evidence in Situational.
