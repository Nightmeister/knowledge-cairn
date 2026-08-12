# Initiatives Extension

Coordinate several independently finalized Cairn tasks toward one larger result without turning that result into a single long-running task.

An **Initiative** owns cross-task intent and current coordination state.
Each linked task keeps its own brief, Base Commit, delta, validation, digest, Finalization, commit, and Archive record.
Durable knowledge still promotes at every task boundary; the Initiative never becomes a delayed digest or a second backlog.
Closing creates a separate Initiative Archive record that explains how the finalized tasks formed the larger result.

This extension supports one active Initiative at a time.

Path references in this file resolve against the target project root.
A path prefixed with `<cairn>/` instead resolves against the Cairn clone root.

## Installed Surface

The extension installs these owned files:

- `ai-context/methodology/extensions/initiatives/lifecycle.md`;
- `ai-context/methodology/extensions/initiatives/placeholders/initiative-brief.md`;
- `ai-context/methodology/extensions/initiatives/placeholders/initiative-progress.md`;
- `ai-context/methodology/extensions/initiatives/templates/initiative-brief.template.md`;
- `ai-context/methodology/extensions/initiatives/templates/initiative-progress.template.md`;
- `ai-context/methodology/extensions/initiatives/templates/initiative-archive.template.md`;
- `ai-context/operational/extensions/initiatives/initiative-brief.md`;
- `ai-context/operational/extensions/initiatives/initiative-progress.md`;
- `ai-context/archive/extensions/initiatives/README.md`;
- `ai-context/archive/extensions/initiatives/index.md`;
- `.claude/commands/cairn/initiative.md` when the target uses Claude Code.

It also makes the additive core edits in the Seam List below.
Fresh core under `<cairn>/system/` contains none of those edits and remains unaware of the extension.

## Handles

- `initiative define <slug>` — open an Initiative after reviewing its contract;
- `initiative amend` — change its Outcomes or boundaries between tasks;
- `initiative status` — report recorded Outcome state, risks, gaps, and related candidates without writing;
- `initiative close` — define the ordinary Cairn closing task after every Outcome is evidenced or explicitly cancelled;
- `initiative abandon` — propose discarding the live Initiative state while leaving completed task records and promoted knowledge intact.

Claude Code users receive `/cairn:initiative` with `define`, `amend`, `status`, `close`, and `abandon` arguments.

## Install Procedure

Install is a semantic seam walk governed by `<cairn>/extensions/README.md`.

Before walking the seams:

- confirm the target is an installed Cairn repository;
- require `ai-context/operational/task-brief.md` and `ai-context/operational/task-progress.md` to be at their placeholders;
- require `git status --short` to be clean;
- read `ai-context/methodology/authoring.md` and `<cairn>/docs/documentation-writing-rules.md` before changing instruction prose.

An active task blocks installation because the extension changes task Definition, Required Context, Review, and Finalization while that task is in flight.

Walk the Seam List in order.
Classify every seam as already present, absent with a clear anchor, or diverged before writing any seam.
If every seam is present or cleanly applicable, apply the whole set additively and preserve surrounding project edits.
If any seam requires a decision, hold the whole changeset and ask the named focused question before applying anything.

After applying:

- run every seam's detect;
- confirm every installed path named by the router and adapter resolves;
- stage only the extension files and woven edits;
- run `git diff --cached --check`;
- report every applied, skipped, reconciled, or deferred seam;
- ask the user to commit the staged install as one reviewable commit.

A completed re-run changes nothing and asks for no commit.

## Upgrade and Repair

Repair is the Install Procedure re-run against the same extension source.
Upgrade is the same seam walk against a newer source, composed with core Upgrade's Extensions rule in `<cairn>/onboarding.md`.

Classify extension-owned files as follows:

- lifecycle documentation and templates are framework-owned and semantically reconcile against the newer extension source;
- an Initiative state file at its shipped placeholder is framework-owned placeholder text and refreshes to the newer placeholder;
- a populated Initiative state file is project-owned active state and survives unchanged unless the newer lifecycle requires a migration;
- the Initiative Archive README and an empty ledger are framework-owned; a populated ledger and every Initiative Archive record are project-owned history that survives unchanged;
- the Claude adapter is installer-owned while it matches a shipped extension version, and project-owned when the user edited it.

When a newer lifecycle changes the active-state shape, stop and present the field mapping before migrating a populated Initiative.
Never replace populated Initiative state with a template or placeholder.

After reconciliation, run every detect and the same staged diff check as Install.

## Uninstall Procedure

Uninstall runs the Seam List in reverse and then sweeps for every detect signature.

Before walking it:

- require no active task;
- require a clean worktree;
- inspect both Initiative state files.

When either Initiative state file is populated, stop.
The user must first run `initiative close` or explicitly complete `initiative abandon`; uninstall never decides the disposition of live cross-task context.

When both files are at their shipped placeholders:

- remove the Claude adapter only when it still matches an extension-owned version; stop and ask before deleting a user-edited adapter;
- remove the extension-owned runtime files and directories;
- reverse every woven seam using its heal rule;
- sweep core and adapters for the extension lifecycle path, the `## Initiative` task field, `Closure: true`, the Operational manifest path, and the adapter handle;
- heal shared sentences rather than deleting project-owned surrounding prose;
- leave historical task Archive records and candidate tags unchanged, because they remain true records rather than live extension wiring;
- preserve `ai-context/archive/extensions/initiatives/` whole when its ledger contains a real record; its self-contained README, ledger, and records become project-owned history;
- remove that Archive directory when its ledger still carries only the shipped empty-state row;
- stage only the uninstall changes and run `git diff --cached --check`;
- report every removed seam and any residue not removed without confirmation;
- ask the user to commit the staged uninstall as one reviewable commit.

When Initiative history remains, heal the core Archive seams to generic extension-record navigation rather than leaving live Initiative lifecycle wiring or making the retained records undiscoverable.
Uninstall's target state reads as if the extension was never installed, except for historical records produced while it was active and the generic Archive navigation that keeps them findable.

## Seam List

### Seam 1 — Runtime Files

- **intent:** install the extension-owned methodology, templates, fixed Operational state, and Initiative Archive surface without making them core payload files.
- **anchor:** the absent target directories `ai-context/methodology/extensions/initiatives/`, `ai-context/operational/extensions/initiatives/`, and `ai-context/archive/extensions/initiatives/`.
- **canonical:** pristine core has no target counterpart; the tracked files under `<cairn>/extensions/initiatives/system/` are the canonical source bytes for their mirror paths beneath the target root.
- **detect:** every tracked source file under `<cairn>/extensions/initiatives/system/` has a target mirror, allowing a populated Initiative Archive ledger and its record files as project-owned additions; both Operational placeholders match their installed canonical files under `ai-context/methodology/extensions/initiatives/placeholders/`, or each state file is a populated artifact headed with its corresponding slug.
- **reconcile:** copy an absent target; preserve a populated state file, populated Initiative Archive ledger, and Initiative Archive records; semantically reconcile a differing lifecycle, template, or Initiative Archive README as framework-owned extension text; refresh a differing placeholder or empty ledger only when it still carries no project history.
- **stop-and-ask:** a target path is occupied by unrelated content, a state file is neither a recognizable placeholder nor a well-formed active artifact, an Initiative Archive record is malformed or absent from its populated ledger, or a framework-owned difference contradicts the extension source.
- **heal:** remove lifecycle, placeholder-owner, and template files; remove state files only when they match the installed canonical placeholders; remove the Initiative Archive directory only while its ledger is empty, otherwise preserve its README, ledger, and records whole; remove directories only when the extension removals leave them empty.

### Seam 2 — Operational Overview

- **intent:** make the human Operational overview truthful about the installed cross-task state.
- **anchor:** the opening description in `ai-context/operational/README.md`.
- **canonical:** `The live working state — the active task's brief, progress, and pending digest; the standing candidate list; and the validation commands.`
- **detect:** the description names Initiative coordination and `extensions/initiatives/`.
- **reconcile:** extend an equivalent description with the Initiative state; preserve locally added Operational roles.
- **stop-and-ask:** the file no longer describes Operational state, or its opening assigns cross-task state to another owner.
- **heal:** remove the Initiative clause and path while preserving every other Operational role; restore the canonical sentence when no other local role remains.

Apply this meaning:

```md
The live working state — the active task's brief, progress, and pending digest; Initiative coordination under `extensions/initiatives/`; the standing candidate list; and the validation commands.
```

### Seam 3 — Operational Manifest

- **intent:** manifest the extension's fixed state files so Operational inspection, documentation reconciliation, and uninstall can find them.
- **anchor:** the resident-file table in `ai-context/operational/index.md`, after the `digest-annex/` row.
- **canonical:** `| \`digest-annex/\` | directory for whole files pending promotion |`
- **detect:** the table has exactly one row for `extensions/initiatives/` naming the Initiative contract and cross-task progress.
- **reconcile:** add the row to an equivalent resident-file table; preserve local rows and ordering conventions.
- **stop-and-ask:** the path is already manifested with a conflicting purpose, or Operational is no longer a fixed manifest.
- **heal:** remove only the `extensions/initiatives/` row.

Apply this row:

```md
| `extensions/initiatives/` | the installed Initiatives extension's active contract and cross-task progress, each at a fixed placeholder when no Initiative is active |
```

### Seam 4 — Knowledge Model

- **intent:** describe Initiative state as Operational coordination rather than a fifth knowledge tier or durable doctrine.
- **anchor:** the Operational subsection of `ai-context/methodology/startup/knowledge-model.md`, after its inventory paragraph.
- **canonical:** `Always load the Operational files the task needs; \`../../operational/index.md\` manifests them, and lifecycle policy is in \`../task-lifecycle.md\`.`
- **detect:** the subsection names `../../operational/extensions/initiatives/` and delegates its policy to `../extensions/initiatives/lifecycle.md`.
- **reconcile:** append the extension sentence to an equivalent Operational description; preserve other installed extension descriptions.
- **stop-and-ask:** the target classifies cross-task coordination as General, Situational, or Archive, or another installed mechanism owns the same active-Initiative concept.
- **heal:** remove only the extension sentence and leave the core Operational description natural.

Apply this sentence:

```md
When the Initiatives extension is installed, `../../operational/extensions/initiatives/` carries one active cross-task contract and its current coordination state; `../extensions/initiatives/lifecycle.md` owns when those files load and change.
```

### Seam 5 — Router

- **intent:** load Initiative context only for linked tasks and Initiative handles, and route task Definition through the extension's link test.
- **anchor:** the selected durable context list and the frame-routing list in `AGENTS.md`.
- **canonical:** the selected-context list begins with `- an active brief's Required Context` and the frame-routing list begins with `- an active task — or \`define\` opening one —`.
- **detect:** `AGENTS.md` contains exactly one routing reference to `ai-context/methodology/extensions/initiatives/lifecycle.md` and one linked-task load rule naming both Initiative state files.
- **reconcile:** insert the rules beside equivalent selection and frame rules; preserve local routes and other extension routes.
- **stop-and-ask:** another route assigns the same handles or Initiative paths to a different procedure, or the selected-context model no longer distinguishes active-brief context from Selection context.
- **heal:** remove the two Initiative bullets and repair punctuation or list flow without touching other routes.

Add to selected context after the active brief's Required Context bullet:

```md
- when the active brief carries an Initiative section, also read `ai-context/operational/extensions/initiatives/initiative-brief.md`, `ai-context/operational/extensions/initiatives/initiative-progress.md`, and `ai-context/methodology/extensions/initiatives/lifecycle.md`;
```

Add to frame routing:

```md
- an `initiative define`, `initiative amend`, `initiative status`, `initiative close`, or `initiative abandon` handle → load `ai-context/methodology/extensions/initiatives/lifecycle.md` and follow that handle there;
```

### Seam 6 — Task Definition

- **intent:** consider the active Initiative while defining work and add a precise link only when the task changes a named Outcome, gap, or risk.
- **anchor:** Definition in `ai-context/methodology/task-lifecycle.md`, after the clean-worktree precondition and before drafting begins.
- **canonical:** `Read \`authoring.md\` before drafting: the brief is instructions to a future agent, and its wording follows that convention.`
- **detect:** Definition loads `extensions/initiatives/lifecycle.md`, names its Linking a Task test, and names the `## Initiative` section.
- **reconcile:** place the extension paragraph immediately before the drafting instructions in an equivalent Definition flow.
- **stop-and-ask:** Definition no longer has a clean pre-draft point, another extension supplies a conflicting parent-work field, or the brief no longer owns Required Context.
- **heal:** remove only the extension paragraph; a task Archive record already carrying an Initiative section remains historical.

Apply this paragraph:

```md
When `../operational/extensions/initiatives/initiative-brief.md` is populated, read it, `initiative-progress.md` beside it, and `extensions/initiatives/lifecycle.md`, Linking a Task before drafting.
Apply that section's contribution test: a linked brief gets its `## Initiative` section and both state files in Required Context; an unrelated brief gets neither.
```

### Seam 7 — Operational Git Hygiene

- **intent:** classify extension state changes precisely without licensing arbitrary mid-task edits to Initiative state.
- **anchor:** the lifecycle-owned Operational-file classification in `ai-context/methodology/task-lifecycle.md`, after its list of task-scoped Operational files.
- **canonical:** `The lifecycle's own Operational task files are task-scoped by construction, never scope drift:` followed by the core task-file list.
- **detect:** Git Hygiene names the linked-task roll-up and closing reset as task-scoped only at their extension-owned Finalization moments, and classifies every other Initiative-state edit during a task as scope drift.
- **reconcile:** append the extension classification after the equivalent core list; preserve classifications from other extensions.
- **stop-and-ask:** Operational files no longer have an explicit task-scoped classification, or another mechanism permits ordinary mid-task writes to the same Initiative files.
- **heal:** remove only the extension classification and leave the core task-file list and other extension classifications intact.

Apply this paragraph:

```md
The Initiatives extension's `../operational/extensions/initiatives/initiative-progress.md` roll-up and its two-file closing reset are task-scoped only at the Finalization moments defined in `extensions/initiatives/lifecycle.md`; any other edit to those files while a task is active is scope drift.
```

### Seam 8 — Task Brief Template

- **intent:** expose the optional Initiative link in the artifact Definition already uses, without changing the live placeholder file.
- **anchor:** `ai-context/methodology/templates/task-brief.template.md` between Required Context and Base Commit, plus Definition's optional-section menu in `ai-context/methodology/task-lifecycle.md`.
- **canonical:** the template's Required Context section is followed immediately by `## Base Commit`; Definition's menu begins `The template's remaining sections — Inputs and Evidence, Required Outputs, Rules and Constraints, Open Questions — are a menu, not a form`.
- **detect:** the template contains exactly one `## Initiative` section with Initiative and Contribution fields, and Definition identifies it as extension-owned and conditional on Linking a Task.
- **reconcile:** insert the template section at the equivalent boundary and extend the equivalent menu sentence; preserve locally added optional sections.
- **stop-and-ask:** the template has no Required Context or Base Commit boundary, Definition has no optional-section menu, or another field already expresses parent-work contribution with incompatible semantics.
- **heal:** remove the whole Initiative section, restore Required Context followed by Base Commit, and remove only Initiative from Definition's menu guidance.

Apply this optional template section:

```md
## Initiative

- Initiative: `<initiative slug>`
- Contribution:
  - outcome `<outcome slug>` — <the exact evidence or state movement this task is expected to produce>
```

Extend Definition's menu with this sentence:

```md
The installed Initiatives extension adds Initiative as a conditional section owned by `extensions/initiatives/lifecycle.md`, Linking a Task; include it only when that test links the task.
```

### Seam 9 — Finalization Inspection and Archive Work

- **intent:** preserve the task-to-Initiative relationship, create aggregate history for a closure task, and update live cross-task state only after an ordinary linked task has settled.
- **anchor:** steps 2 and 4 of `ai-context/methodology/finalization.md`.
- **canonical:** step 2 inspects the task record; step 4 begins by converting Task Progress and ends by appending exactly one row to `../archive/index.md`.
- **detect:** Finalization names `extensions/initiatives/lifecycle.md`; a closure calls Archiving a Closed Initiative before task Archive creation and preserves its pointer; a non-closure linked task invokes Rolling Up a Finalized Task after task Archive creation.
- **reconcile:** add the extension reads and the two conditionally exclusive Archive paths around their equivalent core actions; preserve other post-Archive extension steps in their established order.
- **stop-and-ask:** Archive creation no longer has a point before task-record conversion or a stable task record filename afterward, another extension updates the same Initiative state or Archive family, or task contract preservation has moved to an incompatible owner.
- **heal:** remove the extension inspection, Initiative contract-preservation clauses, aggregate-archive call, and roll-up call while leaving task Archive creation and other extension steps intact; historical Initiative records remain under their own project-owned directory.

Add to step 2:

```md
When the brief carries an Initiative section, also inspect both `../operational/extensions/initiatives/` state files and `extensions/initiatives/lifecycle.md`.
```

At the start of step 4, before converting Task Progress, add:

```md
When the brief's Initiative section carries `Closure: true`, follow `extensions/initiatives/lifecycle.md`, Archiving a Closed Initiative now.
That procedure creates the aggregate record and records its path in Task Progress before this step converts Task Progress into the ordinary task Archive record.
```

Add to step 4's contract preservation:

```md
When the brief carries an Initiative section, the Archive record must preserve that section too.
For a `Closure: true` task, it must preserve the Initiative Archive path recorded in Task Progress and summarize the closure result without duplicating the aggregate Initiative snapshot.
```

After the Archive file and ledger row exist, add:

```md
When the brief links an Initiative and is not its closure task, follow `extensions/initiatives/lifecycle.md`, Rolling Up a Finalized Task now, using the Archive filename this step created.
```

### Seam 10 — Closing Reset and Staging

- **intent:** reset Initiative state only after both aggregate and task closure history exist, and ensure ordinary Finalization commits extension state changes.
- **anchor:** steps 7 and 8 of `ai-context/methodology/finalization.md`.
- **canonical:** step 7 resets the three task files, and step 8 stages intended task-scoped source, test, script, fixture, and documentation changes.
- **detect:** step 7 gates `Closure: true` reset on the Initiative record, Initiative ledger row, and closing task Archive pointer, then names the two exact Initiative placeholders; step 8 explicitly stages Initiative Archive, linked-task roll-up, or closing reset changes.
- **reconcile:** append the conditional reset and staging clauses to equivalent reset and staging steps.
- **stop-and-ask:** task reset no longer precedes the Finalization commit, or another mechanism resets either Initiative path.
- **heal:** remove both conditional clauses; never edit historical Archive records produced while the seam was installed.

Add to step 7:

```md
When the task's Initiative section carries `Closure: true`, first confirm that the aggregate Initiative record exists, its `../archive/extensions/initiatives/index.md` row names it, and the closing task Archive record points to it.
Only after all three agree, copy `extensions/initiatives/placeholders/initiative-brief.md` to `../operational/extensions/initiatives/initiative-brief.md` and `extensions/initiatives/placeholders/initiative-progress.md` to `../operational/extensions/initiatives/initiative-progress.md`.
```

Add to step 8's staging duty:

```md
Include the Initiatives extension's aggregate Archive record and ledger row, linked-task progress roll-up, or closing reset when this Finalization produced them.
```

### Seam 11 — Candidate Advice

- **intent:** let ordinary `cairn:advise` rank Initiative-tagged candidates against current Outcome gaps without turning Initiative Progress into a backlog.
- **anchor:** the fast-suggestion read set and ranking evidence in `.agents/skills/task-selection-advisor/SKILL.md`.
- **canonical:** the read set includes `../../../ai-context/operational/candidates.md` followed by the task brief and progress, and ranking uses stored descriptions, tags, General/task state, and cheap operational facts.
- **detect:** the skill reads both `operational/extensions/initiatives/` files and limits their use to candidates carrying the matching `(initiative: <slug>)` tag.
- **reconcile:** add the files to the cheap read set and add the tag-bounded ranking rule; preserve other extension evidence.
- **stop-and-ask:** the advisor no longer has a bounded fast read set, or another mechanism gives Initiative priority regardless of observable readiness.
- **heal:** remove the two files and the tag-bounded ranking rule, leaving ordinary candidate tags and records untouched.

Add to the fast-suggestion read set:

```md
- `../../../ai-context/operational/extensions/initiatives/initiative-brief.md` and `../../../ai-context/operational/extensions/initiatives/initiative-progress.md` — when installed, to read current Outcome gaps for candidates carrying the active Initiative's tag;
```

Add to ranking:

```md
For a candidate carrying `(initiative: <slug>)` that matches the active Initiative, use its recorded Outcome gaps, Integration Risks, and explicit dependencies as loaded operational evidence.
The tag grants no automatic priority, and Initiative Progress never substitutes for the candidate list.
```

### Seam 12 — Adversarial Review Context

- **intent:** let Review verify a linked task's promised Contribution and Initiative-local constraints.
- **anchor:** Required Context and Review Responsibilities in `.agents/skills/adversarial-reviewer/SKILL.md`.
- **canonical:** Required Context reads the task brief and progress, and Review Responsibilities checks whether work implements the accepted task.
- **detect:** the skill conditionally reads both Initiative state files and checks the named Contribution against the completed delta.
- **reconcile:** add the conditional files beside task state and the responsibility beside task-fidelity review.
- **stop-and-ask:** Review no longer reads the accepted brief, or another review extension defines conflicting parent-work acceptance.
- **heal:** remove the conditional read and Contribution check without touching review findings stored in historical task progress.

Add to Required Context:

```md
- when the task brief carries an Initiative section, `../../../ai-context/operational/extensions/initiatives/initiative-brief.md` and `../../../ai-context/operational/extensions/initiatives/initiative-progress.md`;
```

Add to Review Responsibilities:

```md
- for a linked task without `Closure: true`, check whether the completed delta produces the exact named Outcome Contribution and obeys the Initiative's Shared Constraints;
- for a closure task, check the closure evidence and final read-back instead;
- report a planned Contribution that did not move as a task-fidelity finding, never as credited Initiative progress;
```

### Seam 13 — Claude Command

- **intent:** project the assistant-agnostic Initiative handles into Claude Code's Cairn command namespace.
- **anchor:** `.claude/commands/cairn/initiative.md` when the target uses Claude Code; otherwise this seam is correctly skipped.
- **canonical:** `<cairn>/extensions/initiatives/adapters/claude/commands/cairn/initiative.md` is the canonical source file.
- **detect:** when Claude Code is in use, the target file matches the source semantics, accepts `define`, `amend`, `status`, `close`, and `abandon`, and routes to `ai-context/methodology/extensions/initiatives/lifecycle.md`; when Claude Code is not in use, the seam reports a precondition skip.
- **reconcile:** copy when absent; refresh when it matches an older extension-owned version; preserve a user edit and stop before replacing it.
- **stop-and-ask:** the target exists with project-owned content, or Claude Code uses a different command namespace that makes the target ambiguous.
- **heal:** remove the target only when it still matches an extension-owned version; remove empty parent directories created solely for it.

### Seam 14 — Archive Overview

- **intent:** make aggregate Initiative history discoverable without mixing its rows into the task ledger.
- **anchor:** the inventory in `ai-context/archive/README.md`, after the `index.md` bullet.
- **canonical:** `- What's here: \`index.md\`.`
- **detect:** the overview points to `extensions/initiatives/index.md` as the aggregate Initiative ledger and distinguishes it from task records.
- **reconcile:** add the pointer beside equivalent Archive inventory; preserve pointers from other record families.
- **stop-and-ask:** the Archive overview assigns `extensions/initiatives/` another purpose, or claims that `index.md` manifests every record recursively.
- **heal:** when no Initiative records exist, remove only the Initiative pointer; when records remain, replace it with generic navigation stating that additional historical record families live under `extensions/` and carry their own indexes.

Apply this bullet:

```md
- Closed Initiative history: `extensions/initiatives/index.md` — aggregate records that connect several finalized task records into one larger result.
```

### Seam 15 — Archive Doctrine

- **intent:** admit the aggregate record family to Archive while keeping it historical, selection-loaded, and separate from durable doctrine.
- **anchor:** Purpose and Index in `ai-context/methodology/archive.md`.
- **canonical:** Purpose begins `The Archive contains finalized task-progress evidence for tasks that moved through the accepted \`../operational/task-brief.md\` lifecycle.` and Index assigns the task ledger to `../archive/index.md`.
- **detect:** the doctrine identifies root records as tasks, Initiative records as aggregates under `../archive/extensions/initiatives/`, forbids default loading for both, and assigns each family its own ledger.
- **reconcile:** broaden the Purpose without weakening task-record rules, then add the Initiative family and its ledger beside them; preserve other installed record families.
- **stop-and-ask:** Archive has become doctrine, loads by default, or another mechanism uses `../archive/extensions/initiatives/` for non-historical state.
- **heal:** when no Initiative records exist, restore the task-only Purpose and remove the family clauses; when records remain, replace Initiative-specific lifecycle language with a generic statement that retained extension-owned record families remain historical and own their local README and index.

Replace the opening Purpose statement with:

```md
The Archive contains finalized historical records.
Core records preserve task-progress evidence for tasks that moved through the accepted `../operational/task-brief.md` lifecycle.
The installed Initiatives extension adds aggregate records under `../archive/extensions/initiatives/` that explain how several finalized tasks formed one larger result.
```

Add after the task-contract paragraph:

```md
An Initiative record cites the ordinary task records that established its Outcomes and points to the General or Situational owners of lasting knowledge.
It does not replace those records or become a current-knowledge source.
```

Add to Index:

```md
The separate ledger of closed Initiatives lives in `../archive/extensions/initiatives/index.md`.
Do not add Initiative rows to the task ledger.
```
