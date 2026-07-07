Read `docs/audit/protocol.md` and follow it throughout.

You are running the onboarding audit: the installer, its public contract, its generated surfaces, and the payload it installs.

## Scope

Audit `onboarding.md`, `README.md`, and `ADOPTING.md`, plus every file recursively beneath `adapters/`, `extensions/`, and `validation-profiles/`.
Also audit every file in the repository for its install path, ownership class, installed shape, and any content claim an installer surface makes about it.

## Build the Seam, Mode, Path, and Profile Matrix First

For every seam, record its declared fields; source and target roots; apply, detect, reconcile, and stop behavior; created or filled artifacts; and result in each applicable mode and target state.
Extend that same matrix with each installed or generated path, its ownership class where applicable, and its uninstall disposition.
For each validation profile, also record its stated lesson, moments, primitives, command shapes, and required caveats.
The matrix supplies every check below; do not construct separate seam, mode, path, profile, or output inventories for later checks.

## Checks

- **Seam schema completeness**: the seam list declares its own field schema at Phase 4's head — check the seams against it, and it against the seams.
  Every seam carries the three universal fields (target, apply, detect); each conditional field (precondition, source, canonical, reconcile, stop-and-ask) appears wherever its stated condition holds and nowhere it does not.
  This is `onboarding.md`'s schema and governs its seams; `extensions/README.md` declares its own — judge each list against the schema it declares.
  A field whose definition is true of some seams and false of others is a defect in the schema, not in the seams.
  A seam missing its detect cannot self-check.
- **Classifier-vs-apply agreement**: the classification rule at Phase 4's head decides skip / apply / stop-and-ask before the seam is read, so a state it routes against the seam's own apply is a contradiction the walk hits first.
  Walk each seam's target through the states it can be in — absent, present and matching, present and differing, including a target the project owned before Cairn — and check the rule's branch against what that seam's apply and reconcile actually say.
- **Detect honesty**: each detect signature actually matches what that seam's apply produces — and would still match under the drift its reconcile rule tolerates.
  Check the kind as well as the content: the schema binds detect to be mechanical where the seam's output is fixed and semantic where it is filled or locally adapted, so a well-formedness probe standing in for a claim that can go stale is a defect the schema names against itself.
- **Fill coverage**: detect answers existence, never completeness, so Finish step 3's fill checklist is the other half of that gate — confirm it names every fill the Router and Knowledge applies actually define.
- **Uninstall coverage**: Uninstall disposes by path where the walk installs by seam, so the two must meet — check that its disposition places every path any seam's apply creates, on both branches of its fork, and name any the fork's rules leave unreached.
  Check the blast radius in both directions: nothing it deletes is the project's, and anything Cairn's it leaves standing is left deliberately and reported — the keep branch's archive, a section the scrub cannot classify — never by omission.
- **Idempotence**: re-running the walk over a completed install must skip every seam — by already-present, or by a reconcile that names the install's own fills as its own work.
  Copy seams classify against their own source, so a seam whose apply ends in a fill diverges from that source by construction: find any whose reconcile does not carve its fills out, and any apply that would re-fire or duplicate.
- **Mode coverage**: Onboard, Repair, Upgrade, and Greenfield each have a defined behavior at every seam; the Greenfield Express Lane, its Preflight gate, and its in-lane instruction-file handling compose with the standard phase order without gaps.
  Check Preflight's routing of Uninstall, Upgrade, and the greenfield fork, with no tree state falling between them.
  Check Uninstall behavior by path rather than by seam.
- **Upgrade taxonomy totality**: every seam-owned file lands in exactly one ownership class; walk the payload tree file by file against the classes and name any file the taxonomy cannot place.
- **Base Recovery**: the recovery paths agree with what the Provenance Seam actually records — the no-remote, shallow-clone, dirty-source, and unpinned-Repair cases included.
  Check the inverse too: the line is the only anchor that outlives the session, so any path that lands payload bytes must leave it either still describing the install or carrying the caveat that it does not.
- **Installer path semantics**: every apply, detect, reconcile, recovery, and uninstall path resolves against the correct source or target root, and `<source>` / `<target>` do not change referent across a procedure.
  For every well-formed path, trace the install action it performs.
- **Adapter output agreement**: names are namespaced/prefixed as the seams claim, generated adapter bodies contain the commands and handoff targets their applies promise, and subagent tool lists exclude what the seams say they exclude.
- **Validation-profile fidelity**: every worked profile and the profile index agree with the validation contract and binding format in `system/ai-context/methodology/validation-policy.md` and with the way `onboarding.md` tells the installer to use them.
  Compare each stated lesson, moment, primitive, command shape, rewrite boundary, ignored-artifact caveat, and `not applicable` case with those owners; report only a specific disagreement that would make the installer propose a nonconforming binding.
  Correct the profile to its governing contract; if the example demonstrates that the contract itself is wrong, mark the finding `Decision needed` rather than silently changing the owner.
- **Installer-vs-payload structural agreement**: every claim installation mechanics make about a payload artifact's content, sections, or placeholders is verified against the artifact.
- **Interview routing totality**: for each row in the Interview routing table (step 4), confirm the destination subject's Purpose accepts the content that row carries, checked against `system/ai-context/methodology/startup/general-catalog.md`'s Purpose column.
- **Report and handoff coherence**: the Finish and Upgrade report checklists ask only for things earlier steps actually produced, and every user-facing ask ends where the instructions say it must.

## Output Additions

In the template's `Inspection Ledger`, give the seam count, payload-file taxonomy count, validation-profile count, and the modes exercised by each state walk.
Use the named check above as the finding's `Defect class`.
Put the affected mode(s) (Onboard / Repair / Upgrade / Uninstall / Greenfield) and the exact seam, state branch, structural comparison, validation-profile-to-owner comparison, or path-action trace in `Audit proof`; a defect that only breaks Upgrade ranks below one that breaks every first install, at equal severity.
