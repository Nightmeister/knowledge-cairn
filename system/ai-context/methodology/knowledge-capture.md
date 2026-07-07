# Knowledge Capture

Durable material arrives in the chat and does not survive it: the repository persists and the chat is discarded.
This file governs what to recognize in a turn and what to do before the turn ends; `ingestion.md` governs the same for a handed-over document, and `knowledge-seeding.md` the deliberate interview.

## What to Listen For

Three **listening surfaces** say what counts, and the startup context carries them in every frame that recognizes off-brief or between-task material:
- `startup/general-catalog.md` — a statement matching a subject's Instantiate When, which the project has no General file for yet;
- `../general/index.md` — a statement matching a row's Purpose, which an existing General file already holds, whether or not the catalog ever named its subject;
- `../situational/index.md` — a statement matching a row's Purpose, which an existing Situational file already holds.

A statement matching any is durable knowledge rather than passing conversation, even when it asks for nothing.
The frame decides what recognizing it means:
- between tasks — offer to file it in its durable home, once, in the turn it surfaces, never re-raised in that conversation — a pass is a decision for the conversation; for a user statement, name the handle in a clause; for agent-derived material, show the exact proposed write, since the user is deciding on content they did not author (`ad-hoc.md` governs the write);
- during a task, off the brief — the same one-time offer, to park it in `../operational/candidates.md`, because durable writes hold until Finalization (`task-lifecycle.md`, Durable Changes);
- during a task, on the brief — no offer: it is a breadcrumb in `../operational/task-progress.md`, recorded under What a Turn Records below.

A confirmed safety rail takes none of these routes; it lands at once, per the section below.

## Parking a Candidate

A capture that lands in `../operational/candidates.md` — an off-brief statement parked mid-task, follow-up work saved for later, a surfaced piece whose landing exceeds the current request — is written for the `task-selection-advisor`'s cold read:
- the entry is a pickup command and a functional body: `<verb> <slug>` — a short title, then what and why, enough to make sense of it later;
- the slug is two to four kebab words, unique among the live entries;
- the verb is `do` unless taking the work up would plainly reach for a brief — a default Selection may revise at pickup;
- captured mid-task, include the triggering context ("came up while doing X; matters because Y") and tag the entry with the active task's slug — `(from: <slug>)` — so the advisor can surface it as a follow-up of that thread.

Defined in `candidates-policy.md`.

## A Touchable Is the Trigger for a Rail

The agent does not volunteer safety rails — it nominates one when something real is about to be touched, for the user to confirm or decline (`startup/general-catalog.md`, the `safety.md` row).
A rail the user hands down unprompted needs no nomination: their statement is the confirmation, and it lands the same way.

Before acting on state the changeset neither describes nor can rebuild, you MUST stop and ask, unless `../general/safety.md`, where the project has one, already sanctions the operation.
Acting first destroys the occasion: a boundary cannot be consulted about once the act has crossed it, and the act leaves no trace in the diff to prompt the question later.
The test is that rebuild — with published state counted as unrebuildable, since an undo cannot retract what others may have fetched — not the scale of the act: creating a database role, dropping a schema, installing a tool outside the project, writing a credential, and pushing a branch all fail it, while editing a source file passes it, and so does anything the manifest regenerates.
Reading does not fail it: a read-only probe of state already there is how you learn what a rail should say.

At that stop, while the touchable is concrete (`authoring.md`, Authoring a Safety Rail, binds the wording, the caveat, and a grant's conditions):
- put the boundary or grant to the user;
- at a project's first nomination, tell the user that a rail is a written rule the reading agent obeys, not a mechanical guardrail.

A go-ahead for the single act at hand is an answer to the stop, not a grant: record a standing sanctioned operation only when the user confirms it as standing, conditions included.
A confirmed rail lands at once rather than waiting for Finalization: during a task by the lifecycle's named exception (`task-lifecycle.md`, Durable Changes), between tasks as an ordinary durable write (`ad-hoc.md`, The Floor).

## What a Turn Records

A turn that produces durable-looking material records it before that turn's reply is complete: for the work's own material on the brief, the frame decides where it lands, never whether it lands; inside a requested ad-hoc change, that authority covers the requested content alone — what the work surfaces beyond it takes the offer (What to Listen For), like a user statement outside the work, and a pass is a decision for the conversation.
What counts: discoveries, decisions, dead-ends, standing risks, and the diff-invisible learnings the diff cannot show — what you tried that failed and why, behavior you discovered against the code.
A decision records why it was made, not only what was decided — and a why that restates the chosen option's own pitch is not one; what a later reader needs is why this rather than what it beat.
Record a why only where one actually exists — the user's stated reason, or your own reasoning where the choice was yours to make.
A pick the user made without giving a reason is recorded as exactly that, never dressed in a manufactured rationale: an invented reason is worse than a missing one, because the next reader defends it.

An option the user declined is durable material in its own right, and it is not a dead-end: a dead-end is something tried that failed, while a declined option was never tried.
Record it with its reason and the decision it lost to.
Otherwise the record answers what was chosen and never what was considered, and the next session re-proposes what this one already rejected.

## The Capture Pass

During a task, this file's material arrives faster than it is recorded: under delivery pressure a decision's outcome reaches `../operational/task-progress.md` while its reason stays in the chat, which will eventually be discarded.
A **capture pass** goes back over what the task has produced so far and recovers what the turns dropped: read the progress log entire, ask of it what What a Turn Records calls for — the discoveries, decisions, dead-ends, and standing risks it implies but does not carry — and record what the reading and the conversation together recover.
It is the backstop for What a Turn Records, never its replacement: a turn still records its own material before its reply is complete.
Record what a pass recovers as new entries at the tail, referring back to the work they explain; the append-only sections are never rewritten to insert them.
Ground that a pass has already covered yields nothing the second time, so a pass is never scoped or skipped to avoid repeating one.

The moments a pass is due are the task checkpoints `task-lifecycle.md` names for it (Progress Log).

A pass running in the session that produced the material reaches the conversation as well as the log.
One running after a session boundary reaches only the log: say so where you report it, because the earlier session's warm material is gone and a silent pass reports that loss as completeness.
