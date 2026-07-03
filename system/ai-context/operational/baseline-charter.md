# Baseline Charter

The content rules and hard size budgets for `baseline.md`.
**Load this when creating or updating `baseline.md`** — during Finalization (the baseline-update step) or a direct between-task baseline edit.
Ordinary work that only reads `baseline.md` for orientation does not need it: `baseline.md` itself is always loaded as the orientation/context router; this file governs what may be written into it.

`baseline.md` is a compact last-finalized operational state brief and context router.
It orients an agent to the current project phase, implemented capability boundaries, standing operational constraints, durable risks, and the General/Situational files that own the detail.

Durable knowledge does not belong to `baseline.md`.
Broadly-applicable knowledge — rules, boundaries, terminology — belongs in General.
Slice-specific knowledge belongs in Situational: a one-off requirement or rule, detailed evidence, source analysis, mappings, sample artifacts, command output, verbose rationale.
Archive holds completed task records and is not ordinary current context.

`baseline.md` may summarize only the operational consequence of durable knowledge that already exists in, or is promoted together with, its owner General/Situational location.
A baseline statement that affects implementation, source-of-truth interpretation, schema shape, or validation scope must point to the owning General or Situational file before agents act on the detail.

Admission test: a proposed baseline entry is allowed only if all of these are true: it changes what a future agent must know at startup; it can be stated as a compact current-state consequence; the detailed evidence or rule has an owner General/Situational file when non-trivial; it replaces or consolidates an existing entry where possible; and removing the detail from baseline would not make future agents depend on archive or task-progress files for ordinary work.

Content routing:

| Content type | Owner |
|---|---|
| Current phase, active implementation boundary, and immediate operational objective | `baseline.md`, compact summary only |
| Broad, cross-task knowledge of any kind — rules, boundaries, evidence hierarchy, terminology, invariants | General |
| Slice-specific knowledge of any kind — a one-off requirement or rule, detailed evidence, mappings, sample artifacts, verbose rationale | Situational |
| Accepted task scope and acceptance criteria | `task-brief.md` |
| In-flight execution state, temporary risks, validation attempts, and task-local discoveries | `task-progress.md` |
| Candidates | `candidates.md` |
| Completed task chronology and forensic record | `../archive/` |
| Proposed prompt text for a human or another agent | Chat response only, not `baseline.md` or task Markdown |

Two hard baseline budgets are always-binding, exact-count invariants on the file, enforced at every change to it — a task Finalization or a direct between-task edit alike:
total `baseline.md` length MUST be no more than 30,000 characters, and the `Current Capability Map` section MUST be no more than 12,000 characters.
The rest of the allocation is soft guidance — design targets kept in balance by inspection, not separately counted: aim for `Current Phase` and `Current Primary Objective` together under ~8,000 characters, the standing summary sections (`Standing Constraints`, `Standing Risks`, `Open Items`) together under ~8,000, and all other sections together under ~2,000.
The whole-file total is the backstop: if it holds, no soft section has bloated unnoticed.

The two hard budgets MUST be verified by an exact count, never estimation: run a character-counting command (for example `wc -c`) against the whole file and against the `Current Capability Map` section content before treating them as satisfied.
An inspected or inferred count is not a valid check of a hard invariant — this is exactly the kind of measurement an agent gets wrong silently.
The soft targets are not exact-counted per section; the whole-file total already catches real bloat.

A change that would add to or leave `baseline.md` over a hard budget — the total or the Capability Map, whether at Finalization or a direct between-task edit — is blocked until the baseline delta is consolidated back under budget.
An already over-budget baseline is not permission to add more detail; the next baseline-changing change must replace, consolidate, or move detail to General/Situational before the baseline update is accepted.

## Current Capability Map

The "Current Capability Map" section in `baseline.md` describes current capability boundaries only: what major surfaces exist, what they accept or produce at a summary level, which major areas are still excluded, and which General/Situational owner contains non-trivial detail.

The Current Capability Map must not contain implementation chronology, task history, before/after narratives, field-level details, source evidence, command output, validation transcripts, bug-fix stories, or archive-style rationale.
Move those details to Situational, General, `task-progress.md`, or archive according to the content routing table.

Every non-trivial capability-map entry must include or sit near an owner General/Situational pointer for the detailed evidence, rules, or mappings behind the summary.
If no owner exists yet, create or promote the owner first; do not use baseline as the only durable home.

Organize Current Capability Map entries by domain or module area, not by task sequence.
When a task extends, replaces, or supersedes an existing capability, update or replace the existing entry in place rather than appending a parallel narrative.

Before removing or consolidating rationale, implementation decisions, or specific findings from this section, verify the substance is already present in General or Situational.
Promote the durable substance first, then remove the detail from baseline.

The Current Capability Map budget in the Baseline Charter is blocking.
If adding a new capability entry would exceed the budget, consolidation and General/Situational promotion are required before the new baseline entry is written.
