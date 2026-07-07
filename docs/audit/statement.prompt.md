Read `docs/audit/protocol.md` and follow it throughout.

You are running the statement audit of the Knowledge Cairn payload: one exhaustive occurrence pass plus a durable-file pass.

## Scope

The audited set is:
- `system/AGENTS.md`;
- `system/CLAUDE.md`;
- every Markdown file recursively beneath `system/ai-context/`;
- every `SKILL.md` directly beneath a skill directory in `system/.agents/skills/`.

## Build the Occurrence-Facing Load Map

For each in-scope file, record the frame it loads into and what that frame always co-loads, from `system/AGENTS.md` (Required Startup Context), each first-hop document, and each skill's Required Context.
Count as always co-loaded only what the frame mandates every time — never a task-selected General or Situational file whose presence varies.
For durable-doc conformance, inventory the in-scope files and templates whose installed role is a durable General, Situational, Operational, or Archive artifact.
Classify each as live, record, cache, archive, or template before applying the three durable classes below.
Methodology instructions, router files, and skill bodies are operational source text, not durable artifacts for those three classes.

## One Sentence Pass, Ten Tests

Inspect every sentence and every clause that can be evaluated separately for obligation, firing shape, reader value, placement, frame vocabulary, or template register once under the first seven defect definitions below.
Keep its sentence, neighbors, reader, and always-co-loaded context in hand throughout.

An occurrence can qualify under more than one shape or semantic class; report each transform once and show how the combined edit preserves every live obligation, condition, and ordering marker.

## Defect One — Clause Packing

A sentence packs discrete, independently violable obligations such that a pressured reader can drop a middle duty while retaining the surrounding duties.
An enumeration pinning one predicate ("material changes — new work items, changed criteria, new exclusions") is one rule's test, not packed obligations: no item can be independently obeyed or violated.
Emit a conversion only when you can state `Drop scenario:` and name the specific omitted duty and changed action.
Do not flag a short enumeration under one governing verb, required contents of one compact artifact, alternatives in user-facing prose, conditional branches, or genuinely interdependent reasoning whose clauses depend on one another's outcomes.
Convert packed parallel obligations into a list, preserving every condition and ordering marker; flattening a conditional into an always-do step is a regression.

## Defect Two — Firing-Condition Shape

A retained convention, anti-pattern, safety rail, preview, or guard whose firing moment is narrower than its file's load condition leads with that moment and then states the obligation.
A finding requires `Load condition:`, `Firing moment:`, and `Miss scenario:` naming the plausible wrong action a pressured reader takes because the narrower condition is buried, delayed, or left implicit in topical placement.
Do not flag a statement that binds whenever its file loads, orientation or reference content a reader deliberately consults, or a restrictive mode guard whose imperative must stop wrongful dispatch.
Move or recast only the firing condition.
Preserve the obligation's force, dependencies, and ordering.

## Defect Three — Dead Weight

An occurrence is dead weight when its deletion changes no action, decision, recognition test, scope boundary, or counter-instinct guard for its reader, and no named unsupplied destination reader needs it.
Descriptive prose, reasoning, reassurance, or downstream-consequence explanation fails this test unless it shapes how an action is performed or prevents a specific plausible wrong action.
Recognition criteria dressed as explanation, scope exemplars, validation or expected-result invariants, and shortcut guards can be load-bearing without an imperative.
Under doubt, keep.

A deletion proof is mandatory:
- for an explanatory clause attached to an instruction, complete `Without this clause, the reader still does <same action> because <quoted surviving instruction + file> supplies it — co-loaded via <frame>`;
- for standalone orientation, rationale, or reassurance that supplies no rule to survive, quote its immediate operative context and complete `Without this clause, <reader> in <load set> receives no less instruction or recognition guidance because <proof>`.

The absence of a surviving instruction is not itself proof: if the occurrence could qualify a nearby rule, define a later-used term, identify when a rule fires, or prevent a plausible wrong action, keep it.

## Defect Four — Semantic Locality

An occurrence is semantically mislocalized when it carries behavior or rationale worth retaining but its current document is not the conforming owner or load site.
For every finding, name the current reader and load set, the destination reader and conforming owner, the semantic value retained there, and the placement rule the current site violates.
A topically related destination is not a relocation proof.
If the destination already supplies the whole semantic value, do not relocate another copy there: the current occurrence is either needed independently or dead redundancy.
Confirm the destination loads whenever the value fires; if it does not, do not prescribe the move.
Relocate only when the proof passes, remove the original occurrence, and list the pointers, restatements, provenance markers, and ownership claims the move requires its applier to reconcile.
If only a human or maintainer acts on the rationale, move it to the relevant human-facing rationale only when you can name the decision it informs; otherwise trim it as dead weight.

## Defect Five — Frame Purity

A frame-purity defect introduces another frame's vocabulary or machinery to a reader who would otherwise never need it, most often by defining the current frame through what the other frame does not do.
Name the current frame and load set, quote the foreign term, name the frame that owns it, and state the wrong inference or reader burden its introduction creates.
Keep a boundary on the side that knows the concept; trim a dead negation rather than relocating it, and relocate retained behavior only when the destination frame and load moment are proved.

## Defect Six — Template-Stub Register

A bracketed template stub that describes the content its section will hold uses a descriptive noun phrase, not an imperative that becomes an accidental standing instruction when the template loads.
Quote the stub, identify the section's content genre, state the binding reading the imperative creates, and give the descriptive replacement.
Do not flag a section whose content is itself agent-facing rules — a safety rail, convention, or anti-pattern — because modality is the content there.
When the stub paraphrases a behavioral rule owned elsewhere, remove the paraphrase rather than polishing it into a second rule.

## Defect Seven — Exemplar Disagreement

An illustrative occurrence — a worked example, a quoted exemplar, a template's example text, a recognition cue's sample case — disagrees with the rule governing it: the example performs what the rule forbids, skips what it requires, or uses vocabulary the payload no longer defines.
A pattern-matching reader under pressure executes the example over the rule, so the divergence is what actually runs.
Quote the governing rule from its owner — grep for it when it lives outside the co-loaded set — and emit only when you can name the specific divergence; an example showing one conforming case among several the rule permits conforms.
The prescribed transform corrects the example to the rule; an example that exposes the rule itself as wrong is a `Decision needed`, never a silent rule-side fix.

## Durable-File Pass

Apply the next three classes only to the durable-artifact inventory derived above.
The protocol's fresh-placeholder and Archive caveats apply.
A record or cache follows its own maintenance mode rather than the live-doc rule.

## Defect Eight — Stale Live Occurrence

A live durable occurrence states a superseded fact as current, preserves a retired form as history or a tombstone, or contradicts the present owner that establishes current truth.
Report only with a `Maintenance class:` and grep-reproducible current-owner evidence; age, suspicion, or absence of a recent edit is not proof of staleness.
Exclude dated record entries and Archive history; classify lag behind a declared code source of truth as a cache miss, not as stale live prose under this class.
Rewrite or delete the stale occurrence, promoting only a still-live lesson into present-tense guidance.

## Defect Nine — Volatile Durable Identifier

A durable occurrence uses a generated local row, batch, run, or comparable volatile identifier as if a later reader can resolve it stably.
Quote the identifier, prove what regenerates or invalidates it, name the later lookup that fails, and replace it with a natural key, externally meaningful identifier, timestamp, command argument, or sanitized result path that survives that lookup.
Ordinary ephemeral state in a transient operational placeholder is outside this class.

## Defect Ten — Mixed-Purpose Durable File

A durable file fails the one-file/one-purpose invariant when two independently used purposes require different `type` values or different reader actions.
Name both purposes, their readers and uses, the incompatible `type` assignments, and the reader burden or wrong retrieval the combined file creates.
A `map` may span topics while remaining one routing purpose, and loosely related topics under one genuine purpose do not prove a split.
Prescribe the smallest topic × purpose split and the index, pointer, or metadata adjustments it requires.

## Output Additions

In the template's `Inspection Ledger`, summarize the occurrence-facing load map and show the durable-artifact inventory by maintenance class.
Use `clause packing`, `firing-condition shape`, `dead weight`, `semantic locality`, `frame purity`, `template-stub register`, `exemplar disagreement`, `stale live occurrence`, `volatile durable identifier`, or `mixed-purpose durable file` as the finding's `Defect class`.
For clause packing, put the before/after and `Drop scenario` in `Audit proof`; for firing-condition shape, put the load condition, firing moment, and `Miss scenario` there; for dead weight, put the deletion proof there and batch only same-file trims that share one deletion proof and have no cross-file repercussions; for semantic locality, put the current and destination readers/load sets, conforming owner, relocation proof, and cross-file repercussions there and never batch.
For frame purity, put the current frame/load set, foreign term and owning frame, and wrong inference or reader burden in `Audit proof`; for template-stub register, put the stub, section genre, binding reading, and replacement there; for exemplar disagreement, put the quoted example, the quoted governing rule with its owner's file:line, and the named divergence there.
For each durable class, put its required maintenance classification, owner or volatility evidence, affected later reader, and cross-file repercussions in `Audit proof`.
Never batch mixed-purpose findings or durable findings with different owners.
Within the common severity order, rank by the wrong action or reader burden the occurrence creates, not by ease of editing.
