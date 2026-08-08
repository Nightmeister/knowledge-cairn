# Changelog

All notable changes to Knowledge Cairn are documented here.

## Unreleased

### Extensions

- Knowledge Cairn Index is the first working optional extension: a repository-local Rust CLI with a custom base/delta lexical index, Cairn-tier routing, incremental updates, structural verification, local session metrics, a versioned retrieval corpus, repository-search comparisons, and a controlled task-level evaluation protocol.
- Core remains extension-unaware; the Index package owns its semantic install, repair, upgrade, lifecycle, agent-guidance, and uninstall seams, while extension delivery infrastructure stays outside this repository.
- Index installation now inspects and proposes repository-specific source globs for user confirmation, and its test fixtures use a process-local sequence so parallel tests never contend for one temporary writer lock.
- Index installs build the packaged extension source in a temporary directory with Rust 1.75 or newer and Cargo, copy only the executable into the target project, and remove the temporary build output.
- Installed Index guidance invokes `.cairn/bin/cairn-index` directly and does not depend on repository-specific `PATH` configuration.
- The installed evaluation corpus targets framework knowledge and leaves project-specific code targets to user-authored additions.
- Index now uses scoped exact repository search first for stable identifiers and invokes `task-context` or `before-edit` only when exact routing cannot identify the next evidence.
- Intent packs default to eight files with two locations each, agent retrieval uses a compact line-oriented format with JSON available through `--json`, ordinary `search` omits snippets unless `--snippets` is passed, and usage metrics count retrieval-command output bytes separately from snippet bytes.
- Intent freshness fingerprints include content hashes for dirty, staged, and untracked files, preventing repeated edits under an unchanged Git status from reusing stale chunks.
- Intent invocations, evaluation runs, and warm search benchmarks reuse one decoded base/delta pair, effective snapshot, freshness check, and result-ID map; the ranking hot path also avoids per-posting term-string clones and computes field statistics in one pass.
- Index format 2 omits duplicated source text, merges existing postings for update and compaction, and reads only ranked source files with one per-query file cache; its internal version no longer belongs to user configuration, and the disposable index is rebuilt instead of migrated after a format change.
- Code retrieval decomposes `snake_case`, `camelCase`, and `PascalCase` identifiers while retaining their whole and exact forms, and file-level ranking prevents several internal chunks from consuming several result slots.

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
