# Candidates

A standing list of **candidates** — follow-ups and ideas surfaced during work here, captured functionally (what and why, not code) so they still make sense later.
Each entry is a *candidate*, not an accepted task, and not a plan.

This is **not** your project's authoritative backlog or issue tracker (that may live elsewhere) — only what surfaced in Cairn-tracked work, as advisory input for Selection.
It does not override `baseline.md`.
The `task-selection-advisor` skill reads it as one input and reports options for the user to decide from.

## Discipline

- **Preserve unrelated items.** This is a standing, multi-topic list.
  Acting on one prompt must not repurpose, narrow, or wipe the file — leave items that aren't yours intact.
  Adding, refining, merging, or removing individual items is fine (a new idea may fold into an existing one).
- **No autonomous curation.** Items change only when the user or an AI flags follow-up work, or the advisor proposes and the user accepts.
  A read-only skill never writes here — the invoker does, on the user's say-so.
- **Functional, not code.** Say what and why in functional terms; do not point at files or code — that goes stale, and the executor finds the code fresh at Definition.
- **Lightweight.** Enough to resurface cold, not a task definition — scope and acceptance are settled at Definition, against `baseline.md` and current evidence.
- **Capture for a cold reader.** The task-selection-advisor reads these later, cold — it does not run during Execution.
  So when you capture mid-task ("remember this", "save for next"), include the triggering context ("came up while doing X; matters because Y") and tag it with the active task's slug — `(from: <slug>)` — so the advisor can place it and, under its default continuity lens, surface it as a follow-up of that thread.
- **Reconciled against evidence, never on pickup.** Picking work up from a candidate never removes it — an abandoned `do` or `define` must leave its candidate intact.
  A `define` reconciles at Finalization (removed if fully covered, else trimmed to the remainder).
  A `do` has no Finalization, so it reconciles its own candidate in that same change: **fully done** — delete the entry outright; **partly done** — trim to the remainder (optional — the advisor reconciles it otherwise); **uncertain** — leave it be for the advisor's hygiene pass.
  The durable outcome lives in its General/Situational home or the commit, never parked in the candidate list — a Selection surface, not a done-log — and any follow-up the work surfaces is a *separate* new candidate.
  Delete keeps the live list current — the completed work's record is the commit and its durable home, not a tombstone here.
  Cairn carries this pruning; the user is never asked to keep the list tidy by hand.

## Item format

A stable slug, a short title, optional light tags, and a functional body:

- `<slug>` — **<short title>** `(tag, tag)` <what and why, functionally — enough to make sense of it later>

The **slug** is the entry's handle — two to four kebab-case words (`ingest-readme`, `fill-general`), assigned when the candidate is added and never changed.
(A single word reads as ordinary language in `do`/`define`, so two is the floor.)
Unique among the live entries only — no history lookup ever: a handle may recur across the project's life.
It is how the entry is invoked: `do <slug>` picks it up as ad-hoc work, `define <slug>` opens Definition, and either resolves against this file from any chat (see `../../AGENTS.md`, Task Lifecycle).
Keep it easy to type and say.
Reuse tags lightly to group related candidates; don't build a taxonomy.

## Items

<!-- append below; keep unrelated items intact -->
