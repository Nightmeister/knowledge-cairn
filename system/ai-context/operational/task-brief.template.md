# Task Brief Template

Use this template for bounded tasks.
Instruction prose describes what to fill in — replace it with content.
If the task is later amended, reconcile every affected section of the brief (`../task-lifecycle.md`, Amending an Active Task).

## Task Title

Short imperative title.

- Slug: `<two-to-four-word-kebab-handle>` — inherited from the candidate when this task was defined from one, minted at Definition otherwise; it names this thread in `candidates.md` tags and the archive filename.

## Objective

State the business/technical objective in one paragraph.

## Context To Load

The always-loaded startup set is owned by `../../AGENTS.md`; list here only the durable context this task needs.

### Required General

- Add only the General files needed for this task.

### Required Situational

Select by scanning `../situational/index.md`: include every file whose **Use When** matches this task's domain and operations, each with a one-line reason it is in — do not name Situational from memory.
If the scan turns up nothing relevant, write "none" explicitly — never leave this blank (a blank section reads as *not yet selected*, not *nothing needed*).
If a needed discovery file does not exist yet, say whether to create it or stop and report the gap.

## Base Commit

The full `HEAD` SHA captured at Definition after confirming a clean worktree and before the brief is staged; it anchors the task's change window.
Record `(root)` if the repository has no commits yet.

- Base commit: `<full sha>`

## Review

- Adversarial review: `required` / `not required`
- Reason: <high-risk trigger, user request, or why review is not needed>

## Scope

### Included

- Concrete included work items.
- For a user-guided task, a theme plus "as directed in-session" may stand in for enumerated items; Excluded must then be strong enough to classify scope drift on its own (`../task-lifecycle.md`, User-Guided Tasks).

### Excluded

- Explicit exclusions.
  This is the single home for exclusions — make it strong enough to prevent scope creep.

## Inputs And Evidence

List source files, docs, data sources, API docs, examples, commands, or URLs that are valid evidence.
Classify evidence by its rung in `../general/evidence-hierarchy.md` — repo runtime (code, tests, schemas), contract or specification, upstream dependency, or captured sample — so conflicting sources are weighed by that order.

## Required Outputs

List exact files or artifact types to create/update, including any task-scoped documentation updates that must be made while working.

## Rules And Constraints

State non-negotiable constraints.
Use `MUST`, `MUST NOT`, and `MAY` deliberately.

- Durable docs freeze mid-task: capture durable General/Situational and `baseline.md` changes in the knowledge-promotion package and promote them at Finalization.
  The one named exception is a user-confirmed Hard Boundary or Sanctioned Operation, which lands immediately in the router and `../general/boundaries.md` (`../task-lifecycle.md`, Durable Changes).
- Capture durable-looking discoveries as raw candidate lines in the knowledge-promotion package the moment they land; bring `task-progress.md` current at the mechanical floors (task-scoped commit, review dispatch, review return, finalization-readiness) or when a turn would be expensive to reconstruct.
  Never add filler to either file.

## Implementation Notes

Add useful hints, known likely file names, naming conventions, or sequencing.

## Acceptance Criteria

Use checkable criteria — statements verifiable by reading files or running commands.
For a user-guided task, the checkable floors below may be the whole section — completeness is declared through `finalize`, not encoded as a criterion (`../task-lifecycle.md`, User-Guided Tasks).

- Name the focused checks for this task: the `focused-test` filter, commands, or manual verification that demonstrate the outcome.
- Standing validation floor: the applicable moments per `validation-commands.md` — blast-radius-scaled verify-family checks in-flight, the finalization moment sequence at Finalization.
  A moment or label that does not apply to this task is recorded as not applicable, not skipped silently; a label with pre-existing unrelated failures needs exact failure evidence and proof the task added no new failure.

## Open Questions

List known unknowns.
Mark each as one of:

- `BLOCKING`
- `NON-BLOCKING`
- `DEFERRED`
