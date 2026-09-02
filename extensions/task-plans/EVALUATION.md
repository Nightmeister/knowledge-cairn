# Task Plans Evaluation

Evaluation date: 2026-09-02.

## Verdict

The extension passed an end-to-end operational smoke test in a separate Git repository.
Definition produced a Task Brief and Task Plan as one handoff, Execution advanced only through recorded steps, a failed assumption stayed on the current step until verified, a brief amendment made the plan mechanically stale, Revision `2` recovered the route, and Finalization preserved the contract while resetting all four task-state files.

This run validates the original extension protocol and artifact boundaries except for the model-independent planner/executor authority boundary added after review.
It does not yet demonstrate comparative implementation quality from a different executor model because the environment provided no second model runner such as `ollama` or `llama-cli`.

## Test Repository

The isolated repository was named `knowledge-cairn-task-plans-eval-20260902` and lived under the machine's temporary directory.
It contained a clean core Cairn install plus a dependency-free Windows Script Host catalog fixture.
The fixture exposed `src/catalog.js`, `tests/catalog.test.js`, and the reproducible command `cscript //nologo tests/catalog.test.js`.

The repository history ended with these commits:

- `0c8dc5e` — baseline fixture with core Cairn;
- `09c5933` — Task Plans extension installed through its semantic seams;
- `59bd435` — planned tag-filtering implementation;
- `edab097` — Finalization Archive record and Operational reset.

The final worktree was clean.

## Scenario

The task added `Catalog.filterByTags(requiredTags, mode)` with normalized `any` and `all` matching, stable catalog order, empty-input behavior, invalid-mode errors, input immutability, and focused tests.

The initial contract said blank requested tags were ignored.
After `P1` and `P2`, the contract was amended so every blank requested tag caused an error before matching returned a result.
That amendment deliberately exercised the Brief Hash and replanning boundary.

## Observed Results

| Check | Observed result |
|---|---|
| Extension isolation | Core was copied first, then extension-owned files and twelve semantic seams were installed in a separate commit. |
| Definition handoff | Task Brief and Task Plan were staged together while Task Progress remained at its placeholder. |
| Contract authority | The plan referenced brief items by position and kept the brief as the only Objective, Scope, Rules and Constraints, and Acceptance Criteria owner. |
| Initial currency | The computed Brief Hash `d1708f5999ad3867e1d801c04fe4d79198f2764d` matched Revision `1` before Execution. |
| Step boundary | Task Progress began with Active Revision `1` and Current Step `P1`, and each later step started only after the prior step's successful evidence was recorded. |
| Failed assumption | `P1` found that Windows Script Host lacked `Array.prototype.indexOf`; Progress recorded the failed command, blocker, discovery, repair, and green rerun before Current Step advanced. |
| Progress ownership | Completion, validation, blockers, and replanning history stayed in Task Progress rather than being written into the plan. |
| Amendment gate | The amended brief produced hash `6257d5d207c4a0375a4aaacef726dc1bc1c27a63` while the plan still carried the old hash, visibly blocking the next work-product change. |
| Replanning | Revision `2` preserved completed `P1` and `P2`, retained future `P3`, removed future `P4`, added `P5` and `P6`, and recorded the entire disposition before Execution resumed. |
| Final validation | Sixteen assertions passed and `git diff --check` passed at delta anchor `3a5a9b1c8fa180bf0df106f574bd395ed43f7313`. |
| Finalization | The Archive preserved the amended brief contract, final Revision, completed step identifiers, replan, failed assumption, and validation without copying the plan body. |
| Reset | Task Brief, Task Plan, Task Progress, and Task Digest matched their Base Commit forms after reset, while the installed extension seams remained present. |

## Defects Found and Corrected

The manual seam walk and subsequent design review exposed three documentation defects in the extension package.

1. Definition's replacement staging line repeated the neighboring requirement that Task Progress remain at its placeholder.
   The seam now stages only the brief and plan pair and leaves the existing Progress rule as the single owner.
2. The Abandonment seam named the correct loss clause but did not pin its insertion point tightly enough for a manual installer.
   The seam now places it immediately after the reversal proposal and before the safety-rail exclusion and user go.
3. The original protocol allowed the current-step executor to enter amendment and replanning work, so an executor model different from the planner could edit the Task Brief or Task Plan during Execution.
   The procedure now makes both files read-only to the executor after Task Progress is instantiated, prohibits in-place promotion to planner, and requires a separate planning invocation explicitly assigned by the user for task-state maintenance.

The first two defects did not remain in the installed evaluation repository before the task began.
The third correction was made after the run and is not dynamically validated by this evaluation.
No runtime state-integrity defect appeared under the original protocol during the run.

## Limitations

- The same cloud agent created and executed the plan, so the run did not exercise a handoff to a different executor model.
- The same agent performed Execution and the tested contract amendment, so the later planner/executor separation needs a new run with separate invocations.
- The task was deliberately small and changed two work-product files.
- The test exercised one failed implementation assumption and one contract amendment, but not a discovery-only plan or a blocked Definition plan.
- Installation was a manual semantic seam walk, so this run does not measure installer-to-installer consistency under heavily drifted core text.
- The temporary repository is evaluation evidence on this machine, not a maintained fixture in the framework repository.

## Next Evaluation

The next run needs a second model runner, a separate planning agent, and two comparable fresh repositories.
That executor may be a local open model, another cloud model, or the same model in a fresh isolated session.
One repository receives only the Task Brief, and the other receives the same brief plus the Task Plan.
The planned repository must also verify that the executor stops on an amendment or stale route without editing either protected task-state file, then resumes after an explicit planner handoff.
Compare task completion, user interventions, invalid scope changes, validation failures, tokens, elapsed time, and whether a fresh session can resume from recorded state without chat history.
