# Operational

Operational is the small, current working context for planning and implementation: the active task's files, the compact finalized baseline, and the reference files that support the lifecycle.
This README is the tier's index — the rules bind where they live (see Where The Rules Live below).

Operational is part of the broader knowledge model:

- Operational (this directory) is concise operational state and active-work context.
- General (`../general/`) is broad, always-or-often-loaded knowledge of any kind: rules, boundaries, the evidence hierarchy, terminology, invariants.
- Situational (`../situational/`) is slice-specific knowledge of any kind, loaded on demand: requirements, rules, mappings, schema notes, investigations, open questions.

Planning should load the Operational files the task needs plus relevant General and selected Situational.
Implementation should load the Operational files the task needs plus the General and Situational files required by the accepted task.
`../archive/` is not loaded by default and is consulted only when investigating why prior work was done a certain way.

## Files

- `baseline.md` — compact last-finalized operational state brief and context router.
- `baseline-charter.md` — the content rules and size budgets governing `baseline.md`; load when creating or updating it.
- `candidates.md` — the standing list of candidates (follow-ups discovered in Cairn-tracked work), captured functionally.
  Advisory Selection input, not the project's authoritative backlog.
- `task-brief.md` — the accepted task definition, or a placeholder when no bounded task is active.
- `task-brief.template.md` — template for creating accepted task briefs.
- `task-progress.md` — living execution notes for the task brief, or a placeholder when no task is active.
- `task-progress.template.md` — reusable shape for task-progress notes.
- `task-knowledge-promotion.md` — the durable-change package for the active task, or a placeholder when nothing is pending.
- `task-knowledge-promotion.template.md` — template for the knowledge-promotion package.
- `validation-commands.md` — the validation moments and the commands the project binds to each; load to choose task-specific checks.
- `finalization.md` — the step-by-step Finalization procedure; load at Finalization.
- `knowledge-seeding.md` — the post-install interview that fills the General starting points; load when you pick up its seeded candidate (ad-hoc work, no brief).
- `ingestion.md` — the standing procedure for filing a source's content (one source, or a whole scope) into durable knowledge; load when a caller hands ingestion something to file — the user, or a procedure driving it as one step.
- `payload/` — directory for whole files pending promotion; see `payload/README.md`.

## Where The Rules Live

- The task lifecycle — Selection, Definition, Execution (progress discipline, git hygiene), the Review gate, Durable Changes, Abandonment, and the chat gates, policy and mechanics alike: `../task-lifecycle.md`.
  Load it for any define / execute / review / finalize work.
- The step-by-step Finalization procedure: `finalization.md` — load on `finalize`, not during ordinary work.
- The knowledge-seeding interview procedure: `knowledge-seeding.md` — load when its candidate is picked up, not during ordinary work.
- The document-ingestion procedure: `ingestion.md` — load when the user hands over a document to file; the trigger lives in `../task-lifecycle.md` (Document Ingestion).
- `baseline.md` content rules and hard size budgets: `baseline-charter.md` — load when writing `baseline.md` (at Finalization or a direct between-task edit).
- The validation moments, their contracts, and the project's command bindings: `validation-commands.md` (the owner of validation policy).
- Candidate-list discipline: `candidates.md` describes its own rules.
- Frontmatter for durable General/Situational docs: `../frontmatter.md`.
- Payload mirror-path apply semantics: `payload/README.md`.
