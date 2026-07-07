Read `docs/audit/protocol.md` and follow it throughout.

You are running the onboarding-prose audit: one exhaustive occurrence pass for how an executing installer reads instructions, references other material, follows examples, and decides gated actions.

## Scope

Audit occurrences in exactly `onboarding.md`, `extensions/README.md`, and every Markdown file recursively beneath `adapters/`.
Open a referenced payload file beneath `system/` only to resolve a pointer or compare a locally stated payload rule with its owner; do not add that payload file's other occurrences to the pass.

## Build the Execution-Facing Occurrence Projection

Derive the reader and execution moment for each onboarding mode, phase, seam, and report step; each extension installation or uninstallation step; and each adapter invocation surface.
For each moment, record the source and target roots in force, the material already available, and any payload file or section the instruction brings into use.
Count sentences and clauses that can be evaluated separately for obligation, reader value, or placement by onboarding phase, extension procedure, and adapter.

## Inspect Each Occurrence Once

Test every sentence for clause packing and every binding clause for instruction force and firing-condition shape, then classify every separately evaluable clause under the first applicable semantic class below and finish that class's checks while its reader and moment are in hand.
When shape, force, and a semantic class qualify together, report one combined transform that preserves every live obligation.

1. **Pointer behavior.**
   An explicit file or section reference that changes loading, handoff, or provenance is a pointer: context uses `read` or `load`, handoff uses `follow`, and provenance uses `defined in`.
   A path directly created, updated, copied, compared, or deleted by its governing verb is an action operand, not a pointer.
   A same-file locator is navigation, not a pointer.
   Transcribe bare `see`, `per`, unexplained path parentheticals, and related-material references to the behavior they perform, or trim them when deletion changes no reader action.
   Verify the edge is needed at this reader and moment, its target supplies the procedure, ownership, or detail claimed, and its condition arrives before it is settled; relocate only with the destination reader and moment proved.
   Run the pointer checks only where the reference resolves mechanically.
   Do not flag an adapter body for omitting an invoker duty its `SKILL.md` states, nor for carrying the `SKILL.md` path as a bare parenthetical: the installed router binds reading the `SKILL.md` before every invoke or dispatch, and the path is that read's operand.
   A duty the `SKILL.md` does not state remains reportable.
2. **Payload-rule copy and fidelity.**
   A locally sufficient restatement of a payload-owned rule carries `defined in <target>`.
   Diff the local obligation, force, and modality against its owner, and verify the installer actually needs the local statement at this moment.
   After the owner diff, judge the local occurrence's intrinsic force under instruction force below.
   If no local restatement is needed, trim statement and marker together; if the frame's procedure requires loading the payload owner, report the missing context edge under pointer behavior.
   Inspect the Interview routing table only for its declared copies and owner markers.
3. **Action-gate determinacy.**
   Apply the threshold test, including its exceptions, to every vague word controlling classification, mode, escalation, reconciliation, validation, disposition, or another installer-controlled action.
   Every finding names its pin trace and the wrong branch or action a variable reading permits.
4. **Instruction force.**
   Inspect binding statements against the modality ladder and collision-response axis.
   Report under-binding only when the loaded wording permits an optional or descriptive reading that changes an install action under delivery pressure; report decorative caps on a preference and a caps gate whose site omits its stop-and-ask.
   Every under-binding finding gives the weaker reading and intent evidence or `intent undeterminable`; every fix is marked as transcription or a decision about the rule.
5. **Firing-condition shape.**
   An instruction whose firing moment is narrower than its onboarding phase, extension procedure, or adapter invocation leads with that moment and then states the obligation.
   Emit only with `Load condition:`, `Firing moment:`, and `Miss scenario:` naming the wrong installer or adapter action a pressured reader takes because the condition is buried, delayed, or left implicit in topical placement.
   Do not flag an instruction that binds throughout its enclosing execution moment, orientation or reference content a reader deliberately consults, or a restrictive adapter-mode guard whose imperative must stop wrongful dispatch.
   Move or recast only the firing condition.
   Preserve the obligation's force, branches, dependencies, and ordering.
6. **Clause packing.**
   A sentence packs discrete, independently violable obligations only when a pressured installer can drop a named duty while retaining the surrounding ones.
   Emit only with a `Drop scenario` that names the omitted duty and changed install action; one predicate's examples, one artifact's compact contents, alternatives, conditional branches, and interdependent reasoning stay prose.
7. **Exemplar disagreement.**
   An illustrative occurrence — a worked example, a sample path or command, a template's example text, a quoted report line — disagrees with the rule governing it: the example performs what the rule forbids, skips what it requires, or uses vocabulary the corpus no longer defines.
   A pattern-matching installer executes the example over the rule, so the divergence is what actually runs.
   Quote the governing rule from its owner — an installer section, or the payload file the scope lets you open — and emit only when you can name the specific divergence; an example showing one conforming case among several the rule permits conforms.
   Correct the example to the rule; an example that exposes the rule itself as wrong is a `Decision needed`, never a silent rule-side fix.
8. **Frame purity.**
   Apply this class only to an adapter body as a post-install entry frame.
   Report when it introduces another frame's vocabulary or machinery to a reader who would otherwise never need it, most often by defining the adapter frame through what another frame does not do.
   Name the adapter frame and load set, quote the foreign term, name the frame that owns it, and state the wrong inference or reader burden its introduction creates.
   Keep a boundary on the side that knows the concept; trim a dead negation, and relocate retained behavior only when the destination frame and invocation moment are proved.
9. **Dead weight.**
   Trim only with proof that deletion changes no install action, decision, recognition test, mode boundary, shortcut guard, or adapter behavior for this reader, and no named unsupplied destination reader needs the clause.
   A binding restatement or pointer is decided by its earlier class, not relabeled dead weight.
10. **Semantic locality.**
   Relocate retained non-pointer, non-copy material only when the current reader does not need it and a named destination reader, conforming owner, and load moment do.
   Topical relatedness is not proof; if the destination already supplies the whole value, trim the source rather than creating another copy.

## Output Additions

In the template's `Inspection Ledger`, summarize the mode, phase, extension-procedure, and adapter projection and give sentence/clause counts for each.
Use `pointer behavior`, `payload-rule copy and fidelity`, `action-gate determinacy`, `instruction force`, `firing-condition shape`, `clause packing`, `exemplar disagreement`, `frame purity`, `dead weight`, or `semantic locality` as the finding's `Defect class`, joining class names when one combined transform closes multiple defects in the same occurrence.
In `Audit proof`, include the reader and execution moment plus the class-specific evidence: edge kind/condition and destination proof; owner diff and reachability; `Pin trace` and `Fail-direction`; weaker reading and intent evidence; load condition, firing moment, and `Miss scenario`; `Drop scenario`; the quoted example, governing rule with its owner's file:line, and named divergence; adapter frame/load set, foreign term and owning frame, and wrong inference or reader burden; deletion proof; or current/destination readers, owner, load moment, and repercussions.
