---
description: Why the always-loaded router names the project's knowledge instead of containing it — what an always-read file can hold, why a second copy is the thing to avoid, and why one knowledge file is deliberately a cache of the tree.
tags: [knowledge-cairn, methodology, router, always-loaded, rationale]
load_when: Revisiting what the router carries, adding or removing an always-loaded subject, questioning why `AGENTS.md` holds no project content, or deciding where a new kind of project knowledge lives.
---

# The Router Model — Rationale

Cairn installs an `AGENTS.md` at the repository root that says almost nothing about the repository it sits in.
It names files and it stops.
That is deliberate, and it is the opposite of what this kind of file normally does — so it is worth saying why.
The normative text is `../system/AGENTS.md`'s own; this is the reasoning behind its shape.

## The Question

One file is read at the start of every session.
Everything else is read when something needs it.

So: what earns a place in the file that is always read?

## The Answer Everyone Reaches for

*The important stuff.* Open almost any `AGENTS.md` or `CLAUDE.md` in the wild and you find the same four things: a paragraph on what the project is, a list of what it is built with, the build and test commands, and some house rules.
That shape is close to universal.
Ask an AI assistant to write you one cold and it will produce exactly that, unprompted — it is the genre.

Cairn cannot take that answer, because it already has somewhere for all of it.
What the project is, the rules it holds to, the things an agent must never touch — those live in `ai-context/general/`, as ordinary files that get reviewed and versioned like code.
Putting them in the router as well would mean each of them exists in two places at once.

That is the whole design question, and it is smaller than it sounds: **not what is important, but what may be duplicated.**

## What a Second Copy Costs

Two versions of one fact do not stay two versions of one fact.

They drift.
So something has to say which one wins — and saying so is not enough, because someone then has to *check*, at some moment, and that moment has to be written into a procedure that actually runs.
Now multiply that by the kinds of content involved: a project's identity changes when a user decides something, but the list of what it is built with changes when someone edits a manifest.
A check that fires when knowledge changes cannot catch the second kind.
It never runs.

So a copy costs a rule, a mechanism to enforce the rule, and a different mechanism for every kind of content that lives differently.
All of it in service of keeping a duplicate honest.

Cairn does not have the duplicate.
The router names the file; the agent opens the file.
Nothing is duplicated, so nothing can drift, so no rule is needed, so no mechanism has to exist to run it — a chain of problems that are not solved so much as never created.

None of this is special to project knowledge.
`documentation-writing-rules.md` states the same rule for Cairn's own text: a compact restatement in an always-loaded file "buys nothing" wherever the reader ends up loading the original anyway.
It is a rule about copies, and about when a copy earns its keep — which is rarely, and never merely because the thing copied is important.

## Except That Some Knowledge Cannot Be Waited for

Loading on demand works whenever the task tells you what you need.
The agent reads an index of what exists, matches it against the work, and picks.

It breaks in one specific place: when deciding whether you need a file requires already knowing what is in it.

Safety is the clear case.
To judge whether this task needs the rules about what must never be touched, an agent would have to know what must never be touched.
That is circular, and the cost of guessing wrong has no ceiling.
The same holds, less dramatically, for what the project *is*: it frames the work rather than being consulted by it, so there is no moment where an agent decides it has become relevant.

So such knowledge loads unconditionally — and the boundary of "such" is a tier, not a shortlist: judging whether one General file matters would take already knowing what it says, so the whole tier — every file `../system/ai-context/general/index.md` lists — is read every time.
The router points at that index and stops; a reader who wants the content opens the files.
Keeping the membership in the index rather than the router has one useful consequence: the always-loaded set grows without the router changing.
A project that states its first convention in year two gets it loaded from that moment on — the new file earns its index row, and no promotion step follows, nobody having to notice it graduated.

## The Reflex the Design Has to Live with

An agent asked to write one of these files cold will produce the four things named above.
It will also *fix* the stack section later when it notices the project moved to a different test runner — quietly, without asking, because that reads as a fact it re-derived rather than a decision someone made.

Running Cairn does not switch that off.
So the design uses it, twice.

**It is why the router still says where the knowledge lives.** A file that mentioned no project knowledge at all would read, to that same reflex, as an unfinished file — and the natural repair is to write the sections in.
Improvised, in the one file nothing owns.
So the router answers the question the reflex is already asking, before it invents an answer of its own.
The line is not there to be dutifully followed; it is there to occupy the spot.

**It is also the maintenance mechanism for one file.** Nothing in Cairn keeps the stack list current, and nothing needs to, because the reflex does it — reliably, precisely because it is opportunistic.
It fires on a mismatch already sitting in front of the reader and costs nothing.
Turn it into an obligation to go and check, and you have traded a cheap reliable habit for an expensive unreliable chore.

## What the Router Itself May Hold

The same test turns on the router's own text.
It is the one file the harness injects rather than the agent reads — present even for a prompt too trivial to load anything else — and a trivial prompt does nothing but route.
So the router carries routing only: load directives, dispatch keys, the skills trigger table.
The rest of what every frame needs — the tier model, the evidence order, the subject catalog, and the compact previews of rules whose owners load later — lives in `../system/ai-context/methodology/startup/`, a closed load class the router bulk-names; membership is the directory listing, so there is no manifest to keep honest.
Routing itself never moves out into that set: an injected file is guaranteed present, an instructed read can quietly not happen, and a skipped routing read fails invisibly — the agent that missed it does not know what it failed to assemble.
The split is also a watchdog.
The reflex above writes into `AGENTS.md` and `CLAUDE.md` by name, and against a file whose every line classifies as routing, an added rule is a conspicuous misfit rather than one more paragraph in a mixed file — a defect an audit can find mechanically.

## Why One File Is a Cache, and What That Costs

The list of what a project is built with is not knowledge in the sense the rest of `general/` holds knowledge.
It is derived: the manifests already say it, the tree already shows it, and if the file and the code disagree the code is simply right.
It is worth writing down only because re-deriving it every session costs a survey.

So it is a **cache**, and Cairn says so in the file's own metadata (`source_of_truth: code`).
That single declaration answers questions that would otherwise each need their own rule: refresh it freely, do not treat the refresh as a durable decision that needs independent Review, and do not report it as stale when it lags — a cache lagging is a cache miss, not damage.

Two things are worth being honest about here.

The first is that this is a **declared exception to a stance Cairn otherwise holds hard** — *code owns facts, docs own reasons*.
Three places in the methodology state that prohibition, and each names the cache as its exception outright rather than leaving it to be inferred.
That is the expensive part, and it is deliberate: an exception a reader has to derive from principles is one they re-derive on every encounter, and eventually get wrong in a way nobody notices.
Writing it down three times costs three sentences; leaving it implicit costs an argument per reader, forever.

It earns that cost only because the content exists either way.
The reflex above writes it whether or not there is a place for it — so the real choice is not whether to have the cache, but whether it is a file with rules or a file without.

The second is what a cache must **never** hold: a reason.
A refresh overwrites, and an overwrite cannot tell a reason from a stale fact — it takes both.
So *"we deliberately don't use an ORM"* is not stack knowledge, despite being stack-shaped.
It is a rule, or a decision about the architecture, and left in the cache it survives exactly until the next person notices the file has drifted.

That is also why the shape of a system and the reasons for that shape are two files rather than one.
A single file holding both would be a map and an explanation at once, with two different answers to *may an agent overwrite this without asking* — and Cairn's own doctrine already says a file that cannot take a single type is doing too much.

## The Standing Caveat

The reflex is the load-bearing claim in all of this, and the evidence for it is introspection plus one convergent data point: Anthropic ships a `/doctor` command whose job is to trim "content Claude can derive from the codebase" out of a checked-in `CLAUDE.md`.
You do not build that unless the reflex reliably produces that content.
Their answer is to cut it back periodically; Cairn's is to give it a home and a rule.
Both concede the same thing about the reflex.
Only field use says which response was right.

Nothing here bounds how much the always-loaded set may grow — see `open-questions.md`.
The number would be invented, and the failure it guards against is only visible in its concrete form: someone reporting that the agent missed a rule which was sitting in a file it had supposedly read.
