---
name: adversarial-reviewer
description: Use when the user explicitly asks for adversarial review, pre-finalization review, or review before Finalization, or when the active task brief's Review field is `required`. This skill reviews task fidelity, source-of-truth discipline, safety, validation sufficiency, scope drift, and finalization readiness. It must not edit files, implement fixes, or finalize the task.
---

# Adversarial Reviewer

This skill performs an explicit, read-only adversarial review of active task work.
It checks whether the work is ready for Finalization, but it does not perform Finalization or make any file changes.

## Independence

This review MUST be performed by an **independent agent with a fresh context** where the environment supports it — dispatched as a sub-agent, not run inline in the working conversation — so the work is judged by a reviewer that did not write it.
Prefer a **different model** from the one that produced the work, where the tool allows, for genuine independence.

If no sub-agent or fresh-context capability is available, the main agent must not pretend the review was independent and must not silently skip it.
Notify the user that independent review is unavailable and offer an explicitly marked inline adversarial review as the fallback.
Run that inline fallback only if the user accepts, and record the limitation in the review report.

Independence also depends on what the dispatch prompt contains.
A compliant dispatch hands over pointers to the artifacts — the brief, the progress file, the task delta, relevant General/Situational — and nothing else.
If the dispatch prompt instead included the implementing agent's own summary, conclusions, or argument for why the work is correct, note that as a Methodology Feedback Observation: the review may have been anchored by the author's framing rather than independent of it.

## Mode Guard

Use this skill only when:

- the user explicitly asks for adversarial review, pre-finalization review, or review before Finalization; or
- the brief's Review field is `required`.

Do not run this skill automatically during ordinary Finalization.
Finalization must not be blocked merely because adversarial review was not run, unless the task brief or user explicitly required it.

## Read-Only Rules

The skill is read-only.

It must not:

- edit files;
- implement fixes;
- finalize the task;
- update `../../../ai-context/operational/baseline.md`;
- create archive files.

## Review Target

Review:

- `../../../ai-context/operational/task-brief.md`;
- `../../../ai-context/operational/task-progress.md`;
- the task delta: the commits in `base..HEAD` (where `base` is the Base Commit recorded in `../../../ai-context/operational/task-brief.md`) plus the task-scoped staged, unstaged, and untracked working-tree changes;
- `../../../ai-context/operational/baseline.md` as the last finalized orientation/context-router brief, not as evidence ownership for implementation details.

## Required Context To Read

Read:

- `../../../AGENTS.md`;
- `../../../ai-context/README.md`;
- `../../../ai-context/operational/README.md`;
- `../../../ai-context/operational/baseline.md`;
- `../../../ai-context/operational/task-brief.md`;
- `../../../ai-context/operational/task-progress.md`;
- `../../../ai-context/operational/validation-commands.md` — the validation moments and the project's bindings, to judge whether the recorded per-label evidence covers what the task required;
- `../../../ai-context/operational/baseline-charter.md` — **when the task delta changes `baseline.md`**; it holds the size-budget numbers and the exact-count rule the baseline checks below enforce;
- `../../../ai-context/frontmatter.md` — **when the task delta adds or changes durable General/Situational docs**; the frontmatter convention behind any frontmatter observation;
- relevant General referenced by the task;
- relevant Situational referenced by the task;
- committed and uncommitted changed files in the task delta (see Review Range).

Do not read `../../../ai-context/archive/` by default.

## Review Range

Do not limit review to `git diff` or `git status` output.

The range is the task delta: the commits in `base..HEAD` plus the task-scoped working-tree changes.
Read `base` from the Base Commit recorded in `../../../ai-context/operational/task-brief.md`.
If the recorded Base Commit is `(root)` (the repository had no commits at Definition), treat the entire history plus the task-scoped working-tree changes as the delta.
If the brief records no Base Commit, stop and report a task-state blocker: the review boundary is undefined, and the user must supply the intended base commit or abandon/redefine the task.
Do not infer a fallback boundary from `../../../ai-context/archive/index.md` or any other file.

## Recheck Mode

A re-run after the author has addressed earlier findings is a **recheck**, not a fresh pass.
Read the prior findings from `../../../ai-context/operational/task-progress.md`, where the invoker records each review's verdict and findings at the currency floor that follows a review (see `../../../ai-context/task-lifecycle.md`, Review Gate) — do not rely on chat context alone to know what was previously flagged.
Given the prior findings (blockers and non-blocking) plus the current worktree, report per finding whether it is **resolved** or **still open**, and flag any new issue the fixes introduced.
A `required` review is satisfied only when its latest pass — initial review or recheck — reports no outstanding blockers on the current state.

## Review Responsibilities

- Check whether the work implements the accepted task rather than adjacent work.
- Flag skipped acceptance criteria.
- Flag unsupported claims in `../../../ai-context/operational/task-progress.md`.
- Flag source-of-truth violations (conclusions that contradict the project's evidence hierarchy).
- Flag unsafe or out-of-boundary operations (writes to systems declared read-only, destructive or outward-facing actions outside scope).
- Flag behavior-equivalence risks where the task claims output/behavior parity.
- Flag schema, provenance, and reproducibility risks.
- Assess validation sufficiency.
- Flag planned baseline misuse, including proposed baseline updates that carry detailed durable knowledge, field-level mappings, source evidence, command output, implementation chronology, task history, or implementation-significant claims without owner General/Situational promotion.
- Flag finalization plans that would update `../../../ai-context/operational/baseline.md` before required General/Situational owners are promoted, or that would leave baseline over the Operational size budgets.
- Inspect untracked files and classify whether they appear task-scoped, local-only/generated, or unexplained.
- Distinguish blockers from non-blocking concerns.
- Separate **process-hygiene / methodology-feedback** observations (Cairn bookkeeping issues, unclear framework documentation, wrong or missing frontmatter, unrecorded progress/knowledge-promotion, a skipped phase step, mislabeling) from code/task-correctness findings, and report them distinctly (see Methodology Feedback Observations).
  Do not judge whether such an issue is recurring, systemic, a documentation fix, or an automation feature.

## Review Rules

- If there are no blockers, say so explicitly.
- Do not nitpick style.
- Do not require final documentation cleanup to be complete before review.
- Do not block merely because the finalization moments — the project's bound `normalize-code`, `verify`, and `normalize-docs` lists — have not all run during ordinary Execution or pre-finalization review; not-yet-run gates are the expected mid-task state and need no report.
  They block only when the task brief explicitly required them earlier, there is evidence of a current failure, or — the `verify` list specifically — the task claims finalization readiness or completion.
- Do not prompt the main agent to run the finalization moments merely before ordinary staging or a mid-task commit, or as an "avoid surprises later" step during Execution.
- Block finalization readiness when the `verify` list's per-label evidence in `../../../ai-context/operational/task-progress.md` is missing, stale after material implementation or generated-artifact changes, or failing (a red label) without documented pre-existing unrelated failure evidence.
  The `verify` list is the only evidence due at a readiness claim: `normalize-code` runs at Finalization entry and `normalize-docs` after promotion, so their absence is expected, not a blocker.
  Do not require the `normalize-code` or `verify` moments to rerun merely because documentation promotion, archive creation, or Operational cleanup remains pending; require the final diff-hygiene check when it applies.
- Do not block merely because `../../../ai-context/operational/baseline.md` has not been updated; that belongs to Finalization.
- When finalization readiness is claimed, `../../../ai-context/operational/task-knowledge-promotion.md` at its untouched placeholder is a blocker: it must hold either the knowledge-promotion package or the explicit declaration "No durable knowledge to promote."
- During ordinary Execution review, a placeholder knowledge-promotion package is not a blocker merely because no final package exists yet.
  If the task delta contains durable-looking knowledge (a discovery, decision, or standing risk) with no corresponding raw candidate or Changes entry in `../../../ai-context/operational/task-knowledge-promotion.md`, flag the missing capture as a Methodology Feedback Observation and, when it risks omission from Finalization, as a Non-Blocking Concern.
  Raw candidate lines still awaiting packaging are expected mid-task, not a finding.
- Do block planned Finalization when the only durable home for detailed knowledge is `../../../ai-context/operational/baseline.md`, or when a proposed baseline delta violates the Baseline Charter in `../../../ai-context/operational/baseline-charter.md`.
- Do not block merely because a legitimate task-created file is currently untracked before Finalization.
  Treat it as a finalization action: Finalization must add and commit it before reporting readiness.
- Block on untracked files only when they are unexplained, or appear required for the task but are at risk of being omitted.
- If review was not requested and the task brief does not explicitly require it, do not run this skill.

## Report Shape

Emit exactly this, in order, as your final step: fill each finding once, by severity, tagged with its dimension; omit every section marked *optional* when it has nothing.
Report only what something acts on — a blocker the author must fix, a concern they may fix, an observation the log will collect.
Do not report what you checked and found clean: the verdict covers that, and nothing downstream consumes a "looked, was fine" line.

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
The **invoker** (the main agent that dispatched this review) then (a) surfaces them to the user so they are not lost in the review noise, and (b) appends each to `../../../ai-context/methodology-feedback.log.md`, using the entry format in `../../../ai-context/task-lifecycle.md` (Methodology Feedback).
Do not judge whether an observation is recurring, systemic, a documentation fix, or an automation feature — that is decided later, by the user reviewing the log.
