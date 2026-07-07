# Knowledge Seeding

The post-install interview that fills General from what the user already knows.
This applies when you pick up the knowledge-seeding candidate; ordinary work never needs it.
Onboarding seeds the candidate on a first install; from there it is ordinary ad-hoc work.

## Nudge, Never Force

A subject with no file is a valid steady state, not unfinished setup: a General tier holding only what the project has actually said is the system working, not a job half done.
This interview exists for users who would rather talk than edit — it asks, drafts, and packages, so the user mostly confirms.
Editing General directly, or stating knowledge in ordinary chat as it comes up, is equally first-class; the interview is a third door into the same room, never the required one.
When the knowledge already lives in a document, offer ingestion (`ingestion.md`) instead of interviewing the content out of the user.
This also sets the order when a fresh project has both waiting: ingest what documents already cover first, then run this interview for what no document holds — intent, unwritten conventions, paid-for lessons.
If the user deleted the seeded candidate, it stays deleted — nothing re-seeds or re-offers it.

## Running It as Ad-Hoc Work

Pick it up as ad-hoc work, not a task — no brief and no task-delta Review.
A `define` pickup of this candidate still runs as `do` — say so rather than opening a task.
When a task is active, this candidate waits: seeding writes confirmed drafts directly to durable docs, which the active-task hold on durable writes forbids mid-task (`task-lifecycle.md`, Durable Changes) — leave the candidate intact and take it up once the task finalizes or is abandoned, never folded into it as an amendment.
The content is docs-only and human-authored, confirmed line by line as it is drafted, so the user's confirmation already is the review an independent pass would add; a brief would only wrap a conversation in a contract it does not need.
Confirmed drafts land **directly** in the General and Situational files, the way any between-task durable-doc edit does (`ad-hoc.md`): the durable-doc invariants still bind — valid frontmatter, a current `../general/index.md` or `../situational/index.md` row, and scrubbing any superseded reference to current.
The record is the commit, made when the user is ready.
The user can stop after any round: what is confirmed is already in the files.
On a stop:
- each unreached round becomes one candidate in `../operational/candidates.md`, carrying an `At pickup, follow ../methodology/knowledge-seeding.md, <Round>` handoff (the round's own section) so resolving it re-enters the interview rather than running as generic ad-hoc work;
- those per-round candidates replace the seeding candidate — they are its trim to the remainder (`candidates-policy.md`, Reconciling).

## How to Ask

- **Propose, then confirm.** Every question ships with a drafted answer from evidence — the tree, the README, the filled router sections — so the user edits a draft instead of facing a blank page.
  Read `authoring.md` before the first round: confirmed drafts land durable, so their wording follows the modality convention and the durable-doc invariants (Maintaining Durable Docs) bind them as any durable write.
- **Open with the map and the exit.** The first round's framing names the rounds ahead and says stopping is safe: confirmed content is already landed, and unreached rounds become candidates.
- **At most three questions per round.** If a round wants more, it is trying to become a project audit; keep it a conversation.
- **Never re-ask what onboarding answered.** Read each onboarding-recorded General answer from its named file where the project has one: the identity from `../general/charter.md`, the rails and grants from `../general/safety.md`, and the stack from `../general/stack.md`.
  Read validation bindings from `../operational/validation.md`.
  Re-opening a recorded answer to deepen it (the Charter round does) starts from what was recorded and asks whether it holds; it never asks the question as if it had never been answered.
- **"Don't know" is an answer.** Record it in the target file as an open question, plainly marked — a written open question is knowledge; a silently skipped one is a hole.
- **A sprawling answer is a task, not a longer round.** When an answer opens a topic too big to settle in conversation, offer to capture it as its own candidate in `../operational/candidates.md` and move on.

## The Rounds

Each round is named by the subject it fills; a confirmed draft for a subject the project has no file for yet creates that file from its template (`ad-hoc.md`, which routes the creation through `general-knowledge.md`).
Run them in order; skip any the user waves off — capture each skipped or unreached round as a candidate in `../operational/candidates.md`, the same as a stop.

### Charter — `charter.md`

Where the project has one, open with the one deliberate re-look at `../general/charter.md`: read its *What This Is* back to the user — "here is what onboarding recorded; is this what the project really is?"
Install-time answers are often confirmed in the rush of setup; now, with the system in place, the user can answer at leisure.
Then deepen into the charter's own questions: who it is for, whose needs win when they conflict, what good looks like, what it deliberately is not.
Where the project has one, offer the same re-look at the rails in `../general/safety.md`: a calm second glance at what the install rush may have rushed, not a deepening round like the charter's.
Boundaries are not re-litigated here because they are human safety *decisions* already recorded to the rails, not latent knowledge to draft; a wrong or missing rail is fixed by an ordinary "make that a rule" edit, not by re-interviewing.
Scope (`scope.md`) likewise gets no round of its own: what belongs to the project versus what is deferred emerges from the charter's *what it deliberately is not* and sharpens as tasks expose the edges, so it is filled as work reveals it, not interviewed cold.

### Architecture — `architecture.md`

Where the project has one, read the shape back from `../general/stack.md` — the pieces the survey already found — and ask the user to sort deliberate from accidental: which parts of it were chosen, and why; which just happened.
The reasons are the whole round: the shape is already written down and the tree will keep it current without anyone's help, so what is missing is only what the tree cannot show.
Record a why only where the user says there is one — an invented reason is worse than a missing one, because the next reader defends it (defined in `knowledge-capture.md`).
Ask for the oddities by name: the choice that looks like a mistake and is not, and what breaks if someone tidies it away.

### Conventions — `conventions.md`

Nominate from observed consistency: "every handler returns `Result` — law or accident?"
You nominate; the user legislates.
Only what the user confirms as law lands, each rule with its one-line why; a consistent accident is left unwritten.

### Glossary — `glossary.md`

Draft from the recurring domain nouns — the term a newcomer would misread, the word that means something narrower here than in the industry, the two names for the same thing.
The user confirms or corrects each one-line definition.

### Evidence — `evidence.md`

One question only: "do your sources of truth ever disagree — and when they do, who wins?"
On a no, nothing is created: the default order already settles what this project never argues about.
On a yes, record which source wins for which question.

### External Systems — New Situational Files

Ask for the systems that affect the project without being part of it — the upstream API, the shared database, the legacy system whose output must be matched.
For each: what is it, and where does truth about it live?
The pointer to where truth lives is the durable part; capture anything underdocumented as a deep-dive candidate in `../operational/candidates.md`, not more interview.
When an externality comes with a document — an API doc, a vendor guide — offer ingestion (`ingestion.md`) rather than asking the user to recite it.

### Hard-Won Lessons — Situational Files

Ask for the landmines and lessons already paid for: the thing that breaks under load, the invariant nobody wrote down, the mistake that must not be repeated.
Land these human-stated, not-yet-verified lessons in Situational as provisional: mark them so in prose, give them frontmatter defined in `frontmatter.md`, and add a `../situational/index.md` row.
Promote them to General only after verification clears its bar (`general-knowledge.md`, Promotion Rules).
Let `situational-knowledge.md`'s inclusion rule set granularity: a coherent slice earns its own file; a lone lesson folds into a related one rather than a stub of its own.

## Greenfield

On a greenfield install, direction material — what is being built, for whom, why this stack — is captured by the greenfield foundation task onboarding leaves open, as the decisions are made; this interview typically runs after that task finalizes and covers what its conversation never surfaced.
With no code to survey, the evidence-drafted rounds thin out: there is no `../general/stack.md` to read a shape back from, no consistency to nominate conventions from.
Lead with what the charter still lacks, and let the thinned rounds become candidates for when there is code to ask about.
