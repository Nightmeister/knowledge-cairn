# Situational Knowledge

## Purpose

A Situational file captures a stable, slice-relevant knowledge area.
It is not a per-task run log, triage trail, or chronological findings dump — those stay in `../operational/task-progress.md` and the Archive.

Situational may also preserve reasonably verbose rationale behind durable findings when the reasoning depends on detailed evidence, mappings, experiments, rejected interpretations, or implementation-specific caveats.

When a Situational item is no longer conditional — most work would fire it — and clears General's promotion test (`general-knowledge.md`, Promotion Rules), promote the concise rule and brief rationale into General, leaving detailed evidence and fuller reasoning in Situational.

Use `../situational/index.md` to decide which Situational files to include in a planning or implementation session.

## When a File Is Warranted

A Situational file earns its place by being a coherent slice a task would load as a unit — a system, an area, an investigation, an activity — with its own Use When.
A passing mention or a lone durable line is not a slice: fold it into the relevant General or existing Situational file, or skip it — do not give it a stub of its own.
One coherent slice is one file (defined in `authoring.md`, one file one purpose); resist both a grab-bag that mixes unrelated slices and a scatter of near-empty stubs.

## Usage Rule

Include a Situational file when:
- `../operational/task-brief.md` references it;
- the task brief depends on the system, schema, area, or behavior described by the file;
- a planning or implementation question cannot be answered from Operational and General alone.

Do not include all Situational files by default.

## Index

The Situational index — one row per Situational file, with Purpose and Use When — lives in `../situational/index.md`.

## Maintenance Rule

Each Situational file must carry the frontmatter defined in `frontmatter.md`: the required `description`, `type`, `source_of_truth`, and `load_when` fields, plus `tags` where useful.
The `load_when` field is required because, without it, a file has no Use When on the selection surface and is never picked.
Within the prose:
- distinguish derived mappings from raw evidence;
- distinguish accepted choices from open gaps;
- note fragility as risk;
- mark a reasoned conclusion as an inference rather than an observed fact.

Situational may include source traces, mappings, and implementation rationale when those details are evidence or interpretation, but exact current implementation inventory and mechanics are owned by source files, tests, schemas, scripts, and runtime observations.
Prefer pointing to those owners over restating code-readable detail.

A row's Purpose and Use When must not disagree with the file's `description` and `load_when`, but they need not repeat its wording.
The two surfaces are read differently — a row is scanned against its siblings, a `description` stands alone — and forcing one string to serve both registers is what makes them drift.
The auditor reconciles them by meaning, not by string match.
Frontmatter is the per-file source of truth; `../situational/index.md` is the selection surface.

Keep `../situational/index.md` current whenever Situational changes.
When adding, renaming, deleting, or materially repurposing a Situational file, update `../situational/index.md` in the same change with the file name, a one-line purpose, and when to use it.
Do not leave orphan Situational files that are not listed in `../situational/index.md` unless they are intentionally local-only and ignored by git.
