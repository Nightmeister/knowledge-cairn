---
name: knowledge-digester
description: Use at the digest-ready transition, on a user-requested `cairn:digest`, when Finalization escalates an accumulated standing-draft batch, or as the finalizer's no-draft backup to return a read-only fresh-context digest of durable captures, stale docs, and contradicted norms for `finalize` to apply.
---

# Knowledge Digester

This skill drafts the durable-knowledge digest for a completed task by reading the task delta and returning a proposed digest.

## Independence

This skill MUST run in an agent with a **fresh context** where the environment supports it — dispatched as a subagent, not inline in the working conversation — so the delta is read cold rather than by the agent that just produced it under completion pressure.
Independence is waived only by the absence of that capability, never for convenience — the digest is not run inline when a subagent is available, whether `cairn:digest` invoked it or the finalizer did.

If no subagent or fresh-context capability is available, the main agent must not pretend the digest was independent and must not silently skip it.
Notify the user that a fresh-context pass is unavailable and prepare an explicitly marked inline digest as the fallback.
Record the limitation in the draft.

## When To Run

This skill runs on four occasions: at the **digest-ready transition**, where the executing agent produces the draft unasked (`../../../ai-context/methodology/task-lifecycle.md`, Reaching Completion); on **`cairn:digest`**, where the user forces an independent reconciliation at a moment of their choosing; when Finalization escalates a stale draft's batch to a fresh-context refresh; and as the **finalizer's backup** when `finalize` is reached with the digest at its placeholder (`../../../ai-context/methodology/finalization.md`, step 3).
The digest-ready transition requires current verification and an actual-delta classification; the completed draft is reported with the classification's optional Review recommendation, and later Review-driven work makes the standing draft stale like any other work-product change (defined in `../../../ai-context/methodology/task-lifecycle.md`, Reaching Completion).

This is a **Finalization-boundary** action.
Ad-hoc, between-task work (no brief) does not finalize and so is not digested; its durable changes are applied directly (defined in `../../../ai-context/methodology/task-lifecycle.md`, Durable Changes).

When invoked, it always runs fully — it is not gated by a brief prediction, because whether a task produces durable knowledge is rarely knowable at Definition.
A delta that produces nothing durable yields the explicit output "No durable knowledge to promote." — a valid result, not a failure.
Never invent filler to fill the digest.
The actual-delta classification is never this skill's to run: the invoker completes it — before dispatch at the digest-ready transition, or after this skill returns on Finalization's no-draft backup and stale-draft refresh paths (defined in `../../../ai-context/methodology/adversarial-review.md`, Actual-Delta Classification).

## Read-Only Rules

The skill is read-only.

It must not:

- edit durable General/Situational docs;
- materialize the digest or apply it (the invoker materializes it from this draft; `finalize` applies it — see Handoff);
- finalize the task;
- create Archive files.

## Digest Target

The task delta, read from three sources in this order of trust:

- the **diff** (`base..HEAD` plus the task-scoped staged, unstaged, and untracked working-tree changes — the lifecycle's own bookkeeping excluded: `../../../ai-context/operational/task-brief.md`, `../../../ai-context/operational/task-progress.md`, `../../../ai-context/operational/task-digest.md`, and `../../../ai-context/operational/candidates.md` captures are never delta evidence (the standing digest enters only as the refresh base, the progress log only as the third source below), while `../../../ai-context/operational/digest-annex/` remains evidence through its own path (Capture)) — the ground truth of what changed;
- the delta's **commit messages** — the diff-adjacent record of what each change was for;
- `../../../ai-context/operational/task-progress.md` — the execution log, which carries the **diff-invisible** learnings (approaches tried and abandoned, external-system discoveries, decisions taken against the code) that the diff cannot show.

## Required Context

Read:

- `../../../AGENTS.md`;
- `../../../ai-context/methodology/startup/knowledge-model.md`;
- `../../../ai-context/methodology/startup/evidence-hierarchy.md` — the evidence order and the marking vocabulary the durable text it drafts observes;
- `../../../ai-context/operational/task-brief.md`;
- `../../../ai-context/operational/task-progress.md`;
- the standing `../../../ai-context/operational/task-digest.md`, whenever one stands, stale or not — the refresh base, and only that (Refreshing a Standing Draft);
- `../../../ai-context/methodology/frontmatter.md` — the treatment convention, to assign `type` and `source_of_truth` to captured knowledge and to judge frontmatter on superseded docs;
- `../../../ai-context/methodology/authoring.md` — the wording conventions for the durable text the digest drafts, and the invariants binding durable docs (always-current, no volatile identifiers, one file one purpose): supersede proposes scrubs under the first, and Capture's routing observes the third;
- `../../../ai-context/methodology/templates/task-digest.template.md` — the skeleton this pass emits in and the invoker materializes;
- `../../../ai-context/methodology/general-knowledge.md` — the General tier doctrine;
- `../../../ai-context/methodology/situational-knowledge.md` — the Situational inclusion doctrine: when a file earns its place (a coherent slice, not a stub), to judge whether a capture warrants a new Situational file;
- `../../../ai-context/general/index.md` and `../../../ai-context/situational/index.md` — the indexes, read to route each capture to an existing owner rather than duplicating one;
- every file `../../../ai-context/general/index.md` lists — the always-loaded General set (the project's rails, rules, and evidence departures among them), loaded whole because this pass runs fresh and judges the delta against the project's standing law;
- `../../../ai-context/methodology/startup/general-catalog.md` — the General subjects on offer, read to place a capture the indexes hold no owner for: the subject it belongs to, and the template that creates its file;
- the Situational files the delta touches — the **existing knowledge base**, to detect what the delta supersedes or contradicts;
- the committed and uncommitted changed files in the task delta.

Do not bulk-load all Situational, and do not read `../../../ai-context/archive/` by default.

## Digest Range

Read `base` from the Base Commit recorded in `../../../ai-context/operational/task-brief.md`.
If the brief records no Base Commit, stop and report a task-state blocker: the delta boundary is undefined, and the user must supply the intended base commit or abandon/redefine the task.
Do not infer a fallback boundary from `../../../ai-context/archive/index.md` or any other file (defined in `../../../ai-context/methodology/adversarial-review.md`).

## What To Produce

For the settled delta, produce three findings, each drawn from the delta read against the existing knowledge base.

### Capture — durable knowledge the delta implies

New durable knowledge the work established: a rule, a decision, an explanation, an evidence trail, a discovery about an external system, a standing risk.
Draw it from all three sources — and read `../../../ai-context/operational/task-progress.md` deliberately for the **diff-invisible** learnings, which no other source records.

Admit a statement to durable knowledge only if it survives implementation churn — the **why-only** filter:

> Would this statement become false if the code changed but the reason did not?
> If yes, it states a *what* the code owns — exclude it, or reduce it to a pointer to the owner.
> If it stays true across implementation churn, it is a *why* — keep it.

A **cache** is outside this filter rather than failing it: a doc carrying `source_of_truth: code` mirrors code-owned fact by design, and refreshing one is not durable knowledge to capture.
So never route a capture into a cache, and never propose `code` for one — the delta's stack facts are the code's, and the task refreshes the affected cache directly as part of its work product (`../../../ai-context/methodology/task-lifecycle.md`, Git Hygiene).

For each captured item, propose its owner (General or Situational), its `type` and `source_of_truth`, whether it creates a new file or edits an existing one, and whether it is an incremental change stated inline or a whole-file redo carried in the annex.

Some durable content may already be **authored** by the executor as a file under `../../../ai-context/operational/digest-annex/` — a coherent findings doc or external-behavior writeup written while the work was fresh, where this was the convenient path rather than a requirement (`../../../ai-context/methodology/task-lifecycle.md`, Durable Changes).
Do not regenerate these.
For each annex file:

- confirm the file;
- route it to its owner;
- assign or check its `type`/`source_of_truth` frontmatter;
- record it in the digest as an annex artifact to apply.
For an incremental change or a small new file whose exact wording is stateable, author only its **capture bullet** — the durable statement in the wording it lands in, its owner, and its frontmatter — which the invoker applies inline, marked `(new file)` when it creates the file.
For a whole-file redo the executor did not already warm-hold — a substantial rewrite, or a new file too large to state inline — author the full proposed file body under the capture bullet, frontmatter included, for the invoker to warm-hold under `../../../ai-context/operational/digest-annex/` at its mirror path so it is reviewed as a file before it lands, and mark the bullet `(see annex)` or `(new file, see annex)`; the wording conventions and frontmatter you loaded (Required Context) bind that body from the moment it is authored.

If the delta plainly implies durable knowledge that no breadcrumb recorded, capture what the diff supports as a bullet and flag the gap as a Methodology Feedback Observation.

### supersede — existing docs the delta makes stale

Existing durable docs, **among those whose area the delta touches**, that the change renders stale.
Propose the scrub-to-current per the always-current discipline (defined in `../../../ai-context/methodology/authoring.md`, Maintaining Durable Docs).
A supersede that retires a whole file carries `(delete file)` on its target instead of proposing a scrub.
Do not sweep the whole base for staleness; the digest is bounded to what the delta affects.
A durable doc about an area the delta never touched is out of scope here.
So is a **cache** the delta left behind: a refresh needs no supersede proposal because the lifecycle updates it directly, while adversarial review judges the refreshed cache as part of the task delta (`../../../ai-context/methodology/authoring.md`, Maintaining Durable Docs).

### Contradict — existing norms the delta reverses

Where the delta, or a statement it would capture, contradicts an existing `invariant`, `rule`, or `decision` — or moves against a standing draft's bullet during a refresh with no newer user decision to settle it: a **standing-draft conflict**, blocker grade.
Size the finding by the contradicted item's interrupt level:

- an `invariant` contradiction is a **blocker** — an invariant should have interrupted the work in-flight; if it reaches the digest unresolved, surface it as a blocker for the user before Finalization;
- a `rule` or `decision` contradiction is a **reversal**: propose a `../../../ai-context/operational/candidates.md` do-candidate ("consider the impact of reversing X", with a slug) so `do <slug>` picks up the wider reconciliation later, rather than forcing this task to absorb the blast radius.

## Digest Rules

- Scale to the delta: a trivial delta legitimately produces "No durable knowledge to promote."
- Do not carry task-local execution narrative (progress chronology, run ids, transient state) into durable knowledge; capture its standing consequence, or leave it in the log.
- Propose, do not decide: contentious captures, routing calls, and reversals are for the user's review, not for the skill to settle.
  Where the disposition itself is the user's — keep or drop a nominated entry, how far a supersede scrub reaches — author the bullet as a `Decision:` listing its options as indented bullets (`../../../ai-context/methodology/templates/task-digest.template.md`); it applies only as the user's chosen option, at the `finalize` stop (`../../../ai-context/methodology/finalization.md`, step 3).
  A flag on a `Decision:` bullet states what holds on every option; a fact true of one option alone rides in that option's own bullet.
  A safety boundary is the standing case: one the user confirmed mid-task already landed, outside the digest (`../../../ai-context/methodology/task-lifecycle.md`, Durable Changes) — so a boundary the delta merely suggests is a nomination, authored as a `Decision:` carrying the boundary and its why, never as an applyable capture into `../../../ai-context/general/safety.md`.

## Refreshing a Standing Draft

A standing draft is the reviewed state, not scratch to regenerate: when one exists — an explicit `cairn:digest` re-run, or a stale draft whose accumulated changes Finalization could not reconcile inline — read it as input and reconcile it against the current delta, minimally.
The batch is the tree-to-tree diff between the draft's recorded delta anchor and the current one — the dispatch names both anchors (defined in `../../../ai-context/methodology/task-lifecycle.md`, Work-Product Change); where the recorded anchor no longer resolves, the batch is the whole delta.
One dispatch reconciles the whole batch; never run or report a separate refresh per change.
The refresh may update references and add what the new delta supports; what it may never do is silently discard or silently keep a standing bullet the delta has moved against.
Settle each moved-against bullet by authority, author-blind:

- a newer explicit user decision or correction — a breadcrumbed choice, a chat correction — supersedes the bullet: replace or delete it, and report the change;
- anything no newer user decision settles — a factual bullet current observation contradicts (the fact is settled; its disposition is not), or a claim the delta undermines with no user word either way — stays as written and is surfaced in **Contradict** as a **standing-draft conflict**, blocker grade: `finalize` stops on it (`../../../ai-context/methodology/finalization.md`, step 3).

Report what the batch changed in the standing draft.

## Report Shape

Emit exactly this, in order, as your final step; omit any section that has nothing, and emit only the closing line when the delta is durable-empty.
Report what the invoker will act on — an item to capture, a doc to scrub, a reversal to weigh — not what you read and found unremarkable.

Emit the digest in the skeleton at `../../../ai-context/methodology/templates/task-digest.template.md` — its three sections (**Capture**, **supersede**, **Contradict**), each bullet as that skeleton shows, or its `No durable knowledge to promote.` line alone when the delta is durable-empty.

## Handoff

This skill is read-only and does not materialize the digest.
The **invoker** (the main agent that dispatched the digest) must take this draft and, following `../../../ai-context/methodology/task-lifecycle.md` (Durable Changes), materialize it into `../../../ai-context/operational/task-digest.md` — filling the skeleton (`../../../ai-context/methodology/templates/task-digest.template.md`): the artifact the user reads before `finalize` wherever a draft stands, or the record `finalize` applies and summarizes where it produced one itself.
Before materializing, the invoker must scan every `Decision:` heading a choice — its options listed as indented bullets below it — in Capture and supersede against the skeleton's shape: it must open a top-level bullet's content.
Where any fails that placement, return the draft to the pass for correction instead of materializing it.
Where the draft carries a full file body for a whole-file redo, the invoker must also write that body under `../../../ai-context/operational/digest-annex/` at its mirror path, so `finalize` applies it by copy and the user reviews it as a file.
The invoker must also note the materialization in the **Digest Record** of `../../../ai-context/operational/task-progress.md`, with the path that produced it and the delta anchor it snapshots — that startup-loaded record is how a later session knows a draft stands and what it covers, so the staleness predicate (`../../../ai-context/methodology/task-lifecycle.md`, Work-Product Change) can fire across chats.
Where a draft already stands when `cairn:digest` runs again, the pass refreshes it rather than regenerating (Refreshing a Standing Draft above); the invoker materializes the refreshed draft over the standing one.
Applying the digest to durable docs happens at `finalize`, on the user's command — never here.

## Methodology Feedback Handoff

When the pass surfaces an observation worth later methodology attention — the un-breadcrumbed durable knowledge Capture flags, unclear framework documentation, a process-hygiene miss in the capture trail — report it in a short block placed **before** the digest draft begins, addressed to the invoker ("For the methodology log: …"), never inside the skeleton the invoker materializes into `../../../ai-context/operational/task-digest.md`.
The digester is read-only and does not write the feedback log; the **invoker** must surface each observation to the user, then classify and append it to `../../../ai-context/methodology-feedback.log.md` following `../../../ai-context/methodology/methodology-feedback.md` — its Compliant-Agent Test and entry format.
Do not judge whether an observation is recurring, systemic, or a documentation fix — that is decided later, by the user reviewing the log.
