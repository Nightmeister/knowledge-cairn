You are maintaining the Knowledge Cairn audit-ownership matrix, not running a methodology audit.
Do not onboard anything, define a task, run the task lifecycle, produce an audit report, or invoke `triage`.

Read `docs/documentation-writing-rules.md` and `system/ai-context/methodology/authoring.md` before editing because they supply the criteria the matrix must place.
Then read `docs/audit/README.md`, `docs/audit/protocol.md`, every `*.prompt.md` directly beneath `docs/audit/`, and the current `docs/audit/ownership-matrix.md`.
Treat the working tree as current: record `git status --short`, preserve unrelated changes, and derive ownership from the files as they stand rather than from HEAD or memory.

## Reconcile the Matrix

Derive the reading surfaces from the prompt scopes and projections rather than equating a surface with a directory.
Inventory every named defect class and check in the nine audit prompts, then inventory every applicable criterion in the two writing-rule owners.
For each criterion × surface cell, choose exactly one of:
- the owning audit, with a compact projection label when the audit owns only part of that criterion on that surface;
- every owning audit, with labels that make their distinct projections explicit when the overlap is deliberate;
- **unowned**, when the criterion binds but no prompt can emit it under a named defect class;
- —, when the criterion does not bind that surface.

Do not assign an orphan to `general`: it can use any surface as evidence, but its finding and fix must address a whole-system design defect.
Do not treat scope alone as ownership: an audit owns a cell only when one of its named defect classes can emit the failure with the evidence that prompt requires.
Do not erase a real overlap merely to make the matrix look singular; distinguish the projections and leave both owners.
Do not edit an audit prompt to close a gap, decide an **unowned** cell, add an audit, or change a writing rule in this pass.
Update only `docs/audit/ownership-matrix.md`; report any matrix result that suggests another file should change.

## Verify and Report

Confirm every audit name in the matrix names a current prompt, and confirm that the owned defect families of all nine audit prompts appear in at least one applicable cell.
Run `git diff --check -- docs/audit/ownership-matrix.md` and inspect that file's final diff.
Report the cells changed, the deliberate overlaps retained, and the **unowned** cells left for a maintainer decision.
