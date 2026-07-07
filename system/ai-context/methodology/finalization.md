# Task Finalization

The step-by-step Finalization procedure.
This applies at Finalization (on `finalize`); ordinary Selection, Definition, and Execution work does not need it.

Required steps:

1. **Entry gates — cache leveling and validation.**
   Level the code-owned orientation before validation and digest preparation:
   - Read the Base Commit from `../operational/task-brief.md` and inspect the completed task delta: `base..HEAD` plus the task-scoped staged, unstaged, and untracked changes.
     If the brief lacks a Base Commit, stop: the task boundary is undefined, and the user must supply the intended base commit or abandon/redefine the task before Finalization can continue.
     Classify every changed and untracked file as task-scoped, local-only/generated, or unexplained (`task-lifecycle.md`, Git Hygiene): an unexplained file **stops for the user** before anything below runs — the digest must read a settled delta — and an unrelated file stays out of the delta, excluded from staging at step 8, never swept in.
   - Refresh each `source_of_truth: code` General cache whose mirrored system shape the completed delta changed, instantiating `../general/stack.md` from its catalog template when this task created the project's first code, so validation and later readers see current orientation (`general-knowledge.md`, The Index and the Catalog).
     Check every refreshed cache against the current tree before continuing.
     A cache write is a work-product change: it moves the delta anchor, so it lands before the anchor is taken below.
   - Where a draft, Review state, a recorded classification, or recorded `verify` evidence stands, compute the current delta anchor (`task-lifecycle.md`, Work-Product Change) and record it in the progress log's Digest Record as the **finalize-entry anchor**: the `verify` reuse below and, at step 3, draft staleness, Review currency, and classification currency are all settled against it, so `normalize` rewrites never enter those readings.

   Then run the finalization validation moments, in order — `normalize` (may rewrite files), then `verify` (the point of no return) — before producing a missing digest during this Finalization or performing any durable-doc promotion, Archive creation, annex moves, or Operational resets:
   - Run `normalize`, then the whole `verify` list.
     The one reuse is mechanical: skip the `verify` rerun only when `normalize` rewrote nothing and the finalize-entry anchor equals the anchor recorded with a green `verify` run (`validation-policy.md`, Recording That Validation Ran).
   - If `normalize` rewrote a source-of-truth code cache, check that rewritten cache against the current tree before continuing.
   - If any entry fails without meeting the pre-existing-failure exception (next bullet), stop before applying the digest, creating or renaming Archive files, resetting task files, or committing, and name the abort as moment + label.
   - An entry with pre-existing unrelated failures needs exact failure evidence and a demonstration that the task introduced no new failure at that label.
   - Validation results must be current over the tree that ships: if implementation or generated artifacts change after this step, rerun `verify` before continuing.

2. **Inspect the task record.** Inspect `../operational/task-brief.md`, `../operational/task-progress.md`, changed project files, and any General or Situational files affected by the task.
   Treat the brief and progress log together as the complete cross-session task state, and the task delta as the completed work they describe.

3. **Produce and apply the digest.**
   For a user-guided brief, the progress log must record the read-back — answered, moved to the digest review, or unanswered on a recorded `finalize` (`task-lifecycle.md`, User-Guided Tasks).
   If it records none of these, run it now — read the capture back and fold in the answer — before producing or applying any digest.
   Prepare the digest this Finalization would apply:
   - `../operational/task-digest.md` holds a draft — use it.
     The draft is **read** where a user edit or correction stands below the newest materialization, cold refresh, or inline reconciliation in the progress log's **Digest Record**, or where that entry was produced on `cairn:digest`; a read draft's wording carries the user's approval.
     An unread draft — one the digest-ready transition produced and nobody opened — applies by the unseen-apply path: say so in the close-out and name the finalize commit's diff as its review surface, as for a digest produced here.
     The draft is **stale** where its recorded anchor differs from the finalize-entry anchor (`task-lifecycle.md`, Work-Product Change): reconcile the whole batch once before applying, from the tree-to-tree diff between those anchors — never one cold refresh per change.
     Where that since-diff holds only local-only or generated files, nothing moved: record the finalize-entry anchor as the draft's and continue with the draft standing.
     Otherwise read the since-diff, the progress breadcrumbs below the draft's anchor entry, the standing draft, and any durable owner or standing bullet the diff affects, and resolve the batch one of two ways:
     - **Inline reconciliation.** Update the standing draft here and record the reconciliation with the finalize-entry anchor when the since-diff plus explicit progress breadcrumbs establish every needed addition, update, or deletion and its owner without inference — including the case where they establish that the batch changes nothing durable.
       A behavior-contract change or a touch to a file the draft names is not by itself a cold-pass trigger; compare its actual durable consequence with the standing draft.
       A content-changing inline reconciliation is the newest standing entry, so the draft is unread until the user observes it afterward and otherwise uses the finalized commit's diff as its review surface.
     - **Cold refresh.** Dispatch one fresh-context refresh over the whole batch when the inline reading cannot establish a complete exact update; when the batch may contradict a standing invariant, rule, decision, or draft bullet without a newer user decision settling it; when an amendment changed the brief's Objective, Acceptance Criteria, Required Outputs, or Required Context; or when the draft's recorded anchor no longer resolves and the batch boundary is unknown.

     A cold refresh reads the standing draft as its base, reports what the batch changed, and applies the refreshed draft — the finalized commit's diff is the refresh's review surface (`../../.agents/skills/knowledge-digester/SKILL.md`, Refreshing a Standing Draft).
     An edited draft is the user's reviewed text: the substance — decisions, deletions, intent — binds as edited, and the wording is preserved as the durable text wherever it lands, so long as it can stand under `authoring.md`'s invariants.
     Where an invariant forces touching user wording, say so rather than silently rewording.
     A **standing-draft conflict** the refresh could not settle — a bullet asserting what observation contradicts, or one the delta undermines with no newer user decision to supersede it — is a knowledge-integrity stop, whoever authored the bullet.
     **Stop and ask**, and resolve it one of three ways: correct it; drop it; or, for a claim observation has settled against, recast it as intended state with the implementation mismatch recorded.
     A claim the loaded evidence hierarchy cannot settle may apply as written on the user's confirmation, but a false assertion never lands as current fact.
     Finalize-entry `normalize` ran at step 1 but stales nothing here: staleness reads the finalize-entry anchor taken before it (`task-lifecycle.md`, Work-Product Change), and its post-rewrite `verify` rerun — not re-review or re-digest — gates its output (`validation-policy.md`, `normalize`).
     When the digest-ready transition produced no draft, the digest remains at its placeholder, so the next path applies.
   - When the digest is at its placeholder and the environment supports a fresh-context pass, dispatch the fresh-context digester subagent to produce one now, then continue through the remaining checks below: the independent cold pass is this path's quality gate, and the finalized commit's diff is the content's review surface (`cairn:digest` before `finalize` is the ask-first path).
     Report a brief summary of what it captured at the end — naming any Contradict reversal it parks as a do-candidate — and, since the digest landed unseen, point at the finalize commit's diff as its review surface.
   - Only when no fresh-context pass is available, **stop and ask before producing anything** — produce an inline digest unseen and continue this Finalization, or run `cairn:digest` first to review it? — and produce it only on the user's answer, with the same closing summary (`../../.agents/skills/knowledge-digester/SKILL.md`).
     When producing inline, load the digester's Required Context (`../../.agents/skills/knowledge-digester/SKILL.md`) — the same read set the dispatched pass uses, `frontmatter.md` among it — since the digest's text lands durable.

   The digest states what durable knowledge to **capture**, which existing docs the delta **supersedes**, and which existing norms it **contradicts**.
   How each change is carried follows its scale (Durable Changes in `task-lifecycle.md`):
   - a whole-file redo — a substantial rewrite, or a new file too large to state inline — is warm-held as a full file under `../operational/digest-annex/` at its mirror path and applied by copy;
   - an incremental edit or a small new file is stated inline in `../operational/task-digest.md`;
   - a redo body left unheld is authored by the finalizer here from the capture bullet and the progress breadcrumbs, as a fallback.

   A task that produced nothing durable must say so: `../operational/task-digest.md` states "No durable knowledge to promote." — an untouched placeholder here is an omission to resolve, not an intentional empty digest.

   Follow `adversarial-review.md`, Actual-Delta Classification's Finalization case, then continue with the digest-integrity checks below.

   Before applying, if its **Contradict** section reports an **invariant** contradiction, do not apply yet, regardless of how the digest was produced or reviewed: an invariant should have interrupted the work in-flight, so an unresolved one at the boundary is a knowledge-integrity blocker — **stop and ask** (resolve it, or finalize over it?).
   At the stop, state the contradicted invariant's current rule and what the delta reverses.
   Apply only on the user's answer.
   On a finalize-over answer, the invariant stays live and unedited — narrowing it under boundary pressure is the silent downgrade the stop exists to prevent — and its contradiction is parked for reconciliation like a reversal:
   - append a `../operational/candidates.md` do-candidate (reconcile the invariant against the shipped contradiction — tighten the code back to it, or amend the invariant, with a slug);
   - name that slug to the user in the same exchange;
   - record the finalize-over and its scope in the task Archive entry (step 4, what was deferred).

   Before applying, likewise regardless of how the digest was produced or reviewed, inspect in Capture and supersede every `Decision:` heading that marks a choice — its options listed as indented bullets below it.
   Each must open a top-level bullet's content, the shape defined in `templates/task-digest.template.md`.
   A choice `Decision:` that does not open a top-level bullet's content is malformed placement: do not apply the digest; return it through the cold pass for correction before proceeding.
   For every well-formed `Decision:` bullet, **stop and ask**, putting its options to the user, and fold each answer into the draft as the chosen option before applying.
   An entry the user leaves undecided does not apply: park it as a `../operational/candidates.md` candidate and name the slug in the close-out.
   Each stop's prompt states only its own consequence of proceeding, briefly.

   Then apply the digest.
   Read `authoring.md` and `frontmatter.md` first, since this step is what writes durable state: the always-current scrub each **supersede** bullet asks for, the no-volatile-identifiers bar, and the one-file/one-purpose test bind every write below, and every created or revised General/Situational file must carry the legal metadata `frontmatter.md` owns.
   In order:
   - place each `../operational/digest-annex/` file at its mirror path (creating absent targets, overwriting existing ones — git preserves the prior version), and apply the inline changes;
   - for each capture that the digest carried as a bullet and that was neither warm-held in the annex nor stated inline, author its body at the mirror path from the bullet and the progress breadcrumbs;
   - before creating any General file here, read `general-knowledge.md` (The Index and the Catalog) to identify which subject it is, whether a file already holds that subject, and the template and frontmatter that subject ships with; without that read, a file authored from a capture bullet lands with the wrong subject or the wrong maintenance contract, and both read as correct forever after;
   - apply the **supersede** scrubs to the flagged docs;
   - clear `../operational/digest-annex/` — its files are now at their mirror paths.

   `../operational/task-digest.md` is not reset here: its **Contradict** section is still read at step 5, so the reset waits for step 7.

   The apply obeys this placement rule:
   - For a user-guided brief, an agent-originated capture — one tracing to no user statement in `../operational/task-progress.md` — creates or extends a General file only when the user had it in front of them: it stood in a draft they summoned, or the answered read-back covered it.
     The approval a carried unchanged draft gives (`task-lifecycle.md`, User-Guided Tasks) accepts the captured content, never this placement: a read-back recorded unanswered is not the user's eyes on a capture.
     Otherwise park it as a `../operational/candidates.md` candidate and name the slug in the close-out: agent-derived knowledge enters the always-loaded tier through the user's eyes, never under an unanswered close.
     Situational, selection-loaded, stays the untouched home for agent-discovered evidence.

   Validate the applied durable docs before continuing:
   - every created or revised General/Situational file must pass `authoring.md` (No Invented Empty Sections);
   - every created or revised General/Situational file MUST carry valid frontmatter: required `type` and `source_of_truth`; `description` on every Situational and General file; `load_when` on every Situational file, with any `load_when` stated as a loading condition, not a list of task types;
   - every created or revised General file MUST have a current `../general/index.md` row, and every Situational file a current `../situational/index.md` row, with no orphans;
   - each such row's Purpose and Use When must not disagree with its file's frontmatter, though they need not repeat its wording.

   A malformed or unindexed durable doc blocks Finalization.

   Then count the General tier: exact-count the files `../general/index.md` lists against `general-knowledge.md` (The Size Budget) — already loaded if a General file was created above, otherwise read it now; over budget, seed the demotion candidate it prescribes at step 5 — never trim wording to fit.

4. **Create the task Archive record.** Convert `../operational/task-progress.md` into one Archive file under `../archive/`, named `YYMMDDhhmm-<task-slug>[--<optional-tail>].md`:
   - use a two-digit year, month, day, hour, and minute in local time, with no dash between the date and time portions;
   - use `0000` for the time when only a date is known;
   - `<task-slug>` is the brief's slug; the timestamp separates recurring slugs across time — add the optional tail if two same-slug tasks could finalize within the same minute;
   - the optional tail — separated by a double dash, so the slug stays mechanically extractable — adds a few kebab words of context;
   - keep the whole filename at 80 characters or fewer.

   The entry must summarize:
   - what was done, what changed, and what was validated;
   - when the Review section carries state, the actual-delta recommendation, whether a current pass covered the completed delta, how any review concluded, and which findings remained open when the user finalized;
   - whether the user edited or corrected the digest draft, where a session observed it;
   - what was deferred, and where durable knowledge was promoted.

   It must also preserve the task's contract from `../operational/task-brief.md`: the objective, the scope, the acceptance criteria, and the Base Commit.
   The brief is reset before the finalization commit and may never have been committed on its own, so the Archive entry is the contract's only durable record.
   Then append exactly one row to `../archive/index.md` for the entry (newest-last when straightforward), using this shape: `| <filename> | <short task title> | <one line: why it was done> |`.
   Row order is not a Finalization gate.

5. **Reconcile the candidates.** Read `candidates-policy.md` first: its rules bind every entry this step appends or reconciles.
   - Append every follow-up the task surfaced and left actionable — deferred open questions, out-of-scope findings, and the digest's **Contradict** reversals as do-candidates — to `../operational/candidates.md` as lightweight candidates.
   - Reconcile the candidate this task's `define` picked up (`../operational/task-brief.md`'s slug), if any: remove it if the task fully implemented it, else trim it to the remaining scope.

6. **Reconcile the affected documentation** — a docs consistency check scoped to the completed task:
   - update relevant README, index, or directory-overview files for any created, renamed, moved, or deleted AI-context files;
   - ensure promoted knowledge sits in the correct section;
   - for each open question the task touched: resolved — remove it from active open state; genuinely open — file it as an Open Item in the doc it belongs to — to place it, read `ingestion.md`, Where a Piece Lands;
   - remove any other inconsistency the task introduced.

   The step is satisfied when ordinary future Execution does not require reading task Archive.

7. **Reset the task files.** Reset `../operational/task-brief.md`, `../operational/task-progress.md`, and `../operational/task-digest.md` to their placeholders.
   Reset means the shipped placeholder bytes exactly, recovered rather than retyped — the brief's Base Commit is by construction a commit holding all three at their placeholders, so `git show <base-commit>:<path>` is the source; a paraphrased placeholder breaks every later placeholder-equality read (Execution startup's pickup detect, Upgrade's between-tasks precondition).

8. **Recheck docs, stage, commit, and report.**
   - Do not rerun `normalize` or `verify` (the step-1 entry) merely because promotion changed docs.
   - If a source-of-truth code cache changes after step 1, re-enter step 1: the finalize-entry anchor, the prior classification, and the validation evidence did not cover it.
   - Rerun them if implementation or generated artifacts changed after step 1; and rerun a `verify` label if this promotion rewrote a file that label vouched for — nothing may rewrite what `verify` vouched for after it runs (`validation-policy.md`).
   - Stage all intended task-scoped source, test, script, fixture, and documentation changes, including legitimate untracked files the task created — but not unrelated user changes.
   - Run the `diff-hygiene` check over the staged changes — a documentation hygiene check only; staging first is what lets it see the created, moved, or edited Markdown and generated text (`validation-policy.md` owns the commit-boundary `--cached` form).
   - Commit the finalized state with a concise message that describes the task's outcome in project terms — the change, not the ceremony — and report the commit hash and message in the final chat response, in the same register: outcomes and actionable handles, with exact-count arithmetic and per-label bookkeeping left in the records that carry them.
   - When the finalized work leaves a natural next step, capture it as a candidate and name the single `do <slug>` or `define <slug>` its entry carries (`../operational/candidates.md`), then offer `cairn:advise` to weigh it against the rest.
     When the work produced no next step, name none — never invent one to fill the slot.

   A finalization is not complete while intended task-scoped changes remain untracked, unstaged, or uncommitted.
