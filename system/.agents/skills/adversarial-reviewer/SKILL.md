---
name: adversarial-reviewer
description: Use only when the user explicitly asks for adversarial review, pre-finalization review, or review before Finalization (`cairn:review`), including a request made in response to the post-digest actual-delta recommendation; it reviews task fidelity, source-of-truth discipline, safety, validation sufficiency, scope drift, and finalization readiness without editing files, implementing fixes, or finalizing the task.
---

# Adversarial Reviewer

This skill performs an explicit, read-only adversarial review of active task work.
It checks whether the work is ready for Finalization.

## Independence

This review MUST be performed by an **independent agent with a fresh context** where the environment supports it — dispatched as a subagent, not run inline in the working conversation — so the work is judged by a reviewer that did not write it.

If no subagent or fresh-context capability is available, the main agent must not pretend the review was independent and must not silently skip it.
Notify the user that independent review is unavailable and perform an explicitly marked inline adversarial review as the fallback.
Record the limitation in the review report.

Independence also depends on what the dispatch prompt contains.
The invoker's dispatch must carry pointers to the artifacts — the brief, the progress file, the task delta, relevant General/Situational — and the current delta anchor, and nothing else (defined in `../../../ai-context/methodology/adversarial-review.md`).
If the dispatch prompt instead included the implementing agent's own summary, conclusions, or argument for why the work is correct, note that as a Methodology Feedback Observation: the review may have been biased by the author's framing rather than independent of it.
A dispatch naming no current delta anchor — a direct invocation — is missing its boundary: compute the anchor yourself by the standard recipe (defined in `../../../ai-context/methodology/task-lifecycle.md`, Work-Product Change) — it writes only unreachable `.git` objects, never the worktree, so the Read-Only Rules permit it — and note the malformed dispatch as a Methodology Feedback Observation.

## Mode Guard

Use this skill only when the user explicitly asks for adversarial review, pre-finalization review, or review before Finalization.

Do not run this skill automatically; it is user-invoked (`cairn:review`).
The actual-delta classification's high-risk trigger recommends this skill but does not dispatch it; the user's "run it" is the request above (defined in `../../../ai-context/methodology/adversarial-review.md`).

## Read-Only Rules

The skill is read-only.

It must not:

- edit files;
- implement fixes;
- finalize the task;
- create Archive files.

## Review Target

Review:

- `../../../ai-context/operational/task-brief.md`;
- `../../../ai-context/operational/task-progress.md`;
- the work-product task delta and proposed durable files under `../../../ai-context/operational/digest-annex/` (see Review Range).

## Required Context

Read:

- `../../../AGENTS.md`;
- `../../../ai-context/methodology/startup/knowledge-model.md`;
- `../../../ai-context/methodology/startup/evidence-hierarchy.md` — the evidence order and the marking vocabulary behind the source-of-truth check;
- `../../../ai-context/operational/task-brief.md`;
- `../../../ai-context/operational/task-progress.md`;
- `../../../ai-context/methodology/validation-policy.md` — the validation moments, their contracts, and the evidence-recording discipline, to judge whether the recorded evidence covers what the task required;
- `../../../ai-context/operational/validation.md` — the project's bindings, the labels that evidence is recorded against;
- `../../../ai-context/methodology/frontmatter.md` — **when the task delta adds or changes durable General/Situational docs, including those authored under `../../../ai-context/operational/digest-annex/`**; the frontmatter convention behind any frontmatter observation;
- `../../../ai-context/general/index.md`, then every file it lists — the always-loaded General set (the rails, grants, and evidence departures among them), which binds the work under review whether or not the brief loaded it;
- relevant Situational referenced by the task;
- committed and uncommitted work-product files in the task delta, plus proposed durable files under `../../../ai-context/operational/digest-annex/` (see Review Range).

Do not read `../../../ai-context/archive/` by default.

## Review Range

Do not limit review to `git diff` or `git status` output.

The range is the work-product task delta: the commits in `base..HEAD` plus the task-scoped working-tree changes, with lifecycle bookkeeping excluded and proposed durable files under `../../../ai-context/operational/digest-annex/` included as artifacts under review (defined in `../../../ai-context/methodology/adversarial-review.md`).
Do not read `../../../ai-context/operational/task-digest.md`, even when it stands (defined in `../../../ai-context/methodology/adversarial-review.md`).
Read `base` from the Base Commit recorded in `../../../ai-context/operational/task-brief.md`.
If the brief records no Base Commit, stop and report a task-state blocker: the review boundary is undefined, and the user must supply the intended base commit or abandon/redefine the task.
Do not infer a fallback boundary from `../../../ai-context/archive/index.md` or any other file (defined in `../../../ai-context/methodology/adversarial-review.md`).

## Recheck Mode

A re-run after the author has addressed earlier findings is a **recheck**, not a fresh pass.
Read the prior findings from the **Review** section of `../../../ai-context/operational/task-progress.md`, where the invoker records each review's verdict and findings with the delta anchor it covered (defined in `../../../ai-context/methodology/adversarial-review.md`) — do not rely on chat context alone to know what was previously flagged.
Given the prior findings (blockers and non-blocking):

- report per finding whether it is **resolved** or **still open** — judging resolution yourself, not from the invoker's account;
- review the areas the post-pass work touched — fixes and other work alike — for new issues; the dispatch carries that boundary, drawn from the diff since the prior pass's anchor;
- if the work reached beyond that boundary, say so and recommend widening the recheck.

## Review Responsibilities

- Check whether the work implements the accepted task rather than adjacent work.
- Flag skipped acceptance criteria.
- Flag unsupported claims in `../../../ai-context/operational/task-progress.md`.
- Flag source-of-truth violations (conclusions that contradict the evidence order).
- Flag a *what* the code owns in any durable doc the task authored under `../../../ai-context/operational/digest-annex/` — an implementation fact that would become false if the code changed but the reason did not — instead of the *why* it should hold; a leaked *what* is a staleness liability, not durable knowledge.
  A doc declaring `source_of_truth: code` is exempt from that prohibition because mirroring code-owned fact is its whole job, but it is not exempt from review for correctness (`../../../ai-context/methodology/frontmatter.md`).
  When the delta changes facts an affected cache mirrors or changes the cache itself, compare its orientation against the current tree and flag a missed, unsupported, or incorrect refresh.
  Flag a *why* that has drifted into a cache too, because the next refresh deletes it without noticing.
- Flag unsafe or out-of-boundary operations (writes to systems declared read-only, destructive or outward-facing actions outside scope).
- Flag behavior-equivalence risks where the task claims output/behavior parity.
- Flag schema, provenance, and reproducibility risks.
- Assess validation sufficiency.
- Inspect untracked files and classify whether they appear task-scoped, local-only/generated, or unexplained.
- Distinguish blockers from non-blocking concerns.
- Separate **process-hygiene / methodology-feedback** observations (Cairn bookkeeping issues, unclear framework documentation, wrong or missing frontmatter, a durable-looking discovery left un-breadcrumbed, a skipped phase step, mislabeling) from code/task-correctness findings, and report them distinctly (see Methodology Feedback Observations).

## Review Rules

- If there are no blockers, say so explicitly.
- Do not nitpick style.
- Do not require final documentation cleanup to be complete before review.
- Do not block merely because the finalization moments — the project's bound `normalize` and `verify` lists — have not all run during ordinary Execution or pre-finalization review; gates that have not yet run are ordinary mid-task state and need no report.
  They block only when the task brief explicitly required them earlier, there is evidence of a current failure, or — the `verify` list specifically — the task claims finalization readiness or completion (defined in `../../../ai-context/methodology/adversarial-review.md`).
- Do not prompt the main agent to run the finalization moments merely before ordinary staging or a mid-task commit, or as an "avoid surprises later" step during Execution.
- Block finalization readiness when the `verify` list's recorded evidence in `../../../ai-context/operational/task-progress.md` is missing, recorded against a delta anchor that differs from the current one the dispatch names, or failing (a red label) without documented pre-existing unrelated failure evidence.
  The `verify` list is the only evidence due at a readiness claim: `normalize` runs at Finalization entry, so its absence at the claim is not a finding (defined in `../../../ai-context/methodology/adversarial-review.md`).
  Do not require the `normalize` or `verify` moments to rerun merely because documentation promotion, Archive creation, or Operational cleanup remains pending; require the final diff-hygiene check when it applies.
- Treat neither the presence nor absence of a digest as a finding.
  What review checks is the **breadcrumb trail**: if the task delta contains durable-looking knowledge (a discovery, decision, or standing risk) with no corresponding breadcrumb in `../../../ai-context/operational/task-progress.md`, flag the missing capture as a Methodology Feedback Observation and, when it risks being lost to the digest, as a Non-Blocking Concern — the digest reads breadcrumbs, so an unrecorded one may never reach it.
- Do not block merely because a legitimate task-created file is currently untracked before Finalization.
  Treat it as a finalization action: Finalization must add and commit it before reporting readiness.
- Block on untracked files only when they are unexplained, or appear required for the task but are at risk of being omitted.

## Report Shape

Emit exactly this, in order, as your final step: fill each finding once, by severity, tagged with its dimension; omit every section marked *optional* when it has nothing.
Report only what something acts on — a blocker the author must fix, a concern they may fix, an observation the log will collect.
Do not report what you checked and found clean: the verdict covers that.

```markdown
# Adversarial Review

## Verdict

Pass | Pass conditionally | Block — <one-line headline>.

## Blockers *(optional — omit when none)*

- [<dimension>] <finding> — <why it blocks; what resolves it>.

## Non-Blocking Concerns *(optional — omit when none)*

- [<dimension>] <finding>.

## Methodology Feedback Observations *(optional — omit when none; for the invoker and the log, not the verdict)*

- <process-hygiene / Cairn-bookkeeping / framework-doc observation worth later methodology attention>.
```

## Methodology Feedback Handoff

The reviewer is read-only and does not write the feedback log.
Report process-hygiene / methodology-feedback observations in the section above.
The **invoker** (the main agent that dispatched this review) must surface them to the user so they are not lost in the review noise, then classify and append each to `../../../ai-context/methodology-feedback.log.md` following `../../../ai-context/methodology/methodology-feedback.md` — its Compliant-Agent Test and entry format.
Do not judge whether an observation is recurring, systemic, or a documentation fix — that is decided later, by the user reviewing the log.
