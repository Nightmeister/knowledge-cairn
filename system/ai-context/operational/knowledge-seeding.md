# Knowledge Seeding

The post-install interview that fills the General starting points from what the human already knows.
**Load this when you pick up the knowledge-seeding candidate**; ordinary work never needs it.
Onboarding seeds the candidate on a first install; from there it is ordinary ad-hoc work — surfaced by the advisor like any candidate, picked up without a brief, its drafts confirmed inline and committed like any ad-hoc change.
Onboarding's commit installed the system; this work's commit records the user's knowledge — and a separate commit, not a separate phase, is all that separation needs.

## Nudge, never force

An unfilled starting point is a valid steady state, not unfinished setup: nothing nags about it, and running on the generic files is a supported way to use the system, not a shortfall being put up with.
This interview exists for humans who would rather talk than edit — it asks, drafts, and packages, so the human mostly confirms.
Editing the starting points directly, or stating knowledge in ordinary chat as it comes up, is equally first-class; the interview is a third door into the same room, never the required one.
When the knowledge already lives in a document, offer ingestion (`ingestion.md`) instead of interviewing the content out of the human.
This also sets the order when a fresh project has both waiting: ingest what documents already cover first, then run this interview for what no document holds — intent, unwritten conventions, paid-for lessons.
If the user deleted the seeded candidate, it stays deleted — nothing re-seeds or re-offers it.

## Running it as ad-hoc work

Pick it up as ad-hoc work, not a task — no brief, no review gate.
The content is docs-only and human-authored, confirmed line by line as it is drafted, so the human's confirmation already is the review an independent pass would add; a brief would only wrap a conversation in a contract it does not need.
Confirmed drafts land **directly** in the General and Situational files, the way any between-task durable-doc edit does (`../task-lifecycle.md`, Durable Changes): the promotion package is bypassed, but its invariants still hold — valid frontmatter, a current `../situational/index.md` row, and scrubbing any superseded reference to current.
The record is the commit, made when the user is ready — there is no Finalization gate to clear.
The user can stop after any round: what is confirmed is already in the files, and each unreached round becomes one candidate in `candidates.md` so it can resurface later.
A stop is a decision, not a failure.

## How to ask

- **Propose, then confirm.** Every question ships with a drafted answer from evidence — the tree, the README, the filled router sections — so the human edits a draft instead of facing a blank page.
- **At most three questions per round.** If a round wants more, it is trying to become a project audit; keep it a conversation.
- **Never re-ask what onboarding answered.** Project Identity, Hard Boundaries, Sanctioned Operations, and the validation bindings are already recorded in `../../AGENTS.md` and `validation-commands.md` — read them there.
  Re-opening a recorded answer to deepen it (the Charter round does) starts from what was recorded and asks whether it holds; it never asks the question as if it had never been answered.
- **"Don't know" is an answer.** Record it in the target file as an open question, plainly marked — a written open question is knowledge; a silently skipped one is a hole.
- **A sprawling answer is a task, not a longer round.** When an answer opens a topic too big to settle in conversation, offer to capture it as its own candidate in `candidates.md` and move on.

## The rounds

Each round is named by the file it fills.
Run them in order; skip any the user waves off — a skipped or unreached round becomes a candidate in `candidates.md`, the same as a stop.

### Charter — `../general/project-charter.md`

Open with the one deliberate re-look: read the Project Identity section of `../../AGENTS.md` back to the user — "here is what onboarding recorded; is this what the project really is?"
Install-time answers are often confirmed in the rush of setup; now, with the system in place, the human can answer at leisure.
If the charter's *What this is* already holds content but says less than the router, fold the router's surplus down as part of this re-look — the charter is the owner and is never thinner than its summary.
Then deepen into the charter's own questions: who it is for, whose needs win when they conflict, what good looks like, what it deliberately is not.
Offer the same re-look at Hard Boundaries: a calm second glance at what the install rush may have rushed, not a deepening round like the charter's.
Boundaries are not re-litigated here because they are human safety *decisions* already recorded to the rails, not latent knowledge to draft — their soundness is a judgment the human already made, not a completeness gap to mine, so this round's deepening machinery is the wrong instrument for them; a wrong or missing rail is fixed by an ordinary "make that a rule" edit, not by re-interviewing.

### System map — `../general/system-map.md`

Draft the shape from the tree: the major pieces, one line of responsibility each.
The human's job is to sort deliberate from accidental — which parts of the shape were chosen, and why; which just happened.
Record the why only where the human says there is one: the reasons are what the tree cannot show, and an invented reason is worse than a missing one.

### Conventions — `../general/conventions.md`

Nominate from observed consistency: "every handler returns `Result` — law or accident?"
You nominate; the human legislates.
Only what the human confirms as law lands, each rule with its one-line why; a consistent accident is left unwritten.

### Glossary — `../general/glossary.md`

Draft from the recurring domain nouns — the term a newcomer would misread, the word that means something narrower here than in the industry, the two names for the same thing.
The human confirms or corrects each one-line definition.

### Evidence order — `../general/evidence-hierarchy.md`

One question only: "do your sources of truth ever disagree — and when they do, who wins?"
On a no, the shipped default order stands and the file is not touched.
On a yes, record the project's own order in that file's "This project's own order" section — which source wins for which question.

### Externalities — new Situational files

Ask for the systems that affect the project without being part of it — the upstream API, the shared database, the legacy system whose output must be matched.
For each: what is it, and where does truth about it live?
The pointer to where truth lives is the durable part; anything underdocumented becomes a deep-dive candidate in `candidates.md`, not more interview.
When an externality comes with a document — an API doc, a vendor guide — offer ingestion (`ingestion.md`) rather than asking the human to recite it.

### Paid-for discoveries — Situational stubs

Ask for the landmines and lessons already paid for: the thing that breaks under load, the invariant nobody wrote down, the mistake that must not be repeated.
Each lands as a small Situational file with honest provenance — stated by the human, not yet verified against the code — marked so in its prose, with frontmatter per `../frontmatter.md` and a row in `../situational/index.md`.

## Greenfield

On a greenfield install, direction material — what is being built, for whom, why this stack — is captured by the greenfield initiation task onboarding leaves open, as the decisions are made; this interview typically runs after that task finalizes and covers what its conversation never surfaced.
With no code to survey, the evidence-drafted rounds thin out: there is no tree to draft a system map from, no consistency to nominate conventions from.
Lead with what the charter still lacks, and let the thinned rounds become candidates for when there is code to ask about.
