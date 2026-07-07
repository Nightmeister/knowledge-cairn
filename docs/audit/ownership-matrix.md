# Audit Ownership Matrix

Audit ownership belongs to a criterion on a reading surface, not to a criterion in the abstract.
This matrix is the maintenance check that every applicable cell has an owner and that two audits sharing a cell do so under distinguishable projections.
A cell names the audit and, where useful, its narrower projection; **unowned** means the criterion applies but no prompt currently names a defect class that can emit it, and — means the criterion does not apply on that surface.
`general` may take evidence from every surface, but it owns only a whole-system defect; it never absorbs an otherwise unowned occurrence.
`triage` is absent because it evaluates reports rather than owning a defect class.

The surfaces are read roles, not just directories: **payload runtime** is the shipped router, knowledge tree, and skills under `../../system/`; **adapter runtime** is a command or subagent body under `../../adapters/` read as a post-install entry frame; **installer execution** is `../../onboarding.md` or an extension procedure under `../../extensions/` read by its executing agent; **human prose** is the root narrative (`../../README.md`, `../../ADOPTING.md`, `../../DESIGN.md`, `../../CONTRIBUTING.md`) and maintainer material under `../`; **installed/generated products** are paths and bodies created in an adopted repository; **worked examples** are standalone example surfaces such as `../../validation-profiles/`.

| Criterion | Payload runtime | Adapter runtime | Installer / extension execution | Human prose | Installed / generated products | Worked examples |
| --- | --- | --- | --- | --- | --- | --- |
| Core promise, human supervision, lifecycle topology, and file-breakdown fitness | `general` — whole-system evidence only | `general` — whole-system evidence only | `general` — whole-system evidence only | `general` — whole-system evidence only | `general` — whole-system evidence only | `general` — whole-system evidence only |
| Cold-fire names, vocabulary identity, naming conventions, and mechanical file/section resolution | `mnemonics` | `mnemonics` | `mnemonics` | `mnemonics` | `onboarding` — generated names and installed path identity | `mnemonics` |
| Installer seams, modes, states, paths, taxonomy, recovery, uninstall, reports, and output agreement | `onboarding` — payload taxonomy and structural comparison | `onboarding` — generated adapter agreement | `onboarding` — seam and state-machine behavior | `onboarding` — public contract in `../../README.md` and `../../ADOPTING.md` | `onboarding` — install path, disposition, and structural comparison | — |
| Context/handoff edges: behavior, need, target truth, condition, reachability, arrival, and frame weight | `routing` | `onboarding-prose` — pointer behavior | `onboarding-prose` — pointer behavior | — | `onboarding` — generated-output agreement only | — |
| Rule delivery, same-context redundancy, ownership, and static collision | `coverage` | `coverage` | — | — | — | — |
| Copy/preview need, provenance, and fidelity | `coverage` — rule projection; `routing` — edge fitness | `coverage` — rule projection; `onboarding-prose` — occurrence and owner diff | `onboarding-prose` — payload-rule copy and fidelity | — | — | — |
| Agent-controlled threshold and action-gate determinacy | `coverage` | `coverage` — rule projection; `onboarding-prose` — occurrence pin | `onboarding-prose` | — | — | — |
| Clause packing, dead weight, rationale weight, and semantic locality | `statement` | `onboarding-prose` | `onboarding-prose` | — | — | — |
| Exemplar-to-rule agreement | `statement` | `onboarding-prose` | `onboarding-prose` | — | — | `onboarding` — validation-profile fidelity |
| Deontic force and collision legibility | `deontics` | `onboarding-prose` | `onboarding-prose` | — | — | — |
| Turn/state behavior, restartability, human-gate information, and adversarial shortcuts | `walkthrough` | `walkthrough` — when a scenario invokes the adapter | `onboarding` — installer state and report paths | — | `onboarding` — completed-install and generated-state comparison | — |
| Leading a narrow statement with its firing condition | `statement` | `onboarding-prose` | `onboarding-prose` | — | — | — |
| Frame purity | `statement` | `onboarding-prose` — adapter entry frames only | — | — | — | — |
| Descriptive rather than instructive template-stub register | `statement` | — | — | — | `statement` — source occurrence; no product re-audit | — |
| Current truth and no supersession in a live durable artifact | `statement` — stale live occurrence | — | — | — | `statement` — source occurrence; no product re-audit | — |
| No volatile identifiers used as durable references | `statement` — volatile durable identifier | — | — | — | `statement` — source occurrence; no product re-audit | — |
| One durable file, one purpose | `statement` — mixed-purpose durable file | — | — | — | `statement` — source occurrence; no product re-audit | — |
| One-sentence-per-line, paragraph separation, and file-reference markup form | `mnemonics` — surface convention | `mnemonics` — surface convention | `mnemonics` — surface convention | `mnemonics` — surface convention | `mnemonics` — source form; no product re-audit | `mnemonics` — surface convention |

When a prompt gains or loses a defect class, update its cells here in the same change; `ownership-matrix.prompt.md` supplies the refresh procedure.
Resolve an **unowned** cell by assigning an evidence-bounded class to an existing audit, adding a new audit only when no existing working view can prove it, or recording that the criterion does not actually bind that surface and changing the cell to —.
