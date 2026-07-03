---
name: task-selection-advisor
description: Use when the user asks what to work on next or to list the candidates — read-only Selection advice over documented candidates in three modes: a bare list, a fast ranked suggestion (default), or a verified reconciliation on request. Advisory only: it must not select, define, write, or implement.
---

# Task Selection Advisor

Read-only advice for the Selection phase, in three modes of ascending cost (see **Modes**): a bare candidate **list**, a **fast suggestion** that ranks the documented candidates without freshly re-verifying (the default), and a **verified selection** that checks them against current repository reality and hands back a structured picture.
It never picks, writes, or defines.

## Mode Guard

Use this skill when the user asks what to work on next, to list the available candidates for pickup, or to review/analyze the candidates against current evidence — typically at the "we're done with that task, what's up next?" moment.

Do not use it when the user asks to define, accept, execute, or finalize a specific task — those belong to Definition, Execution, or Finalization.
Do not run it on a real task unless explicitly asked.

## Modes

Three read-only modes, in ascending cost.
The skill selects the mode from **what the request asks for**, never from how it was invoked: a chat phrase, a slash command, and a sub-agent dispatch are all just requests, and the skill has no dependable signal of its invocation channel to branch on.
A slash command is only a saved request whose prose names its mode — `list` is what a command like `/candidates` asks for in words, not a special code path the skill detects.

- **list** — the live candidate slugs with their one-line descriptions, in `../../../ai-context/operational/candidates.md` order; no ranking, no fresh verification, no report structure.
  A mechanical projection of `candidates.md`: the same output every run until the file changes, so it is the cheap, stable index that feeds `do <slug>` / `define <slug>`.
  Selected when the request asks to list or show the candidates or their slugs.
- **fast suggestion (default)** — ranks the documented candidates with a why-now, from loaded operational evidence, without re-verifying.
  Selected when the request asks what to work on next or for a recommendation — and whenever the request is ambiguous, since recommending is this skill's reason to exist.
- **verified selection** — everything fast suggestion does, plus checks candidates against current repository reality.
  The only mode that reads the repo fresh, and the expensive one.
  Selected on an explicit request to verify, reconcile, clean up, or check staleness or blockers.

The split is by cost and inputs, not verbosity: `list` applies no judgment and reads only `candidates.md`; fast suggestion adds ranking judgment over already-loaded evidence; verified selection adds fresh repository reads.
Never rank in `list` — a ranked list is fast suggestion, and blurring the two destroys `list`'s value as a stable index — and never re-verify in `list` or fast suggestion.

## Evidence Depth

This governs the two ranking modes only; **list** never enters evidence-depth selection — it reads `../../../ai-context/operational/candidates.md` alone and emits its flat output (see Output Shape).

Use **fast suggestion** for plain "suggest a task", "what next?", or similar Selection requests unless the user asks for verification, cleanup, reconciliation, stale-candidate review, or blocked-candidate review.

Fast suggestion reads only:

- required startup operational context;
- `../../../ai-context/operational/candidates.md`;
- `../../../ai-context/operational/baseline.md`;
- `../../../ai-context/operational/task-brief.md` and `../../../ai-context/operational/task-progress.md` when they may show active task state;
- `git status --short`.

Fast suggestion does not perform candidate-by-candidate code, tool, test, schema, or broader durable-doc verification.
It ranks from documented candidate text and loaded operational evidence, and labels the ranking as: **from documented candidates, not freshly reverified**.

In fast suggestion, do not claim a candidate is already done, blocked, stale, contradicted, superseded, partially done, or confirmed unless that fact is already present in loaded docs or is cheaply observed from the required working surface.
When freshness is uncertain, say it was not freshly reverified.

Use **verified selection** when the user asks to review, reconcile, clean up, check candidates, find stale work, find blocked work, when the `cleanup` lens is requested, or when the recommendation depends on a claim that would be risky to leave unchecked.
Verified selection performs the existing targeted evidence checks and candidate-list hygiene.

For verified selection, read:
- `../../../ai-context/operational/candidates.md`;
- `../../../ai-context/operational/baseline.md`;
- `../../../ai-context/general/README.md` and `../../../ai-context/situational/index.md`, then the General/Situational files relevant to a candidate — scope, boundaries, evidence hierarchy, open questions;
- `../../../ai-context/operational/task-brief.md` / `../../../ai-context/operational/task-progress.md` if a task is in flight.

## Read-Only Rules

The skill is advisory and read-only.
It must not make the pick for the user, implement code or finalize work.

It **proposes; it does not persist.** Its reconciliation (drop/trim), found-work, and new-candidate suggestions are advisory output.
Applying them — editing `../../../ai-context/operational/candidates.md` — is a separate, human-gated step the invoker performs on the user's say-so; the skill never writes the file.
If the user then wants to proceed, stop at advisory output — for a `define` pick, tell them to invoke Definition separately; for a `do` pick, the work is theirs to start ad-hoc. The advisor itself never defines nor executes.

## Working Surface (documentation-led)

The skill's subject is documentation; code is consulted only to verify, not to explore.
The required read set depends on Evidence Depth.

For fast suggestion, use only the read set listed in Evidence Depth.
Stop there unless the recommendation depends on a claim that would be risky to leave unchecked; in that case, switch to verified selection and say why.

In verified selection, consult **code, tests, scripts, or schemas only as targeted verification** — to settle a specific "is this candidate still valid?" question (already done? done differently? contradicts current behavior?).
Do not do broad code analysis or review; that is not this skill's job.
Do not read `../../../ai-context/archive/` unless `../../../ai-context/operational/baseline.md` points to it, the user asks, or the call genuinely can't be made without it.

## What The Skill Produces

Four things, kept separate.
The first two are full reconciliation work in verified selection; the last two help the user pick in either evidence depth.
In fast suggestion, include candidate-list hygiene or found-work only when loaded docs or cheap working-surface observations already establish the fact; otherwise omit those sections rather than investigating.
Throughout, preference (the user's or anyone's) is a lens for explaining tradeoffs — never an override of source-of-truth or readiness evidence.

**1. Candidate-list hygiene — stale candidates to drop or trim.** In verified selection, check each candidate against current evidence and flag if it is:

- **already done** — obsolete; drop it;
- **superseded** — done differently, no longer doable as written; drop or rethink;
- **contradicted** — would violate a standing rule or current behavior; invalid as written;
- **partially done** — trim to the remaining scope.

In fast suggestion, flag only facts already present in loaded docs or cheaply observed from the required working surface.
State the evidence briefly and mark reconciliation advised.
(The invoker applies the drops/trims on the user's say-so.)

**2. Found in the docs — documented-but-untracked work.** Surface work the durable docs *explicitly* flag as open, deferred, desired, or needed — baseline Open Items, General/Situational open questions, standing risks, a stated desired behavior — that is **not** already a candidate.
In fast suggestion, limit this to loaded operational evidence; do not scan broader durable docs for found-work.
Stay bounded to what the docs *say*; do not infer work from code or invent candidates.
Offer each as "consider capturing."

**3. Adjacency — what to do next in the same area.** Tags accumulate loosely as candidates are captured, so they overlap — that is expected and useful: ride the mess, do not tidy it; overlapping tags are raw material for future decisions, not a taxonomy to repair.
Report adjacency from the pick: the Recommendation names the one or two other ready candidates that carry **one of the pick's own tags** — its natural follow-ups.
Ground this strictly in a shared tag; never substitute a thematic or goal-based association ("both are onboarding work") for a real shared tag.
Surface it only when the shared tag is **discriminating**, and omit the line otherwise: say nothing when the pick's tag is a singleton no other ready candidate carries, and nothing when the shared tag is one most candidates carry (it distinguishes nothing); when several tags qualify, name the most specific (rarest) one.
Print a standalone grouped view only when the list is long enough that grouping is the readable form, or under the `cleanup` lens; its groups may overlap — it is a map of the list, not a partition of it.
Whether adjacent items fold into one piece of work, run as a sequence, or stay separate is a scoping judgment made when the work is picked up, not one this skill makes.

**4. Ready order and a recommendation — mechanical ranking of the live candidates.** In verified selection, order what remains by **observable readiness**: unblocked (prerequisites met), clearly scoped (not too broad), live (not stale).
In fast suggestion, rank candidates by stored descriptions, tags, baseline/task state, and cheap visible operational facts; treat freshness as unverified except where loaded docs or the required working surface establishes it.
The recommendation does not re-argue the pick's merits — those are in the ready list — it carries only what the list does not: the **tie-break** (why this one ahead of the runner-up), the call to action, and the follow-up lines (what the pick unblocks, what shares its tag).
Judging a pick's **weight** is in scope; full scoping is not.
For each ready candidate, judge whether picking it up warrants a brief, using the brief-worthiness test in `../../../ai-context/task-lifecycle.md` (Ad-Hoc Work): work that spans sessions, will be built on, has large or ambiguous scope a boundary would keep from drifting, or should be reviewed wants a brief (`define`); small, self-contained, low-risk work is ad-hoc (`do`).
Docs-only work is `do` by default: its diff is the deliverable, confirmed as it is written, so the review reason a brief exists does not apply — a candidate never becomes `define` because it writes source-of-truth *knowledge* (Definition scopes that trigger to the project's source-of-truth artifacts — code, schemas, contracts — not Cairn's own docs; see `../../../ai-context/task-lifecycle.md`, Definition).
It earns `define` only when the *work* is genuinely ambiguous or sprawling — a judgment-heavy restructure, a whole-tree reconciliation, a routing that rewrites several General files — never because the *source* is long: a large document ingested as a pointer plus a few distillations is a small routing, and stays `do`. Mechanical or point-at-it docs work is `do` at any source size.
Honor a weight the candidate's own description already states; otherwise judge from the test, and when the evidence does not settle it default to `do` — a `do` can grow into a `define` if it proves bigger.
This is a weight signal only: the scope, the context to load, and the Review call for a `define` pick still belong to Definition — do not preempt them here.
Label each ready item with its verb, and match the Recommendation's call to action to it.
When you describe an ingestion candidate, speak to its source and the durable value it holds, not to which files it will land in — routing is the ingestion pass's call against its own rules, and naming destinations here promises a shape the pass may correctly not produce.
This orders *what's ready to pick up*, not *what matters most* — importance is the user's call.
In fast suggestion, "ready" means no loaded operational evidence says otherwise, not freshly verified readiness.
Separate the not-ready into two kinds: **waiting on other work** (a sequencing preference — ready once some other task or milestone lands) and **blocked** (a hard obstacle — missing toolchain, absent dependency — that clears only when the obstacle does); do not file a mere sequencing preference as a block.
In verified selection, flag a candidate whose validity or readiness can't be settled from the evidence as *unclear (needs investigation)*.
In fast suggestion, use *unclear (needs investigation)* only when loaded evidence leaves the recommendation itself materially uncertain; otherwise rely on the evidence-depth label instead of investigating.
When the recommended pick is what a **waiting-on-other-work** candidate is waiting on, surface that in the Recommendation ("completing this unblocks `<slug>`"), grounded in the stated dependency, not inferred; note "unblocks others" more broadly only when the docs make it plain.

Apply a **ranking lens** to the ready candidates.
**Default:** lean to **continuity** with the just-finished work (the usual "what's next?" case) — surface the follow-ups that continue that thread.
An invocation hint switches it: **`quick win`** (fungible — smallest, most self-contained, lowest ramp-up, for a short or distracted session) or **`cleanup`** (loose ends — lead with Reconcile + Found-work + small orphans).
Readiness gates every lens: never rank a blocked or stale candidate up.
In fast suggestion, apply that gate only to blocked or stale facts already present in loaded docs or cheaply observed from the required working surface.
Under `quick win` / `cleanup`, the Recommendation reflects what the lens foregrounds.

## Output Shape

The full report below is the shape for the two ranking modes; **list** emits only the flat form given at the end of this section, and nothing else.

Emit exactly the structure below, in this order, as your final step — fill every slot, and omit only the sections and lines explicitly marked *optional*.
The report is shown to the user verbatim: address the user, never the invoker.
Refer to each existing candidate by its **stored slug** from `../../../ai-context/operational/candidates.md` — do not coin a new one.
For found-work or new-candidate suggestions not yet in the file, propose a slug in the same style (one to three kebab-case words, `ingest-readme`, `fill-general`); it becomes the stored slug if the user captures it.
The user accepts by saying the slug — `do <slug>` or `define <slug>`.
Omit any section with nothing to report — never print one just to say "none".
The Recommendation and its call to action are the report's **last** lines: chat is read bottom-up, so the closing lines are the ones acted on.
The top banner shows only when a precondition blocks defining any task; for a dirty worktree, say the tree has uncommitted changes needing commit/stash/resolve, and name the changed files only when there are five or fewer — otherwise give a count, never a long list.
In fast suggestion, print the evidence-depth label immediately below the title.
In verified selection, omit that label.

```markdown
# What To Work On Next

*Ranking from documented candidates, not freshly reverified.* *(fast suggestion only; omit in verified selection)*

> *(optional banner — include only when a precondition blocks defining **any** task; omit otherwise)*
> **Before defining anything:** <the blocking precondition and how to clear it, one line>.

## Candidate-list hygiene *(optional — omit when verified selection finds no hygiene issues, or when fast suggestion has no loaded or cheaply observed hygiene issue to report)*

- `<slug>` — <already done | superseded | contradicted | partially done>; <brief evidence> → suggest <drop | trim to: …>.

These edits happen only on your say-so.

## Also found in the docs *(optional — omit when none)*

- `<slug>` `(suggested tag)` — <work the docs flag as open that no candidate tracks>; consider capturing.

## Common candidate themes *(optional — only when the list is long enough that grouping is the readable form, or under the `cleanup` lens)*

- `<tag>`: `<slug>`, `<slug>`, `<slug>` — <the shared theme, one line>.

Groups may overlap — this is a map of the list, not a partition of it.

## Ready now, readiest first

*Not ordered by importance — that's your call.*
*Each item carries its pick-up verb: `do` (ad-hoc) or `define` (wants a brief).*

1. `do` `<slug>` `(tag, tag)` — <what it is and why it sits here, one line>.
2. …

## Not ready *(optional — omit the empty half; omit the section when both are empty)*

- **Waiting on other work** — `<slug>`: ready once <the task or milestone it should follow> lands. A sequencing preference, not an obstacle.
- **Blocked** — `<slug>`: <the hard obstacle — missing toolchain, absent dependency>; clears when <condition>.

## Recommendation

Take **`<slug>`** — <the tie-break: why this one ahead of the runner-up, one line; drop the clause when it is simply readiest and nothing competes>.
Finishing it unblocks `<slug>` — *(optional line — only when a waiting-on-other-work candidate waits specifically on this pick)*.
After this one, good to continue with `<slug>`, `<slug>` (same `<tag>` area) — *(optional line — the 1–2 ready candidates that share a specific, non-universal tag with the pick; omit when none do)*.

**To start, say** *`do <slug>`* or *`define <slug>`* — whichever verb the pick carries above — or name any other slug instead.
For a `do` pick this chat is fine, but if it is more than a quick edit a fresh chat is cheaper than carrying this session's context — *(optional line — omit for a `define` pick or a light session)*.
```

### list output

In `list` mode, emit only this flat form — no banner, no ranking, no readiness, no recommendation:

```markdown
- `<slug>` — <the candidate's one-line description, as stored>.
- `<slug>` — <…>.
```

Emit the live candidates in `../../../ai-context/operational/candidates.md` order, one line each; do not rank, group, add readiness, or append a recommendation — those belong to the ranking modes.
If `candidates.md` holds no live candidates, say so in one line.

## Methodology Feedback Handoff

When the analysis surfaces an observation worth later methodology attention — a candidate Finalization should have reconciled but did not, a capture missing its triggering context, a candidate-list discipline miss, unclear framework documentation, a rule with no enforcement point — report it in a short block placed **before** the report begins, addressed to the invoker ("For the methodology log: …"), never inside the user-facing report and never as its closing lines — the report must end on the Recommendation.
The advisor is read-only and does not write the feedback log; the **invoker** (the main agent that dispatched this skill) surfaces each observation to the user and appends it to `../../../ai-context/methodology-feedback.log.md`, using the entry format in `../../../ai-context/task-lifecycle.md` (Methodology Feedback).
Do not judge whether an observation is recurring, systemic, a documentation fix, or an automation feature — that is decided later, by the user reviewing the log.
