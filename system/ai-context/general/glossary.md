---
description: Shared terminology for this project.
type: glossary
source_of_truth: repo
---

# Glossary

> A section still shown in `[brackets]` is not yet filled.
> Add the terms, acronyms, and domain names that recur in this project, so every agent reads them the same way.
> A shared glossary prevents the same word from meaning two things across tasks.

## Operating-model terms

These come from the operating model itself and are stable across projects:

- **Operational / General / Situational** — the three knowledge tiers (current state / broad doctrine / slice-specific, loaded on demand).
  See `../README.md`.
- **Task brief** — the contract for one bounded task (`../operational/task-brief.md`).
- **Task progress** — the in-flight execution overlay (`../operational/task-progress.md`).
- **Candidates** — follow-ups surfaced in tracked work, captured functionally as advisory Selection input (`../operational/candidates.md`); not a backlog.
- **Ad-hoc work** — a change made between tasks with no brief: it skips the ceremony, never the checks — validation proportional to blast radius, a clear commit (`../task-lifecycle.md`, Ad-Hoc Work).
- **Chat gates** — the verbs that drive the lifecycle from chat: `define <slug>` opens Definition from a candidate, `do <slug>` picks one up as ad-hoc work, `finalize` closes the active task, `abandon` drops it, and a plain "commit this" makes a mid-task commit (`../task-lifecycle.md`, Chat Gates).
- **Base Commit** — the `HEAD` SHA captured at Definition and recorded in the task brief; it anchors the task's change window.
- **Task delta** — the commits in `base..HEAD` plus the task-scoped working-tree changes; the range the Review gate and Finalization inspect.
- **Review gate** — the optional adversarial-review gate within Execution, recorded in the brief's Review field.
- **Baseline** — the compact, budgeted last-finalized state and context router (`../operational/baseline.md`).
- **Knowledge-promotion package** — the reviewable buffer that stages a task's durable-knowledge changes and applies them in one step at Finalization (`../operational/task-knowledge-promotion.md` + `../operational/payload/`).
- **Finalization** — the boundary that promotes durable knowledge, archives the progress record, resets task files, and commits.
- **Validation moment** — one of the three bindable finalization slots (`normalize-code`, `verify`, `normalize-docs`); Cairn owns the moment and its contract, the project binds the command list (`../operational/validation-commands.md`).
- **Normalize / verify** — the two validation verbs: *normalize* rewrites files to conform (formatters, lint-fix); *verify* proves a property without touching anything (compilers, typecheckers, tests, diff checks); the binding rule between them lives in `../operational/validation-commands.md`, The one rule.

## Project terms

[Add your project's own terms here — domains, entities, subsystems, acronyms — with a one-line definition each.]
