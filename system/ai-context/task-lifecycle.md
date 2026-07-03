# Task Lifecycle

This is the binding process layer: the task lifecycle, how durable knowledge is promoted, and which skills run when.
It is methodology, not project-domain knowledge.

It pairs with:

- `README.md` — the knowledge-tier model (Operational / General / Situational) and context loading.
- `operational/README.md` — the Operational tier index: file roles and where each rule lives.
- `operational/baseline-charter.md` — the `operational/baseline.md` content rules and size budgets (load when updating baseline).
- `operational/finalization.md` — the step-by-step Finalization procedure (load at Finalization).
- `operational/validation-commands.md` — the validation **moments** (`normalize-code` → `verify` → `normalize-docs`) and the verify-family primitives (`focused-test`, `fast-check`, `diff-hygiene`), the contract each moment carries, and the project's command bindings.
  This methodology references validation by moment name; that file owns what each moment may touch and the commands that run.

Load this doc for Definition, Execution, or Finalization.
Skill trigger phrases live in `../AGENTS.md` (the always-loaded router); per-skill guardrails live in each `../.agents/skills/<name>/SKILL.md`.

## The Working Surface

Work runs in a single stream on the repository's main branch.
`operational/task-brief.md` is the contract, `operational/task-progress.md` the overlay, and `operational/baseline.md` the finalized orientation and context router — updated at Finalization, after General/Situational promotion, never mid-task.

## Ad-Hoc Work (No Brief)

Not every change needs a task brief when no task is active.
A brief is for work that needs to be **tracked** — it is not permission to touch the code.
Between tasks, small, low-blast changes may be made ad-hoc.
Ad-hoc work skips the *ceremony* (the brief, `operational/task-progress.md`, the archive entry), never the *checks*.

Two obligations bind every change, brief or not:

- **Validation proportional to blast radius.** A quick fix skips the paperwork, not the tests.
  Scale validation to what the change can break: a trivial doc or comment fix may need little or nothing; a change to a schema, a source-of-truth doc, a contract, or shared behavior must run the checks its blast radius demands — the affected `focused-test` and a `fast-check`, escalating to running the full `verify` list when the blast radius is wide.
  "Quick" must never mean "unchecked."
- **A durable record.** Ad-hoc work's record is the commit — a clear message stating what changed and why.
  The commit may be made manually by the human or through an ordinary commit request.
  (A brief's record is its archive entry.)
  Between-task durable-doc edits additionally obey the durable-doc invariants (see Durable Changes).

Reach for a brief — without being required to — when the work spans multiple sessions, agents, or machines; will be built on or need explaining later; has large or ambiguous scope a written boundary would keep from drifting or landing half-done; or should be adversarially reviewed (review runs against a brief, so "I want this reviewed" is itself the signal to write one).

Advise, then comply only when no task is active.
When an ad-hoc request looks bigger than a quick fix — wide blast radius, a change to the project's source-of-truth artifacts (code, schemas, contracts) or to shared behavior, or scope that will clearly sprawl — say so and recommend doing it as a brief instead, with a one-line why.
If the user still wants it ad-hoc, proceed — and hold the validation floor regardless.

When a task is active, ad-hoc file-changing work is never applied as asked.
If the user asks for work outside the active brief and the request would create, edit, delete, stage, or commit any file, do not apply it silently — it would corrupt the active task's `base..HEAD` Review/Finalization boundary.
Lead with the ways forward, not a flat refusal: offer to fold the work into the task as an amendment (for a small unrelated fix this is a one-line Scope addition — see Amending an Active Task), park it in `operational/candidates.md`, or defer it to a separate workspace or to after the task finalizes or is abandoned.
Apply nothing until the user picks one.
Read-only questions and commands may proceed.

## Document Ingestion

When the user hands over information about the project — a repo file, a URL, an attachment — to be put where it belongs ("I have this doc about the project"), load `operational/ingestion.md` and follow it.
It routes the content through one routing table the user approves; its ceremony follows the Ad-Hoc Work rules above and the Durable Changes rules below, never a process of its own.

## Lifecycle

The four phases are Selection → Definition → Execution → Finalization.
They are context-state transitions, not heavyweight project management.
Review is not a phase but an optional adversarial-review **gate within Execution** (see Review Gate below): it creates no state of its own, and remediating its findings is ordinary Execution work.

### Selection

Advisory and read-only.
To recommend, review, analyze, or check candidates against current evidence, use the `task-selection-advisor` skill.
The advisor's analysis must not mutate `operational/task-brief.md`, `operational/task-progress.md`, or `operational/baseline.md`, and must not implement work — it proposes only.
Recording an accepted proposal into the candidate list (`operational/candidates.md`) is a separate, human-gated append the invoker makes on the user's say-so; the advisor never writes the file itself.
No task is active until it is written into `operational/task-brief.md` during Definition.

### Definition

Write the accepted task into `operational/task-brief.md` using `operational/task-brief.template.md`.
Record the task's slug — inherited from the candidate on `define <slug>`, minted otherwise (two to four kebab words, the `operational/candidates.md` format, checked against live candidates only): it names this thread in candidate tags and the archive filename.
Select Required Situational by scanning `situational/index.md`: include each file whose Use When matches the task, each with a one-line reason, and record `none` rather than leaving the section blank — do not name Situational from memory.
Recommend a reasoning-effort level for the executing agent in the Definition chat response only, using the scale the tool offers; it is not written into the brief.
Calibrate by task shape: lowest for mechanical edits with no real ambiguity; moderate for a small implementation or documentation update with known files and clear acceptance criteria; higher for discovery, reconciliation, schema/API mapping, or implementation with moderate ambiguity; toward the top of the scale for cross-system reasoning, risky migrations, security-sensitive work, or careful source-of-truth separation.
The recommendation names the need; whether hard work earns the tool's maximum tier is the user's cost call, not a task property.
Do not put proposed prompt text in `operational/task-brief.md` — that goes only in the chat response.
Leave `operational/task-progress.md` at its placeholder until Execution begins.
Definition alone must not create an empty progress skeleton; a prior task's unfinished progress is reset only on explicit user authorization — an explicit abandon/discard request is such an authorization (see Abandonment).

Active-task guard: before defining a new task, check `operational/task-brief.md` and `operational/task-progress.md`.
If either holds unfinished active work, refuse the new Definition and say whether the request is adjacent to the active task — if adjacent, suggest extending the active task; if not, recommend abandoning or finalizing the active task first (see Abandonment); if the user still chooses to proceed over unfinished work, require an explicit override and warn it will likely break task-state continuity and Finalization.

Require a clean worktree at Definition.
Before writing a new brief, run `git status --short`.
If any tracked or untracked file is present, stop and ask the user to commit, stash, remove, ignore, or otherwise resolve the dirty state before Definition continues.
Do not define a new task on top of unrelated working-tree changes, and do not try to preserve them in task state.

Record the Base Commit.
After the worktree is clean and before staging the brief, capture the current `HEAD` SHA (`git rev-parse HEAD`) into the brief's Base Commit section.
This is the task's change-window anchor: everything in `base..HEAD` plus the task-scoped working-tree changes is the task delta that Review and Finalization inspect.
If the repository has no commits yet, record `(root)`.

Set the Review requirement.
Record whether adversarial review is `required` in the brief's Review field: default `required` when the task touches the project's source-of-truth artifacts — its code, schemas, or contracts — or carries behavior-equivalence, migration, or production-safety risk, and recommend it in the Definition chat response; default `not required` otherwise.
Writing Cairn's own knowledge docs does not trip the default by itself, however authoritative the doc: durable-doc changes already pass through the human-approved knowledge-promotion gate, where the diff is the deliverable the user reads.
The user may override either way; record the decision and its reason.
A `required` brief blocks Finalization until an independent review (and any recheck) reports no outstanding blockers, or the user explicitly chooses to proceed after a disputed blocker is explained.

### User-Guided Tasks

Some work is steered by the human turn by turn — an improvement session worked as directed, a design conversation, a debugging triage that works a list of related issues over one shared surface rather than opening a task apiece, the opening conversation of a brand-new project — rather than specified up front.
That is a first-class brief shape, not a degenerate one: Definition must not refuse it for lacking enumerable work items, and must not manufacture concreteness the work does not have — an invented work-item list or padded acceptance criteria are Definition defects, not rigor.

A user-guided brief differs from a spec-shaped one in exactly two places:

- **Scope (Included) may be a theme** ("UX improvements to the settings flow, as directed in-session") — provided Scope (Excluded) still does real work: the theme plus the exclusions must be sharp enough to classify any changed file as in or out, because the git-hygiene classification and the active-task ad-hoc guard depend on that boundary, not on an item list.
- **Acceptance Criteria may hold only the checkable floors** — the standing validation floor and whatever focused checks apply — with no completeness criterion at all.
  Completeness is what the user's `finalize` declares, exactly as for any task; do not invent a checkable stand-in for it.

Review is judged by what the task touches, as for any brief — the shape itself neither requires nor waives it.
Where Review is set `not required` because the human steers and confirms each change inline, record that as the reason, and re-evaluate on amendment as usual.
Everything else applies unchanged: Base Commit, the progress currency floors, knowledge-promotion capture, git hygiene, validation proportional to blast radius, and the chat gates.

A user-guided task adds one gate of its own before Finalization: read the captured decisions back to the user — "here is everything I captured; what did I miss?" — and fold the answer in before the package is applied.
This exists because the conversation is often the only diff such work leaves: Finalization's diff-reconciliation has nothing to check the package against, so the human, who was present, is the reconciliation source — a capture the scribe missed leaves no other trace.

### Execution

`operational/task-progress.md` is the in-flight overlay on `operational/baseline.md`.
Instantiate it from `operational/task-progress.template.md` when Execution begins, and keep it current: record meaningful progress, discoveries, validation attempts, risks, and changed assumptions there — for execution prompts, follow-ups, and corrections that belong to the brief, across chats.
The binding currency floors are the mechanical moments: bring it current before any task-scoped commit, before dispatching review, immediately after a review or recheck returns, and at any finalization-readiness claim.
Between those floors, update it when a turn's outcome would be expensive to reconstruct — a material discovery, a changed assumption, a validation result worth keeping — rather than as a per-turn ritual; it must stay current enough for a fresh agent to resume without replaying the chat.
It describes only the current task, not a historical log.
Do not write volatile generated identifiers (local row ids, batch ids, run ids) into durable Operational/Situational docs as if they were stable references — use natural keys, externally meaningful ids, timestamps, command arguments, and sanitized result paths; volatile ids may appear only as temporary notes in `operational/task-progress.md` or in the knowledge-promotion package's raw candidate lines, removed or generalized at packaging and before durable docs are finalized.
Ad-hoc requests that did not start from `operational/task-brief.md` MUST NOT update `operational/task-progress.md`.

When follow-up work surfaces mid-task that is too big or off-scope to fold in ("save this for next"), capture it to `operational/candidates.md` with the triggering context and a thread tag — the `task-selection-advisor` runs later, cold, and needs that to act on it.
See that file's discipline.

Git hygiene: treat `git status --short` as the explicit **classification** surface.
At material checkpoints — before review, before Finalization, before a task-scoped commit if one is being made, and before handing work to another agent or role — run it and classify every changed and untracked file as task-scoped, local-only/generated, or unexplained.
A file earns the task-scoped bucket only when it falls within the brief's Scope (Included); a changed or untracked file outside that boundary is scope drift, however task-related it looks — route it through Amending an Active Task or the Ad-Hoc Work rules instead of classifying it in.
The lifecycle's own operational task files are task-scoped by construction, never scope drift — `operational/task-brief.md` and its amendments, `operational/task-progress.md`, `operational/task-knowledge-promotion.md`, `operational/payload/`, and `operational/candidates.md` captures: the brief's Scope bounds the work, not the lifecycle's bookkeeping about the work.
This is a classification action, not a validation gate — do not skip it because heavier validation is deferred.
Legitimate task-created source, test, script, fixture, and documentation files must be classified before review, Finalization, or role handoff; if a file is intentionally not promoted, keep it unstaged and record the reason in `operational/task-progress.md`.
Do not stage local-only runtime artifacts or private/generated working files (environment files, logs, data dumps, dependency directories, transient caches, unpromoted generated artifacts) — they stay untracked or ignored; if such a file matters only as validation evidence, record the result rather than staging the file.
Mid-task commits are optional and are not a substitute for Finalization.
At Execution startup, an already staged `operational/task-brief.md` that defines the active task is the expected Definition handoff — treat it as task-scoped.

In-flight validation uses the smallest sufficient subset: a `focused-test` during iteration, with a `fast-check` and a `diff-hygiene` check at meaningful checkpoints or when the change needs them.
The bound moment lists run at Finalization, not as a routine pre-staging step — in-flight work wields the verify-family primitives, not the moment lists — unless the user or task brief asks earlier, or a finalization-readiness claim makes the `verify` list due (`operational/validation-commands.md`, Recording that validation ran).
(The validation moments and the project's command bindings are owned by `operational/validation-commands.md`.)
This validation rule narrows command selection only; it does not relax the git-hygiene staging obligation.

Do not mutate `operational/baseline.md` or durable General/Situational mid-task to reflect in-flight work; capture durable changes in the knowledge-promotion package instead (next section — including its one named exception, user-confirmed safety rails).

### Amending an Active Task

When the user extends or adjusts the current task rather than starting a new one (signals like "extend scope to include…" or "as part of the active task"), amend `operational/task-brief.md` in place and log the change event in `operational/task-progress.md`.
The brief is the contract Review and a fresh agent read against, so it must stay the task's current, internally consistent definition — not the original narrow one plus a note elsewhere.

An amendment is rarely one line in the Objective.
Reconcile **every affected section** of the brief so the whole contract matches the new scope — typically Scope (Included/Excluded), Acceptance Criteria, Required Outputs, Inputs And Evidence, Required Situational/General, Open Questions — and the Review field: re-evaluate it against the extended scope, since an extension can trip a high-risk trigger that the original `not required` decision predates.
A new work item with no matching acceptance criterion, output, or loaded context is an incomplete amendment: Review checks work against the brief's acceptance criteria and scope, so a half-updated brief produces false scope-drift flags and unverifiable criteria.

`operational/task-progress.md` records that the amendment happened and why; the brief records what the task now is.
Only material changes (new work items, new or changed acceptance criteria, new exclusions, newly required context) need the brief edit; a trivial clarification can stay in `operational/task-progress.md`.
At the other end, a small auxiliary addition folded in mid-task (a typo-level fix the user wants carried along) needs only a one-line Scope (Included) entry plus the progress log line — reconcile the other sections only if the addition genuinely affects them, and re-check the Review field only if it could trip a high-risk trigger.
Amending the brief is ordinary task work — it is a task file inside `base..HEAD`, not a durable doc, so it needs no knowledge-promotion package.
The **Base Commit does not change** on amendment: the task's change window still starts where the task was defined.

### Durable Changes (capture for Finalization)

Within a task, durable knowledge lands in the reviewable **knowledge-promotion package** (`operational/task-knowledge-promotion.md` + `operational/payload/`) and is applied to General/Situational/`operational/baseline.md` in a single step at Finalization, on the user's approval — never mid-task.
One named exception: a Hard Boundary or Sanctioned Operation the user confirms mid-task lands immediately in both its homes — the `../AGENTS.md` rails and `general/boundaries.md` — because a confirmed safety rail the agent is not yet obeying is worse than an early durable write.
Log the early application as a raw line in the package, so Finalization's reconciliation reads it as applied, not missing.
The package is also the **capture surface**: the moment a durable-looking discovery, decision, or standing risk lands, append it as one raw line to the package's Candidates (captured, not yet packaged) section — a single event-triggered write, so the package accretes visibly as work proceeds rather than being reassembled from memory at the end.
The guarantee that no durable change is dropped is Finalization's reconciliation of the package against the task diff (`operational/finalization.md`), not this capture step.
`operational/task-progress.md` stays pure execution narrative and holds no durable-knowledge capture of its own.
Raw candidates mature at the mechanical packaging moments — before a task-scoped commit, before dispatching review, and at any finalization-readiness claim: promote each into a proper Changes entry, or strike it with a one-line reason; a raw candidate is buffer text, never applied as-is.
If the work produced no durable knowledge and no durable-package decision, leave `operational/task-knowledge-promotion.md` unchanged; agents must not invent filler just to touch the file.
A task that produces nothing durable declares it by the time Finalization or a finalization-readiness claim is on the table: `operational/task-knowledge-promotion.md` holds either the package or the explicit line "No durable knowledge to promote." — never the untouched placeholder, which Review and Finalization read as an omission, not a decision.
In the package, whole new or substantially rewritten files go under `operational/payload/` at their target mirror path; small edits to existing files are described inline in `operational/task-knowledge-promotion.md`.
The package is never drained mid-task: keeping durable docs untouched until Finalization means a task that fails validation leaves no half-applied knowledge behind.
General/ Situational owners are applied before any dependent `operational/baseline.md` summary.
Close every change: a deferred or escalated item must emit a standing open question or risk in the durable docs so nothing in flight silently disappears, and superseded knowledge is removed or replaced, never left to read as current.

Between tasks (when `operational/task-brief.md` is at its placeholder), apply requested durable-doc changes directly, bypassing the package — this keeps ad-hoc and mechanical fixes low-ceremony.
Bypassing the package skips only its staging/approval/archive ceremony, not the durable-doc invariants: a direct change must still obey the Baseline Charter budgets and content routing, carry valid frontmatter and a current `situational/index.md` row, and scrub any superseded reference to current.

### Always-Current (no supersession)

Durable docs hold **current truth only**.
When a live doc (a rule, decision, or reference genre) changes, the task making the change **scrubs every stale reference to current** — rewrite or delete the old form; do not leave "this used to be true" in the knowledge base, because an AI reader mis-binds it as current.
Before deleting a dead form, promote any still-live *lesson* into current guidance ("avoid X; it fails because Y") so the lesson survives as a present-tense rule, not a historical narrative.
Delete fully: leave no guard asserting the absence of what was retired — an "X no longer exists / is not a thing" note is itself a stale reference, and it introduces the dead concept to readers who would otherwise never meet it.
The "what changed and why" lives in the task's `archive/` record; git holds the prior material.
There is no `superseded_by`/`status` tag — git is the supersession store.
This scrub applies to **live** docs; **record** docs (`evidence`, `log`) instead accumulate dated entries — distill their standing consequence into a live doc rather than rewriting them.
A wide change may warrant an explicit `documentation-auditor` pass to confirm no stale reference survives.

### Review Gate

Review is an optional adversarial-review **gate within Execution**, not a separate phase: it runs against the in-flight task delta, and any fixes it prompts are ordinary Execution work that re-enters this gate on a recheck.
When no review is required, Execution proceeds straight to Finalization.

Whether adversarial review is required is recorded in the brief's **Review** field, set at Definition (see Definition).
It defaults to `required` for high-risk work — the project's source-of-truth artifacts (code, schemas, contracts), behavior-equivalence, migration, or production-safety — and `not required` otherwise; the user may override either default, and the recorded value governs.
Run review with the read-only `adversarial-reviewer` skill when the brief marks it `required` or the user asks.

Review runs **independently**: dispatch it to a sub-agent with a fresh context — preferably a different model — so the work is judged by a reviewer that did not write it.
The dispatch prompt carries only pointers to the artifacts under review — `operational/task-brief.md`, `operational/task-progress.md`, the task delta, and the relevant General/ Situational — never the implementing agent's own summary, conclusions, or argument for why the work is correct; handing a reviewer the author's narrative anchors it and defeats the independence this gate exists for.
The main agent must not silently run or skip it: when review is due it offers to dispatch the sub-agent.
If the environment has no sub-agent/fresh-context capability, notify the user that independent review is unavailable and offer an explicitly marked inline adversarial review as the fallback.
Run that inline fallback only if the user accepts; record the limitation in the review report and Finalization notes.
After the author addresses findings, the re-run is a **recheck** (verify each prior finding is resolved and catch any new issue the fixes introduced).
Finalization is blocked while a `required` review is outstanding or its latest recheck still reports blockers, unless the user explicitly chooses to proceed after a disputed blocker is explained; a `not required` brief does not block on review, though the user may request one at any time.

When adversarial review runs, its range is the task delta: the commits in `base..HEAD` — where `base` is the Base Commit recorded in `operational/task-brief.md` — plus the task-scoped staged, unstaged, and untracked changes in the working tree.
Do not review only the current uncommitted diff.
If `operational/task-brief.md` records no Base Commit, the review boundary is undefined: stop, report the task-state defect, and ask the user to supply the intended base commit or abandon/redefine the task.
Do not infer a fallback boundary from `archive/index.md` or any other file.

Review evaluates validation sufficiency against the lifecycle stage under review: during ordinary Execution or pre-finalization review, not-yet-run finalization moments (the bound `normalize-code`, `verify`, and `normalize-docs` lists) are the expected mid-task state — not blockers, and not worth reporting — unless the brief required them earlier or there is evidence of a current failure, in which case they block.
When finalization readiness is claimed, the evidence due is the `verify` list: missing or stale `verify` evidence (per label) is a blocker, and a failing label blocks unless exact pre-existing unrelated failure evidence is recorded.
`normalize-code` runs at Finalization entry and `normalize-docs` after promotion, so their absence at the claim is expected, not a finding.

After a review returns, the main agent: records the verdict and each finding (blocking and non-blocking) into `operational/task-progress.md` at the currency floor this triggers, so a later recheck reads prior findings from a durable file rather than chat continuity; fixes valid blockers before Finalization; when disagreeing with a claimed blocker, explains the disagreement and asks the user whether to proceed, fix, or redefine the task; asks whether non-blocking issues are handled now, during Finalization, or deferred as follow-up candidates; and reruns review as a recheck after addressing findings.
A `required` review is satisfied only when its latest pass — initial review or recheck — reports no outstanding blockers on the current state.

### Finalization

Finalization promotes General/Situational first, archives `operational/task-progress.md` under `archive/`, then updates `operational/baseline.md` as a compact state summary/router and reconciles `operational/candidates.md` (harvesting new follow-ups the task surfaced; clearing or trimming candidates it completed), resets `operational/task-brief.md` and `operational/task-progress.md`, stages all intended task-scoped changes (including legitimate untracked files), and commits.
Baseline size-budget violations are blockers.
The full step-by-step procedure is in `operational/finalization.md`.

### Abandonment

A task can be dropped without finalizing.
On an explicit user request to abandon, discard, or drop the active task, reset `operational/task-brief.md`, `operational/task-progress.md`, and `operational/task-knowledge-promotion.md` to their placeholders and clear `operational/payload/`.
Because durable knowledge is applied only at Finalization, the discarded knowledge-promotion package holds nothing live: abandonment promotes nothing, writes no `archive/` entry, and needs no documentation reconciliation.
Code and commits the task already produced are left as-is for the user to keep, revert, or salvage — abandonment resets task tracking, not the working tree.
It is user-initiated only; never abandon a task without an explicit request.

### Chat Gates

The user drives task closure through chat, not by editing task files:

- `finalize` / `finalize the task` — run full Finalization.
  This is the single point at which the knowledge-promotion package is applied: General/Situational and `operational/baseline.md` are written, the progress record is archived, task files reset, and the task is committed.
  `finalize` is the user-initiated trigger for this gate; it is never automatic.
  Unless the user explicitly excludes or amends part of the knowledge-promotion package, the command approves applying the pending knowledge-promotion package as part of Finalization.
- A plain mid-task commit request (`commit this`, `save the work`, `commit and resume`, or similar) — make an ordinary task-scoped commit and continue.
  It does **not** apply the knowledge-promotion package and does **not** close the task.
  Because a task may span several such commits, the review gate and Finalization scope the whole task delta, not just the latest commit (see Review Gate).
- `abandon` / `discard the task` / `drop this task` — reset the task-tracking files to placeholders and clear `operational/payload/` without promoting or archiving (see Abandonment).
  Not a Finalization; produces no durable change and no archive entry.

Before finalizing, briefly echo what will be applied (durable-doc changes, baseline edits, staged files) so the user sees the effect — and flag any package entry first captured at finalization-readiness packaging rather than during the task, so end-loaded additions are visible instead of blended in.
If the user amends, excludes, or objects to any part of that echo, honor that before applying the knowledge-promotion package; otherwise the `finalize` command is the approval to apply it.

## Methodology Feedback

`methodology-feedback.log.md` (a sibling of this file) is a local, git-ignored, append-only log for self-improvement observations.
These observations may be documentation failures, confusing workflow language, missing enforcement points, automation opportunities, or ordinary process-hygiene misses such as wrong frontmatter, unrecorded progress/knowledge-promotion, or a skipped phase step.
Capturing one is intentional feedback, not a determination that the framework itself is broken.
The log is not project knowledge, task state, or history, and it is never loaded as task context.

It is fed by the read-only advisory skills — `task-selection-advisor`, `adversarial-reviewer`, and `documentation-auditor` — which **report** such observations; the **invoker** (the main agent that dispatched the skill) surfaces them to the user so they are not lost in the noise, and **appends** them to the log.
The skills never write it themselves.
The main agent may also append on its own behalf, on a hard trigger only: two methodology docs that disagree, or a framework instruction that cannot be satisfied as written — append, don't judge, same as any capture.
The trigger is deliberately that narrow so the log stays observation, not opinion: softer signals — confusing language, automation ideas — reach it through the skills' reports.

Capture is mechanical: the observer — an advisory skill, or the main agent itself — flags that something is worth later methodology attention; nobody judges at capture time whether it is recurring, systemic, a docs fix, or an automation feature.
That analysis is a separate, human-initiated pass where the user points the assistant at the log and the patterns become visible in aggregate — the material for deciding a real system improvement.
Nothing in this loop changes the methodology automatically; the log is inert until acted on deliberately.

Entry format (append, newest last).
Each entry must stand on its own — git and the task archive will not reliably preserve the surrounding context (a lapse is usually fixed in the worktree before it lands, and it is usually unrelated to the task), so capture enough to reconstruct it later without them:

```
## <YYYY-MM-DD> — <short title>
- Observation: <the specific process-hygiene issue, documentation failure, ambiguity, or automation opportunity>
- Where: <file(s)/artifact + the phase or step where it happened>
- Caught by: <which review / recheck / audit / advisor analysis — or the main agent, for a self-appended entry>
- Task context: <what was being worked on — enough to picture it later>
- Expected: <what the correct state should have been>
- Resolved in place: <what was done, if anything>
```
