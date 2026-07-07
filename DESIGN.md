# Design Intent

*What Knowledge Cairn is built to get right, and the design choices behind it.*

`DESIGN.md` is the human-facing rationale page.
The methodology files are written for agents; this page is for deciding whether the system is worth adopting.

## The Claim

Knowledge Cairn is structured working memory for supervised AI-assisted development.

The bet behind it: AI-assisted coding has a context-control problem before it has an autonomy problem.
A capable agent reads code, writes code, discovers behavior, and carries a task forward faster than anyone can write down what it learned — and that knowledge lands in the worst place it could, the chat that happened to discover it.

Cairn moves that knowledge into the repository, next to the code, where it can be read, diffed, versioned, and corrected.
The point is not tidier documents; it is to make knowledge changes visible enough to supervise.
The chat becomes a workbench; the repository becomes the memory.

## The Failure Mode

The hard part is not that teams lack documentation.
Most projects already have some mixture of README files, ticketing, backlog lists, decision notes, code comments, architecture diagrams, Slack threads, meeting minutes, and tribal memory.
The hard part is that none of them reliably behaves as working memory for an AI agent arriving cold.

The agent needs to know what is true now, what is only assumed, what was decided, what is still open, what is safe to touch, what must not be touched, what command validates a change, and what prior work already discovered.
If those answers are scattered, stale, or trapped in conversation history, the agent fills gaps by inference.
That is useful for momentum and dangerous for correctness.

## The Obvious Answer, and the Catch

The obvious answer is a **diligent secretary**: capture each material fact when it appears, file it where the next reader will find it, keep it reconciled with the code, and flag contradictions instead of smoothing them over.
Then, when the next task is defined, assemble its context out of what was filed rather than out of memory.
Humans do not reliably want to be that secretary; AI is the first worker in the room that does not mind the paperwork.

But AI also needs supervision.
An agent can be instructed to maintain context and still violate its own instructions under task pressure.
Cairn therefore does not treat memory as automatic accumulation, but rather as a controlled integration process.
New knowledge can be proposed by the agent, and it lands at your approval, reviewable as a proposed change set before it becomes durable knowledge.
That gate is not decorative: it is what keeps AI memory from becoming unreviewed authority.

## What It Should Get Right

These are the properties Cairn is built to hold.

A session should start oriented, not archaeological.
The broadly loaded project knowledge, the code-owned orientation cache where code exists, and any active work's written scope and progress are all on disk before the session opens, so it starts from where the project actually is rather than from a reconstruction of old chats.

A finding should not need to be discovered twice.
If a task reveals how an internal system really behaves, that knowledge should either become durable project context or remain explicitly unresolved as an open question.
It should not disappear because the conversation ended.

An idea should cost almost nothing to keep.
Work generates them faster than it can absorb them — a refactor noticed mid-fix, a stale doc, a question nobody answered.
When parked with enough context to make sense cold, they are the cheapest memory in the system.
Without somewhere to park them, they die with the chat that had them.

A durable change should be reviewable the way a code change is: visible, reversible, and never landed on the agent's own initiative.
The proposal is there before it lands, when you ask; the final wording is always there afterward, in the committed change.
Closing a task without reading that proposal is still your go-ahead, so it lands as drafted — the gate is yours to use, not a checkpoint that stops and waits for you.
You command the update, and a conflict with an existing invariant stops for you before anything lands.

A chat should be disposable.
If the browser tab closes, the model changes, or the task moves to another machine, a fresh agent should resume from files.
Conversational memory is allowed to be helpful; it is not allowed to be the system of record.

Ceremony should follow what the work needs, not what it weighs.
The lifecycle exists to turn a tracked delta into durable knowledge, so work that will not be built on, explained later, or reviewed has nothing for it to turn — and should not pay for it.
And work you steer turn by turn — an improvement session, a design conversation, a debugging triage across related issues — is a first-class task shape, not a misfit the system has to be talked into accepting.

A project should be able to begin with Cairn, not only adopt it later.
The conversation where a project's foundations are settled — stack, purpose, scope — is the densest reasons-producing event in its life, and it normally happens before any system exists to keep them.
Installing first is the difference between that conversation landing as reviewed knowledge, rejected alternatives included, and landing as chat history.

The agent should be useful without becoming quietly authoritative.
Inference is marked as inference.
Open questions stay open.
Conflicting evidence is surfaced rather than silently reconciled.
Rules hold until you change them.
None of that is a request you re-make each session; it is written into the context every session loads.

## The Operating Model

Cairn separates current task state from durable project knowledge.
That separation is the core of the system.

Operational context answers: what are we doing right now?
It holds the active task, progress notes, pending knowledge promotion, saved follow-ups, and execution state that matters during the task.
It is allowed to be temporary, tactical, and incomplete.

Durable knowledge answers: what should future tasks continue to know?
It holds rules, invariants, accepted decisions, boundaries, explanations, evidence trails, maps, risks, and open questions.
It is expected to remain current across tasks.

The installed project carries that split as three live tiers plus the Archive, and the task lifecycle is the mechanism that keeps them from blurring.
[README.md](README.md) names the tier directories and diagrams the lifecycle's four phases; what follows is what each phase is *for*.

Selection surfaces what is worth doing next; you pick.
Definition makes the task explicit enough to execute.
Execution performs the work and leaves material discoveries as breadcrumbs, without pretending they are already durable truth.
At the end of Execution, a fresh pass derives the durable knowledge from the verified diff as a digest; Finalization lands it, archives the task, resets operational state, and commits the work.

The lifecycle has this shape for two reasons.

The first is supervision: the ask and the yardstick are both fixed in writing before the work, where the work cannot move them.
Definition bounds the ask (the brief) and anchors the diff (the base commit); the validation commands are bound once, not renegotiated at the end.
So the delta is reviewable against a statement of intent that could not drift, and "done" is a condition you set rather than a verdict the agent reaches.
Review covers the gap tests leave — whether the work matches the brief's intent — and it is run by an agent that did not do the work.
You invoke it; if the completed delta carries one of Cairn's high-risk shapes and no current pass covers it, the actual-delta classification records the concrete reason and the post-digest completion response recommends the independent pass.
The same response offers `finalize` as the immediate alternative: Review stays optional, and the user's close command proceeds directly.

The second is memory: doing work and accepting project knowledge are separate acts.
Execution leaves what the work teaches as breadcrumbs, without pretending it is already durable truth; Finalization is a phase of its own because that is where the knowledge is made durable, on your command.
The digest is drafted by an agent that is cold, like the reviewer, because the author who just did the work is the worst-placed to see it whole.
That cold read is deliberately amortized: once its draft stands, later work-product changes — including review-driven fixes — accumulate as one batch, Finalization reconciles exact bounded effects inline, and only an ambiguous or structurally changed batch spends another cold pass.
On your command it lands in the durable tiers in one step, the task record is archived, and operational state resets so the next task starts clean.
Without that step, everything a task learned would stay in the chat that learned it.

## The Knowledge Model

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

## Why the System Is Shaped This Way

**By-construction over remembered duties.**
Where a guarantee matters, Cairn tries to attach it to a step that must happen anyway.
The digest is the clearest case: deriving durable knowledge from the diff at Finalization means capturing it never depends on the author — mid-task, pressured, sure the work is already done — remembering a separate documentation chore.
Onboarding seams carry detect signatures, so an install can verify what it changed.

**Code owns implementation truth; docs own reasons.**
Cairn does not try to duplicate the codebase in prose.
Current implementation detail should be read from source, tests, schemas, and runtime evidence.
Documentation should preserve what code alone does not: boundaries, decisions, rationale, evidence trails, operating rules, and open questions.
A doc that merely narrates the code is drift waiting to happen.
A doc that explains why the code has its shape earns its keep.

**Always current — the aim, honestly scoped.**
Durable knowledge should state present truth: superseded knowledge is removed from live files, with git history and the task archive holding the past.
This matters more than in ordinary documentation because AI readers mis-bind stale prose as current more readily than humans do.
But it is a *consequence* of the stances above — knowledge as code; code owns the churning *what* — not a separate guarantee, and its enforcement is scoped rather than absolute.
Staleness is scrubbed by construction where a task's diff touches a doc: the digest flags what it supersedes at Finalization.
External facts, which drift unobservably, are re-verify-prompted rather than guaranteed, and a doc in an area no task has touched can lag until one reaches it.
The aim holds; the guarantee reaches as far as the system can see change.

**Tool- and stack-agnostic core.**
Cairn assumes a git repository and an AI coding assistant.
It does not assume a language, framework, database, test runner, editor, or model vendor.
Concrete commands are bound to validation moments inside the adopted project.
The methodology supplies the operating shape; the project supplies the mechanics.

**No installer program.**
Onboarding, repair, upgrade, uninstall, and extension setup are semantic operations, not blind patches.
The payload is prose that adopters are expected to edit.
A conventional installer would have to assume pristine files or maintain a version database.
Cairn instead asks the assistant to read the actual state, reconcile by meaning, propose before writing, and stop on anything unclassifiable.
That makes the installer match the material: prose installed by a reader that can understand prose.

**Extensions leave the core unaware.**
Optional capabilities wire themselves through documented seams.
A project that does not use a given extension should not carry its assumptions in the core.
A project that does use one will get explicit wiring, self-checks, and a way back out.

## What Cairn Is Not

Cairn is not a spec-kit.
It can carry requirements, but it does not prescribe a product-planning doctrine.

Cairn is not an autonomous-agent framework.
It is built for supervised AI work, where you remain responsible for direction, acceptance, and interpretation.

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
That is the point where Cairn is meant to pay for itself — against a real price.
Each tracked task asks for a brief before the work starts and a finalize pass at the end.
Once, at install, you bind your validation commands and write your boundaries.
Continuously, you own what no mechanism covers: reading knowledge changes as they land, and retiring what the project has outgrown.
Cairn can make that discipline cheap to keep; it cannot keep it for you.

## Why This Repository Does Not Run Cairn on Itself

This repository is the product, not a project using the product.
`system/` is kept as a faithful mirror of what lands in an adopted project, so everything that installs reads as it will read after installation.
The build inputs that do not land verbatim — `adapters/` (remapped into `.claude/`) and `extensions/` (installed on demand) — sit beside it, not within.
A live install at the repository root would place an operational `ai-context/` beside the payload `ai-context/`, making the repository harder for both visitors and onboarding agents to reason about.

There is also a calibration reason.
Cairn needs evidence from real projects: codebases with validation gates, changing requirements, integration quirks, stale assumptions, and actual implementation churn.
A prose-only methodology repository is the least informative testbed for a system about AI-assisted development in code.

Field reports therefore matter more than self-application.
They show where the workflow holds, where the ceremony costs too much, which open questions deserve implementation, and which attractive ideas should stay unbuilt.

## Additional Documentation

[docs/knowledge-metadata-model.md](docs/knowledge-metadata-model.md) explains the durable-knowledge metadata model and the vocabulary calibration method.

[docs/general-catalog-model.md](docs/general-catalog-model.md) explains why `ai-context/general/` starts nearly empty and fills as work states things, rather than shipping a set of files to fill in.

[docs/router-model.md](docs/router-model.md) explains why the always-loaded router names where your knowledge lives and carries none of it — and why one of those files is deliberately a cache of your own tree.

[docs/open-questions.md](docs/open-questions.md) records candidate additions deliberately held back until real projects prove the need.

The interactive path is also intentional: clone the repository and ask an assistant why any part works the way it does.
The root [AGENTS.md](AGENTS.md) tells an agent opened in this repository to answer from the actual files.
For design interrogation, a grounded conversation often beats another static document.
