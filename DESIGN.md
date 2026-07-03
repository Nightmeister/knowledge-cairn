# Design Intent

*The operating experience Knowledge Cairn is built to create, and the design choices behind it.*

`DESIGN.md` is the human-facing rationale page.
The methodology files are written for agents; this page is for deciding whether the system is worth adopting.

## The claim

Knowledge Cairn is structured working memory for supervised AI-assisted development.

The bet behind it: AI-assisted coding has a context-control problem before it has an autonomy problem.
A capable agent reads code, writes code, discovers behavior, and carries a task forward faster than anyone can write down what it learned — and that knowledge lands in the worst place it could, the chat that happened to discover it.

You already know the shape of what follows.
A later session starts by reconstructing intent.
A later agent re-pays for a fact the last one already learned.
A decision from three weeks ago is a vague memory; a rule set in one prompt is missed in the next; a stale note keeps sounding current because nothing made it expire.

Cairn moves that knowledge into the repository, next to the code, where it can be read, reviewed, diffed, versioned, and corrected.
The chat becomes a workbench.
The repository becomes the memory.

## The failure mode

The hard part is not that teams lack documentation.
Most projects already have some mixture of README files, tickets, decision notes, comments, architecture diagrams, Slack threads, meeting notes, and tribal memory.
The hard part is that none of them reliably behaves as working memory for an AI agent arriving cold.

The agent needs to know what is true now, what is only assumed, what was decided, what is still open, what is safe to touch, what must not be touched, what command validates a change, and what prior work already discovered.
If those answers are scattered, stale, or trapped in conversation history, the agent fills gaps by inference.
That is useful for momentum and dangerous for correctness.

The obvious answer is a diligent secretary: capture each material fact when it appears, file it where the next reader will find it, keep it reconciled with the code, and flag contradictions instead of smoothing them over.
Humans do not reliably want to be that secretary.
AI is the first worker in the room that does not mind the paperwork.

But AI also needs supervision.
An agent can be instructed to maintain context and still violate its own instructions under task pressure.
Cairn therefore does not treat memory as automatic accumulation.
It treats memory as a controlled integration process.
New knowledge can be proposed by the agent, but durable knowledge lands only through a human-reviewed gate.

## The target experience

Cairn is built for a particular day-to-day feel.

A session should start oriented, not archaeological.
The agent reads the compact baseline, the active task brief, and the relevant knowledge indexes, then starts from the current project state rather than from a reconstruction of old chats.

A finding should not need to be discovered twice.
If a task reveals how an internal system really behaves, that knowledge should either become durable project context or remain explicitly unresolved as an open question.
It should not disappear because the conversation ended.

A durable change should pass human eyes as a diff.
Project knowledge should change the way source code changes: visible, reviewable, and reversible.
The agent can prepare the update, but the human accepts the update.

A chat should be disposable.
If the browser tab closes, the model changes, or the task moves to another machine, a fresh agent should resume from files.
Conversational memory is allowed to be helpful; it is not allowed to be the system of record.

Ceremony should scale with blast radius.
A small fix between tracked tasks should remain a small fix: validate it, commit it, move on.
The full lifecycle exists for work that earns tracking, not as a ritual tax on every edit.
And work the human steers turn by turn — an improvement session, a design conversation, a debugging triage across related issues — is a first-class task shape, not a misfit the definition gate argues with.

A project should be able to begin with Cairn, not only adopt it later.
The conversation where a project's foundations are settled — stack, purpose, scope — is the densest reasons-producing event in its life, and it normally happens before any system exists to keep them.
On an empty repository, onboarding therefore ends by opening a user-guided initiation task: the human thinks aloud or dictates, the agent captures the decisions and their reasons — rejected alternatives included — and the foundation lands as reviewed knowledge instead of chat history.

The agent should be useful without becoming quietly authoritative.
Inference is marked as inference.
Open questions stay open.
Conflicting evidence is surfaced rather than silently reconciled.
Rules hold until a human changes them.

## The operating model

Cairn separates current task state from durable project knowledge.
That separation is the core of the system.

Operational context answers: what are we doing right now?
It holds the active task, progress notes, the current context bundle, and execution state that matters during the task.
It is allowed to be temporary, tactical, and incomplete.

Durable knowledge answers: what should future tasks continue to know?
It holds rules, invariants, accepted decisions, boundaries, explanations, evidence trails, maps, risks, and open questions.
It is expected to remain current across tasks.

The installed project uses three live context tiers.
`ai-context/operational/` contains current task state.
`ai-context/general/` contains broadly loaded project knowledge.
`ai-context/situational/` contains task-relevant knowledge loaded on demand.
Finished task records settle into `ai-context/archive/`, which is consulted for history and rationale rather than treated as live truth.

The task lifecycle is the mechanism that keeps those tiers from blurring.

```text
Selection  ->  Definition  ->  Execution  ->  Finalization
(advise;       (write the      (do the work;  (promote durable
 you pick)      task brief)     optional        knowledge, archive,
                                review gate)    reset, commit)
```

Selection surfaces what is worth doing next; the human picks.
Definition makes the task explicit enough to execute and records the review boundary.
Execution performs the work and captures material discoveries without pretending they are already durable truth.
Finalization reconciles what changed, promotes durable knowledge, archives the task, resets operational state, and packages the result for review.

The lifecycle has this shape for two reasons.

The first is supervision: making sure you got what you asked for.
Definition bounds the ask (the brief) and anchors the diff (the base commit); the validation moments bound the proof, with commands you bind once — so the delta is reviewable against the ask, and "done" means your own checks pass: you fixed the yardstick in advance, and it stays fixed while the work happens.
Review exists for what tests cannot check: whether the work matches the brief's intent.

The second is memory: doing work and accepting project knowledge are separate acts.
Execution captures what the work teaches without pretending it is already durable truth, and Finalization is a phase of its own because that is where the human accepts it: the discoveries are promoted into the durable tiers as one reviewed step, the task record is archived, and the operational state resets so the next task starts clean.
Without that step, everything a task learned would stay in the chat that learned it.

## The knowledge model

Human readers naturally think in genres: requirements, decisions, external facts, discoveries, risks, assumptions, and open questions.
Cairn keeps those distinctions, but it does not primarily file knowledge by human genre.
It files knowledge by how an AI reader should treat it.

Some statements are normative: an invariant should stop work if it cannot be met; a rule should hold unless explicitly changed; a decision is a standing convention until replaced.
Some statements are descriptive: an observed repository fact is stronger than an external statement; an external statement is stronger than an inference; an assumption is weaker still.
Some files are references: a guide tells the agent how to proceed, a map routes it to the right owner, an explanation gives the reason behind a shape.

This is why Cairn's durable files carry deliberately small metadata.
The fields exist only where they change agent behavior and can be assigned consistently.
The detailed rationale for that model lives in `docs/knowledge-metadata-model.md`.

The practical test is simple: when a fresh agent opens a file, the words should fire the right behavior without requiring a private tutorial.
The vocabulary is therefore written in LLM-English: plain, explicit, and calibrated for a reader that arrives cold.

## Why the system is shaped this way

**Knowledge as code.**
Project knowledge is versioned, diffable, reviewable, and maintained under the same discipline as source.
The point is not to make documents prettier.
The point is to make knowledge changes visible enough to supervise.

**Human-gated by default.**
New information never silently overwrites accepted knowledge.
The agent may discover, infer, and propose.
The human decides whether the project accepts the change.
That gate is not decorative; it is how Cairn avoids turning AI memory into unreviewed authority.

**By-construction over remembered duties.**
Where a guarantee matters, Cairn tries to attach it to a step that must happen anyway.
Definition records the base commit, so the review boundary exists before execution starts.
Finalization is where durable knowledge is reconciled, so discoveries do not depend on someone remembering a separate documentation chore.
The baseline's total size is checked by exact command, not by estimation.
Onboarding seams carry detect signatures, so an install can verify what it changed.

**Code owns implementation truth; docs own reasons.**
Cairn does not try to duplicate the codebase in prose.
Current implementation detail should be read from source, tests, schemas, and runtime evidence.
Documentation should preserve what code alone does not: boundaries, decisions, rationale, evidence trails, operating rules, and open questions.
A doc that merely narrates the code is drift waiting to happen.
A doc that explains why the code has its shape earns its keep.

**Always current means no stale truth in live docs.**
Durable knowledge states present truth.
Superseded knowledge is removed from live files; git history and the task archive hold the past.
This is stricter than ordinary documentation practice because AI readers mis-bind stale prose as current more readily than humans do.
If a sentence is no longer true, it should not remain in the live knowledge tier as a historical aside.

**Tool- and stack-agnostic core.**
Cairn assumes a git repository and an AI coding assistant.
It does not assume a language, framework, database, test runner, editor, or model vendor.
Concrete commands are bound to validation moments inside the adopted project.
The methodology supplies the operating shape; the project supplies the mechanics.

**No installer program.**
Onboarding, repair, upgrade, and extension setup are semantic operations, not blind patches.
The payload is prose that adopters are expected to edit.
A conventional installer would have to assume pristine files or maintain a version database.
Cairn instead asks the assistant to read the actual state, reconcile by meaning, propose before writing, and stop on anything unclassifiable.
That makes the installer match the material: prose installed by a reader that can understand prose.

**Extensions leave the core unaware.**
Optional capabilities wire themselves through documented seams.
A project that does not use a given extension should not carry its assumptions in the core.
A project that does use one will get explicit wiring, self-checks, and a way back out.

## What Cairn is not

Cairn is not a spec-kit.
It can carry requirements, but it does not prescribe a product-planning doctrine.

Cairn is not an autonomous-agent framework.
It is built for supervised AI work, where the human remains responsible for direction, acceptance, and interpretation.

Cairn is not a guardrail system in the mechanical sense.
Its boundaries are written rules that a reading agent obeys — reliably enough to be worth writing, but nothing in Cairn technically prevents a violation.
Where a line must be impossible to cross rather than forbidden to cross, that enforcement — permissions, sandboxing, separate credentials — remains yours, outside the methodology.

Cairn is not a documentation generator.
It does not reward volume.
It tries to keep only the knowledge that changes future behavior.

Cairn is not a replacement for tests, review, design judgment, or source-of-truth systems.
It makes context inspectable; it does not make context correct by magic.

Cairn is also not the right overhead for every repository.
For a one-hour throwaway script, chat memory may be enough.
For a project that will survive multiple sessions, multiple agents, multiple decisions, or multiple rounds of discovery, the cost of unmanaged context starts compounding.
That is the point where Cairn is meant to pay for itself.

## Why this repository does not run Cairn on itself

This repository is the product, not a project using the product.
`system/` is kept as a faithful mirror of what lands in an adopted project, so everything that installs reads as it will read after installation.
A live install at the repository root would place an operational `ai-context/` beside the payload `ai-context/`, making the repository harder for both visitors and onboarding agents to reason about.

There is also a calibration reason.
Cairn needs evidence from real projects: codebases with validation gates, changing requirements, integration quirks, stale assumptions, and actual implementation churn.
A prose-only methodology repository is the least informative testbed for a system about AI-assisted development in code.

Field reports therefore matter more than self-application.
They show where the workflow holds, where the ceremony costs too much, which open questions deserve implementation, and which attractive ideas should stay unbuilt.

## Where the deeper reasoning lives

[docs/knowledge-metadata-model.md](docs/knowledge-metadata-model.md) explains the durable-knowledge metadata model and the vocabulary calibration method — and is the one rationale doc an adopted project can install, for editing durable knowledge in place.

[docs/open-questions.md](docs/open-questions.md) records candidate additions deliberately held back until real projects prove the need.

The interactive path is also intentional: clone the repository and ask an assistant why any part works the way it does.
The root [AGENTS.md](AGENTS.md) tells an agent opened in this repository to answer from the actual files.
For design interrogation, a grounded conversation often beats another static document.
