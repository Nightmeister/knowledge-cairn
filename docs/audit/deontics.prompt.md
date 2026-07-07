Read `docs/audit/protocol.md` and follow it throughout.

You are running the deontics audit of the Knowledge Cairn payload: every statement's deontic force as read, checked against the modality ladder and its collision-response axis.

## Scope

The audited set is exactly:
- `system/AGENTS.md`;
- `system/CLAUDE.md`;
- every Markdown file recursively beneath `system/ai-context/`;
- every `SKILL.md` directly beneath a skill directory in `system/.agents/skills/`.

## Hunt

- **Under-binding (Group A):** a binding statement a pressured reader could take as optional or descriptive — a rule in `should` or hedged phrasing, and bare present readable as a description of typical flow rather than an obligation.
  Test delivery-pressure realism for the weakest reader, not mere constructibility.
  Use a weakest reader that follows explicit local instructions but does not supply the bare-present binding convention on its own.
  For bare present, the ability to construct a non-binding reading is insufficient.
  Ask whether that reader, under delivery pressure and with the loaded section header, adjacent imperatives, never-tails, and enclosing procedure, would adopt the weaker reading and thereby corrupt durable state, task-delta integrity, a user-facing guarantee, or a cross-session resume.
  Mark the occurrence only when the answer is yes.
  An imperative sibling commanding the same act, a binding section frame, or a named-alternative tail forecloses the weaker reading; the exclusions below apply this test.
  Report every candidate, including low-confidence candidates, with confidence stated; this class overrides the protocol's verified-finding emission floor.
  It is not a candidate when:
  - it is an imperative-equivalent bare-present rule addressed to the executing reader ("the agent records X", "Finalization appends") — the default register, foreclosed by its own imperative form;
  - its binding form is owned at a single enforcement site elsewhere and this is a descriptive mention of it — hardening the mention duplicates enforcement;
  - it states a genuine default in words ("prefer X over Y", "by default …") or a ranked preference ("prefer the source tree over documentation" states an evidence ordering) — the sanctioned default form, not a soft marker; deviation is permitted, so its consequence bound fails;
  - it defines what a thing is or is not — a role, a category, a boundary ("each entry is a candidate, not a plan"; "Situational is not a run log") — that is the concept being oriented, not a condition an author maintains;
    the markable case is a maintainable invariant an author can violate ("one `type` per file"), not a definition.
  For each candidate, record the intent evidence — the corpus signal (an enforcement site, a rationale tail, a sibling statement) establishing the statement was meant to bind — or state `intent undeterminable`.
- **Over-marking:** decorative caps — a `MUST` on a preference — that dilutes the interrupt marker where it is load-bearing.
- **Collision legibility:** a caps **gate** whose site does not state its stop-and-ask; an ordinary rule whose surroundings invite silent deviation or nominal satisfaction.
  A caps invariant needs no restatement — its collision response is the inherent "do not violate"; do not flag an invariant for lacking a per-site stop, and do not propose a new failure-handling path as if it were transcription.

## Do Not Flag

- The caps marker is one-way: an invariant-force rule in lowercase or bare present conforms; "invariant not in caps" is never a finding.
- `should` as counterfactual or expectation ("should have interrupted") conforms.
- The deliberate vocabularies: the task-brief template's caps declaration and frontmatter's force ladder.

## Output Additions

In the template's `Inspection Ledger`, give per-file counts of binding statements inspected and candidates emitted.
Use `Group A — under-binding`, `Group B — over-marking`, or `Group B — collision legibility` as the finding's `Defect class`.
For Group A, put the weaker reading, intent evidence or `intent undeterminable`, and confidence in `Audit proof`.
Propose every fix as a local transcription using the ladder's own tools: re-subject the sentence to its actor where the document's addressee is unique; `must` for stative grammar and third-person duties; a never-tail where the wrong alternative is nameable; caps only where the reserve qualifies.
A fix backed by intent evidence transcribes what the text already meant; one without decides the rule itself — mark each item as one or the other, and never present the deciders as batch-appliable.
