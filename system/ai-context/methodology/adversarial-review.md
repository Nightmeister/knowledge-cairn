# Adversarial Review

Review is an optional adversarial activity within Execution; it is not a separate phase.
It runs against the in-flight task delta, and any fixes it prompts are ordinary Execution work.
Review is **user-invoked**: the user runs `cairn:review` (the read-only `adversarial-reviewer` skill) when they want the independent pass.

Review may be recommended after classifying the completed delta.
A bare `finalize` selects the immediate Finalization path regardless of any recommendation, absent or stale pass, or open review finding.
A concrete fact surfaced by Review may still trip the validation, safety, scope, or knowledge-integrity rule that owns that fact; the owning rule, not Review status, determines whether Finalization stops.

Review runs **independently**: dispatch it to a subagent with a fresh context, so the work is judged by a reviewer that did not write it.
The dispatch prompt carries pointers to the artifacts under review — `../operational/task-brief.md`, `../operational/task-progress.md`, the work-product task delta, proposed durable files under `../operational/digest-annex/`, and the relevant General/Situational — plus the current delta anchor (`task-lifecycle.md`, Work-Product Change), and nothing else: never `../operational/task-digest.md`, the implementing agent's own summary, conclusions, or argument for why the work is correct — handing a reviewer a prior synthesis biases it toward the author's framing and defeats the independence this activity exists for.
The main agent does not run review on its own.
Without subagent/fresh-context capability, the inline fallback is the skill's Independence case (`../../.agents/skills/adversarial-reviewer/SKILL.md`).

The **Review** section holds actual-delta recommendations, passes, findings, and the later work-product change records below them.
A task with no Review state has no entry there; seeding a condition-read section is forbidden by the Progress Log rule (`task-lifecycle.md`).

When the user invokes Review during Execution, dispatch it.
When a review or recheck returns, the main agent must:
- record the pass's verdict and each finding (blocking and non-blocking) into `../operational/task-progress.md`'s **Review** section at this **return** checkpoint (`task-lifecycle.md`, Task Checkpoints), so a later recheck reads the durable record instead of relying on chat continuity;
- **on disagreement** with a claimed blocker, explain the disagreement and ask the user whether to proceed, fix, or redefine the task;
- ask whether findings are handled now, handled during Finalization when they fall within its documentation-reconciliation duties (`finalization.md`, step 6), deferred as follow-up candidates, or left as the user proceeds to `finalize`.

Once Review state exists:
- keep the section append-ordered, newest last;
- record each pass with the delta anchor current at its dispatch (`task-lifecycle.md`, Work-Product Change);
- a pass covers exactly the state its anchor names: the tree-to-tree diff from that anchor, not chat continuity, answers what changed since.

A recheck verifies each prior finding and reviews the changed areas for issues the changes introduced.
Its breadth follows the diff since the prior pass's anchor: work contained to the flagged areas is rechecked there, while work that reached beyond re-reviews the affected task delta.
Review stays user-invoked, so the author recommends the useful scope — recheck-only or full re-review, self-costly toward full — and names `cairn:review` for the user to run.
The dispatch carries the scope as a boundary drawn from that diff, never the author's claim the work is now correct.

## Actual-Delta Classification

Run the actual-delta classification at digest readiness before the automatic digest.
At a completion point where a draft already stands, reuse a current classification or record a replacement before the completion response.
At Finalization, run it only when no current classification covers the completed delta and only after the digest has been produced or reconciled for that delta.
Evaluate the completed delta against these high-risk triggers:
- a behavior change to shared or depended-on code;
- a schema or contract other code or systems rely on;
- security- or production-adjacent work;
- a migration;
- a wide or hard-to-reverse blast radius.

A trigger the loaded evidence cannot rule out fires, recorded with its unresolved reach as the affected area: `no trigger` claims every trigger ruled out, never one left unsettled.
Treat all triggers that fire and their affected areas as one actual-delta Review recommendation.
Record every classification in the progress log's **Digest Record**, with its trigger set and affected areas or `no trigger`, and the delta anchor it covers (`task-lifecycle.md`, Work-Product Change).
A classification is current while its recorded anchor matches the current one; bookkeeping never moves the anchor, so digest materialization stales nothing.
When triggers fire without a current pass covering the completed delta, append the recommendation to the **Review** section unless that same current recommendation already stands there.
When a current pass covers the completed delta, record no recommendation.
When no trigger fires, create no Review state.

After the automatic digest materializes, report the classification and the standing draft in the same response.
At a completion point where a draft already stands, report the classification in the completion response.
When the triggered delta lacks a current pass, recommend `cairn:review`, name the concrete trigger and useful scope, and present `finalize` as the immediate alternative.
When no trigger fired, report that no actual-delta Review trigger was found and present optional `cairn:review` alongside `finalize`.
When a current pass covers the triggered delta, report that coverage and present `finalize`.
Report the same current classification once, not on every later turn or completion point — recommendation or `no trigger` alike.

At Finalization, reuse a current classification or record a replacement after preparing the digest.
The `finalize` invocation selects the immediate alternative, so continue without another Review decision and do not dispatch the reviewer.
Record in the Archive whether a recommendation stood without a current pass and whether any review findings remained open.

## Review Currency

A pass is **current** while the anchor recorded for its latest initial review or recheck matches the current delta anchor, or the diff between them holds only local-only or generated files (`task-lifecycle.md`, Work-Product Change).
A source-of-truth code-cache instantiation or refresh is a work-product change, so a pass predating it is stale.
Finalize-entry `normalize` output does not stale a pass: at Finalization, currency is settled against the finalize-entry anchor, taken before `normalize` runs (defined in `task-lifecycle.md`, Work-Product Change).
Currency determines whether Cairn recommends Review or recheck and what scope it recommends; it never authorizes Finalization.

When adversarial review runs, its range is the work-product task delta: the commits in `base..HEAD` — where `base` is the Base Commit recorded in `../operational/task-brief.md` — plus the task-scoped staged, unstaged, and untracked changes in the working tree, with lifecycle bookkeeping excluded (defined in `task-lifecycle.md`, Work-Product Change) and proposed durable files under `../operational/digest-annex/` included as artifacts under review.
Do not read or review `../operational/task-digest.md`; whether it stands or is absent is not a finding.
Do not review only the current uncommitted diff.
If `../operational/task-brief.md` records no Base Commit, the review boundary is undefined: stop, report the task-state defect, and ask the user to supply the intended base commit or abandon/redefine the task.
Do not infer a fallback boundary from `../archive/index.md` or any other file.

Review evaluates validation sufficiency against the lifecycle stage under review: during ordinary Execution or pre-finalization review, finalization moments that have not yet run (the bound `normalize` and `verify` lists) are ordinary mid-task state — not blockers, and not worth reporting — unless the brief required them earlier or there is evidence of a current failure, in which case they block.
When finalization readiness is claimed, the evidence due is the `verify` list (recorded evidence and the pre-existing-failure discipline: `validation-policy.md`).
`normalize` runs at Finalization entry, so its absence at the claim is not a finding.
