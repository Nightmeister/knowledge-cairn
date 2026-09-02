# Task Plans Extension

Add a detailed, resumable execution route beside every accepted Cairn Task Brief so a receiving executor can implement one externally recorded step at a time without relying on the planner's model or chat context.

The extension keeps three authorities separate:

- `ai-context/operational/task-brief.md` is the stable task contract and the acceptance source;
- the extension-owned `ai-context/operational/extensions/task-plans/task-plan.md` is the current derived route through that contract;
- `ai-context/operational/task-progress.md` is the record of completed steps, deviations, evidence, and blockers.

The plan never widens Scope, weakens a Rule or Constraint, or substitutes its own completion state for Acceptance Criteria and validation.
Its Brief Hash makes contract changes mechanically stale the route, and its Revision plus the progress record makes partial replanning visible across sessions.
Once Task Progress is instantiated, the executor treats both the Task Brief and Task Plan as read-only.
A contract change or replanning trigger stops Execution until the user explicitly assigns task-state maintenance to a separate planning invocation or agent.
Planner and executor may use the same model or different models; authority comes only from the active lifecycle role.

Path references in this file resolve against the target project root.
A path prefixed with `<cairn>/` instead resolves against the Cairn clone root.

## Installed Surface

The extension installs these owned files:

- `ai-context/methodology/extensions/task-plans/planning.md`;
- `ai-context/methodology/extensions/task-plans/placeholders/task-plan.md`;
- `ai-context/methodology/extensions/task-plans/templates/task-plan.template.md`;
- `ai-context/operational/extensions/task-plans/task-plan.md`.

It also makes the additive core edits in the Seam List below.
Fresh core under `<cairn>/system/` contains none of those edits and remains unaware of Task Plans.

## Install Procedure

Before Install, read `<cairn>/extensions/README.md`, Installing and Uninstalling; it governs the semantic seam walk.

Before walking the seams:

- confirm the target is an installed Cairn repository;
- require `ai-context/operational/task-brief.md`, `ai-context/operational/task-progress.md`, and `ai-context/operational/task-digest.md` to be at their placeholders;
- require the target Task Plan path to be absent or to byte-match the packaged placeholder;
- require `git status --short` to be clean;
- read `ai-context/methodology/authoring.md` and `<cairn>/docs/documentation-writing-rules.md` before changing instruction prose.

An active task blocks installation because the extension changes Definition, cross-session task state, amendment handling, Execution, Finalization, and Abandonment while that task is in flight.

Walk the Seam List in order.
Classify every seam as already present, absent with a clear anchor, or diverged before writing any seam.
If every seam is present or cleanly applicable, apply the whole set additively and preserve surrounding project edits.
If any seam requires a decision, hold the whole changeset and ask the named focused question before applying anything.

After applying:

- run every seam's detect;
- confirm every installed path named by the router and lifecycle resolves;
- confirm the live Task Plan byte-matches the installed placeholder;
- confirm the core task files remain at their placeholders;
- stage only the extension files and woven edits;
- run `git diff --cached --check`;
- report every applied, skipped, reconciled, or deferred seam;
- ask the user to commit the staged install as one reviewable commit before defining a task.

The installation commit must precede a task's Base Commit so that Finalization and Abandonment can recover the plan placeholder from that Base Commit.
A completed re-run changes nothing and asks for no commit.

## Upgrade and Repair

Repair is the Install Procedure re-run against the same extension source.
Before Upgrade, read `<cairn>/onboarding.md`, Upgrade, Extensions.
Upgrade is the same seam walk against a newer source, composed with that core rule.

Run Repair or Upgrade only between tasks with a clean worktree.
Classify extension-owned files as follows:

- planning methodology, template, and placeholder are framework-owned and semantically reconcile against the newer extension source;
- the live Task Plan at its shipped placeholder is framework-owned placeholder text and refreshes to the newer placeholder;
- a populated live Task Plan is project-owned active state and blocks Repair or Upgrade until the task finalizes or is explicitly abandoned.

When a newer version changes the plan or Plan Execution shape, stop and present the field mapping before migrating any populated state found despite the between-task gate.
Never replace a populated Task Plan with a template or placeholder.

After reconciliation, run every detect and the same staged diff check as Install.

## Uninstall Procedure

Uninstall runs the Seam List in reverse and then sweeps for every detect signature.

Before walking it:

- require the three core task files to be at their placeholders;
- require the live Task Plan to byte-match the installed placeholder;
- require `git status --short` to be clean.

A populated Task Plan blocks uninstall.
The user must first finalize or explicitly abandon the active task; uninstall never decides the disposition of its unexecuted route or recorded implementation state.

When the task files are at their placeholders:

- remove the extension-owned runtime files and directories;
- reverse every woven seam using its heal rule;
- sweep core for `task-plans`, `task-plan.md`, `## Plan Execution`, and `Brief Hash`;
- heal shared sentences rather than deleting project-owned surrounding prose;
- stage only the uninstall changes and run `git diff --cached --check`;
- report every removed seam and any residue not removed without confirmation;
- ask the user to commit the staged uninstall as one reviewable commit.

Task Archive summaries produced while the extension was installed remain true historical records.
Do not rewrite them or remove their plan-execution evidence during uninstall.

## Seam List

### Seam 1 — Runtime Files

- **intent:** install the extension-owned planning procedure, exact placeholder, plan template, and live Operational file without making them core payload files.
- **anchor:** the absent target directories `ai-context/methodology/extensions/task-plans/` and `ai-context/operational/extensions/task-plans/`.
- **canonical:** pristine core has no target counterpart; files under `<cairn>/extensions/task-plans/system/` mirror beneath the target root after stripping the `system/` prefix.
- **detect:** every packaged methodology and Operational file has one target mirror, and the live Task Plan byte-matches the canonical placeholder.
- **reconcile:** copy an absent target; semantically reconcile differing methodology or template text; refresh a differing live placeholder only when it carries no active task.
- **stop-and-ask:** a target path is occupied by unrelated content, the live file differs from the canonical placeholder, or a framework-owned difference contradicts the package.
- **heal:** remove framework-owned methodology, placeholder, template, and live placeholder files; remove directories only when the removals leave them empty.

### Seam 2 — Operational Overview

- **intent:** make the human Operational overview truthful about the installed Task Plan state.
- **anchor:** the opening description in `ai-context/operational/README.md`.
- **canonical:** `The live working state — the active task's brief, progress, and pending digest; the standing candidate list; and the validation commands.`
- **detect:** the description names the execution plan under `extensions/task-plans/`.
- **reconcile:** extend an equivalent description with the Task Plan state and preserve locally added Operational roles.
- **stop-and-ask:** the file no longer describes Operational state, or its opening assigns execution planning to another owner.
- **heal:** remove the Task Plan clause and path while preserving every other Operational role; restore the canonical sentence when no other local role remains.

Apply this meaning:

```md
The live working state — the active task's brief, its execution plan under `extensions/task-plans/`, progress, and pending digest; the standing candidate list; and the validation commands.
```

### Seam 3 — Operational Manifest

- **intent:** manifest the extension's fixed live plan so Operational inspection, documentation reconciliation, and uninstall can find it.
- **anchor:** the resident-file table in `ai-context/operational/index.md`, after the `task-brief.md` row.
- **canonical:** `| \`task-brief.md\` | the accepted task definition, or a placeholder when no bounded task is active |`
- **detect:** the table has exactly one row for `extensions/task-plans/task-plan.md` naming the derived execution route and placeholder state.
- **reconcile:** add the row to an equivalent resident-file table and preserve local rows and ordering conventions.
- **stop-and-ask:** the path is already manifested with a conflicting purpose, or Operational is no longer a fixed manifest.
- **heal:** remove only the `extensions/task-plans/task-plan.md` row.

Apply this row:

```md
| `extensions/task-plans/task-plan.md` | the installed Task Plans extension's current derived execution route, or its fixed placeholder when no task is active |
```

### Seam 4 — Knowledge Model

- **intent:** classify the Task Plan as Operational coordination rather than contract, durable knowledge, or Archive evidence.
- **anchor:** the Operational subsection of `ai-context/methodology/startup/knowledge-model.md`, after its inventory paragraph.
- **canonical:** `Always load the Operational files the task needs; \`../../operational/index.md\` manifests them, and lifecycle policy is in \`../task-lifecycle.md\`.`
- **detect:** the subsection names `../../operational/extensions/task-plans/task-plan.md` and delegates its policy to `../extensions/task-plans/planning.md`.
- **reconcile:** append the extension sentence to an equivalent Operational description and preserve other installed extension descriptions.
- **stop-and-ask:** the target classifies the route as the task contract or durable doctrine, or another installed mechanism owns the same plan path.
- **heal:** remove only the extension sentence and leave the core Operational description natural.

Apply this sentence:

```md
When the Task Plans extension is installed, `../../operational/extensions/task-plans/task-plan.md` carries the active task's derived execution route; `../extensions/task-plans/planning.md` owns when it is created, checked, revised, and reset.
```

### Seam 5 — Methodology Index

- **intent:** expose the installed planning procedure to a human or maintainer browsing methodology files.
- **anchor:** the file table in `ai-context/methodology/index.md`, after the `task-lifecycle.md` row.
- **canonical:** `| \`task-lifecycle.md\` | the four-phase task lifecycle and its chat gates |`
- **detect:** the table has exactly one row for `extensions/task-plans/planning.md`.
- **reconcile:** add the row beside the lifecycle entry in an equivalent file inventory and preserve other extension rows.
- **stop-and-ask:** the methodology index is no longer a file inventory, or the path is already assigned a conflicting purpose.
- **heal:** remove only the Task Plans row.

Apply this row:

```md
| `extensions/task-plans/planning.md` | the installed Task Plans extension's plan state, Definition, executor boundary, stepwise Execution, and planning-handoff procedure |
```

### Seam 6 — Router Loads

- **intent:** load the Task Plan as active cross-session state and load its procedure in task frames without placing planning rules in the router.
- **anchor:** `AGENTS.md`, Required Startup Context and frame routing.
- **canonical:** the startup list reads the brief before `ai-context/operational/task-progress.md`, and active-task routing loads `ai-context/methodology/task-lifecycle.md`.
- **detect:** startup names `ai-context/operational/extensions/task-plans/task-plan.md` exactly once between brief and progress, and active-task routing loads `ai-context/methodology/extensions/task-plans/planning.md` for active tasks and Definition.
- **reconcile:** insert equivalent mechanically gated load lines beside the brief, progress, and active-task routes; keep all plan mechanics in the extension procedure.
- **stop-and-ask:** Required Startup Context no longer reads fixed Operational task state, or active task and Definition no longer share a route.
- **heal:** remove the Task Plan startup bullet, then remove the planning-procedure load from the active-task route while preserving core lifecycle routing and other extensions.

Add this startup bullet after the Task Brief bullet:

```md
- `ai-context/operational/extensions/task-plans/task-plan.md` — the installed Task Plans extension's current execution route, or its placeholder.
```

Extend active-task routing with this load:

```md
- an active task — or `define` opening one — → also load `ai-context/methodology/task-lifecycle.md` and `ai-context/methodology/extensions/task-plans/planning.md`; the lifecycle owns the task contract and gates, and the extension owns plan creation, currency, and stepwise execution;
```

### Seam 7 — Definition State and Handoff

- **intent:** require a clean plan placeholder before Definition, create the plan from the completed brief, and stage both artifacts as one handoff while leaving Task Progress untouched.
- **anchor:** Definition in `ai-context/methodology/task-lifecycle.md`: the No Active Task precondition, the drafting block after the brief's section rules, and the staged-brief handoff.
- **canonical:** No Active Task checks `../operational/task-brief.md` and `../operational/task-progress.md`; Definition leaves Task Progress at its placeholder; Definition stages the written brief; its response names the staged brief as the contract.
- **detect:** Definition checks the extension plan placeholder, follows `extensions/task-plans/planning.md`, Creating the Definition Plan before staging, stages brief and plan together, and distinguishes contract from derived route in the response.
- **reconcile:** add the plan state to equivalent preconditions and handoff wording; preserve locally added Definition artifacts and review steps.
- **stop-and-ask:** Definition no longer has a clean pre-draft state gate, another extension owns a conflicting execution-plan artifact, or task acceptance no longer precedes staging.
- **heal:** remove the plan placeholder check, planning handoff, and plan staging references; restore brief-only wording without touching other Definition additions.

Apply these meanings:

```md
- **No active task.** Check `../operational/task-brief.md`, `../operational/task-progress.md`, and `../operational/extensions/task-plans/task-plan.md`.
```

```md
After the brief's spine and any earned optional sections are complete, follow `extensions/task-plans/planning.md`, Creating the Definition Plan.
Present the brief as the contract and the plan as its derived route, and reconcile corrections in that order.
```

Replace the staged-brief bullet with:

```md
- Stage the written brief and `../operational/extensions/task-plans/task-plan.md` together — the staged pair is the expected Definition handoff.
```

Replace the Definition response bullet with:

```md
- Name the staged brief as the contract and the staged `../operational/extensions/task-plans/task-plan.md` as its derived execution route, so the user can open both before Execution starts.
```

### Seam 8 — Execution State, Authority, and Progress Ownership

- **intent:** make brief, plan, and progress the complete resumable task state, make plan currency a work-product-change gate, and prevent the current-step executor from editing the contract or route.
- **anchor:** Execution startup and Progress Log in `ai-context/methodology/task-lifecycle.md`.
- **canonical:** Execution startup branches on the Task Progress placeholder, and Progress Log says the Task Brief and Task Progress are the complete cross-session task state.
- **detect:** Execution startup follows `extensions/task-plans/planning.md`, Starting and Resuming Execution before work-product changes, its Authority Boundary makes brief and plan read-only to the executor, and Progress Log assigns future route to plan and actual execution to progress.
- **reconcile:** insert the check before ordinary Execution begins and extend the complete-state sentence without moving core progress duties or planner authority into Execution.
- **stop-and-ask:** Execution no longer has a startup boundary, another mechanism lets an executor edit active brief or plan state, another mechanism selects implementation steps from conflicting state, or Progress Log no longer owns executed work and discoveries.
- **heal:** remove the startup handoff and plan clause, restoring the brief-plus-progress complete-state sentence.

Apply these paragraphs:

```md
Before the first work-product change in a new or resumed Execution session, follow `extensions/task-plans/planning.md`, Starting and Resuming Execution.
Its state checks select the current plan step and instantiate the extension's Plan Execution progress state on first pickup.
```

```md
`../operational/task-brief.md`, `../operational/extensions/task-plans/task-plan.md`, and `../operational/task-progress.md` are the complete cross-session task state: the brief holds the current contract, the plan holds the derived execution route, and the progress log holds what Execution has done, learned, changed about that route, and left open.
```

### Seam 9 — Task Progress Template

- **intent:** externalize the active plan Revision, current step, completed boundaries, replans, and blockers in the existing record of actual Execution.
- **anchor:** `ai-context/methodology/templates/task-progress.template.md`, after Work Performed and before Adjustments.
- **canonical:** the Work Performed section is followed immediately by Adjustments.
- **detect:** the template contains exactly one `## Plan Execution` section with Active Revision, Current Step, Completed Steps, Plan Changes, and Blockers.
- **reconcile:** insert the section at the equivalent boundary and preserve other extension-owned progress sections.
- **stop-and-ask:** another section already owns plan Revision or current-step state with incompatible semantics, or the template no longer distinguishes append-only evidence from current blockers.
- **heal:** remove the whole Plan Execution section and restore Work Performed followed by Adjustments.

Apply this section:

```md
## Plan Execution

- Active Revision: `<positive integer>`
- Current Step: `<step id | complete | blocked>`

### Completed Steps

- `<step id>` — <observable postcondition and verification evidence>

### Plan Changes

- `revision <old> → <new>` — <trigger evidence; retained, replaced, added, and removed future step ids; new current step or blocker>

### Blockers

- [unresolved current-step blockers and their concrete evidence]
```

### Seam 10 — Operational Git Hygiene and Amendments

- **intent:** classify the plan as task-scoped bookkeeping, keep active contract and route maintenance outside the executor role, and force route reconciliation after every material contract amendment.
- **anchor:** Git Hygiene's lifecycle-owned Operational task-file list and the opening and closing boundaries of Amending an Active Task in `ai-context/methodology/task-lifecycle.md`.
- **canonical:** Git Hygiene names the core task files as task-scoped by construction; amendment updates the brief and progress while preserving Base Commit.
- **detect:** the task-file classification includes the extension plan, the amendment opening redirects an executor to an explicit planning handoff, and an authorized amendment recomputes its Brief Hash and follows `extensions/task-plans/planning.md`, Planning Handoff and Replanning before work resumes.
- **reconcile:** extend equivalent task-file and amendment rules while preserving other Operational extensions, the executor boundary, and core Base Commit behavior.
- **stop-and-ask:** plan edits are classified as work-product delta, another mechanism lets the current-step executor amend the brief or plan, another mechanism permits implementation against a stale contract, or amendment changes the Base Commit.
- **heal:** remove the plan from the task-scoped file list and remove only the planning-handoff guard and post-amendment reconciliation instruction.

Apply this classification:

```md
The Task Plans extension's `../operational/extensions/task-plans/task-plan.md` and the Plan Execution section of Task Progress are task-scoped Operational bookkeeping by construction, never work-product change or durable knowledge.
```

Insert this guard at the start of Amending an Active Task, before the core amendment procedure:

```md
When Task Progress is populated, an executor encountering a requested material change follows `extensions/task-plans/planning.md`, Authority Boundary: record the request and its consequence, stop affected work-product changes, and request a separate planning invocation explicitly assigned by the user.
The change request itself does not start that handoff and never lets the executor promote itself into the planner role.
The amendment procedure below continues only while that planning handoff is active.
```

Apply this amendment rule after the brief is reconciled inside the planning handoff:

```md
After a user-authorized material brief amendment, recompute its Brief Hash and follow `extensions/task-plans/planning.md`, Planning Handoff and Replanning before handing the task back to Execution; Task Progress records both the contract amendment and the resulting plan Revision.
```

### Seam 11 — Finalization Inspection, Archive, and Reset

- **intent:** inspect plan integrity, preserve the meaningful execution-route outcome without archiving the plan body, and restore the exact plan placeholder at task close.
- **anchor:** `ai-context/methodology/finalization.md`, steps 2, 4, and 7.
- **canonical:** step 2 inspects brief and progress as complete state; step 4 preserves the brief contract in the task Archive; step 7 resets brief, progress, and digest from Base Commit and says that commit holds all three placeholders.
- **detect:** Finalization reads the Task Plan, records its final Revision and execution disposition without treating it as contract, resets its path from Base Commit with the core task files, and says that commit holds all four placeholders.
- **reconcile:** extend equivalent inspection, Archive, and reset steps; preserve other extension records and never copy the full plan into Archive.
- **stop-and-ask:** the Base Commit lacks the installed plan placeholder, Archive creation treats the plan as accepted contract, or another extension owns the same reset path.
- **heal:** remove the plan inspection and plan-summary requirement, remove the plan reset target, and restore the Base Commit explanation to the core three placeholders while preserving historical Archive text and every other target.

Replace step 2's task-state inspection and complete-state sentences with this meaning, then add the procedure handoff:

```md
Inspect `../operational/task-brief.md`, `../operational/extensions/task-plans/task-plan.md`, `../operational/task-progress.md`, changed project files, and any General or Situational files affected by the task.
Treat the brief, plan, and progress together as complete cross-session state while keeping the brief alone as the task contract.
Follow `extensions/task-plans/planning.md`, Finalization and Abandonment for the plan-integrity and record boundary.
```

Add this requirement to step 4's Archive summary:

```md
For an installed Task Plan, the Archive summary also records its final Revision, completed step identifiers, each deviation that changed a step's Act, Complete When, dependencies, or Revision, and every unfinished step's candidate or other disposition; it never copies the plan body or promotes it to contract.
```

Replace step 7's reset paragraph with:

```md
Reset `../operational/task-brief.md`, `../operational/extensions/task-plans/task-plan.md`, `../operational/task-progress.md`, and `../operational/task-digest.md` to the placeholder bytes at the brief's Base Commit.
Reset means the shipped placeholder bytes exactly, recovered rather than retyped — the brief's Base Commit is by construction a commit holding all four at their placeholders, so `git show <base-commit>:<path>` is the source; a paraphrased placeholder breaks every later placeholder-equality read.
```

### Seam 12 — Abandonment

- **intent:** include the unexecuted route in the user's abandonment loss and clear it through the same recoverable boundary as other task state.
- **anchor:** Abandonment in `ai-context/methodology/task-lifecycle.md`, its reversal proposal and placeholder-reset action.
- **canonical:** Abandonment names what task changes will be lost, then resets brief, progress, and digest from Base Commit on the user's go.
- **detect:** the loss summary names the populated Task Plan and the reset list contains `../operational/extensions/task-plans/task-plan.md`.
- **reconcile:** extend equivalent loss and reset instructions while preserving safety-rail and candidate behavior.
- **stop-and-ask:** abandonment no longer has an explicit user go, the Base Commit cannot recover the plan placeholder, or another mechanism retains the active plan after task reset.
- **heal:** remove the plan-loss clause and reset target, restoring the core reset list without touching other extension state.

Insert this sentence immediately after Abandonment's paragraph that determines the task changes and proposes the reversal, before the safety-rail exclusion and the user's go:

```md
When the installed Task Plan is populated, include its unexecuted route and any plan change absent from Task Progress in the stated abandonment loss.
```

Extend the reset action under the user's go with this meaning:

```md
- reset `../operational/task-brief.md`, `../operational/extensions/task-plans/task-plan.md`, `../operational/task-progress.md`, and `../operational/task-digest.md` to their placeholders.
```
