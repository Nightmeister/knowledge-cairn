# AGENTS.md

This repository uses Knowledge Cairn: `ai-context/` is the durable operating manual for AI-assisted work.
Start there before planning or editing.

> This file is the always-loaded router and the per-project adoption seam.
> The sections marked `<!-- FILL IN -->` are project-specific — complete them when you adopt Cairn.
> Everything else is the methodology and applies as written.

## Required Startup Context

For every non-trivial task, read these first:

- `ai-context/README.md` — the three-tier knowledge model and context loading.
- `ai-context/operational/baseline.md` — compact last-finalized state and context router.
- `ai-context/operational/task-brief.md` — the active task, or a placeholder.
- `ai-context/operational/task-progress.md` — in-flight execution notes, or a placeholder.

To select task-relevant durable context, consult the section indexes:

- `ai-context/general/README.md` — General index and inclusion guide.
- `ai-context/situational/index.md` — Situational catalog and "use when" selection surface (doctrine in `ai-context/situational/README.md`).

Then load only the General and Situational files those indexes and the task brief mark as relevant.
Do not bulk-load all of Situational or `ai-context/archive/` by default.

`ai-context/operational/baseline.md` is loaded for orientation and context routing only.
It is a compact state brief, not the durable owner of implementation detail, rules, or evidence.
When a baseline statement affects implementation, source-of-truth interpretation, schema shape, or validation scope, load the owning General or Situational document before acting on that detail.

Load these only when the task needs them:

- `ai-context/task-lifecycle.md` — the task lifecycle, durable-knowledge promotion, and chat gates; load for Definition, Execution, or Finalization.
- `ai-context/operational/README.md` — the Operational tier index: file roles and where each rule lives.
- `ai-context/operational/baseline-charter.md` — the `ai-context/operational/baseline.md` content rules and size budgets; load when creating or updating `ai-context/operational/baseline.md`.
- `ai-context/operational/finalization.md` — the step-by-step Finalization procedure; load at Finalization (`finalize`).

Section roles:

- Operational (`ai-context/operational/`) is the current operational state, plus the reference and procedure docs that support the lifecycle.
- General (`ai-context/general/`) is stable project doctrine.
- Situational (`ai-context/situational/`) is slice-specific knowledge of any kind, loaded on demand.
- `ai-context/archive/` is the finalized task record; consult it only when researching why prior work was done.

## Project Identity

<!-- FILL IN -->
Describe what this project is and what it is not, in a paragraph or two.
State the goal, the shape of the system, and any framing that should constrain every task (for example: "this is a bounded internal service, not the whole platform" or "this is a library, not an application").
Keep it short; this section is the always-loaded distillation of `ai-context/general/project-charter.md`, which owns the full statement.
<!-- /FILL IN -->

## Hard Boundaries

<!-- FILL IN -->
Declare the things the agent must never do.
These are safety rails, not preferences.
Typical entries:

- Which systems, data stores, or services are **read-only references** and must not be mutated.
- Data that must never appear in logs, tests, fixtures, commits, or prompts to external services.
- Destructive or outward-facing operations that are off limits without explicit re-scoping.
- Anything that touches production, shared, or team-owned state.

If a boundary matters, state it here explicitly.
An agent obeys what is written, not what was assumed.
Obedience is also all this section provides: a rail is a written rule for a reading agent, not a mechanical control — nothing in Cairn technically prevents a violation.
Anything that must be impossible rather than merely forbidden needs real enforcement — permissions, sandboxing, separate credentials — owned outside Cairn.
<!-- /FILL IN -->

## Sanctioned Operations

<!-- FILL IN -->
The counterpart to boundaries: operations that might look risky by default but are explicitly normal work in this project — stated so the agent neither refuses nor invents extra ceremony.
Give each grant its conditions.
Typical entry:

- Deploying to production from this machine is sanctioned: on explicit request, after `verify` passes.

A written sanction is as binding as a prohibition.
Leave this section empty when nothing needs pre-authorizing.
<!-- /FILL IN -->

## Evidence Rules

Do not infer rules or behavior without evidence.
When evidence sources disagree, follow the order defined in `ai-context/general/evidence-hierarchy.md`.

Always distinguish, in your writing and reasoning:

- external-system or source behavior (what some other system actually does);
- inferred logic (a conclusion you reasoned to, not observed);
- local implementation decisions (choices this project made).

Do not state uncertain conclusions as fact.
A fact observed in one place is not automatically true everywhere — generalizing it is itself an inference.
Mark them plainly in prose: a reasoned-but-unverified conclusion is an **inference**; an unanswered question is **open**; an unsupported assumption is a **risk** and should name what breaks if it is wrong.

For current implementation facts, prefer the source tree, tests, schemas, and scripts over documentation.
Documentation should preserve durable rationale, decisions, evidence trails, boundaries, and routing guidance — with only enough implementation summary to orient the reader.

Keep durable docs **current**: when knowledge changes, scrub stale references to current rather than recording "used to be" — except **record** docs (`evidence`, `log`), which accumulate dated entries (`ai-context/task-lifecycle.md` defines the discipline).
Git and the `ai-context/archive/` task record hold history; live docs do not.
Write documentation prose one sentence per line, so knowledge diffs stay sentence-sized for review.

## Task Lifecycle

The task lifecycle (Selection → Definition → Execution → Finalization), durable-knowledge promotion, and the chat gates — policy and mechanics — are defined in `ai-context/task-lifecycle.md`.
Load it for any define / execute / review / finalize work.

A few rules apply to every prompt, including ad-hoc work:

- Durable General/Situational/`ai-context/operational/baseline.md` changes go through the knowledge-promotion package while a task is active and are applied in one step at Finalization (user-confirmed safety rails excepted — they land immediately: `ai-context/task-lifecycle.md`, Durable Changes); between tasks (placeholder brief) apply them directly, still honoring the durable-doc invariants (baseline budgets, content routing, frontmatter/index currency, always-current scrub).
  Do not edit `ai-context/operational/baseline.md` or durable docs to reflect in-flight task work.
- During active Execution, capture durable-looking discoveries as raw candidate lines in `ai-context/operational/task-knowledge-promotion.md` the moment they land, and bring `ai-context/operational/task-progress.md` current at the mechanical floors (before a task-scoped commit, before review dispatch, immediately after a review or recheck returns, at finalization-readiness) or when a turn's outcome would be expensive to reconstruct.
  Do not invent filler entries in either file.
- Ad-hoc requests that did not start from `ai-context/operational/task-brief.md` must not update `ai-context/operational/task-progress.md`.
- When the user hands over a document about the project to be filed ("I have this doc — put things where they belong"), follow `ai-context/operational/ingestion.md`: one routing table the user approves, never a silent merge.
- When the user extends or adjusts the active task mid-flight ("extend scope to include…", "also do X as part of this task"), amend `ai-context/operational/task-brief.md` in place rather than starting a new task — the mechanics (reconciling every affected section, re-evaluating Review, the unchanged Base Commit) live in `ai-context/task-lifecycle.md` (Amending an Active Task).
- Definition requires a clean worktree.
  Before writing a new task brief, run `git status --short`; if any tracked or untracked file is present, stop and ask the user to resolve the dirty state before Definition continues.
- Not every change needs a brief when no task is active; small, low-blast changes may be made ad-hoc between tasks.
  A brief is for work that needs tracking, not permission to change code.
  Any change — ad-hoc or not — still owes validation proportional to its blast radius and a clear commit record.
  Knowing whether a task is active is a precondition of any file-changing work, however small: check `ai-context/operational/task-brief.md` first — the startup set's non-trivial qualifier never licenses skipping that check.
  When an active task exists, never silently apply an ad-hoc request outside the brief that would create, edit, delete, stage, or commit files — it would corrupt the active task's Review/Finalization boundary.
  Offer the ways forward instead — fold it into the task as an amendment (often a one-line Scope addition), park it as a candidate, or defer it past the task — and apply nothing until the user picks.
  See `ai-context/task-lifecycle.md` (Ad-Hoc Work).
- `do <slug>` and `define <slug>` pick up the `ai-context/operational/candidates.md` entry with that slug — `do` as ad-hoc work, `define` through Definition — resolving `<slug>` against that file, from any chat.
  A `do` / `define` that matches no stored slug is ordinary language, not an invocation.
  A `do` never deletes its candidate on pickup — it deletes the entry only when a write plainly concludes what it asked for, otherwise the advisor reconciles it later (see `ai-context/operational/candidates.md`, Reconciled against evidence).
- Name the handle: when an action lands in a Cairn mechanism the user did not invoke by name — a capture to candidates, an ad-hoc classification, a suggested brief — give its handle in one clause ("parked as a candidate — `do <slug>` picks it up anytime"), so using the system teaches the system.
- A mid-task commit request (`commit this`, `save the work`, `commit and resume`, or similar) means proceed with a task-scoped commit after normal status/classification and the applicable in-flight validation, without asking for extra confirmation.
  It does not apply the knowledge-promotion package or close the task.
- Commit messages describe the change, not the process: state what changed in the project and why, as a reader scanning `git log` for the change would want it.
  Lifecycle ceremony is not message content ("finalized the task", "checkpoint…") — task closure is marked by the archive ledger, not the log.
- Adversarial review scopes the whole task delta from the brief's Base Commit, never only the current uncommitted diff — the mechanics (the exact range, and the no-Base-Commit case) live in `ai-context/task-lifecycle.md` (Review Gate).

## Skills

Local repo skills live under `.agents/skills/`.
Invoke a skill on its trigger phrases; each skill's full guardrails and read-only constraints live in its `SKILL.md`.

| Skill | Invoke when the user says… | Role |
|---|---|---|
| `task-selection-advisor` | advise on / recommend / review / analyze candidates, or what to work on next | read-only Selection evidence review; does not define a task or mutate operational files |
| `adversarial-reviewer` | adversarial review / pre-finalization review / review this before Finalization | read-only adversarial review; report only, no edits |
| `documentation-auditor` | audit documentation / check docs against code / find documentation discrepancies | out-of-cycle doc-integrity audit; distinct from Finalization |

The read-only/advisory skills (`task-selection-advisor`, `adversarial-reviewer`, `documentation-auditor`) must not edit files, define tasks, or mutate `ai-context/operational/baseline.md`.
`task-selection-advisor` and `documentation-auditor` run only on explicit request.
`adversarial-reviewer` runs on request or when the brief's Review field is `required`; it is dispatched to an independent sub-agent (preferably a different model) when that capability is available.
If sub-agents are unavailable, notify the user and offer an explicitly marked inline adversarial review fallback; never run or skip review silently.
None of them writes the methodology feedback log — the invoker does (see `ai-context/task-lifecycle.md`, Methodology Feedback).

## Implementation Rules

- Work in bounded tasks and prefer the first useful vertical slice over broad implementation.
- Prefer explicitness over framework magic.
- Preserve type safety where the language offers it.
- Add or update tests for implemented behavior.
- Avoid broad speculative refactors.
- Modify application code only when the accepted task requires it.
- Do not model deferred domains unless the active slice requires them.

## Stack & Structure

<!-- FILL IN -->
List the project's stack (languages, frameworks, datastores, test runner) and its important directories, so the agent places code and tests correctly.
Keep durable structure doctrine in `ai-context/general/system-map.md` and point to it from here.

Bind your project's commands to each validation moment in `ai-context/operational/validation-commands.md`.
<!-- /FILL IN -->

## Methodology Provenance

<!-- FILL IN (recorded by onboarding; updated on upgrade) -->
- Knowledge Cairn `<commit or release>`, installed `<YYYY-MM-DD>` from `<origin URL, or "a local clone — no canonical source">`.
  Any Cairn clone serves for repairs, upgrades, extensions, and the rationale doc.
<!-- /FILL IN -->

Editing the methodology itself — the lifecycle, the skills, the `ai-context/` layout — is allowed, but first learn why the part you are changing exists: the knowledge-metadata rationale is in `docs/knowledge-cairn/` when installed, and for everything else read `DESIGN.md` in any Knowledge Cairn clone — or ask an agent grounded in one.
Do not relax a rule without knowing why it exists.
