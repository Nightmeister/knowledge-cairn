# Document Ingestion

The standing procedure for filing a source's content where it belongs — a single source, or a whole scope swept at once.
**Load this when a caller hands ingestion a source to file** — a repo file, a folder, a URL, an attachment — whether the caller is the user ("I have this doc about the project, put things where they belong") or a procedure driving ingestion as one step of a larger job.
It is available at all times, between tasks or during one — a standing feature, not a one-time setup step. Its input is one source or a whole scope at once; its output is one routing table — a soft cap of about ten rows, the count a caller can weigh at once — plus, when the scope holds more than that, a plain report of what it did not reach, for the caller to act on.
The promise is triage with a gate: every piece is classified and routed only on the user's approval, nothing is merged silently, and the job never turns into "let me restructure your document" — the source is filed, not rewritten.
Its floor: every ingestion lands *strictly more* than the trivial alternative — registering the document in an index with a one-line description (and frontmatter, if `.md`). A pass that does no better than that is filing, not ingestion.

## The procedure

1. **Read the source** in full.
2. **Split it by meaning** — pieces that each say one thing, not pages or paragraphs.
3. **Classify every piece twice** — where it lands, and how much it can be trusted (both below).
4. **Frame it, then present one routing table.** Open by naming the sources you read and confirming nothing is edited yet; then say what this ingestion does and why — it files what the source states into Cairn's durable knowledge so later work reads it from one place instead of re-deriving it — and, since this may be the reader's first look inside the knowledge base, gloss each destination the table uses in a few words (General: broad, often-loaded project truth — charter, conventions, glossary; Situational: load-on-demand slice knowledge; a candidate: deferred work; skip / pointer: deliberately not made durable). Then the table — but a row only for each piece that *lands* somewhere durable (the decisions worth the user's eye); everything skipped is named together on one line ("skipped as furniture / code-owned / historical: …"), never a row each.
The table's length tracks what is worth keeping, not the source's length: a short furniture-heavy file is a short table, and a long one is still a short table plus a pointer and a mine-candidate — never a row-per-paragraph transcript.
The table has four columns: **Source piece** (what the source states), **Routes to** (a General file, a Situational stub, a candidate, or skip), **Trust** (vouched → lands as stated / inferred → marked as your read / stale → cleanup candidate), and **Durable result** (the exact text or change it would land).
For a piece that writes prose — a charter paragraph, a convention — the Durable result column carries the wording itself, so the user approves what lands, not just that it routes.
Apply nothing until the user approves — and invite reshaping, not just assent: the routing is a proposal, and "I'd file that differently" is the feedback the gate exists for.
A procedure driving ingestion may relocate this approval to its own gate — onboarding, for one, folds the sweep's table into the install report and reviews it at the single commit that ends onboarding — as long as the table still reaches the user before anything is final and nothing merges silently.
5. **The source stays put by default** (below) — raise removing it only when there's a real reason, and never remove it silently or by assumption.

A **large source is not a large routing.** Ingest it as a reference pointer — a Situational stub with a Use When, trust marker, and provenance (`The source file` below) — plus the General-level pieces that are *obviously* durable, distilled now, and any contradiction with recorded knowledge flagged; defer only the exhaustive, non-obvious mine, as one candidate in `candidates.md` ("mine `<doc>` for durable knowledge").
This keeps a big document's ingestion a small, direct `do` — and the Use When, the trust call, and the obvious durables are what clear the floor above; a bare pointer would not.

**A scope of many files is batched by the table, not the folder.** Sweeping several files at once, route the highest-value pieces first and stop at the soft ten-row cap; then report which files you reached and which still wait — "filed A, B, C; D–H need another pass" — and stop there, neither looping nor deciding the waiters' fate.
The caller continues with the next batch or defers them, and a deferral leaves a Situational pointer to the sources (they stay in the tree, found on demand) plus one mine-candidate for the pass still owed.
The only call ingestion always makes is *what fits this table*; the loop is the caller's.

**A heavy scope may run in a sub-agent.** When reading the sources would bury the caller's own working context, the caller may dispatch ingestion to a sub-agent that reads the scope in isolation and returns only the proposed table and the remainder report, then applies it on the user's approval exactly as an inline pass would — the read-then-propose-then-apply gate holds either way.
This is optional, and unnecessary when the caller already holds the sources in context.

## Where a piece lands

Route each piece by the question it answers:

| The piece says… | Routes to |
|---|---|
| what the project is, who it is for | `../general/project-charter.md` |
| how the system is shaped, and why | `../general/system-map.md` |
| a rule no tool enforces | `../general/conventions.md` |
| who wins when sources disagree | `../general/evidence-hierarchy.md` |
| what belongs to the project now, what is deferred | `../general/scope.md` |
| never do X / it's fine to X | `../general/boundaries.md` (durable detail); reflect rail-worthy entries in `../../AGENTS.md` Hard Boundaries / Sanctioned Operations, so the always-loaded rail and the durable file agree |
| what a term means here | `../general/glossary.md` |
| slice-specific detail — a mapping, an external system, an investigation | a Situational stub that earns its place per `../situational/README.md`, with frontmatter per `../frontmatter.md` and a row in `../situational/index.md` |
| work someone should do | a candidate in `candidates.md` |
| an unanswered question | an Open Item in the file it belongs to |
| implementation detail the code already owns | **not ingested** — the table says "code owns it" |
| how things used to be | **skipped** — the table says "historical" |
| project governance, legal, or community process — license, contribution/community docs, maintainer, funding, badges, homepage | **skipped, or one pointer** — repo furniture, not working knowledge (see below) |

A piece that contradicts recorded knowledge is a table row of its own — "contradicts <the recorded rule> — resolve which way?" — never a silent merge; the recorded rule holds until the user resolves it.
A source claim that contradicts current repository reality is stale: skip it, never ingesting a wrong claim as truth, and if the source itself is worth fixing, seed that as its own candidate — ingestion files the source, it never repairs it.
Residue that fits nowhere is named explicitly in the table and seeded as one mining candidate in `candidates.md` ("the rest of <doc> — worth mining?"), never forced into a home.
Ingestion writes only to durable **content** — the General and Situational documents, `candidates.md`, and (for rail-worthy boundaries) the `../../AGENTS.md` rails.
Never edit a methodology doc to reflect an ingestion — the tier READMEs, `../task-lifecycle.md`, the skills, and the templates are methodology-owned, and a local edit there becomes drift the next upgrade must reconcile.
When you fill the charter's identity, keep it at least as complete as the router's Project Identity (`../../AGENTS.md`): the router distills the charter, so the charter is never the thinner of the two — fold any router surplus down.
What earns a place in General is **frequent-load benefit**: General is the broad, often-loaded tier (loaded selectively by relevance, not on every task), so a piece belongs only if many tasks would gain from having it loaded — not just one slice.
The project's purpose and who it serves — its role and fit expectations, not a customer persona — clear that bar easily; they calibrate decisions across the work.
End-user orientation does not — where the manual or mailing list live, how a user installs or backs up — nor does repo furniture: license, contribution and community process, funding, badges, homepage.
Skip those, or leave a single pointer, unless the project's own work is about them.
When a user-facing piece might carry downstream developer impact, let the test settle it: clear frequent gain → General; otherwise skip it, or give it a Situational home loaded on demand — never force it onto every task on a maybe.
Mine a governance doc such as `CONTRIBUTING` for the durable *rules* inside it — tests required, the style guide — and skip the *process* wrapped around them.
Do not manufacture content to fill a destination the source does not feed: a user-facing README has no architecture for `../general/system-map.md`, so ingesting it leaves that file untouched.
A thin or empty section is honest; a furniture-stuffed one is a lie — the file fills when a source that actually carries its content is ingested, or the seeding interview drafts it from the code.

## How much a piece can be trusted

The same table carries the second call, per piece:

- **The user vouches for it as current truth** — lands as stated.
- **Plausible but unverified — including anything the ingestion infers or extrapolates beyond what the source states** (a priority, a boundary, a "what good looks like" the source only implies) — lands with the doubt visible: marked in the prose as the agent's read, or a to-verify candidate in `candidates.md`. Extrapolate enough to make the start useful, but never let inference wear the certainty of a sourced fact — a README that says "GTD app, back up your data" does not itself assert "users first, correctness beats speed." The foundation must show what to review, not invite blind trust.
- **Stale or historical** — skipped; durable docs hold current truth only.

When a piece could be any of the three, the row says so and the user decides — settling trust is exactly what the gate is for.

## External-system material

The canonical case: an API doc for a system the project will integrate soon.

- The system's behavior lands as Situational stubs with `source_of_truth: external` and recorded provenance — the document's title and version (or URL) and the ingestion date — so a later agent knows what to re-verify and where.
- The **intent to integrate** is a candidate, never durable truth: durable docs never claim a planned thing exists.

## Ceremony

Ingestion invents no ceremony of its own; the lifecycle's existing rules govern (`../task-lifecycle.md`):

- **Between tasks, a small routing** — a handful of durable edits — is applied directly, honoring the durable-doc invariants (frontmatter, index rows, always-current scrub, baseline budgets).
- **Between tasks, a large routing** — recommend a brief: rewriting several General files is work worth tracking.
- **During an active task**, the ad-hoc guard applies unchanged: offer to amend the brief, park the ingestion as a candidate, or defer it past the task — and apply nothing until the user picks.

## The source file

The source stays where it is by default — ingestion files a copy of its meaning; it never touches the original.
For an ordinary tracked repo doc that is the whole story: it stays, and there is nothing to decide — state it plainly if at all ("`README.md` stays in place"), never as a recommendation weighed against removing it.
Raise its handling **only when removal is genuinely on the table** — a scratch or temporary file, or a real duplicate the user might want gone now that its content is filed — and then offer the choice, nothing removed unless the user picks it and never silently:

- **Keep it as a reference artifact.** A Situational stub owns the pointer to it, with a Use When, so it stays findable without being loaded by default.
- **Distill and discard.** The routed pieces are the surviving content, and provenance survives in the distilled stubs. When the source is not in git, say plainly that discarding is irreversible before doing it.

When another tool still reads the file (the `.cursorrules` case), flag the duplication as a standing risk and seed a consolidation candidate; otherwise it simply stays.
