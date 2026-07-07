# Task Lifecycle

This is the binding process layer: the task lifecycle, when durable knowledge is captured and promoted, and which skills run when.

Load each of these companion docs only when its own work arises, never as a set up front:
- `../operational/index.md` — the Operational tier's fixed, framework-owned manifest; when a task adds, removes, or repurposes an Operational file, load it first, so the change respects the manifest.
- `methodology-feedback.md` — the self-improvement capture procedure: read when a feedback observation arises — a dispatched advisory skill reported one, or you hit your own hard trigger — to capture it to `../methodology-feedback.log.md`.

## The Working Surface

Work runs in a single stream on the repository's main branch; a task is not a branch.
Never deviate from the single stream silently — say so where you do.

## Naming the Handle

When the agent puts an action through a Cairn mechanism the user did not invoke by name — parking a candidate, taking work up ad-hoc, suggesting a task be defined — it names the handle in one clause, so using the system teaches the system.
The handle is the invocation the user would type to drive it themselves: a candidate's own pickup command (`../operational/candidates.md`), or the `cairn:` skill that opens the mechanism.
Name it once, where the action lands; never belabor the vocabulary.

## Off-Brief Requests

When a task is active, do not apply an off-brief request that would create, edit, delete, stage, or commit a file.
Without an amendment, the change would corrupt the task delta that Review and Finalization inspect.
Lead with the ways forward, not a flat refusal:
- fold the work into the task as an amendment — for a small unrelated fix this is a one-line Scope addition (see Amending an Active Task);
- park it in `../operational/candidates.md`;
- defer it to after the task finalizes or is abandoned.

Apply nothing until the user picks one.
Read-only questions and commands may proceed.
A safety rail or sanctioned operation the user confirms is the one exception.
It lands at once (Durable Changes), not held here, then folds into Scope like a small amendment.

## Lifecycle

The four phases are Selection → Definition → Execution → Finalization.
No task is active until it is written into `../operational/task-brief.md` during Definition.
Review is an optional adversarial activity within Execution, not a separate phase; remediating its findings is ordinary Execution work.

### Definition

Two preconditions come before writing any brief:
- **No active task.** Check `../operational/task-brief.md` and `../operational/task-progress.md`.
  If either holds unfinished active work, refuse the new Definition and say whether the request is adjacent to the active task:
  - adjacent — suggest extending the active task instead;
  - not adjacent — recommend abandoning or finalizing the active task first (see Abandonment);
  - if the user still chooses to proceed over unfinished work, the override abandons the prior task in place.
    Require an explicit go that names the costs: the prior task's delta stays as it stands, never archived, and its unpromoted durable knowledge is dropped.
    On the go, follow Abandonment's steps without the reversal, then continue this Definition.
- **A clean worktree.** Run `git status --short`.
  If any tracked or untracked file is present, stop and ask the user to commit, stash, remove, ignore, or otherwise resolve the dirty state before Definition continues.
  Do not define a new task on top of unrelated working-tree changes, and do not try to preserve them in task state.

Read `authoring.md` before drafting: the brief is instructions to a future agent, and its wording follows that convention.

Then write the accepted task into `../operational/task-brief.md` using `templates/task-brief.template.md`:
- Record the task's slug.
  On `define <slug>`, inherit the candidate's slug.
  Otherwise, mint a two-to-four-word kebab-case slug, checked against live candidates only (defined in `candidates-policy.md`, Item Format).
- Record the Base Commit: after the worktree is clean and before staging the brief, capture the current `HEAD` SHA (`git rev-parse HEAD`) into the brief's Base Commit section.
  This is the task's change-window anchor: everything in `base..HEAD` plus the task-scoped working-tree changes is the task delta that Review and Finalization inspect.
- Fill Required Context: scan `../situational/index.md` and include, with a one-line reason for each, every Situational file whose Use When matches the task and any other file the task must read — an Archive record, a source doc.
  Record `none` when nothing is needed; never leave the section blank, because a blank section reads as *not yet selected*, not *nothing needed*.
  Situational is never named from memory.
  Where the task needs a Situational file that does not exist yet, report the gap to the user and ask whether to create it.
- Fill the spine — Objective, Required Context, Base Commit, Scope (Included/Excluded), Acceptance Criteria — in every brief.
  The template's remaining sections — Inputs and Evidence, Required Outputs, Rules and Constraints, Open Questions — are a menu, not a form: include one only where it carries a constraint, input, output, or unknown the spine does not, and omit an unneeded section entirely.
  A section filled to complete the form is a Definition defect, not rigor.
- Keep adversarial Review out of Acceptance Criteria; the user invokes this optional Execution activity through `cairn:review`.
- Leave `../operational/task-progress.md` at its placeholder until Execution begins.
  Definition alone must not create an empty progress skeleton; a prior task's unfinished progress is reset only on explicit user authorization — an explicit abandon/discard request is such an authorization (see Abandonment).
- Stage the written brief — an already staged brief is the expected Definition handoff (see Execution).

In the Definition chat response only — never in the brief:
- Name the staged brief as the contract the next Execution session will treat as accepted, so the user can open it before Execution starts.
- Recommend a reasoning-effort level for the executing agent, using the scale the tool offers; it is not written into the brief.
  Calibrate by task shape:
  - lowest for mechanical edits with no real ambiguity;
  - moderate for a small implementation or documentation update with known files and clear acceptance criteria;
  - higher for discovery, reconciliation, schema/API mapping, or implementation with moderate ambiguity;
  - toward the top of the scale for cross-system reasoning, risky migrations, security-sensitive work, or careful source-of-truth separation.

  The recommendation names the need; whether hard work earns the tool's maximum tier is the user's cost call, not a task property.
- Do not put proposed prompt text in `../operational/task-brief.md` or any other task file — that goes only in the chat response.

#### User-Guided Tasks

Some work is steered by the user turn by turn rather than specified up front.
Examples include an improvement session worked as directed, a design conversation, a debugging triage that works a list of related issues over one shared surface rather than opening a task apiece, and the opening conversation of a brand-new project.
Definition must neither refuse this work for lacking enumerable work items nor manufacture concreteness the work does not have.
An invented work-item list or padded acceptance criteria are Definition defects, not rigor.

A user-guided brief differs from a spec-shaped one in exactly three places:
- **Scope (Included) states that the work is user-guided** — free wording, "as directed in-session" or anything that says it plainly.
  A later session reads the brief's shape from that statement alone — the read-back duty and the placement rule (`finalization.md`, step 3) branch on it — so state it even when the opening work is concrete enough to enumerate as items.
- **Scope (Included) may be a theme** ("UX improvements to the settings flow, as directed in-session") — provided Scope (Excluded) still does real work.
  The theme plus the exclusions must be sharp enough to classify any changed file as in or out, because the git-hygiene classification and the active-task ad-hoc guard depend on that boundary, not on an item list.
- **Acceptance Criteria may hold only whatever focused checks apply** — with no completeness criterion at all; the standing validation floor applies regardless, defined in `validation-policy.md`.
  Completeness is what the user's `finalize` declares, exactly as for any task; do not invent a checkable stand-in for it.

Everything else applies unchanged: Base Commit, the task checkpoints, breadcrumb capture, git hygiene, validation proportional to blast radius, and the chat gates.

A user-guided task adds one required step of its own before Finalization: read the captured decisions back to the user — "here is everything I captured; what did I miss?" — and fold the answer in before the digest is applied.
The conversation is often the only diff such work leaves, and the user is the reconciliation source.
Record the read-back and its fold-ins in `../operational/task-progress.md`: the finalizer reads that record, not chat memory, to know it ran (`finalization.md`, step 3).
If the user replies to the read-back with a gate command, honor it without asking the question again.
For `finalize`, record the read-back as unanswered.
The standing draft is the review surface.
Treat the user's edits there as corrections; if the unchanged draft is carried to `finalize`, treat that as approval of the capture as it stands.
The fold and the approval both live in `finalization.md`, step 3.
Raise the read-back as the done-state signal rather than waiting for the user to ask whether the task is done.
When you judge the acceptance criteria substantially met — decisions settled and validation green — read the capture back and name the close-out ("what did I miss? — say `finalize` when ready, or keep going").
Finalizing itself stays the user's call: surface the readiness and let them keep steering, and never declare the task done for them.

### Execution

At Execution startup, `../operational/task-progress.md` tells you which pickup this is:
- at its placeholder — this is the first Execution session: instantiate it from `templates/task-progress.template.md` and begin;
- already instantiated — Execution began in an earlier session: resume from it.
  Tell the user plainly that anything that session did not record there is not available to you; this is a heads-up, not a question.

Read `knowledge-capture.md` at this startup: the task's own turns are durable material, and it owns what a turn must produce before it ends.
When resuming an already-instantiated log, follow `knowledge-capture.md`, The Capture Pass before continuing the work, and fold its disclosure into the same heads-up.
At Execution startup, reconcile `../operational/task-digest.md` with the progress log's **Digest Record**:
- If the digest is at its placeholder, reset the Digest Record to empty.
- If the digest is populated but the record is empty, add a materialization entry marked as an unread finalizer-backup draft and route it through refresh.
- If the file and record agree, honor them.

An already staged `../operational/task-brief.md` that defines the active task is the expected Definition handoff — treat it as task-scoped.

#### Task Checkpoints

Execution's recurring duties are keyed to five named moments — the **task checkpoints**; each duty names its checkpoints in the section that defines it:
- **commit** — before any task-scoped commit;
- **dispatch** — before dispatching review or the digest;
- **claim** — at any digest-readiness or finalization-readiness claim;
- **return** — immediately after a review or recheck returns;
- **handoff** — before handing work to another agent or role.

#### Progress Log

`../operational/task-brief.md` and `../operational/task-progress.md` are the complete cross-session task state: the brief holds the current contract, and the progress log holds what Execution has done, learned, and left open.
Keep it current across the chats that belong to the brief — execution prompts, follow-ups, and corrections.
Record meaningful progress, discoveries, validation attempts, risks, and changed assumptions there.
This log is where a task's durable-looking material lands as it happens (`knowledge-capture.md`, What a Turn Records).
The binding currency duty is mechanical — bring it current at the **commit**, **dispatch**, **claim**, **return**, and **handoff** checkpoints (Task Checkpoints).
At **commit**, **dispatch**, **claim**, and **handoff**, follow `knowledge-capture.md`, The Capture Pass.

Between checkpoints, update it when a turn's outcome would be expensive to reconstruct — a material discovery, a changed assumption, a validation result worth keeping — rather than as a per-turn ritual; it must stay current enough for a fresh agent to resume without replaying the chat.
It describes only the current task, not a historical log.
Remove an item from Remaining Unknowns, or from Risks and Tentative Conclusions, only after recording its standing consequence in an append-only section.
Those lists are kept current by deletion; removing a resolved item before recording its lesson would erase that lesson from the log where no later pass can recover it.
A section that a condition reads for a decision shows what has not happened yet by the absence of entries, never by a seed line such as `none`, `not run yet`, or a copied expectation.
This applies to the Review record (Review Currency), the per-label Validation rows (the finalizer's evidence), and the Digest Record (the staleness predicate).
A later real entry appended below such a line would contradict it, in a record the condition trusts over the chat.
Volatile generated identifiers (local row ids, batch ids, run ids) may appear only as temporary notes in `../operational/task-progress.md`.
Remove or generalize them before durable docs are finalized; durable docs never carry them (defined in `authoring.md`).
Ad-hoc requests that did not start from `../operational/task-brief.md` MUST NOT update `../operational/task-progress.md`.

When follow-up work surfaces mid-task that is too big or off-scope to fold in ("save this for next"), capture it to `../operational/candidates.md`.

#### Git Hygiene

Treat `git status --short` as the explicit **classification** surface, run at the **commit**, **dispatch**, **claim**, and **handoff** checkpoints (Task Checkpoints).
At each, classify every changed and untracked file as task-scoped, local-only/generated, or unexplained.
A file earns the task-scoped bucket only when it falls within the brief's Scope (Included).
Treat any changed or untracked file outside that boundary as scope drift, however task-related it looks.
Route it through Amending an Active Task or the Off-Brief Requests rules instead of classifying it in.
The lifecycle's own Operational task files are task-scoped by construction, never scope drift: `../operational/task-brief.md` and its amendments, `../operational/task-progress.md`, `../operational/task-digest.md`, `../operational/digest-annex/`, and captures in `../operational/candidates.md`.
The brief's Scope bounds the work, not the lifecycle's bookkeeping about the work.
A cache refresh — bringing a cache like `../general/stack.md` level with the tree — is likewise never scope drift.
It mirrors the code rather than stating knowledge, so it is not a durable-General write and the mid-task hold on those (Durable Changes) does not reach it.
It stages as part of the task delta, not through an amendment.
When work changes a fact a code cache mirrors, refresh the smallest affected cache from the tree at the **dispatch** and **claim** checkpoints.
When work creates the project's first code, instantiate `../general/stack.md` from its catalog template at those same checkpoints, following `general-knowledge.md` (The Index and the Catalog).
This is a classification action, not a validation gate — do not skip it because heavier validation is deferred.
If a task-created file is intentionally not promoted, keep it unstaged and record the reason in `../operational/task-progress.md`.
Do not stage local-only runtime artifacts or private/generated working files: environment files, logs, data dumps, dependency directories, transient caches, and unpromoted generated artifacts.
Keep them untracked or ignored; if such a file matters only as validation evidence, record the result rather than staging the file.
Mid-task commits are optional and are not a substitute for Finalization.

#### In-Flight Validation

In-flight validation uses the smallest sufficient subset:
- during iteration, run a `focused-test`;
- at the latest at the **commit** and **claim** checkpoints, run a `static-check` and a `diff-hygiene` check;
- otherwise, run the primitives the change needs.

The bound moment lists run at Finalization, not as a routine pre-staging step — unless the user or task brief asks earlier, or a **claim** checkpoint makes the `verify` list due (`validation-policy.md`, Recording That Validation Ran).
This validation rule narrows command selection only; it does not relax the git-hygiene staging obligation.

#### Amending an Active Task

When the user extends or adjusts the current task rather than starting a new one (signals like "extend scope to include…" or "as part of the active task"), amend `../operational/task-brief.md` in place and log the change event in `../operational/task-progress.md`.
The brief is the contract Review and a fresh agent read against, so it must stay the task's current, internally consistent definition.
Do not leave the original narrow definition in place with an amendment recorded only elsewhere.

Before amending, weigh the accumulated task rather than only the addition in front of you.
The work has outgrown the brief if an amendment replaces its Objective rather than widening it, or if a run of amendments produces a scope that would not have been written as one Objective at Definition.
Say so once per task, naming the two routes — finalizing what stands and defining the next from there, or parking the extension as a candidate — then honor the user's choice.
Record the raise in `../operational/task-progress.md`'s Adjustments so no later session repeats it.
Do not raise this merely because the scope widens while the Objective still covers it.
The guard protects the `base..HEAD` delta that Review and Finalization read as one unit, not the brief's tidiness.

Read `authoring.md` before revising the brief: the amended sections are instructions to a future agent, as at drafting.

Reconcile **every affected section** of the brief so the whole contract matches the new scope:
- typically Scope (Included/Excluded), Acceptance Criteria, Required Outputs, Inputs and Evidence, Required Context, and Open Questions;
- a menu section the Definition omitted is created when the amendment first needs it (Definition).

A new work item with no matching acceptance criterion, output, or loaded context is an incomplete amendment.
Review checks work against the brief's acceptance criteria and scope, so a half-updated brief produces false scope-drift flags and unverifiable criteria.
Read every file the amendment newly requires before resuming the work — listing it is not reading it.

`../operational/task-progress.md` records that the amendment happened and why; the brief records what the task now is.
Only material changes (new work items, new or changed acceptance criteria, new exclusions, newly required context) need the brief edit; a trivial clarification can stay in `../operational/task-progress.md`.
At the other end, a small auxiliary addition folded in mid-task (a typo-level fix the user wants carried along) needs only:
- a one-line Scope (Included) entry;
- the progress-log line;
- reconciliation of another section only when the addition genuinely affects it.

Amending the brief is ordinary task work — it is a task file inside `base..HEAD`, not a durable doc, so it needs no digest.
The **Base Commit must not change** on amendment: the task's change window still starts where the task was defined.

#### Adversarial Review

The optional Review activity's mechanics are in `adversarial-review.md`, read when Review work arises: independent dispatch, the fix→recheck loop, Review currency, the actual-delta recommendation, and the Review delta boundary.

#### Durable Changes (Captured at Finalization)

Do not write durable knowledge to General or Situational mid-task.
Keeping durable docs untouched until Finalization means a task that fails validation leaves no half-applied knowledge behind.
During Execution the task leaves two kinds of trace, and the durable docs are produced from them only at the Finalization boundary:
- **Breadcrumbs.** Durable-looking learnings land in `../operational/task-progress.md` as they happen, per Execution's breadcrumb discipline (see Execution).
- **Annex artifacts (optional).** The executor *may* hold a whole file under `../operational/digest-annex/` at its target mirror path when both conditions hold:
  - durable content is itself the task's output — a General or Situational doc authored or substantially rewritten as a deliverable, an exploratory findings doc, an external-behavior writeup;
  - the executor has already authored a coherent body while the work is fresh.

  Read `authoring.md` and `frontmatter.md` before authoring the body: the durable-doc invariants and wording convention, and valid frontmatter, bind it from the moment it is authored.
  Before authoring a General file held this way, take its subject, template, and frontmatter from `general-knowledge.md` and `startup/general-catalog.md`.
  The boundary copies what it finds, so a wrong subject or a wrong `source_of_truth` decided here is what lands.
  This is an available shortcut, not an obligation: the breadcrumb trail is the primary capture, and a whole-file body the executor does not warm-hold is drafted into `../operational/digest-annex/` at the digest step instead (below).
  `../operational/digest-annex/` is a holding area, not a durable write: nothing there is live until Finalization applies it, so it is reviewed at the boundary like everything else and may keep evolving as the task drifts.
  Hold warm when a finished, coherent artifact already exists and re-deriving it at the boundary would cost fidelity; otherwise a breadcrumb that records the discovery is enough.

The digester reads the settled delta — diff, commit messages, progress breadcrumbs, and any artifacts held under `../operational/digest-annex/` — against the existing knowledge base.
It produces **the digest** (`../operational/task-digest.md`, plus the `../operational/digest-annex/` files it routes): what durable knowledge to **capture**, which existing docs the delta **supersedes**, and which existing norms it **contradicts** (`../../.agents/skills/knowledge-digester/SKILL.md`).
`finalize` **applies** the digest to General and Situational in a single step, on the user's go; the gates at `finalize` are defined in `finalization.md`.

The digest states a change inline in `../operational/task-digest.md` when its exact final wording can be stated without the finalizer inferring or authoring omitted text — an incremental edit, or a new file small enough to state exactly.
A whole-file redo — a substantial rewrite, or a new file too large to state inline — is instead carried whole as its full proposed file under `../operational/digest-annex/` at its mirror path, warm-held there before the boundary and applied by copy.
This way a durable file the project will load is reviewed as itself rather than reconstructed at the boundary.
A redo body left unheld is authored by the finalizer at the boundary from the capture bullet and the progress breadcrumbs — a fallback that keeps a missing draft from blocking `finalize`, never the primary path (Annex artifacts above).
The fork is by scale of change, not by whether the change is whole-file or partial.

A task that produces nothing durable declares it in the digest as the explicit line "No durable knowledge to promote." — never a silent omission.
Close every change:
- a deferred or escalated item must emit a standing open question or risk in the durable docs, so nothing in flight silently disappears;
- superseded knowledge is removed or replaced, never left to read as current.

One named exception — safety rails land immediately.
A safety rail or sanctioned operation the user confirms mid-task must land at once in `../general/safety.md`.
A confirmed safety rail the agent is not yet obeying is worse than an early durable write, and because that file is loaded in every frame, writing it is what makes the rail bind.
Read `authoring.md` before writing it: this is a durable write made early rather than at the boundary, and it binds as it would at Finalization.
Where `../general/safety.md` does not exist yet, also read `general-knowledge.md` (The Index and the Catalog) first: the write creates the file from its template and earns its `../general/index.md` row.
Note it as a progress breadcrumb so the digest reads it as applied, not missing.
Then fold it into the brief with a one-line Scope (Included) entry (Amending an Active Task), so the git-hygiene classification reads the rail write as task-scoped rather than scope drift — the fold needs no fresh user confirmation.

Between tasks (when `../operational/task-brief.md` is at its placeholder) there is no digest: durable-doc changes are applied directly as ad-hoc work, under `ad-hoc.md`'s durable-doc invariants.

#### Work-Product Change

A materialized **draft** in `../operational/task-digest.md` — produced at the digest-ready transition, or on `cairn:digest` before one — is a preview of what `finalize` will promote, snapshotting the delta as it stands.
While a draft stands, the user's review arrives in either channel: hand edits to the file, or corrections stated in chat.
A chat correction to the draft is applied to the draft and breadcrumbed in `../operational/task-progress.md` before the reply ends.
A **work-product change** is any change to the task delta itself.
Operational bookkeeping is not the delta: progress-log entries (Review records included), digest materialization, standing-draft edits, annex edits, and candidate captures move nothing, and an annex file holds proposed durable content, not the task delta.
A source-of-truth code-cache instantiation or refresh is part of the task delta and is a work-product change.

The delta's state at a moment is captured as a **delta anchor** — a tree hash computed through a temporary index, never the real one:
- `GIT_INDEX_FILE=<temp-file> git add -A -- . ':(exclude)ai-context/operational'` (a fresh temp path, so the index starts empty);
- `GIT_INDEX_FILE=<temp-file> git write-tree` — the printed hash is the anchor.

The anchor covers every tracked and untracked-unignored file outside Operational, so bookkeeping never moves it and any work-product change does.
Each digest materialization, cold refresh, and inline reconciliation records its anchor in the progress log's **Digest Record**; each Review pass records its own with its entry in the Review section, and each actual-delta classification with its entry in the **Digest Record** (both defined in `adversarial-review.md`).
A draft **stands** while the current anchor equals its newest recorded one, and is **stale** where they differ.
A stale draft's unseen movement is the tree-to-tree diff between the recorded and current anchors (`git diff <recorded> <current>`); where that diff holds only local-only or generated files (Git Hygiene's classification), nothing moved — record the current anchor (a **re-anchor**) and the draft stands.
A recorded anchor that no longer resolves — git prunes unreachable objects after a grace period, so a long-dormant task can outlive its anchor — settles nothing: treat the draft as stale with an unknown boundary, reconciled only by the cold pass over the whole delta.
The draft itself stands — the edits it carries are reviewed state, and no reset may discard them — while later work-product changes accumulate as one reconciliation batch.
Those changes never trigger an automatic digest refresh one by one.
The next explicit `cairn:digest` or Finalization reconciles the whole batch once, inline where its exact durable effect is bounded and through the cold pass only where it is not (`finalization.md`, step 3; `../../.agents/skills/knowledge-digester/SKILL.md`, Refreshing a Standing Draft).
Finalize-entry `normalize` output is the sole exception — not a work-product change: Finalization settles draft staleness and Review currency against a finalize-entry anchor taken before `normalize` can rewrite the tree (`finalization.md`, step 1), and the post-rewrite `verify` rerun is its only gate.

#### Reaching Completion

Assessing digest readiness is a **claim** checkpoint: run its duties first (Task Checkpoints) — a cache write they make moves the delta anchor, so it lands before validation freshness or the actual-delta classification's currency is judged.

A **digest-ready transition** is a moment where all of these hold:
- the **claim** checkpoint's duties have run (Task Checkpoints);
- the `verify` evidence due at a digest-readiness claim is current (`validation-policy.md`);
- where the task created the project's first code and it bound moments that were unbound at its Base Commit, the progress log holds the proposed bindings and the user's answer, as defined in `validation-policy.md`;
- no task-state blocker stands — an undefined Base Commit, or an unresolved standing-draft conflict;
- the progress log's **Digest Record** holds no materialization.

At that transition, follow `adversarial-review.md`, Actual-Delta Classification before producing the digest.
Record the classification in the progress log's **Digest Record**.
Produce the digest before replying: dispatch the digester (`../../.agents/skills/knowledge-digester/SKILL.md`) and materialize its draft into `../operational/task-digest.md`.
This way, the durable knowledge the task would promote is a file to open rather than a command to know.
It applies nothing.

After materializing, follow `adversarial-review.md`, Actual-Delta Classification's post-materialization response.
Raise this close-out only at a genuine completion point, not as a per-turn nag.
At a completion point that does not reach digest readiness, produce no digest and name what is missing instead.
When the only reason is that a draft already stands, do not report that as missing readiness and do not dispatch another digest, because later changes accumulate against the draft's anchor as one reconciliation batch.
At that completion point, follow `adversarial-review.md`, Actual-Delta Classification before replying.
Say that the later changes are queued for one reconciliation at `finalize`, with `cairn:digest` available only when the user wants a refreshed preview now.
An unmet precondition means the delta is not settled, and digesting an unsettled delta buys the same refresh later at the same cost.

### Finalization

Finalization is one pass: on the user's `finalize`, follow `finalization.md` — the step-by-step procedure that owns the entry gates, the digest produce-and-apply paths, and the step ordering.

### Abandonment

A task can be dropped without finalizing, on an explicit user request only — never abandon a task unasked.
Like Finalization, Abandonment must leave a clean frame — the task's working-tree residue resolved, never orphaned in a tree no frame owns.

Determine what the task changed — code, and the effects git does not track — and propose the reversal, naming anything that cannot be put back.
An already-landed confirmed safety rail (Durable Changes) is excluded from the reversal: the user confirmed it as a standing boundary, not task residue, so it survives abandonment.
Proceed only on the user's go; a decline leaves the task active, not abandoned.
On the user's go, in order:
- carry out the reversal;
- reset `../operational/task-brief.md`, `../operational/task-progress.md`, and `../operational/task-digest.md` to their placeholders.
  Use the shipped bytes from the brief's Base Commit, never a retype (defined in `finalization.md`, step 7);
- clear `../operational/digest-annex/`.

Abandonment promotes nothing, writes no Archive entry, and reconciles no documentation.
A candidate this task's `define` picked up stays intact: Abandonment reconciles no candidates, so the recorded remainder survives (defined in `candidates-policy.md`, Reconciling).

### Chat Gates

The user drives task closure through chat, not by editing task files:
- `cairn:digest` — force an independent reconciliation of the durable knowledge now, against the delta as it stands (`../../.agents/skills/knowledge-digester/SKILL.md`).
  It produces or refreshes `../operational/task-digest.md` and applies nothing.
  The ordinary path to a reviewable draft is the digest-ready transition, which produces one unasked (Reaching Completion); this command is for a draft wanted earlier, or for the user to explicitly spend a fresh cold read on all changes accumulated since a standing one's anchor.
- `finalize` / `finalize the task` — run full Finalization.
  This is the single point at which the digest is **applied**: General and Situational are written, the progress record is archived, task files reset, and the task is committed.
  `finalize` is user-initiated and never automatic.
  It is also not unconditional: its entry gates and their mechanics are defined in `finalization.md` (steps 1 and 3).
- A plain mid-task commit request (`commit this`, `save the work`, `commit and resume`, or similar) — make an ordinary task-scoped commit and continue, its message describing the change, not the ceremony (task closure is marked by the Archive ledger, not the log).
  It does **not** produce or apply the digest and does **not** close the task.
  Because a task may span several such commits, Review and Finalization scope the whole task delta, not just the latest commit (see Adversarial Review).
- `abandon` / `discard the task` / `drop this task` — close the task without finalizing: undo the task's changes, then reset the task-tracking files to placeholders — on explicit request only (see Abandonment).
  Not a Finalization; produces no durable change and no Archive entry.

The **optional** acceptance-mirror — the "did this do what I wanted?" review — is to read `../operational/task-digest.md` before `finalize`: the digest-ready transition puts the draft there, and `finalize` applies what the user leaves in it.
