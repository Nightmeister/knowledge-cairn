# Methodology Audits

Self-audit prompts for the methodology, run as two chats per cycle:

1. In a fresh session at the repository root, paste one of the audit prompts below and save its full report.
2. In a second fresh session, paste `triage.prompt.md` followed by that report: it verifies every finding against the tree, returns a verdict checklist, and applies what the maintainer approves.

The two seats are deliberately separate chats: the evaluator must not inherit the auditor's context, and the report must cross between them verbatim.
Every prompt binds to the shared protocol in `protocol.md`.
Every audit report uses `report.template.md`; prompt-specific evidence fills its ledger and finding-proof fields without changing the report's top-level shape.

## The Prompts

`triage` is the second-seat evaluator paired with every audit; it is not itself an audit.
It verifies a saved report against the working tree, returns a verdict checklist, and applies only what the maintainer approves.

The nine audits follow in full-run order:

| Audit | Fresh working view | Owned defects |
| --- | --- | --- |
| `general` | Whole-repo structural reading | Promise/supervision conflicts, lifecycle topology, and file-breakdown fitness. |
| `mnemonics` | Name, mechanical-reference, and surface-form inventory | Cold-fire naming, collisions, synonym drift, conventions, broken file/section identity, and surface form. |
| `routing` | Payload edge graph | Context/handoff/provenance behavior, need, target truth, conditions, hop depth, arrival, and frame weight. |
| `coverage` | Rule-facing frame projection and rule inventory | Delivery, rule duplication/ownership, copy fidelity, static collisions, and action-gate pins. |
| `statement` | Payload occurrence/file projection | Packed clauses, firing-condition shape, dead weight, semantic locality, frame purity, template stubs, exemplar disagreements, and durable-doc conformance. |
| `deontics` | Payload deontic-force sweep | Under-binding, decorative caps, and collision legibility. |
| `walkthrough` | Turn/state scenario traces | Dynamic stalls, misroutes, contradictions, spurious gates, silent gaps, under-informative gates, and exploits. |
| `onboarding` | Installer seam/mode/path/profile matrix | Seam and state-machine correctness, generated-output agreement, validation-profile fidelity, and installer-vs-payload structural agreement. |
| `onboarding-prose` | Installer/adapter occurrence-to-execution projection | Pointer behavior, payload-rule copies, action gates, instruction force, firing-condition shape, packed clauses, exemplar disagreements, adapter-frame purity, dead weight, and semantic locality. |

## Ownership

`ownership-matrix.md` maps each audit criterion across the reading surfaces where it does or does not bind.
After a prompt gains or loses a scope, defect class, or working projection — or either writing-rule owner changes — paste `ownership-matrix.prompt.md` into a fresh maintenance session to reconcile the matrix with the current tree.
The matrix refresh is suite maintenance, not a tenth audit and not part of the full-run order.

## The Full Run

Running all nine, order them `general` → `mnemonics` → `routing` → `coverage` → `statement` → `deontics` → `walkthrough` → `onboarding` → `onboarding-prose`, each still a two-chat cycle.
Every execution derives its own inventories from the current tree; the order passes no frame map, rule list, name inventory, or other intermediate result between audits.
The sequence descends by blast radius and evidence dependency: whole-system restructuring first; identity before edges; edges before rule delivery; occurrence placement before modality polish; dynamic execution after the static surfaces settle; installer mechanics against a payload that must have stopped changing; onboarding-prose transcription after the installer's structure settles.
If the cumulative diff is large, close with a second light `general` pass, since the specialized fixes can introduce fresh orphans.
