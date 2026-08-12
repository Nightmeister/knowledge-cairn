# Initiative Lifecycle

This extension coordinates several independently finalized Cairn tasks toward one larger result.
It does not turn the Initiative into a task, widen a task delta across task boundaries, or delay durable-knowledge promotion until the Initiative closes.

For `initiative define`, `initiative amend`, and `initiative abandon`, read `../../ad-hoc.md`; its knowledge-capture and validation duties bind those between-task changes, while this procedure owns their Initiative state and commit gates.
For linked work and `initiative close`, read `../../task-lifecycle.md`.
The core task lifecycle continues to own task Definition, Execution, validation, digest production, Finalization, abandonment, and Archive records.

## State Model

At most one Initiative is active.
Its live state has two extension-owned Operational files:

- `../../../operational/extensions/initiatives/initiative-brief.md` holds the accepted cross-task contract;
- `../../../operational/extensions/initiatives/initiative-progress.md` holds the current state accumulated from finalized linked tasks.

No Initiative is active only when each live file byte-matches its corresponding file under `placeholders/`.
An Initiative is active only when both live headings carry the same slug and neither file is a placeholder.
A mixed pair, mismatched slugs, or any other malformed state is a blocker: stop and ask the user to repair or recover it before any Initiative handle or linked-task transition writes.

The brief changes only when the user changes the Initiative contract.
The progress file changes at linked-task Finalization and at an explicit Initiative correction.
During a linked task's ordinary Execution, record prospective cross-task decisions, risks, and gaps in `../../../operational/task-progress.md`; do not update Initiative Progress before the task settles at Finalization.
This boundary prevents an abandoned or failing task from becoming accepted Initiative state.

Initiative state is Operational, not durable project knowledge.
A linked task promotes every durable rule, decision, boundary, finding, and rationale through its own digest at its own Finalization.
Never hold durable knowledge in Initiative Progress for promotion when the Initiative closes.

Closed Initiative history lives under `../../../archive/extensions/initiatives/`.
It is an aggregate record family inside Archive, not a durable-knowledge owner and not a replacement for the linked task records it cites.

## Handles

The extension has five chat handles:

- `initiative define <slug>` opens an Initiative;
- `initiative amend` changes the active Initiative contract between tasks;
- `initiative status` reports its current state without writing;
- `initiative close` defines the ordinary Cairn task that verifies and closes it;
- `initiative abandon` proposes discarding its live coordination state without rewriting completed task records or promoted knowledge.

A slug is two to four kebab-case words.
The Initiative Brief heading is the live slug's owner.

## Opening an Initiative

`initiative define <slug>` fires only when all of these conditions hold:

- `../../../operational/task-brief.md` and `../../../operational/task-progress.md` are at their placeholders;
- both Initiative files are at the extension's shipped placeholders;
- `git status --short` is clean.

If any condition fails, stop and name the exact state that must be resolved.
Never replace one active Initiative with another through `initiative define`; close or abandon the standing one first.

Read `../../authoring.md` before drafting the Initiative Brief because its Shared Constraints instruct later agents.
Draft the brief from `templates/initiative-brief.template.md` and progress from `templates/initiative-progress.template.md`.

The Objective states the larger result independently of its possible task decomposition.
Each Outcome gets a stable two-to-four-word kebab-case handle and an observable end state.
Outcomes are the coordination keys linked tasks cite; task names and a proposed task sequence never substitute for them.
Scope Excluded must distinguish adjacent work strongly enough that Definition can classify a proposed task as linked or unrelated.
Shared Constraints holds Initiative-local coordination constraints only.
A constraint that should bind work outside this Initiative belongs in General or Situational and lands under the core ad-hoc knowledge rules in the same reviewed change, never duplicated here.
Objective, Outcomes, Scope, and Closure Criteria are the Initiative Brief's required spine.
Omit Shared Constraints when the Initiative has none; never carry its template stub into the live brief.

Initialize every Outcome State row from named current evidence, using `open` when no evidence establishes progress and `in progress` or `met` only when repository or task Archive evidence supports it.
Name the current gap for every Outcome not already met.
Omit the other progress sections when no source has supplied an entry; never preserve template stubs or invent empty claims.

Present the drafted files for user review.
After the user accepts them, stage only the Initiative files and ask to commit them as one commit describing the Initiative opening.
Do not define the first linked task until that commit lands and the worktree is clean, because ordinary task Definition requires a clean Base Commit boundary.

## Amending an Initiative

`initiative amend` fires only when an Initiative is active, no task is active, and `git status --short` is clean.
A linked task has accepted the Initiative contract in its Required Context, so finish or abandon that task before changing the contract it reads.

Read `../../authoring.md`, then update the Initiative Brief to current intent and reconcile Initiative Progress against it.
Give every new Outcome a new stable handle; never reuse a removed handle for a different end state.
Only the user's explicit decision can remove or cancel an Outcome.
When the user removes an Outcome from the current brief, retain its Outcome State row as `cancelled` with the decision and reason until closure.

Present the whole amendment and its consequences for current Outcome State, gaps, risks, and tagged candidates.
After the user accepts it, stage both Initiative files that changed and ask to commit the amendment as one commit.

## Linking a Task

At task Definition, an active Initiative is selected context before the brief is drafted.
A task is linked only when completing at least one Acceptance Criterion would change the evidence or standing state of a named Outcome, or would resolve a named Remaining Gap or Integration Risk.
Mere topical similarity, a shared directory, or timing during the Initiative does not link it.

A candidate tag such as `(initiative: <slug>)` is evidence of intended adjacency, not proof of contribution.
Definition applies the test above against current Initiative state.

For a linked task, add this section to `../../../operational/task-brief.md`:

```md
## Initiative

- Initiative: `<initiative slug>`
- Contribution:
  - outcome `<outcome slug>` — <the exact evidence or state movement this task is expected to produce>
```

Include both Initiative files in Required Context, each with a one-line reason.
Every Contribution names an existing Outcome handle.
A task may contribute to several Outcomes, but a vague contribution such as "moves the Initiative forward" is a Definition defect.

For an unrelated task, omit the Initiative section and do not load Initiative state during Execution.
An active Initiative never blocks unrelated work.

When an amendment changes how a linked task contributes, reconcile its Initiative section together with the core brief sections and record the change in Task Progress.
When an amendment removes every qualifying contribution, remove the Initiative section and its Required Context entries.
When an amendment gives an unrelated task a qualifying contribution, add both.

## Executing a Linked Task

The linked task remains an ordinary bounded, verifiable Cairn task.
Its Base Commit, task delta, validation, Review, digest, Finalization, and Archive record remain task-local.

Use Initiative state as context, never as authority over current General or Situational knowledge.
Where an Initiative-local statement conflicts with durable knowledge, the durable knowledge holds and the conflict goes to the user.

Record material cross-task consequences in Task Progress as they arise:

- which expected Contribution changed and why;
- a decision later linked tasks need;
- an interaction risk between completed and future slices;
- a remaining gap exposed by the work;
- evidence that an Outcome may now be met.

These breadcrumbs feed the Initiative roll-up at Finalization.
They do not replace the ordinary durable-knowledge capture pass.

## Rolling Up a Finalized Task

After core Finalization creates the task Archive record, but before it reconciles candidates, roll up a linked task into Initiative Progress.
An unlinked task leaves Initiative state untouched.

Use the finalized task's brief, progress, validation evidence, digest disposition, and Archive filename.
Apply all of these updates that the evidence supports:

- append one Completed Tasks entry naming the task Archive filename, the Outcome Contributions that actually moved, and any intended Contribution that did not move;
- reconcile each affected Outcome State row to current state;
- add or revise current Cross-Task Decisions that later linked tasks need;
- add, revise, or remove Integration Risks as their evidence changes;
- add, revise, or remove Remaining Gaps as the completed slice changes them.

Outcome State uses exactly four values:

- `open` — recorded evidence establishes none of the observable end state;
- `in progress` — recorded evidence establishes part, but not all, of the observable end state;
- `met` — named task Archive filenames and validation evidence establish the observable end state;
- `cancelled` — the user explicitly removed the Outcome from this Initiative.

Only the user can set `cancelled`.
Do not mark an Outcome `met` from implementation presence alone when its observable end state or required validation is unproven.
Where the task finalized without producing an intended Contribution, record the actual result and keep the corresponding gap current rather than crediting the plan.

Initiative Progress holds current coordination state plus the Completed Tasks ledger.
Scrub superseded live decisions, resolved gaps, and expired risks to current while preserving the append-only Completed Tasks entries.
Do not copy task chronology, implementation inventories, digest prose, or durable rules into it.

The roll-up is part of the linked task's Finalization changeset.
Stage and commit the updated Initiative Progress with the ordinary task Finalization commit.

When Finalization creates a natural next slice, capture it through the core candidate procedure with the light tag `(initiative: <initiative slug>)`.
Initiative Progress may name the gap that motivates the candidate, but `../../../operational/candidates.md` or the project's external tracker remains the Selection surface.

## Reporting Status

`initiative status` is read-only.
If no Initiative is active, say so and stop.

Report:

- the Objective;
- each Outcome and its current state;
- the most recent Completed Tasks entry;
- current Integration Risks and Remaining Gaps;
- live candidates carrying `(initiative: <initiative slug>)`.

Do not inspect the whole Archive or reverify the implementation unless the user asks for verification.
Label an unverified status as drawn from recorded Initiative state.

## Closing an Initiative

`initiative close` begins only when no task is active and `git status --short` is clean.
If no Initiative is active, say so and stop.

Inspect every Outcome State row against its named task Archive filename under `../../../archive/` and its validation evidence.
An Initiative is closure-ready only when every Outcome is `met` or `cancelled`, and the Closure Criteria are supported by those records.
When an Outcome remains `open` or `in progress`, stop and name the exact missing evidence or standing gap.
The user may continue the Initiative, explicitly cancel an Outcome, or amend the Initiative contract; never reinterpret an unfinished Outcome as complete.

When the Initiative is closure-ready, define an ordinary Cairn closing task with slug `close-<initiative slug>`, shortened only as needed to keep the task slug within the core naming rule.
The closing task's Required Context includes both Initiative files and every task Archive record needed to establish closure.
Its Scope includes reconciling the Outcomes, creating the aggregate Initiative Archive record, linking that record from the closing task Archive, and resetting the two Initiative files.
Its Required Outputs name the Initiative Archive record, its ledger row, the closing task Archive pointer, and the Finalization-owned reset of both state files.
Its Acceptance Criteria require every Outcome disposition and Closure Criterion to be evidenced and the final Initiative read-back to be presented to the user.
Its Initiative section names the active Initiative and marks `Closure: true` instead of claiming a further Outcome Contribution.

During the closing task, record in Task Progress:

- the Initiative Objective and Scope snapshot;
- every Outcome's final disposition and supporting task Archive filenames;
- the Closure Criteria evidence;
- the final Cross-Task Decisions and Integration Risks that remain relevant;
- every deferred remainder and its candidate or external owner;
- the user's answer to the final read-back.

The closing task uses the ordinary digest.
Any durable lesson not already promoted lands through that digest before the Initiative state resets.

At the closing task's Finalization, create the aggregate record by Archiving a Closed Initiative below before the ordinary task Archive record is created.
The ordinary task Archive preserves its closing-task contract and points to that Initiative record; it does not duplicate the aggregate snapshot.
Then copy `placeholders/initiative-brief.md` to the live Initiative Brief and `placeholders/initiative-progress.md` to the live Initiative Progress.
The closing task performs no ordinary linked-task roll-up after the reset.

## Archiving a Closed Initiative

This procedure runs only inside core Finalization step 4 for a task whose Initiative section carries `Closure: true`.
The digest has already applied, so the record can point at the final durable owners; the live Initiative files still stand, so the aggregate snapshot is available before reset.

Read `../../archive.md`, the Initiative Brief, Initiative Progress, closing Task Progress, every linked task Archive record named by Outcome State or Completed Tasks, and `templates/initiative-archive.template.md`.
Create one record under `../../../archive/extensions/initiatives/`, named:

```text
YYMMDDhhmm-<initiative-slug>[--<optional-tail>].md
```

Use the closing task Finalization's local timestamp, the live Initiative slug, and the same two-digit year, month, day, hour, and minute convention core task Archive uses.
Use `0000` for the time when only a date is known.
Add a short `--<optional-tail>` only when another record would otherwise take the same filename, and keep the whole filename at 80 characters or fewer.

Instantiate the record from the template with:

- the accepted Initiative Objective and Scope;
- one Outcome Dispositions row for every Outcome, with its final `met` or `cancelled` disposition, relative task Archive links or recorded user decision as evidence, and the observable result that stands at closure;
- the final Cross-Task Decisions whose rationale explains the aggregate result;
- every Closure Criterion and the evidence that satisfied it;
- the General and Situational files that own lasting knowledge after the closing digest applied;
- every deferred remainder and its candidate or external owner.

Represent every finalized linked task from Initiative Progress in at least one Outcome Dispositions Evidence cell.
Where one task contributed to several Outcomes, link it in every affected row; where several tasks established one Outcome, keep their links together in that Outcome's row.

Omit Cross-Task Decisions or Deferred when no source supplies an entry.
Never copy task chronology, implementation inventory, validation bookkeeping, or durable prose into the aggregate record; point to the task record, code owner, or durable owner that carries it.
The Initiative record explains how the pieces formed the result, while linked task records preserve how each piece was executed.

Append exactly one row to `../../../archive/extensions/initiatives/index.md`, newest-last when straightforward, using:

```md
| `<filename>` | <short Initiative title> | <one line: why the Initiative existed> |
```

Remove the shipped empty-state row when appending the first real row.
Record the new Initiative Archive path in closing Task Progress so core task Archive creation can preserve the pointer without reconstructing it from chat.

An existing record or ledger row for this closing task is recovery state, not permission to duplicate it.
Where both already agree with the live snapshot, reuse them and continue.
Where only one exists, repair the missing side from the live snapshot.
Where either conflicts with the live snapshot or names a different Initiative at the intended timestamp, stop and ask before overwriting history.

## Abandoning an Initiative

`initiative abandon` applies only on an explicit user request, when no task is active and the worktree is clean.
It discards only the live Initiative Brief and Initiative Progress.
Completed task Archive records, task commits, promoted General and Situational knowledge, and candidates remain untouched.

Before resetting, summarize what cross-task context will be lost and name any live candidate tags that will remain without an active Initiative.
Proceed only on the user's go.

On the go, copy `placeholders/initiative-brief.md` to the live Initiative Brief and `placeholders/initiative-progress.md` to the live Initiative Progress.
Stage only those resets and ask to commit them as one commit describing the abandoned Initiative.
