# Task Finalization

The step-by-step Finalization procedure.
**Load this at Finalization (on `finalize`)**; ordinary Selection, Definition, and Execution work does not need it.
The Finalization rule and chat triggers are in `../task-lifecycle.md`; the Baseline Charter budgets and Current Capability Map rules this procedure enforces are in `baseline-charter.md`; the validation moments this procedure runs (`normalize-code`, `verify`, `normalize-docs`) and their contracts are owned by `validation-commands.md`.
This procedure converts task-brief state into durable documentation, a task archive, a clean Operational baseline, and a committed finalized state.

Documentation reconciliation is part of Finalization.
The `normalize-code` and `verify` moments run before durable-doc promotion, archive creation, and Operational cleanup, so a broken task does not rename/reset task state or promote pending knowledge.
After `verify` passes, documentation reconciliation remains a docs consistency check scoped to the completed task; broader out-of-cycle documentation integrity audits use the manually invoked `documentation-auditor` skill.

Required steps:

1. **Entry gates — review and validation.** Confirm no `required` adversarial review remains outstanding: if the brief's Review field is `required` (or review was requested), confirm an independent review ran and its latest pass (initial review or recheck) covers the current task state with no unresolved blockers — or that the user has explicitly chosen to proceed after each remaining disputed blocker was explained.
   Then run the finalization validation moments in order — `normalize-code` (may rewrite code), then `verify` (read-only, the point of no return) — before any durable-doc promotion, archive creation, payload moves, or Operational resets.
   Per label, rerun exactly the entries whose evidence is stale or red and accept fresh per-label evidence for the rest: an entry whose ✓ in `task-progress.md` post-dates the last material implementation or generated-artifact change needs no rerun (`validation-commands.md` owns the two-occasion, per-label evidence discipline).
   If any entry fails, stop before applying the knowledge-promotion package, creating/renaming archive files, resetting task files, or committing, and name the abort as moment + label; an entry with pre-existing unrelated failures needs exact failure evidence and a demonstration that the task introduced no new failure at that label.
   `normalize-docs` does not run here — docs are normalized after promotion, in step 9.
   Validation results must be current after the last material implementation or generated-artifact change; if either changes after this step, rerun the affected labels before continuing.

2. **Inspect the task delta.** Inspect `task-brief.md`, `task-progress.md`, `baseline.md`, changed project files, and any General or Situational files affected by the task.
   Treat `baseline.md` as the pre-task finalized baseline and `task-progress.md` plus the working tree as the task-local overlay.
   If `task-brief.md` lacks a Base Commit (other than `(root)` for a repository with no commits), stop: the task boundary is undefined, and the user must supply the intended base commit or abandon/redefine the task before Finalization can continue.

3. **Apply the knowledge-promotion package.** Confirm every durable change this task produced is already captured in `task-knowledge-promotion.md`, with whole new or rewritten files placed under `payload/`, consistent with the capture-on-landing rule (Durable Changes in `../task-lifecycle.md`).
   Resolve any surviving raw candidate line first — promote it into a proper Changes entry or strike it with a one-line reason; a package with unresolved raw candidates is unfinished packaging, and raw text is never applied.
   If the final inspection finds a missed durable change or stale package entry, reconcile it now from the task diff and the `task-progress.md` narrative before applying anything, and flag anything first captured at this step as end-loaded in the pre-finalization echo.
   A task that produced nothing durable must say so: `task-knowledge-promotion.md` states "No durable knowledge to promote."
   — an untouched placeholder here is an omission to resolve, not evidence of an intentional empty knowledge-promotion package.
   The user's `finalize` command is approval to apply the package after the pre-finalization echo in `../task-lifecycle.md`; if final inspection changes the package, or the user excludes or amends part of it, confirm the amended package before applying.
   Then place payload files at their mirror paths (creating absent targets, overwriting existing ones — git preserves the prior version), apply the inline edits, then reset `task-knowledge-promotion.md` to its placeholder and clear `payload/`.
   (A no-promotion declaration is likewise reset to the placeholder.)
   General receives stable rules and assumptions with brief rationale; Situational receives detailed evidence and mappings.
   Required General/Situational owners MUST be promoted before the baseline summary is updated.
   If the package touched `../general/boundaries.md` or the charter's identity, reconcile the router in the same step: `../../AGENTS.md`'s Hard Boundaries, Sanctioned Operations, and Project Identity must agree with their durable owners before Finalization proceeds — the always-loaded rail is exactly where a stale entry does the most harm.
   Validate the applied durable docs before continuing: every created or revised General/Situational file MUST carry valid frontmatter per `../frontmatter.md` (required `type` and `source_of_truth` — `repo` or `external`; `description` on every Situational file and on conditionally-loaded General; `load_when` on every Situational file, and any `load_when` stated as a loading condition, not a list of task types), and every Situational file MUST have a current `../situational/index.md` row (Purpose/Use When mirrored from its frontmatter) with no orphans.
   A malformed or unindexed durable doc blocks Finalization.
   Do not leave durable knowledge only in archive.

4. **Archive the progress record.** Convert `task-progress.md` into one archive file under `../archive/`, named `YYMMDDhhmm-<task-slug>[--<optional-tail>].md` per `../archive/README.md` (File Naming): the double-dash tail adds context for humans, the whole filename stays at 80 characters or fewer, the timestamp disambiguates recurring slugs, and `0000` stands in for the time when only the date is known.
   It should summarize what was done, what changed, what was validated — including whether adversarial review ran and how it concluded — what was deferred, and where durable knowledge was promoted.
   It must also preserve the task's contract from `task-brief.md`: the objective, the scope, the acceptance criteria, and the Base Commit.
   The brief is reset before the finalization commit and may never have been committed on its own, so the archive entry is the contract's only durable record.
   Then append exactly one row to `../archive/index.md` for the entry (newest-last when straightforward, above the trailing format comment), using this shape: `| <filename> | <short task title> | <one line: why it was done> |`.
   Row order is a browsing convenience, not a Finalization gate; the filename timestamp and row contents identify the record.

5. **Update the baseline.** Promote only compact durable task outcomes from `task-progress.md` and the working tree into `baseline.md`: implemented capability boundary changes, changed standing operational risks, and unresolved durable items — updating existing entries in place rather than appending task narrative, and promoting rationale or findings to their durable section before removing them from baseline.
   Bring the `Current Phase` paragraph current as part of this step — the onboarded-state opening in particular goes stale at the first Finalization.
   On the first Finalization into a fresh-project baseline, remove the fresh-project blockquote (the note above the first section marking sections still at their shipped text); once the baseline carries finalized state, its fresh-project framing is stale and reads as current.
   Do not add task brief status, accepted task instructions, execution chronology, temporary validation notes, task-local discoveries, transient follow-up ideas, validation command catalogs, field-level details, source evidence, command output, or advisory candidate lists to `baseline.md`.
   Measure the exact character counts before and after the delta — per the exact-count rule in `baseline-charter.md`, never by estimation; if `baseline.md` or the Current Capability Map exceeds the Baseline Charter budgets, Finalization is blocked until it is consolidated under budget (the budgets and the Current Capability Map rules are in `baseline-charter.md`).

6. **Reconcile the candidates.** Append obvious follow-ups the task surfaced (deferred open questions, out-of-scope findings) to `candidates.md` as lightweight candidates per that file's format, and remove each candidate the task fully implemented or trim them to the remaining scope.

7. **Reconcile the affected documentation.** Update relevant README, index, or directory overview files for any created, renamed, moved, or deleted AI-context files; remove inconsistencies introduced by the task; ensure promoted knowledge sits in the correct section; remove resolved questions from active open state while preserving genuinely open items in the appropriate active or durable location; and confirm that ordinary future Execution does not require reading task archive.

8. **Reset the task files.** Reset `task-brief.md` and `task-progress.md` to their placeholders.
   (`task-knowledge-promotion.md` and `payload/` were already reset at step 3.)

9. **Normalize docs, stage, commit, and report.** Run the `normalize-docs` moment (it may rewrite docs only; it runs here because docs cannot be final before promotion), then — since docs changed — run the `diff-hygiene` check over the created, moved, or edited Markdown or generated text (a documentation hygiene check only; `normalize-code` and `verify` remain the step-1 entry above and do not rerun unless implementation or generated artifacts changed).
   Stage all intended task-scoped source, test, script, fixture, and documentation changes, including legitimate untracked files the task created, but not unrelated user changes.
   Then commit the finalized state with a concise message that describes the task's outcome in project terms — the change, not the ceremony (task closure is marked by the archive ledger, not the log) — and report the commit hash and message in the final chat response.
   A finalization is not complete while intended task-scoped changes remain untracked, unstaged, or uncommitted.

Archive files are not loaded by default.
Consult them only when researching why prior work was done a certain way.

Finalization should leave the AI context in a state where a new agent can start from Operational and durable General and Situational docs without needing to inspect archived task records.
