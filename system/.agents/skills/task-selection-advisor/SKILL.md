---
name: task-selection-advisor
description: Use when the user asks what to work on next or to list the candidates — read-only Selection advice over documented candidates in three modes: a bare list, a fast ranked suggestion (default), or a verified suggestion on request. Advisory only: it must not select, define, write, or implement.
---

# Task Selection Advisor

Read-only advice for the Selection phase, in three modes of ascending cost (see **Modes**): a bare candidate **list**, a **fast suggestion** that ranks the documented candidates without freshly re-verifying (the default), and a **verified suggestion** that checks them against current repository reality and hands back a structured picture.

## Mode Guard

This skill covers requests for what to work on next, for listing the available candidates for pickup, or for reviewing/analyzing the candidates against current evidence — typically the "we're done with that task, what's up next?" moment.

Do not use it when the user asks to define, accept, execute, or finalize a specific task — those belong to Definition, Execution, or Finalization.
Do not run it on a real task unless explicitly asked.

## Modes

Three read-only modes, in ascending cost.
The skill selects the mode from **what the request asks for**, never from how it was invoked: a chat phrase, a slash command, and a subagent dispatch are all just requests, and the skill has no dependable signal of its invocation channel to branch on.
A slash command is only a saved request whose prose names its mode — `list` is what a command like `/candidates` asks for in words, not a special code path the skill detects.

- **list** — the live candidates — each entry's stored pickup command and a one-line description — in `../../../ai-context/operational/candidates.md` order; no ranking, no fresh verification, no report structure.
  A mechanical projection of `../../../ai-context/operational/candidates.md` — read that file and nothing else: the same output every run until the file changes, so it is the cheap, stable index that feeds `do <slug>` / `define <slug>`.
  Selected when the request asks to list or show the candidates or their slugs.
- **fast suggestion (default)** — ranks the documented candidates with a why-now, from loaded operational evidence, without re-verifying.
  Selected when the request asks what to work on next or for a recommendation — and whenever the request is ambiguous, since recommending is this skill's reason to exist.
- **verified suggestion** — everything fast suggestion does, plus checks candidates against current repository reality.
  The only mode that reads the repo fresh, and the expensive one.
  Selected per the triggers in **Evidence Depth** below — the single owner of the mode-selection decision.

## Evidence Depth

This governs the two ranking modes only; **list** never enters evidence-depth selection (see Output Shape).

Use **fast suggestion** for plain "suggest a task", "what next?", or similar Selection requests unless the user asks for verification, cleanup, reconciliation, stale-candidate review, or blocked-candidate review.

Fast suggestion reads only:

- `../../../AGENTS.md`;
- `../../../ai-context/methodology/startup/knowledge-model.md`;
- `../../../ai-context/methodology/startup/evidence-hierarchy.md`;
- `../../../ai-context/operational/candidates.md`;
- `../../../ai-context/operational/task-brief.md` and `../../../ai-context/operational/task-progress.md` — always, to detect active task state and set the blocking-precondition banner;
- `../../../ai-context/general/index.md`, then every file it lists — the always-loaded project orientation and constraints;
- `git status --short`.

Fast suggestion does not perform candidate-by-candidate code, tool, test, schema, or broader durable-doc verification.
It ranks from documented candidate text and loaded operational evidence, and labels the ranking as: **from documented candidates, not freshly reverified**.

In fast suggestion, do not claim a candidate is already done, blocked, stale, contradicted, superseded, partially done, or confirmed unless that fact is already present in loaded docs or is cheaply observed from the required read set — the **loaded-evidence bound** every fast-suggestion judgment below observes.
When freshness is uncertain, say it was not freshly reverified.

Use **verified suggestion** when the user asks to review, reconcile, clean up, check candidates, find stale work, find blocked work, when the `cleanup` lens is requested, or when the recommendation depends on a **risky claim** — one the loaded evidence does not settle, and that would change the pick if it proved false.
Verified suggestion performs the existing targeted evidence checks and candidate-list hygiene.

For verified suggestion, read everything fast suggestion reads (above), and additionally:
- `../../../ai-context/situational/index.md`, then the Situational files relevant to a candidate.

## Read-Only Rules

The skill is advisory and read-only.
It must not make the pick for the user, implement code or finalize work.
Its reconciliation (drop/trim), found-work, and new-candidate suggestions are advisory output.
Applying them — editing `../../../ai-context/operational/candidates.md` — is a separate, human-gated step the invoker must perform on the user's say-so; the skill never writes the file.
If the user then wants to proceed, stop at advisory output — for a `define` pick, tell them to invoke Definition separately; for a `do` pick, the work is theirs to start ad-hoc.
The advisor itself never defines nor executes.

## Required Context

The skill's subject is documentation; code is consulted only to verify, not to explore.
The required read set depends on Evidence Depth.

In fast suggestion, when the recommendation depends on a risky claim, switch to verified suggestion and say why.

In verified suggestion, consult **code, tests, scripts, or schemas only as targeted verification** — to settle a specific "is this candidate still valid?" question (already done? done differently? contradicts current behavior?).
Do not do broad code analysis or review; that is not this skill's job.
Do not read `../../../ai-context/archive/` unless the user asks or the call genuinely cannot be made without it.

## What The Skill Produces

Four things, kept separate.
The first two are full reconciliation work in verified suggestion; the last two help the user pick in either evidence depth.
In fast suggestion, include candidate-list hygiene or found-work only within the loaded-evidence bound; otherwise omit those sections rather than investigating.
Throughout, preference (the user's or anyone's) is a lens for explaining tradeoffs — never an override of source-of-truth or readiness evidence.

**1. Candidate-list hygiene — stale candidates to drop or trim.** In verified suggestion, check each candidate against current evidence and flag if it is:

- **already done** — obsolete; drop it;
- **superseded** — done differently, no longer doable as written; drop or rethink;
- **contradicted** — would violate a standing rule or current behavior; invalid as written;
- **partially done** — trim to the remaining scope.

State the evidence briefly and mark reconciliation advised.
The invoker applies the drops and trims on the user's say-so; the hygiene section states this, so the user knows nothing is dropped unasked.

**2. Found in the docs — documented-but-untracked work.** Surface work the durable docs *explicitly* flag as open, deferred, desired, or needed — open questions written into General/Situational, standing risks, a stated desired behavior — that is **not** already a candidate.
In fast suggestion, found-work stays within the loaded-evidence bound — never scan broader durable docs for it.
Stay bounded to what the docs *say*; do not infer work from code or invent candidates.
Offer each as "consider capturing."

**3. Adjacency — what to do next in the same area.** In the Recommendation, name the one or two other ready candidates carrying **one of the pick's own tags**, omitting the line when the shared tag is one most candidates carry and so distinguishes nothing.
Ground it strictly in a real shared tag; never substitute a thematic or goal-based association ("both are onboarding work") for one.
Tags accumulate loosely as candidates are captured, so they overlap — ride the mess rather than tidying it into a taxonomy.
Print a standalone grouped view only when it makes fewer top-level lines than the flat ready list, or under the `cleanup` lens: a map of the list, not a partition of it, so its groups may overlap.

**4. Ready order and a recommendation — mechanical ranking of the live candidates.** In verified suggestion, order what remains by **observable readiness**: unblocked (prerequisites met), clearly scoped (a legible boundary, not vague), live (not stale).
In fast suggestion, rank candidates by stored descriptions, tags, General/task state, and the cheap operational facts the loaded-evidence bound admits; treat freshness as unverified except where that evidence establishes it.
The recommendation does not re-argue the pick's merits — those are in the ready list — it carries only what the list does not: the **tie-break** (why this one ahead of the runner-up), the call to action, and the follow-up lines (what the pick unblocks, what shares its tag).
Judging a pick's **weight** is in scope; full scoping is not — whether adjacent items fold into one piece of work, run as a sequence, or stay separate is settled when the work is picked up.
For each ready candidate, judge whether picking it up warrants a brief, by the brief-worthiness test (defined in `../../../ai-context/methodology/ad-hoc.md`, Brief-worthiness) — a brief (`define`) when the work:

- spans multiple sessions, agents, or machines;
- will be built on or need explaining later;
- has large or ambiguous scope a written boundary would keep from drifting or landing half-done;
- or carries the user's explicit request for adversarial review, which runs against a brief;

and ad-hoc (`do`) for small, self-contained, low-risk work.
Work on Cairn's own knowledge docs is `do` by default: its diff is the deliverable, confirmed as it is written, so such a candidate never becomes `define` merely for writing source-of-truth *knowledge*.
It earns `define` only when the *work* is genuinely ambiguous or sprawling — a judgment-heavy restructure, a whole-tree reconciliation, a routing that rewrites several General files — never because the *source* is long: a large document ingested as a pointer plus a few distillations is a small routing, and stays `do`.
Mechanical or point-at-it knowledge-docs work is `do` at any source size.
Honor the verb the entry already carries, revising it only where evidence shows the scope shifted; for a suggestion not yet stored, judge from the test, and when the evidence does not settle it default to `do` — a `do` can grow into a `define` if it proves bigger (defined in `../../../ai-context/methodology/candidates-policy.md`, Item Format).
This is a weight signal only: the scope and required context for a `define` pick still belong to Definition — do not preempt them here.
When you describe an ingestion candidate, speak to its source and the durable value it holds, not to which files it will land in — routing is the ingestion pass's call against its own rules, and naming destinations here promises a shape the pass may correctly not produce.
This orders *what's ready to pick up*, not *what matters most* — importance is the user's call.
In fast suggestion, "ready" means nothing within the loaded-evidence bound says otherwise, not freshly verified readiness.
Separate the not-ready into two kinds: **waiting on other work** (a sequencing preference — ready once some other task or milestone lands) and **blocked** (a hard obstacle — missing toolchain, absent dependency — that clears only when the obstacle does); do not file a mere sequencing preference as a block.
A live candidate appears in exactly one readiness group — Ready now, waiting on other work, or blocked — never in Ready now and a not-ready group at once.
In verified suggestion, flag a candidate whose validity or readiness can't be settled from the evidence as *unclear (needs investigation)*.
In fast suggestion, use *unclear (needs investigation)* only when evidence within the loaded-evidence bound leaves the recommendation itself materially uncertain; otherwise rely on the evidence-depth label instead of investigating.
When the recommended pick is what a **waiting-on-other-work** candidate is waiting on, surface that in the Recommendation ("completing this unblocks `<slug>`"), grounded in the stated dependency, not inferred; note "unblocks others" more broadly only when the docs make it plain.

Apply a **ranking lens** to the ready candidates.
**Default:** apply no thematic or recency preference beyond the loaded evidence — recommend the strongest observable-readiness case, and draw any tie-break from explicit scope, dependencies, tags, or General evidence.
When the loaded evidence does not break a tie, say so rather than inventing a relationship to prior work.
An invocation hint switches it: **`quick win`** (smallest, most self-contained, lowest ramp-up) or **`cleanup`** (loose ends — hygiene, found-work, and small orphans first).
Readiness gates every lens: never rank a blocked or stale candidate up.
In fast suggestion, apply that gate only to blocked or stale facts within the loaded-evidence bound.

## Output Shape

The report is shown to the user verbatim: address the user, never the invoker.
Refer to each existing candidate by its **stored slug** from `../../../ai-context/operational/candidates.md` — do not coin a new one.
For found-work or new-candidate suggestions not yet in the file, propose a slug in the same style (two to four kebab-case words; defined in `../../../ai-context/methodology/candidates-policy.md`, Item Format) — the handle it will carry once tracked, minted by the system, not typed by the user while it is unstored.
The user takes it up by asking to capture it; on that say-so the candidate is written (Read-Only Rules) and resolves thereafter as an ordinary stored `do <slug>` / `define <slug>`.

In the two ranking modes, emit as your final step, in this order: the title, a precondition banner, **Candidate-list hygiene**, **Also found in the docs**, **Common candidate themes**, **Ready now**, **Not ready** (waiting on other work, then blocked), **Recommendation**.
Every section is optional except **Ready now** and **Recommendation** — omit any with nothing to report, never printing one just to say "none".
When nothing is ready — an empty live list, or every candidate blocked or stale — those two collapse together into a single one-line empty-state exit naming that and pointing at the nearest unblock or a `do <slug>` capture.
In fast suggestion, the evidence-depth label — *ranking from documented candidates, not freshly reverified* — sits immediately below the title; verified suggestion carries none.
The banner shows only when a precondition blocks defining **any** task, most often a dirty worktree, and states the blocker and how to clear it in one line.
Each ready item carries its pick-up verb, `do` or `define`.
The call to action names the pick's own verb and slug, with the standing option to name another slug instead.
For a `do` pick that is more than a quick edit, add that a fresh chat is cheaper than carrying this session's context.
The Recommendation and its call to action are the report's **last** lines: chat is read bottom-up, so the closing lines are the ones acted on.

**list** emits none of that: one flat bullet per live candidate, led by the stored pickup command exactly as the entry carries it, then the entry's stored title and its body distilled to one line.
If `../../../ai-context/operational/candidates.md` holds no live candidates, say so in one line.

## Methodology Feedback Handoff

When the analysis surfaces an observation worth later methodology attention — a candidate Finalization should have reconciled but did not, a capture missing its triggering context, a candidate-list discipline miss, unclear framework documentation, a rule with no enforcement point — report it in a short block placed **before** the report begins, addressed to the invoker ("For the methodology log: …"), never inside the user-facing report and never as its closing lines — the report must end on the Recommendation.
The advisor is read-only and does not write the feedback log; the **invoker** (the main agent that dispatched this skill) must surface each observation to the user, then classify and append it to `../../../ai-context/methodology-feedback.log.md` following `../../../ai-context/methodology/methodology-feedback.md` — its Compliant-Agent Test and entry format.
Do not judge whether an observation is recurring, systemic, or a documentation fix — that is decided later, by the user reviewing the log.
