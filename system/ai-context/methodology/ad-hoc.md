# Ad-Hoc Work

These rules apply when `../operational/task-brief.md` is at its placeholder and the request changes files; read-only questions and commands need nothing from here.

## The Floor

A brief is for work that needs to be **tracked** — it is not permission to touch the code.
Between tasks, small, low-blast changes may be made ad-hoc.
Ad-hoc work skips the *ceremony*, never the *checks*.

Six obligations bind every ad-hoc change:
- **Validation proportional to blast radius.** A quick fix skips the paperwork, not the tests.
  Scale validation to what the change can break: a trivial doc or comment fix may need little or nothing; a change to a schema, a source-of-truth doc, a contract, or shared behavior must run the checks its blast radius demands — the affected `focused-test` and a `static-check`, escalating to the full `verify` list when the `focused-test` and `static-check` cannot fully isolate what the change affects (`validation-policy.md` owns the primitives, `../operational/validation.md` the bindings).
- **The machine outside the worktree is not the change.** When the work needs a mutation beyond the repository — installing dependencies or toolchains, creating databases or services, writing outside the tree — ask in chat first, naming what would change and where, unless `../general/safety.md`, where the project has one, grants it under conditions that hold.
  A harness approval prompt is not that ask: it may be answered by the harness itself, never by the user.
- **The conversation is a source.** Before the first file-changing turn, read `knowledge-capture.md`: it owns what a turn must produce before it ends.
  Because ad-hoc work keeps no running record to hold what surfaces, every turn ends with that material landed, offered, or parked — never held only in chat.
- **Durable knowledge lands under the invariants.** The request authorizes exactly the content it names: the requested change lands directly in its General or Situational home, never re-confirmed — and so does any write the user has already confirmed in chat, a safety rail included.
  Knowledge the work surfaced beyond that — a durable write the request did not name, whether its substance came from the user or from the work — lands only through the one-time offer, never unproposed (defined in `knowledge-capture.md`, What to Listen For); a surfaced piece whose landing would require work outside the user's current request is parked as a candidate in `../operational/candidates.md` instead.
  The durable-doc invariants bind every such write — load each owner the write touches and apply its rules:
  - `candidates-policy.md` — when the write touches `../operational/candidates.md`: the entry format, and the list's discipline and reconcile rules;
  - `authoring.md` — for every durable write: the always-current scrub, no volatile identifiers, and the one-file/one-purpose test; and, when the write drafts instruction-bearing text, the modality ladder and the threshold-trigger rule;
  - `frontmatter.md` — when the write creates or revises a General or Situational file: the required fields, with a current `../situational/index.md` row for a Situational file, and a `../general/index.md` row for a new General file;
  - `general-knowledge.md` (The Index and the Catalog) — when the write would create or add to a General file: which file the statement belongs in, and the template that creates one where none holds it;
  - `situational-knowledge.md` (When a File Is Warranted) — when the write would create a new Situational file: whether it earns one.
- **Code-owned orientation stays aligned.** When ad-hoc work creates the project's first code, instantiate `../general/stack.md` from its catalog template in the same change so the next session does not have to rediscover the new system shape.
  When it changes technologies, major capabilities or pieces, or code/test placement, refresh that cache from the current tree in the same change so the always-loaded orientation does not lag.
  Read `general-knowledge.md` (The Index and the Catalog) before either write, and check the result against the tree.
- **A durable record.** Ad-hoc work's record is the commit — a clear message stating what changed and why.
  The commit may be made manually by the user or through an ordinary commit request.
  An ad-hoc fix may begin in a tree already holding unrelated or pre-existing work.
  Before committing:
  - classify what changed;
  - stage only this change's files — never sweep unrelated, generated, or private files in;
  - if the change cannot be cleanly separated from pre-existing state, stop and ask.

  Close by:
  - reporting the validation result;
  - naming the pending commit;
  - naming the natural next step when the work left one — a follow-up candidate it parked, by the single pickup command its entry carries (`../operational/candidates.md`), or `cairn:advise` to weigh it against the rest — and naming none when it left none, inventing no next step to fill the slot;
  - never committing unasked;
  - never reporting the work complete while the change sits uncommitted and unannounced.

  When work will not finish in this session, take this same close early:
  - stop adding scope;
  - report what stands — complete, half-done but safe as it is, or half-done and unlandable;
  - before the session ends, offer the remainder one home: a parked candidate or `define`.
  Nothing is undone ahead of the answer: a half-done piece that is safe as it stands — incomplete, not incorrect — lands in the pending commit rather than being reverted to be redone; revert only what cannot stand, and only once the fork is answered.
  Ad-hoc keeps no running record, so remainder state survives in no other form.

A hard framework contradiction — two methodology docs that disagree, or an instruction that cannot be satisfied as written — is captured to the methodology feedback log; classify and append following `methodology-feedback.md` — its Compliant-Agent Test and entry format.

## Brief-worthiness

A brief is worth reaching for — without being required — when the work:
- spans multiple sessions, agents, or machines;
- will be built on or need explaining later;
- has large or ambiguous scope a written boundary would keep from drifting or landing half-done;
- or carries the user's request for adversarial review, which runs against a brief.

When the user's ad-hoc request shows these signals, advise, then comply: say so and recommend doing it as a brief instead, with a one-line why.
If the user still wants it ad-hoc, proceed — and hold the validation floor regardless.
The test re-fires mid-flight at one exact trigger: the request named only documentation, and an edit is about to land in an executable input (code, a script, configuration a tool reads).
For a `do <slug>`, its entry is the request for this test.
Before that edit lands, say so once and offer the fork — finish the named scope and park the rest as a candidate, or `define` the grown work — then honor the choice; ad-hoc on the user's say-so holds the validation floor for what the work has become, not what was first named.

## Common Ad-Hoc Shapes

- **A candidate picked up with `do <slug>`** — resolve the slug against `../operational/candidates.md`; picking it up never deletes the entry — an abandoned `do` must leave it intact.
  As the work lands, reconcile the entry in the same change: **fully done** — delete it outright; **partly done** — trim it to the remainder; **uncertain** — leave it be for the advisor's hygiene pass.
  Defined in `candidates-policy.md`, Reconciling.
- **Filing a handed-over document** — `ingestion.md` owns the procedure; its between-task ceremony is the rules above.
- **Methodology edits** — changing the lifecycle, the skills, or the `ai-context/` layout is ad-hoc work too; one that adds, removes, or repurposes an Operational file loads `../operational/index.md` first, so the change respects the fixed, framework-owned manifest.
