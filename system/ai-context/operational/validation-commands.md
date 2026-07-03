# Validation Commands

Cairn owns the validation **moments** and their contracts; your project owns the **commands** bound to each.
The task lifecycle and `finalization.md` reference moments only — never a tool or a command — so the methodology works with any stack.
Bind the moments once when you adopt Cairn; the workflow then applies unchanged.

## The one rule

Every validation activity is exactly one of two verbs:

- It **normalizes** — it rewrites files to make them conform (a formatter, a lint-fix pass).
- It **verifies** — it proves a property without touching anything (a compiler, a typechecker, a test run, a diff check).

**Nothing may rewrite what `verify` vouched for after `verify` runs.**
That is the model.
A moment's name carries this contract, not its position in the sequence: the run order is visible below, but the contract must fire on sight of the name.

## The moments

Three moments are bindable, in this fixed finalization order (`promote` and `commit` are the surrounding Finalization steps, shown for position, not moments you bind):

`normalize-code` → `verify` → *promote* → `normalize-docs` → *commit*

Each moment below is a heading stating its contract in plain words, followed by the ordered command list you bind.

### `normalize-code` — may rewrite code

Runs before `verify`, so nothing write-capable ever runs after the final green.
Bind the commands that rewrite source to conform: formatters, lint-fix passes.

<!-- FILL IN: your project's commands, in run order — or record not-applicable (see Unbound and not-applicable). -->
1. `<label>` — `<command>`
<!-- /FILL IN -->

### `verify` — read-only; the point of no return

Everything bound here MUST pass before any durable-doc promotion, archive creation, or task-file reset.
Bind the commands that prove properties without changing a file: compilers, typecheckers, the test suite.
Do not bind a check that `normalize-docs` could later invalidate — a docs link-checker or a snapshot test over generated docs belongs at the tail of the `normalize-docs` list, not here, or its green would not survive the one rule above.

<!-- FILL IN -->
1. `<label>` — `<command>`
<!-- /FILL IN -->

### `normalize-docs` — may rewrite docs only

Runs after the knowledge-promotion package is applied, because docs cannot be final before promotion — the docs-only scope in its name is what makes a write-capable pass legal after `verify`.
Bind the commands that rewrite documentation to conform: Markdown formatters, docs linters.
A check-only docs verifier — a link-checker, a snapshot test over generated docs — may be bound as a trailing entry here: the docs-only scope is a ceiling on what an entry may touch, not an obligation to rewrite, and entries stop at the first failure, so a red check still halts Finalization before the commit.
The finalization Markdown recheck lives here: after this moment runs, a `diff-hygiene` check covers the changed docs (`finalization.md`, step 9).

<!-- FILL IN -->
1. `<label>` — `<command>`
<!-- /FILL IN -->

## How a moment runs

A moment binds an **ordered list of labeled entries**; a single entry is the ordinary case.
Execution is exactly three rules:

1. Run the entries in listed order.
2. Stop at the first failure.
3. Report a failure as **moment + label + command + output tail**.

There are no conditions, dependencies, or per-entry properties — the moment carries the contract and every entry inherits it.
Anything that needs more logic than "run these in order until one fails" belongs in your project's own task runner (a `make` / `just` / `npm` target), bound here as a single entry; that is the recommended form for a moment that would otherwise hold several commands.

A label is a project-chosen name whose only job is reporting; the command is whatever your stack runs.
For example, a `verify` entry might read:

1. `static-check` — `npx tsc --noEmit`

## Verify-family primitives

These are commands the agent picks per change, not moments: they sit outside the moment lists because the agent chooses the smallest sufficient one for what it just touched.
They keep their tool-adjacent names.

- **focused-test** — the smallest sufficient test subset for the change: a command template plus a filter the agent narrows.
- **fast-check** — the cheapest seconds-scale "does this hold together without running it" command: a compiler, a typechecker, `cargo check`, `go vet`.
  An explicit not-applicable is a legitimate binding.
- **diff-hygiene** — a builtin; default `git diff --check`.

<!-- FILL IN -->
| Primitive | Command |
|---|---|
| **focused-test** | `<command + filter>` |
| **fast-check** | `<command>`, or `not applicable` |
| **diff-hygiene** | `git diff --check` |
<!-- /FILL IN -->

In-flight validation is not a moment: at meaningful checkpoints during Execution the agent wields these primitives, scaled to what the change can break.
Ad-hoc work with no brief owes the same blast-radius-scaled validation — a quick fix is not exempt (`../task-lifecycle.md`, Ad-Hoc Work).

## Recording that validation ran (per label)

Per-label evidence is recorded in `task-progress.md` on two occasions:

- **Preparing for finalization.** Before any finalization-readiness claim, run the `verify` list and record each entry's result in `task-progress.md` — label ✓ or ✗, with the output tail on a ✗.
  A fix-rerun loop targets the failed label.
- **Finalization entry.** Rerun exactly the labels whose evidence is missing, stale, or red; accept fresh per-label evidence for the rest (`finalization.md`, step 1, permits evidence reuse per label).
  An abort names moment + label.

The adversarial reviewer reads these per-label records to judge validation sufficiency; it never reruns them.

## Unbound and not-applicable

A `<label>` / `<command>` placeholder means the moment is unbound.
A file-changing task that needs an unbound moment stops, tells the user which moment is missing, and asks for the command list or an explicit not-applicable decision before applying the change.
Finalization is blocked while a required moment is still a placeholder.

An explicit not-applicable beats silence.
If a moment or primitive does not apply — a dynamically typed project may bind no `fast-check`; a project with no docs tooling may record `normalize-docs` not-applicable — say so here rather than leaving it ambiguous.

## Pre-existing failures

If a required entry has pre-existing, unrelated failures, record exact failure evidence (moment + label + command + output) and demonstrate that the task introduced no new failure at that label before continuing.
Do not silently absorb a red label.
