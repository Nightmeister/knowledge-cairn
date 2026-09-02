# Task Planning

This extension adds an execution plan to every accepted Cairn task.
The Task Brief remains the task contract: it owns the Objective, Scope, Required Outputs, Rules and Constraints, Acceptance Criteria, and Base Commit.
The Task Plan derives an ordered execution route from that contract, and Task Progress owns what Execution actually completed, learned, changed, or left blocked.
Never treat plan completion as acceptance evidence; the brief and the validation evidence remain authoritative.

Before drafting or revising a plan, read `../../authoring.md` because the plan instructs a later executing agent.
Before writing a Verify field that invokes a Cairn validation moment or primitive, read `../../validation-policy.md` and `../../../operational/validation.md` for its contract and exact project binding.

## State Model

The extension owns these task-scoped files:

- `../../../operational/extensions/task-plans/task-plan.md` holds the current execution route;
- `placeholders/task-plan.md` holds the exact between-task bytes;
- `templates/task-plan.template.md` defines a populated plan.

No Task Plan is active only when the live file byte-matches `placeholders/task-plan.md`.
An active plan's heading carries the active Task Brief slug, its Brief Hash matches the current brief content under the repository's Git attributes, and its Revision is a positive integer.
A placeholder plan beside an active brief, a populated plan beside a placeholder brief, mismatched slugs, a non-positive Revision, or any other malformed pairing is a task-state blocker: stop and ask the user to repair or recover it before changing the work product.

The Brief Hash is the output of `git hash-object --path=ai-context/operational/task-brief.md ai-context/operational/task-brief.md` over the current brief content under the repository's Git attributes.
It makes a brief amendment mechanically stale the prior plan without copying the brief's contract into the plan.

Revision `1` is the accepted Definition plan.
Increment the Revision by one after Definition when Coverage, State, Brief Hash, step identifiers, step order, or any step field changes; whitespace, wrapping, and punctuation-only repairs retain it.
Task Progress records the active Revision, completed steps, plan changes, and current blocker.
Never store step completion or current-step status in the Task Plan.

Step identifiers are `P` followed by a positive integer.
Assign them in increasing order, never reuse an identifier within the task, and preserve the text of completed steps.
When later evidence requires undoing completed work, add a new step rather than rewriting the completed step.
Future uncompleted steps may be rewritten or removed during a replan; Task Progress records the disposition of every removed identifier before the revised plan becomes active.

## Authority Boundary

During Definition, the agent drafting the Task Brief and Task Plan is the planner.
Once Task Progress is instantiated, the agent performing Current Step is the executor.
The Execution handoff may retain or change the agent, model, provider, machine, or session because the repository artifacts carry the required state.
The executor MUST NOT edit `../../../operational/task-brief.md` or `../../../operational/extensions/task-plans/task-plan.md`.
This boundary follows the active lifecycle role rather than model identity, capability, or deployment location.

When the user requests a contract change during Execution, the executor records the requested change in Adjustments, records the current-step consequence in Blockers, leaves Current Step unchanged, and stops before any affected work-product change.
When evidence triggers replanning without a contract change, the executor records the trigger and blocker, leaves Current Step unchanged, and stops before work crosses the standing plan.
In either case, ask the user to hand the task to a separate planning invocation or agent for brief or plan maintenance.

A request made while the executor is active does not itself begin a planning handoff and never lets the executor promote itself into the planner role.
A planning handoff begins only when the user explicitly starts or assigns a separate planning invocation to amend the contract or reconcile the plan.
During that handoff, the planner changes no work product.
The planner may edit the Task Brief only to apply the contract change the user authorized; a route correction, failed assumption, or implementation discovery alone never authorizes a brief edit.
The planner reconciles the Task Plan and Plan Execution state together, then hands the task back with matching hashes, matching Revisions, and an executable Current Step.
Ordinary Execution resumes only after those state checks pass.

## Creating the Definition Plan

After the Task Brief is fully drafted and before either task artifact is staged, inspect the repository evidence needed to make the route concrete.
Use the brief's Required Context, Inputs and Evidence, and named repository surfaces first.
Do not invent a file, symbol, command, API, or dependency to make a step look executable.
When the next implementation fact is not established, map the affected Coverage rows to an evidence-producing discovery step, mark its Act as requiring a replan after verification, and do not invent the dependent implementation steps.

Instantiate `../../../operational/extensions/task-plans/task-plan.md` from `templates/task-plan.template.md` with Revision `1` and the current Brief Hash.
The plan State is `ready` only when the first uncompleted step is executable from repository state and loaded evidence.
Omit the Blocker field when State is `ready`.
Use `blocked` when a user decision or unavailable external input prevents even an evidence-producing first step, state the exact unavailable input in Blocker, and omit Steps when no truthful step can be authored yet.

For a spec-shaped brief, Coverage contains one row for every top-level Scope Included item, Required Output, and Acceptance Criterion.
Omit the Required Outputs rows when that optional brief section is absent.
For a user-guided brief, Coverage contains every named opening work item and every stated Acceptance Criterion; it never invents future user direction to claim complete coverage.
When no executable user-directed item stands, use State `blocked`, name the awaited direction in Blocker, and omit Steps without manufacturing one.

Coverage references a brief item by Section name and one-based top-level bullet position, never by copying its text.
The Brief Hash makes those positional references invalid when the contract changes.
In a `ready` plan, every Coverage row names at least one step, and every step contributes to at least one Coverage row or enables a step that does.
A `blocked` plan may leave an item unmapped only when Blocker names the exact input needed to map it.

Write Steps in intended execution order.
A step is executable only when all of these statements hold:

- its Depends On field names only earlier steps or `none`;
- Read names the exact evidence to load, and every named existing path or symbol was observed during planning;
- Act produces one reviewable state transition, or produces the evidence required to replan dependent work;
- Verify names an exact command or manual observation available after Act;
- Complete When is an observable postcondition rather than an activity such as "implementation finished";
- If Blocked names the failed assumption or result that stops this route and what Task Progress must retain.

Split a proposed step when one part can reach its Complete When condition while another part can independently fail or be deferred.
Keep tightly coupled edits in one step when separating them would leave the repository in a state that cannot satisfy either part's Verify.
The dependency graph must be acyclic.
The final steps include the task-wide focused checks named by the brief and the validation moments bound by core Cairn.

Present the Task Brief as the contract and the Task Plan as the derived execution route in the same Definition review.
Apply contract corrections to the brief first, recompute its Brief Hash, and then reconcile the plan.
Apply route-only corrections to the plan without changing the brief.

## Starting and Resuming Execution

Before changing the work product, run these state checks:

1. Compute the current Brief Hash and compare it with the Task Plan.
2. Confirm that the brief and plan headings carry the same slug and the plan State is `ready`.
3. When Task Progress is at its placeholder, instantiate it from the installed task-progress template seam with Active Revision set to the plan Revision and Current Step set to the first step.
4. When Task Progress is populated, confirm its Active Revision matches the plan Revision and its Current Step exists in the plan or is `complete`.
5. Confirm every dependency of Current Step appears in Completed Steps.

A failed check makes the execution route stale or malformed.
The executor does not repair brief or plan state.
Stop work-product changes and request a planning handoff or explicit state recovery until every check passes.

When instantiating Plan Execution, resolve every template stub.
Leave Completed Steps and Plan Changes empty until a real entry exists, and omit Blockers until a current blocker exists.

Execute Current Step from its recorded fields.
Read the named current evidence before editing, even when the plan describes the expected content.
Complete and record one step before beginning the next, so a fresh session never reconstructs a boundary from chat memory.

After a step's Verify succeeds:

- append its identifier, postcondition, and verification evidence to Completed Steps in Task Progress;
- set Current Step to the first next uncompleted step in document order whose dependencies are complete, or `complete` when none remains;
- record any durable-looking discovery or decision in the core progress section that owns it.

When the completed step's Act requires a replan, record completion, leave Current Step on that step, add the replan trigger to Blockers, and request a planning handoff before selecting another step.

When Verify fails, record the evidence under core Validation and the step's concrete blocker under Plan Execution.
Leave Current Step unchanged.
When the failure invalidates an assumption used by this or a later step, request a planning handoff; otherwise repair within the same step's stated Act boundary and verify again.
Remove a resolved Blockers entry only after recording its outcome in Completed Steps, Plan Changes, Discoveries and Decisions, or Validation.

At every core commit, dispatch, claim, return, and handoff checkpoint, make the Plan Execution section current before the checkpoint continues.
A readiness claim requires Current Step `complete`, current hashes and revisions, and the brief's acceptance and validation evidence; Current Step `complete` alone never supports the claim.

## Planning Handoff and Replanning

The executor requests a planning handoff when any of these conditions holds:

- the current Brief Hash differs from the plan's Brief Hash;
- Task Progress names a plan Revision or Current Step absent from the plan;
- a step's named path, symbol, command, API, or dependency does not exist as planned;
- a step cannot reach its Complete When condition without crossing Scope, a Rule or Constraint, or another step's independent outcome;
- verification evidence invalidates an assumption used by the current or a later step;
- an evidence-producing discovery step requires the route to be completed from its verified result;
- the user changes the execution route without changing the task contract.

In the separate planning invocation explicitly assigned by the user, read the current brief, plan, progress, task delta, and the evidence that triggered replanning.
When the user authorized a contract change, follow `../../task-lifecycle.md`, Amending an Active Task first and change only the affected contract sections.
Recompute the Brief Hash after an authorized amendment.
When no contract change was authorized, keep the Task Brief byte-for-byte unchanged.
If the route cannot satisfy the standing contract, stop and ask the user to change the contract, defer the conflicting work, or abandon the task; never use a replan to widen or weaken it.

Build one reconciled plan rather than appending a second route.
Preserve completed step text, revise or remove only future steps, allocate new identifiers above every identifier previously used, and restore complete Coverage against the current brief.
Increment Revision, set the current Brief Hash, and choose State from Creating the Definition Plan.

Before the revised plan becomes active, append one Plan Changes entry to Task Progress containing:

- the old and new Revision;
- the evidence that triggered the change;
- every retained, replaced, added, or removed future step identifier;
- the first step to execute under the new Revision, or the exact blocker when State is `blocked`.

Then set Active Revision and Current Step to the reconciled values and remove resolved planning blockers after their outcome stands in Plan Changes.
If a session stops between the plan edit and the progress edit, the revision mismatch blocks work-product changes and exposes the partial transition for recovery.

## Finalization and Abandonment

At Finalization, include the Task Plan in task-state inspection.
Before Finalization writes, confirm that the plan and brief slugs and Brief Hash agree and that Task Progress names the plan's Revision; malformed or partial state stops for repair or an explicit recovery decision.
The Task Archive summary must record the final Revision, completed step identifiers, each deviation that changed a step's Act, Complete When, dependencies, or Revision, and any unfinished planned work with its candidate or other disposition; it does not copy the plan body or treat it as contract.
A user-requested Finalization may proceed with unfinished steps under core lifecycle authority, but never claim the plan complete and never drop the unfinished work from the Archive and candidate reconciliation.

Reset the live Task Plan from the Base Commit's placeholder bytes at the same Finalization step as the core task files.
The Base Commit must contain the installed Task Plan placeholder, so a missing path at that commit is a task-state defect that stops reset and requires repair or an explicit recovery decision.

On core Abandonment, include the populated Task Plan and its unrecorded route in the stated loss, then reset it from the Base Commit beside the other task files.
Plan content is Operational coordination, not durable knowledge, and never promotes through the digest.
