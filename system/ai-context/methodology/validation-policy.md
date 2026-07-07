# Validation Policy

Cairn owns the validation **moments** and their contracts; the project owns the **commands** bound to each.
The task lifecycle and `finalization.md` reference moments only — never a tool or a command.
The bindings live in `../operational/validation.md`, in the format this file defines.
Bind the moments once when adopting Cairn.

## The One Rule

Every validation activity is exactly one of two verbs:
- It **normalizes** — it rewrites files to make them conform (a formatter, a lint-fix pass).
- It **verifies** — it proves a property without rewriting anything it vouches for (a compiler, a typechecker, a test run, a diff check).

**Nothing may rewrite what `verify` vouched for after `verify` runs.**
A moment's name carries this contract, not its position in the sequence: the run order is visible below, but the contract must fire on sight of the name.

## The Moments

Two moments are bindable, in this fixed finalization order (`promote` and `commit` are the surrounding Finalization steps, shown for position, not moments a project binds):

`normalize` → `verify` → *promote* → *commit*

Each moment's heading states its contract in plain words; the ordered command list bound to it lives in `../operational/validation.md`.

### `normalize` — May Rewrite Files

Bind the commands that rewrite files to conform: formatters, lint-fix passes.
A semantic autocorrector bound here (`eslint --fix`, `rubocop -A`) rewrites the project-code delta at finalize entry before a missing digest is produced; scoped out of the Cairn-owned tree (required below), it cannot alter durable docs.
That project-code output lands unreviewed by design, with the post-rewrite `verify` rerun as its gate; bind one knowing that trade.
A formatter bound here must scope to the project's own files and exclude the Cairn-owned tree, using the formatter's repository-root-relative configuration patterns: `ai-context/`, the router (`AGENTS.md`/`CLAUDE.md`), `.agents/`, and Cairn's own paths under `.claude/` (the `commands/cairn/` namespace, the `cairn-` prefixed agents, and any copied skill mirror).
That tree is written one sentence per line, so a reflowing formatter run over a repo-wide glob rewrites all of it into a large spurious diff — and cannot touch `.agents/` at all, where the host mounts it read-only.

### `verify` — Rewrites Nothing It Vouches for; the Point of No Return

Every entry bound here MUST either pass or meet the pre-existing-failures exception below before any durable-doc promotion, Archive creation, or task-file reset.
Bind the commands that prove properties without rewriting any tracked input: compilers, typecheckers, the test suite.
A verify command may write ignored build, cache, and test artifacts (a build tree, a test cache); keeping that output ignored is part of the binding — an unignored artifact directory turns every git-hygiene classification into noise.

## How a Moment Runs

A moment binds an **ordered list of labeled entries**, and the model binding is a single entry — one project-owned runner target (a make / just / npm script) composing whatever the stack needs.
Bind several entries only where the project has no runner to compose them into one.
Execution is exactly three rules:

1. Run the entries in listed order.
2. Stop at the first failure.
3. Report a failure as **moment + label + command + output tail**.

There are no conditions, dependencies, or per-entry properties — the moment carries the contract and every entry inherits it; anything needing more logic than "run these in order until one fails" belongs inside the project's own runner.

## The Binding Format

`../operational/validation.md` is the project's binding record and carries no rules of its own; this section owns its format.
Bindings sit under two headings — `## Moments` and `## Primitives` — each a list keyed by the names this file defines:
- a moment's binding is a list item naming the moment, holding its ordered entries — ``- `verify`:``, then numbered `` `<label>` — `<command>` `` lines;
- a primitive's binding is a single list item — ``- `focused-test` — `<command>` ``;
- an explicit not-applicable decision is `not applicable` in the entry's command position;
- an unresolved note (Bound but Unresolved below) sits on the entry it describes;
- a moment or primitive with no entry is **unbound** — absence is the unbound state and takes no marker.

A label is a project-chosen name whose only job is reporting; the command is whatever the stack runs.

Bind the command a fresh checkout runs on any machine — not a workaround for the box you happen to bind from.
The test is whether the command reproduces on a fresh checkout, not whether the bare tool is on this PATH: a launcher that resolves the same anywhere — a version-pinned package-manager launcher, an on-demand package runner, a repo-local build wrapper — is a fine binding; what is not is anything encoding this box's transient state, like a flag that silences a one-time migration prompt or an absolute path to a locally-installed binary.
Baking such state into the command freezes a machine dependency into the durable binding — the next checkout inherits a `verify` carrying a fix for a problem it does not have — so when the environment needs a workaround to make a moment resolve, record it as a finding (a candidate, or the unresolved note below), never a silent part of the command.

## Verify-Family Primitives

These are commands the agent picks per change, not moments: they sit outside the moment lists because the agent chooses the smallest sufficient one for what it just touched:
- **focused-test** — the smallest sufficient test subset for the change: a command template plus a filter the agent narrows.
- **static-check** — the cheapest seconds-scale "does this hold together without running it" command: a compiler or typechecker run.
- **diff-hygiene** — a builtin carrying its own commands, never bound per project: use `git diff --check` for an unstaged in-flight check and `git diff --cached --check` at a commit boundary.
  At a commit boundary, run the check after staging so that it also sees the newly created files that a bare `git diff --check` cannot see.

`focused-test` and `static-check` are bound in `../operational/validation.md` like the moments.

In-flight validation is not a moment: during Execution the agent wields these primitives, scaled to what the change can break, at the task checkpoints `task-lifecycle.md` sets.
Ad-hoc work with no brief owes the same blast-radius-scaled validation — a quick fix is not exempt (`ad-hoc.md`).

## Recording That Validation Ran

`verify` evidence is recorded in `../operational/task-progress.md` on two occasions:
- **Preparing for the boundary.** Before any digest-readiness or finalization-readiness claim, run the `verify` list and record each entry's result — label ✓ or ✗, with the output tail on a ✗ — and the delta anchor the run covered (`task-lifecycle.md`, Work-Product Change).
  A fix-rerun loop targets the failed label.
- **Finalization entry.** Rerun the `verify` list; the one reuse is mechanical — skip the rerun only when `normalize` rewrote nothing and the finalize-entry anchor equals the anchor a green run recorded (`finalization.md`, step 1).
  An abort names moment + label.

The adversarial reviewer reads these records to judge validation sufficiency; it never reruns them.

## Unbound and Not-Applicable

When a file-changing task needs an unbound moment, stop, tell the user which moment is missing, and ask for the command list or an explicit not-applicable decision before applying the change — an ask drafted from what already stands in the tree: the scripts, tool configs, and manifests already there to bind.
A task creating the project's first code reverses that order: build first, then propose the bindings from the commands the new code actually exposes, and confirm them before the task's first digest-readiness or finalization-readiness claim — never a guess confirmed before the tree holds anything to run.
On that path, record the exact proposed bindings and the user's answer in `../operational/task-progress.md` before the claim.
A binding with no such record remains unconfirmed; a later `review` or `finalize` invocation never supplies the missing answer.
Finalization is blocked while a required moment is unbound.

If a moment or primitive does not apply — a dynamically typed project may bind no `static-check` — record `not applicable` in `../operational/validation.md` rather than leaving it unbound to be asked about again.

## Bound but Unresolved

A binding the install or a repair could not resolve on this machine (a missing toolchain, most often) carries a short **unresolved note** on its entry in `../operational/validation.md`: the reason resolution failed, and the candidate that tracks confirming it.
The command stays the project's confirmed choice; the note says only that it has never resolved here.
A run that fails for the note's reason still fails its moment — the note changes the diagnosis, not the gate: the fix is the environment, not this task's change.
The run that first resolves the entry clears the note in the same change; the tracking candidate is reconciled through Selection's ordinary hygiene, not silently here.

## Pre-Existing Failures

If a required entry has pre-existing, unrelated failures, record exact failure evidence (moment + label + command + output) and demonstrate that the task introduced no new failure at that label before continuing.
Do not silently absorb a red label.
