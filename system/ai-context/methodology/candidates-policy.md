# Candidate-List Policy

The content rules for `../operational/candidates.md`: what a candidate is, how the list is disciplined, and how each entry is written and reconciled.
Ordinary work that only reads the candidate list for Selection does not need this file; it governs what may be written into the list, loaded when an entry is added, reconciled, or seeded.

A **candidate** is a follow-up or idea surfaced during work here, captured so it still makes sense later.
Each entry is a candidate, not an accepted task and not a plan.
The list is advisory input for Selection over Cairn-tracked work; it is not the project's authoritative backlog or issue tracker, which may live elsewhere.

## Discipline

- **Preserve unrelated items.** The list is a standing, multi-topic list.
  Acting on one prompt must not repurpose, narrow, or wipe it — leave items that aren't yours intact.
  Adding, refining, merging, or removing individual items is fine (a new idea may fold into an existing one).
- **No autonomous curation.** Items change only when the user or an AI flags follow-up work, the `task-selection-advisor` proposes and the user accepts, a `do <slug>` reconciles its own candidate as its work lands, or a task's Finalization reconciles the candidate its `define` picked up (both under Reconciling below).
  A read-only skill never writes the list — the invoker does, on the user's say-so.
- **Functional, not code.** Say what and why in functional terms; do not point at files or code — that goes stale, and the executor will find the code fresh at Definition anyway.
  A stable methodology pickup procedure is the exception: an entry may carry an `At pickup, follow ../methodology/<file>` handoff so resolving it re-enters that procedure — the ban is on volatile project references, which a methodology handoff is not.
- **Lightweight.** Enough to resurface cold, not a task definition — scope and acceptance are settled at Definition against current General, selected Situational, and repository evidence.
- **Capture for a cold reader.** The `task-selection-advisor` reads these later, cold — it does not run during Execution.
  So when an entry is captured mid-task ("remember this", "save for next"), include the triggering context ("came up while doing X; matters because Y") and tag it with the active task's slug — `(from: <slug>)` — so a later advisor can understand its provenance and use the tag as evidence-backed adjacency when relevant.

## Reconciling

Picking work up from a candidate never removes it — an abandoned `do` or `define` must leave its candidate intact:
- A `define` reconciles at Finalization: removed if fully covered, else trimmed to the remainder.
- A `do` has no Finalization, so it reconciles its own candidate in that same change: **fully done** — delete the entry outright; **partly done** — trim to the remainder; **uncertain** — leave it be for the advisor's hygiene pass.
  Fully done is judged against the stored body, re-read at reconcile time: every source, outcome, and remainder the entry names is accounted for in what landed, or the entry is trimmed to what is not — silence about a named item never counts as completion.
- The advisor's hygiene pass reconciles what pickup left: it proposes drops and trims against current evidence, applied by the invoker on the user's say-so.

The durable outcome lives in its General/Situational home or the commit — the list is a Selection surface, not a done-log, so a completed entry is deleted, never left as a tombstone — and any follow-up the work surfaces is a *separate* new candidate.
Cairn carries this pruning; the user is never asked to keep the list tidy by hand.

## Item Format

A pickup command — a verb and a stable slug — then a short title, optional light tags, and a functional body:
- `<verb> <slug>` — **<short title>** `(tag, tag)` <what and why, functionally — enough to make sense of it later>

The **slug** is the entry's handle — two to four kebab-case words (`ingest-readme`, `fill-project-knowledge`), assigned when the candidate is added and never changed.
(A single word reads as ordinary language in `do`/`define`, so two is the floor.)
A slug must be unique among the live entries only — no history lookup ever: a handle may recur across the project's life.
Keep it easy to type and say.

The **verb** leads the entry and is set when the candidate is added: `define` when taking the work up would reach for a brief, `do` when it is small and self-contained — and `do` when capture cannot yet tell, since a `do` can grow into a `define` at pickup (Brief-worthiness is defined in `ad-hoc.md`).
One verb, never both — the handle names a single command wherever it appears.
Unlike the slug the verb is a default, not fixed: Selection may revise it at pickup as scope shifts, and the user may always take the other.

Reuse tags lightly to group related candidates; don't build a taxonomy.
