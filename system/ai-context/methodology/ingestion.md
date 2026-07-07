# Document Ingestion

The standing procedure for filing a source's content where it belongs — a single source, or many swept at once.
This applies when a caller hands ingestion a source to file — a repo file, a directory, a URL, an attachment — whether the caller is the user ("I have this doc about the project, put things where they belong") or a procedure driving ingestion as one step of a larger job.
It is available at all times, between tasks or during one — a standing feature, not a one-time setup step.
Its input is one source or many at once; its output is one routing table — a soft cap of about ten rows, the count a caller can weigh at once — plus, when the sweep holds more than that, a plain report of what it did not reach, for the caller to act on.
The promise is triage with a gate: every piece is classified and routed only on the user's approval, nothing is merged silently, and the job never turns into "let me restructure your document" — the source is filed, not rewritten.
Its floor: every ingestion must land *strictly more* than the trivial alternative — registering the document in an index with a one-line description (and frontmatter, if `.md`).
A pass that does no better than that is filing, not ingestion.

## The Procedure

1. **Read the source** in full.
2. **Split it by meaning** — pieces that each say one thing, not pages or paragraphs.
3. **Classify every piece twice** — where it lands, and how much it can be trusted (both below).
   When the split holds any piece bound for a durable home — a General or Situational file — read `general-knowledge.md`, `situational-knowledge.md`, and `frontmatter.md` first: the promotion test, the earns-a-file test, and the metadata schema decide where each piece lands and in what shape, so routing built without them is approved before its own doctrine loads.
   A pass that lands nothing durable — only skips and candidates — needs none of them.
4. **Frame it, then present one routing table.**
   Read `authoring.md` before drafting the rows' **Durable result** text: what lands durable is instructions a future agent reads, under the invariants binding every durable write.
   The frame opens the response:
   - name the sources you read and confirm nothing is edited yet;
   - say what this ingestion does and why — it files what the source states into Cairn's durable knowledge so later work reads it from one place instead of re-deriving it;
   - since this may be the reader's first look inside the knowledge base, gloss each destination the table uses in a few words (General: broad, often-loaded project truth — charter, conventions, glossary; Situational: load-on-demand slice knowledge; a candidate: deferred work; skip / pointer: deliberately not made durable).

   Then the table:
   - four columns: **Source piece** (what the source states), **Routes to** (a General file, a Situational stub, a candidate, or skip), **Trust** (vouched → lands as stated / inferred → marked as your read / stale → cleanup candidate), and **Durable result** (the exact text or change it would land);
   - a row only for each piece that *lands* somewhere durable (the decisions worth the user's eye); everything skipped is named together on one line ("skipped as furniture / code-owned / historical: …"), never a row each;
   - length tracks what is worth keeping, not the source's length: a short furniture-heavy file is a short table, and a long one is still a short table plus a pointer and a mine-candidate — never a row-per-paragraph transcript;
   - for a piece that writes prose — a charter paragraph, a convention — the Durable result column must carry the wording itself, so the user approves what lands, not just that it routes.

5. **Apply only on a later approval.** A pickup or request authorizes the ingestion pass, not its writes.
   You MUST NOT edit any file in the turn that first presents the table: end that turn on the approval question — inviting reshaping, not just assent, since the table is a proposal and "I'd file that differently" is the feedback the gate exists for — and apply only what the user's reply approves or amends.
   A procedure driving ingestion may relocate this approval to its own gate — onboarding, for one, folds the sweep's table into the install report and reviews it at the single commit that ends onboarding — as long as the table still reaches the user before anything is final and nothing merges silently.
   On approval, apply the routing per Ceremony (below).
6. **The source stays put by default** (below) — raise removing it only when there's a real reason, and never remove it silently or by assumption.

A **large source is not a large routing.** A source is *large* when its durable pieces would overflow the single ~10-row routing table (the soft cap above); ingest it as:
- a reference pointer — a Situational stub with a Use When, trust marker, and provenance (`The Source File` below);
- plus the General-level pieces that are *obviously* durable, distilled now;
- any contradiction with recorded knowledge still gets its table row now (Special rows below) — never deferred to the mine;
- deferring only the exhaustive, non-obvious mine, as one candidate in `../operational/candidates.md` ("mine `<doc>` for durable knowledge").

This keeps a big document's ingestion a small, direct `do` — and the Use When, the trust call, and the obvious durables are what clear the floor above; a bare pointer would not.

**A sweep of many files is batched by the table, not the directory.** Sweeping several files at once, route the highest-value pieces first and stop at the soft ten-row cap; then report which files you reached and which still wait — "filed A, B, C; D–H need another pass" — and stop there, neither looping nor deciding the waiters' fate.
The caller continues with the next batch or defers them; if they defer, leave a Situational pointer to the sources (they stay in the tree, found on demand) plus one mine-candidate for the pass still owed.
The only call ingestion always makes is *what fits this table*; the loop is the caller's.

**A heavy sweep may run in a subagent.** Reading the sources in full may bury the caller's own working context — its active task state, the durable docs it has loaded, or the conversation it needs to keep working.
Run inline when the read would displace none of these.
When it would displace any, name which and dispatch ingestion to a subagent.
At dispatch:
- tell the subagent to follow this `ingestion.md` procedure;
- tell it to read `startup/general-catalog.md`, `../general/index.md`, and `../situational/index.md` as its starting context;
- name the sources it reads in full at step 1, rather than loading them into the dispatch.

Working in that fresh context, the subagent must return only the proposed table and the remainder report.
After the user's approval, apply the routing exactly as an inline pass would — the read-then-propose-then-apply gate holds either way.
The starting context is not a sandbox: the subagent still makes every later read this procedure mandates as it reaches it — the routing doctrine at classification (step 3), `authoring.md` before the **Durable result** text (step 4), and, at Ceremony, the frame owner it applies under (`ad-hoc.md` or `task-lifecycle.md`).
This is optional, and unnecessary when the caller already holds the sources in context.

## Where a Piece Lands

Route each piece by the question it answers:

| The piece says… | Routes to |
|---|---|
| broad project truth — what the project is, why the system is shaped and flows as it does, a rule no tool enforces, who wins when sources disagree, what belongs to the project now, what a term means here | that subject's General file, the File its `startup/general-catalog.md` row names: match the piece against the catalog's Purpose column, and where the project has no file for that subject yet, create one from its template |
| never do X / it's fine to X | `../general/safety.md` |
| slice-specific detail — a mapping, an external system, an investigation | a Situational stub that earns its place, with frontmatter and a row in `../situational/index.md` |
| work someone should do | a candidate in `../operational/candidates.md` |
| an unanswered question | an Open Item in the file it belongs to |
| implementation detail the code already owns | **not ingested** — the table says "code owns it"; where a cache mirrors it, say so — `../general/stack.md` is refreshed from the tree, never ingested from a source |
| how things used to be | **skipped** — the table says "historical" |
| project governance, legal, or community process — license, contribution/community docs, maintainer, funding, badges, homepage | **skipped, or one pointer** — repo furniture, not working knowledge (see below) |

**Special rows:**
- A piece that contradicts recorded knowledge is a table row of its own — "contradicts <the recorded rule> — resolve which way?" — never a silent merge; the recorded rule holds until the user resolves it.
- A **descriptive** source claim that current repository reality contradicts — a statement of what the system does that the code shows it does not — is stale: skip it, never ingesting a wrong claim as truth, and if the source itself is worth fixing, seed that as its own candidate — ingestion files the source, it never repairs it.
- A **normative** claim the code fails — a requirement or contract the source says must hold — is a table row of its own: "code does not comply — requirement to keep, or doc to retire?"; the user resolves it, never the ingestion.
- Residue that fits nowhere is named explicitly in the table and seeded as one mine-candidate in `../operational/candidates.md` ("the rest of `<doc>` — worth mining?"), never forced into a home.

**The write boundary.**
Ingestion writes only to durable **content** — the General and Situational documents, `../operational/candidates.md`, and the index rows a new file requires (a `../situational/index.md` row, a `../general/index.md` row).
Never edit a methodology doc beyond those index rows — the tier READMEs' doctrine, `task-lifecycle.md`, the skills, and the templates are methodology-owned, and a local edit there becomes drift the next upgrade must reconcile.

**What earns General.**
Route to General only what passes its Promotion Rules — the every-frame-benefit test: would most work gain from having this always loaded?
The project's purpose and who it serves — its role and fit expectations, not a customer persona — clear that bar easily; they calibrate decisions across the work.
When a user-facing piece might carry downstream developer impact, let the test settle it: clear every-frame gain → General; otherwise skip it, or give it a Situational home loaded on demand — never force it onto every task on a maybe.
Mine a governance doc such as `CONTRIBUTING` for the durable *rules* inside it — tests required, the style guide — and skip the *process* wrapped around them.

**No manufactured content.**
Do not manufacture content to fill a destination the source does not feed: a user-facing README states what the project is built with and rarely why any of it was chosen, so ingesting one may fill the charter and still create no `architecture.md`.
Thin sourced content is honest, but absence is not content: omit an unreached section instead of furnishing it or narrating its thinness (defined in `authoring.md`, No Invented Empty Sections).
A subject gets a file when a source that actually carries its content is ingested, or the seeding interview draws it out of the user.

## How Much a Piece Can Be Trusted

The same table carries the second call, per piece:
- **The user vouches for it as current truth** — lands as stated.
- **Plausible but unverified — including anything the ingestion infers or extrapolates beyond what the source states** (a priority, a boundary, a "what good looks like" the source only implies):
  - lands with the doubt visible: marked in the prose as the agent's read, or a to-verify candidate in `../operational/candidates.md`;
  - extrapolate enough to make the start useful, but never let inference wear the certainty of a sourced fact — a README that says "GTD app, back up your data" does not itself assert "users first, correctness beats speed";
  - the foundation must show what to review, not invite blind trust.
- **Stale or historical** — skipped; durable docs hold current truth only.

When a piece could be any of the three, the row says so and the user decides — settling trust is exactly what the gate is for.

## External-System Material

The canonical case: an API doc for a system the project will integrate soon.

- The system's behavior lands as Situational stubs with `source_of_truth: external`; record their provenance — the document's title and version (or URL) and the ingestion date — so a later agent knows what to re-verify and where.
- The **intent to integrate** is a candidate, never durable truth: durable docs never claim a planned thing exists.

## Ceremony

Ingestion invents no ceremony of its own; the existing rules govern — `ad-hoc.md` between tasks, the lifecycle's Off-Brief guard during one (`task-lifecycle.md`):
- **Between tasks, a small approved routing** is applied directly, honoring `ad-hoc.md`'s durable-doc invariants — "directly" contrasts with the during-task deferral below, never with the approval, which step 5 puts before every apply.
- **Between tasks, a large routing wants a brief** — Brief-worthiness (defined in `ad-hoc.md`) favors a brief for work such as rewriting several General files, so recommend one; it is work worth tracking.
- **During an active task**, ingestion is an off-brief request — follow `task-lifecycle.md`, Off-Brief Requests, and apply nothing until the user picks a way forward.
  Folded into the brief, apply the approved routing by destination:
  - its `../operational/candidates.md` rows land at once;
  - its General and Situational outputs and any index rows they require wait for the Finalization boundary — follow `task-lifecycle.md`, Durable Changes.

## The Source File

The source stays where it is by default — ingestion files a copy of its meaning; it never touches the original.
For an ordinary tracked repo doc that is the whole story: it stays, and there is nothing to decide — state it plainly if at all ("`../README.md` stays in place"), never as a recommendation weighed against removing it.
Raise its handling **only when removal is genuinely on the table** — a scratch or temporary file, or a real duplicate the user might want gone now that its content is filed — and then offer the choice, nothing removed unless the user picks it and never silently:
- **Keep it as a reference artifact.** A Situational stub owns the pointer to it, with a Use When, so it stays findable without being loaded by default.
- **Distill and discard.** The routed pieces are the surviving content, and provenance survives in the distilled stubs.
  When the source is not in git, say plainly that discarding is irreversible before doing it.

When another tool still reads the file (the `.cursorrules` case), flag the duplication as a standing risk and seed a consolidation candidate; otherwise it simply stays.
