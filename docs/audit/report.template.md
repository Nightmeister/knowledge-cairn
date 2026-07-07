# Audit Report Template

Use this shape for every audit report.
Replace angle-bracketed text, preserve the headings and field names, and write `None.` where a required section has no entries.
Audit-specific prompts may require content in `Inspection Ledger` and `Audit proof`; they do not add a competing report structure.

# `<audit-name>` Audit Report by `<active agent's model-name>`

## Run

- Audit: `<audit-name>`
- Model: `<active agent's model-name>`
- HEAD: `<git rev-parse HEAD>`
- Working tree: `<clean, or the exact git status --short output with multiple entries separated by semicolons>`
- Scope completed: `<the prompt's in-scope surfaces, or an exact limitation that prevented completion>`

## Inspection Ledger

Record the compact counts, maps, scenario outcomes, or other sweep evidence the audit prompt requires.
Summarize the freshly derived inventory rather than dumping raw working notes; quote the inventory detail needed to prove a finding in that finding's `Audit proof`.
Write `None required by this audit.` only when the audit prompt requires no ledger material.

## Findings Summary

Total: `<count>`: `<count>` blockers, `<count>` material, `<count>` minor.

## Findings

Order findings by severity, then by consequence within a tier, and assign stable IDs `<audit-name>-<active agent's single-word model name>-1`, `<audit-name>-<active agent's single-word model name>-2`, and so on.
If the report is clean, replace all finding entries with `No findings.` and keep the zero-count summary above.

### `<audit-name>-<active agent's single-word model name>-1` — `<blocker | material | minor>` — `<short defect title>`

- Defect class: `<the prompt's named class or transform>`
- Location(s): `<repo-relative file:line locations>`
- Issue: `<the defect stated precisely>`
- Evidence: `<short grep-reproducible quotes at the cited locations>`
- Execution effect: `<the changed action, decision, recognition, routing, integrity, drift surface, or reader burden under this audit's lens>`
- Smallest fix: `<the smallest conforming change that closes the defect>`
- Decision: `<None — the fix follows from stated semantics | Required — the exact choice, options, and recommendation>`
- Audit proof: `<the prompt-specific proof fields, or None required>`

## Intentional-Looking Observations

List only non-findings that match a named defect check but are justified by a writing-rule or design passage, each with its location and that passage.
Write `None.` when there are none.
