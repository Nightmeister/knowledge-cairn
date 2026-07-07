# Authoring

Instruction wording governs a task brief's sections, a durable General or Situational doc (including a proposed file temporarily held under `../operational/digest-annex/`, or an immediately landed safety rail), an ingestion row's durable result, a General template, and a digest.
Each drafting frame that produces one of these names this file at its drafting step.
The reader of what you draft is an agent under delivery pressure — often you, later — and a rule worded too softly fails silently: it is reread as advice or description, not violated but never applied.
Word the text for that reader.

## The Modality Ladder

Deontic force is flat across the ladder: every tier binds, none is advice.
What varies besides grammar is the collision response — what the reader does when a rule meets a situation it cannot survive.
For every tier except caps, the response is deviation out loud: when the rule cannot be satisfied, or you judge deviating necessary, say so where you do it.
Two moves are the defects: silent deviation, and nominal satisfaction — reinterpreting the rule so your case technically complies.
Caps alone removes that option.

- **Bare present and the imperative** are the default register, and they bind: a statement of what an agent, a phase, a gate, or a file does is a rule, and deviation from it is a defect.
  The only non-binding bare present is orientation whose subject is the world, not conduct ("Selection is choosing the next task").
- **Lowercase `must` / `must not`** carries the same force as bare present; pick it on grammar, not force.
  Use it when the requirement is a condition that has to hold of an artifact or state ("the brief must stay current") — where bare present would read as a description of how things reliably are instead of an obligation to keep them so.
  The same grammar governs a duty of an actor other than the document's addressee ("the invoker surfaces…"): third-person bare present reads as pipeline narration — mark it with `must`.
  A consequential stative obligation takes `must` regardless of how it reads to you: you cannot assume the executing model shares the "bare present binds" default, and marking costs a word — hedge rather than rely on the register.
  Consequential means its under-execution would corrupt durable state or task-delta integrity, break a user-facing guarantee, or mislead a cross-session resume — not merely that the statement is stative; a low-stakes description stays bare.
  Mark it unless the surrounding text already forecloses the misread under delivery pressure — an imperative sibling commanding the same act, a binding section frame, a named-alternative tail — in which case the context binds it and the `must` is redundant.
- **`never` / `always`** state an absolute prohibition or absolute scope, equal in force to `MUST NOT`.
  Attach one when the tempting wrong alternative is nameable — prefer the contrastive tail, "X, never Y", which names the shortcut it forbids.
- **Caps `MUST` / `MUST NOT`** mark an interrupt: on collision, stop and ask before acting — deviation-with-disclosure is not on the table.
  Write caps when the stop is the behavior you intend, and where mechanics allow, state the stop at the site itself (a gate's stop-and-ask): caps is the salience, the stated behavior is the rule.
  The marker is one-way: caps flags the interrupt response; lowercase never licenses reading a rule as weaker, or its collision as free.
  Reserve it for rules guarding durable-state, task-delta, or machine integrity at a boundary; among those, cap the ones a pressured or eroded reading is most tempted to shortcut — those whose stop-and-ask is slow, costly, or counter-instinctive to honor under delivery pressure.
  An off-reserve cap buys no force: it re-teaches the marker as emphasis, cheapening every real cap — and, by contrast, demoting the unmarked register it shouts over.
   (In a brief's Rules and Constraints section, the template's own vocabulary applies — `MUST`, `MUST NOT`, and `MAY` used deliberately; ordinary prose never uses caps `MAY`.)
- **`may`** grants genuine permission — use it only where the agent has a real choice, and state the bound in the same sentence where one exists ("may X, but must not Z").
  `may` with the world as subject is ordinary-English possibility, not a grant.
- **`should` never states a rule**: if a sentence tells the agent what to do, `should` does not appear in it.
  An obligation is bare present or `must`; a genuine default is said in words ("by default …; deviating needs a stated reason").
  `should` survives only as counterfactual or expectation ("an invariant should have interrupted the work").

## A Threshold Never Stands Bare

A vague word that gates an agent-controlled action — routing, mode or verb choice, escalation, validation selection, promotion, upgrade disposition — never stands bare: the reader draws the line differently each session.
State the test — a mechanical trigger, a one-line decision procedure, or an enumeration — at the use site.
The pin's form follows the word's reach: a one-shot word is replaced by its test outright; a word other sites reference becomes a defined term at first use ("a **risky claim** — one the loaded evidence does not settle"), while a definition appended to a word nothing references leaves dead vocabulary standing.
Prefer a procedure over an invented constant: a number nothing real fixes is false precision, not sharpness.
Two classes stay deliberately vague:
- user-owned timing and preference ("when they judge the work ready") — a pin would move the call from the user to the agent;
- safety-stop catchalls ("anything unrelated", "too entangled to cherry-pick") — an enumeration converts everything outside it into permission, and a stop must keep firing on uncertainty.

Vagueness in a stop fails safe; vagueness in an action gate fails differently each session.

## Lead with the Firing Condition

Some durable statements are never consulted: a convention, an anti-pattern, a rail, or a guard on a deliberate oddity is not something its reader goes looking for — it has to fire on its own, at the moment it applies, against what the reader would otherwise do.
When such a statement applies only at a moment narrower than the condition its whole file already loads on, open it with that moment, then the obligation: "when writing a DB migration: include the down migration".
The leading condition is the match key: filed under its topic, the statement fires only for a reader already thinking about the topic; opened with its moment, it fires for the reader who is merely in it.
What follows the condition keeps its own genre — an imperative, a prohibition, or the fact that blocks the tempting "fix" ("before simplifying the double write in the exporter: the order is deliberate — the audit log replays it").
Two shapes take no leading condition: one is a statement that binds whenever its file is loaded, whose condition would only restate the file's own load terms; the other is orientation or reference content, which a reader consults rather than needs fired at them.

## The Shape of a Statement

The two failure modes these rules prevent: an agent dropping a middle clause of a long sentence under compression, and an agent reconstructing "where am I in this sequence" across turns and fresh chats.

- Discrete, parallel obligations never share a run-on sentence: split them into a list, preserving every relationship the prose carried — a conditional stays a per-item condition, an ordering stays a per-item marker.
  Flattening a conditional into an always-do step is a regression, not a fix.
- A multi-turn, state-driven process is written as reactions to externalized state — "the artifact shows X → do Y", read off a durable record — never as an ordinal sequence the agent must remember its position in.
  Separate the actions that genuinely happen at one moment (a short list) from the standing obligations that fire when a condition holds (keyed to the condition).
  If the obligations have no durable state artifact to drive them, that is the finding — the missing state home, not the prose.
- Genuinely interdependent reasoning stays prose: where one clause's meaning depends on another clause's outcome, bullets sever the dependency.
  Interdependence is the test — not length, and not how run-on the sentence looks.
- A one-moment procedure may legitimately be a numbered sequence, provided each step leaves a durable trace, so a resumed session reads state instead of remembering a step number.

## Trim Rationale to the Load-Bearing Why

Keep the why that changes how the action is performed or that guards a deliberate oddity against being "fixed"; everything else — design justification, persuasion toward an action the agent needs no persuading toward, explanations of what a downstream actor will do with the output — is cut, or moved to a design or rationale doc kept apart from operational text.
"Repetition survives long-context degradation" is never a valid reason to keep a line: session hygiene is the user's, by design.

## Authoring a Safety Rail

Writing a boundary or grant into `../general/safety.md` carries duties beyond wording it well:
- When a boundary is being set, tell the user plainly that it is obeyed by the reading agent, not mechanically enforced: anything that must be *impossible* rather than merely forbidden — a credential that must stay unreadable, a system that must stay unreachable — needs real enforcement outside Cairn, and a rail cannot stand in for the access controls, sandboxing, or separate credentials that alone guarantee it.
- Record each grant with the conditions that make it safe: allowed when, on whose request, after which gate — the threshold rule above applied to the operation it authorizes, since an unconditioned grant is a bare gate.
- Record why a boundary exists, not only that it does: a recorded why keeps a future agent from "helpfully" relaxing a boundary it does not understand.

## Maintaining Durable Docs

The following rules keep durable docs current, stable, and single-purpose over their life, whether or not the doc bears instructions (`frontmatter.md` owns the metadata schema these same files carry):
- **Always-current (no supersession).** Durable docs must hold **current truth only**.
  When a live doc (a rule, decision, or reference genre) changes, the change's author **scrubs every stale reference to current** — rewrite or delete the old form; do not leave "this used to be true" in the knowledge base, because an AI reader mis-binds it as current.
  Before deleting a dead form, promote any still-live *lesson* into current guidance ("avoid X; it fails because Y") so the lesson survives as a present-tense rule, not a historical narrative.
  Delete fully: leave no guard asserting the absence of what was retired — an "X no longer exists / is not a thing" note is itself a stale reference, and it introduces the dead concept to readers who would otherwise never meet it.
  There is no `superseded_by`/`status` tag — git holds the prior material, and a task's "what changed and why" lives in its `../archive/` record.
  The scrub applies to **live** docs; **record** docs (`evidence`, `log`) instead accumulate dated entries — distill their standing consequence into a live doc rather than rewriting them.
  A **cache** — a doc declaring `source_of_truth: code` (`frontmatter.md`) — is neither: the code owns its content, so it is overwritten from the tree rather than scrubbed, and lagging behind the code is a cache miss, not a stale reference for anyone to find or fix.
  A wide change may warrant an explicit `documentation-auditor` pass to confirm no stale reference survives; a cache is out of that pass's scope for the same reason.
- **No Invented Empty Sections.** In an instantiated General or Situational knowledge doc, each section earns its presence independently of the file.
  - When a source or the user supplies content for a section, keep its heading and that content.
  - When the user explicitly confirms that a section has no items, keep its heading with the fixed line `Confirmed empty.` as its only body — a recorded decision, legible without this file.
  - When the conversation, source, or evidence never reaches a section, omit its heading and template stub entirely.
  Never mark absence any other way.
  `None`, `not decided`, `TBD`, or prose explaining that a section is thin all turn absence into durable claimed knowledge, whereas `Confirmed empty.` records a decision the user actually made.
  This rule applies at instantiation and on every later revision.
- **No volatile identifiers.** Do not write volatile generated identifiers (local row ids, batch ids, run ids) into durable docs as if they were stable references — use natural keys, externally meaningful ids, timestamps, command arguments, and sanitized result paths instead.
- **One file, one purpose.** If you can't assign a single `type`, the file does too much — split it by (topic × purpose), and prefer a new file over appending to a loosely-related one.
  A `map` hub spans topics by design, so the topic half of that test does not split it; its single `type` binds like any other file's.
  When a map grows a section doing something other than routing, it has earned the split the type test asks for.

## Surface Conventions

Beyond the rules above, these conventions bind the form of the text you author; the project's own documentation is the project's to format:
- write documentation prose one sentence per line, so knowledge diffs stay sentence-sized for review;
- use proper capitalization for all section names, including prose locators;
- reference files as inline-code relative paths from the referencing document's own directory — directories end with `/` — never as Markdown links.
