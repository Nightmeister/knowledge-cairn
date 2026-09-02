# Changelog

All notable changes to Knowledge Cairn are documented here.

## Unreleased

### Extensions

- Add the optional Task Plans extension for deriving a detailed, revisioned execution route from every accepted Task Brief.
  It installs extension-owned Operational plan state, planner-only contract and route maintenance, model-independent Execution handoffs, explicit replanning handoffs, Task Progress integration, and Finalization and Abandonment seams without adding Task Plan awareness to core.

## v0.2.0 — 2026-07-28

A large incremental release: the payload is reorganized around a dedicated methodology tier, onboarding becomes a full multi-mode installer, and Finalization gains a digest step.
Upgrading an existing v0.1 install goes through the new Upgrade mode in `onboarding.md`, which reconciles local edits instead of replacing files.

### Reorganization

- The framework now lives in `ai-context/methodology/` — the task lifecycle, procedures (ingestion, knowledge seeding, finalization, ad-hoc work, adversarial review, archiving), authoring rules, and all templates moved there from the `ai-context/` root, `operational/`, and `general/`.
  The operational tier holds only live state; the always-loaded methodology sits in `methodology/startup/`.
- `AGENTS.md` (the router) is rewritten as routing-only: load directives, dispatch keys, and the skills table.
  Project knowledge and rule previews live in the files it routes to, never in the router itself.
- Every tier gains an `index.md` as its selection surface; `ai-context/knowledge-cairn.md` records the installed version and canonical source (the provenance moved out of the router).
- Installer sources moved out of `system/`: Claude Code adapters to `adapters/`, extensions to `extensions/`.

### General tier: knowledge, not forms

- `ai-context/general/` no longer ships seeded starter files.
  Onboarding instantiates only what has confirmed content — the charter's identity section, `safety.md` (Hard Boundaries plus Sanctioned Operations, replacing `boundaries.md`), and `stack.md` read off the project's manifests and tree.
- The remaining subjects (conventions, architecture, scope, glossary, evidence) wait as templates under `methodology/templates/general/` and get a file the moment the project states something that belongs in one.
  On greenfield installs even the first three wait.

### Onboarding

- The installer moved to `onboarding.md` at the repo root.
  It now defines explicit modes — Onboard, Repair, Upgrade, Uninstall — plus a Greenfield Express Lane, all built on a shared seam walk.
- Repair is idempotent and restores the recorded installed version, never the clone's current payload; Upgrade reconciles the current payload against the installed copy using an ownership taxonomy and base recovery from the provenance record.
- Onboarding verifies its own install by resolving the project's validation bindings, and the existing-docs sweep is now explicitly bounded: what one pass cannot reach stays behind a pointer plus a mining candidate, never silently filed.

### Lifecycle and skills

- New knowledge-digester skill: a read-only, fresh-context pass that drafts the durable-knowledge digest (capture / supersede / contradict) before Finalization.
  `task-digest.md` and the digest annex replace task-knowledge-promotion; Claude Code gets a `/cairn:digest` command and a `cairn-knowledge-digester` subagent.
- The task lifecycle doc is substantially reworked: off-brief request handling, task checkpoints, amending an active task, work-product change tracking, and chat gates are now explicit sections.

### Validation

- `validation-commands.md` split into `operational/validation.md` (the project's bindings) and `methodology/validation-policy.md` (the moments' contracts).
- Moment and primitive names simplified: `normalize` replaces `normalize-code`/`normalize-docs`, `static-check` replaces `fast-check`.
- All validation profiles updated to the new shape, including formatter-scoping guidance so project-wide formatters never rewrite the Cairn tree.

### Documentation

- New design deep-dives: `docs/router-model.md`, `docs/general-catalog-model.md`, and `docs/documentation-writing-rules.md`.
- New methodology self-audit suite under `docs/audit/`: nine audit prompts plus a second-seat triage evaluator, a shared protocol, a report template, and an ownership matrix.
- New article: `docs/articles/knowledge-as-code.md` with diagrams.
- `README.md`, `ADOPTING.md`, and `DESIGN.md` rewritten to match the new model.

## v0.1.0 — 2026-07-03

- Initial public release.
