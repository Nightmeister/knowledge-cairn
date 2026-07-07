# Documentation Writing Rules

These rules govern all framework documentation, and they bind themselves — this file included.
Which of them bind a given file follows from how that file is read:
- **Agent-facing operational documentation** — the payload under `../system/`, read as a load set assembled per frame, and the agent-executed procedures outside it (`../onboarding.md`, `../extensions/README.md`, the adapter bodies under `../adapters/`), each anchoring the load set its own directives assemble — is bound by that load set: the loaded-context accounting, the copy and preview disciplines, pointer behavior, frame purity, and routing all turn on it.
  For a procedure small enough to read at once, that load set is the whole file.
  `../onboarding.md` is the exception: its Reading Map dispatches by mode, so each run loads only the resolved mode's sections — the accounting is therefore per mode, and content shared across modes it never co-loads is a legitimate copy, not a same-load-set duplication.
  Methodology audits check the payload against these rules, and an edit to the payload's text also owes the maintainer-facing files that restate it.
- **Human-facing documentation** — the root narrative docs (`../README.md`, `../ADOPTING.md`, `../DESIGN.md`, `../CONTRIBUTING.md`) and this maintainer-facing `docs/` directory — is read linearly by a person.
  Only the rules whose concern survives linear reading reach it: the Surface Conventions (the house style) and the editing hygiene under When Editing, in Practice.
  The duplication machinery — copy, preview, and their provenance markers — does not, because a document read top to bottom has no load set to account for.
  The cut warrant does reach them, and its load-set term reads differently for a linear reader.
  What stands in for the load set is the reading order the corpus establishes: content is owned elsewhere when a doc this one links the reader to owns it.
  The narrative docs are built to that split — `../README.md` states the claim and points, `../DESIGN.md` carries the argument, `../ADOPTING.md` holds the install contract — so a fact lives in one of them and is named in the others only as a claim with a link.
  The link is what earns the cut; without one, the content stays where it is.

Never installed.

## The Unit of Counting Is the Loaded Context, Not the Repo

An agent never reads the repo; it reads a load set.
The router's dispatch (`../system/AGENTS.md`, Required Startup Context) defines the frames and what each mandates loading; a skill's frame is its `SKILL.md` plus its own Required Context list, nothing more.
A rule is stated once, in the document its firing frame mandates loading.
Counting statements per repo misleads in both directions: a rule stated in five separately-loaded contexts may be correctly placed five times, and a rule stated twice inside one load set is a drift surface even though "twice" sounds harmless.

The admission test for any statement: does the reader of this file, in the context it is loaded, **act** on this line?
Orientation, downstream-consequence explanation, and reassurance all fail the test; a *why* passes only when it shapes how the reader performs the action (typically: it guards a counter-instinctive instruction against "helpful" deviation).
The failure mode this prevents is not just wasted tokens: duplicated statements drift independently, and the narrower or staler copy eventually contradicts its sibling.

## Duplication Is Sanctioned Only When Declared

Duplication comes in two forms — the **copy** and the **preview** — and both declare their owner the same way: "defined in `<owner>`", stated as fact.
The marker asserts ownership and nothing else; which form the statement takes, and whether its owner is loadable from the firing frame, are judged from the load-set graph.
The `<owner>` is the methodology or operational document that owns the rule, never another frame that merely restates it: frames that seem to share a rule are each deriving it frame-locally from the same upstream owner, so its home is that document, not whichever frame stated it first.
Either form is faithful to the rule, not its wording: the obligation, its force, and its modality marker carry over unchanged, while phrasing, path prefixes, and frame-local framing may adapt.
A rule a second frame genuinely needs at a different modality — a caps interrupt that would be off-reserve where the stakes are lower — is that frame's own statement there, owned locally and carrying no provenance, not a duplicate; a modality shift under a `defined in` tag is drift.
Neither form carries maintainer instructions ("keep in sync with…") — sync-keeping is owned by the documentation auditor and the upgrade reconcile, not by notes; and agent-facing operational docs address exactly one audience, the executing agent.
Provenance rides on the duplicate only; the owner carries no point-back, because an owner does not track its copies or previews.
An unmarked paraphrase of a rule owned elsewhere is a defect even while the texts still agree.

A separately-loaded context whose reader acts on a rule earns its own **copy**: the frame's mandated load set never reaches the owner, so the copy carries the rule from a home the frame does not reach.

A rule owned by a document loaded only in some frames may also carry a compact form in a document the frame already holds when the rule fires, so an agent holds it in frames its owner does not load.
This is the **preview**, and it answers a different need than the copy: the copy's frame never reaches the owner, while the preview's frame reaches it too late — the rule may be needed before the sometimes-loaded owner arrives.
Marked with its owner, a preview is the sanctioned form, not a same-context redundancy, even where owner and preview co-load.
Reserve it for a rule an agent needs before its owner loads: where every frame that fires the rule already loads the owner, the preview buys nothing and is plain redundancy — the owner alone carries it.
A preview whose only reason is that no frame ever mandated it is a missing load directive wearing a preview's marker — write the directive, and delete the preview.
The main frame's previews co-locate in `../system/ai-context/methodology/startup/previews.md` — one file, so preview-against-owner drift is a single audit surface — and the router hosts none: a preview in `../system/AGENTS.md` is misfiled whatever its marker says.

A frame's own load-protocol line — a skill's read-set bound, the router's dispatch clause, an index header's selection guard — is not a copy of the rule it resembles, and declares no provenance: each frame derives its load policy from the tier model, and the derivations legitimately differ (the Archive lines across the skills' read sets run from read-by-default through a conditioned exception to the auditor's hard never — divergence a copy could not survive).
Judge each such line by the admission test at its own site; the "do not bulk-load" family passes it — the sweep is the agent default under uncertainty and the locally optimal move under a completeness-shaped goal, and an Archive sweep also poisons context with intentionally historical truth.

The dispatched skills are the discipline's standing case: a fresh-context skill reaches nothing beyond its own read set, so the payload's copies concentrate in `SKILL.md`s.
The peer-copy ban's recurring instance is skill-from-skill: a rule two skills both need is owned by the methodology document upstream of both, and each states it frame-locally from there, never from the other skill.
Cross-skill relationships — dispatch order, a handoff, "run the other one instead" — are owned by the router (`../system/AGENTS.md`) and the lifecycle (`../system/ai-context/methodology/task-lifecycle.md`); a skill references those owners, never the peer.

## Mechanics Live in the Step That Executes Them

A rule that binds only at one procedure step is owned by that step, however much it feels like "policy": the Archive filename rules live in the Finalization procedure that creates Archive files, and the finalize-time gate mechanics live in `../system/ai-context/methodology/finalization.md` steps 1 and 3, with the lifecycle routing to them.
Policy that reaches beyond one step stays with its broader owner; the procedure enforces it and says so.

## Frame Purity

Each frame document speaks only its own vocabulary.
The no-task frame (`../system/ai-context/methodology/ad-hoc.md`) never mentions the digest or other task-frame machinery; a frame boundary is stated once, from the side that knows the concept ("between tasks there is no digest" is the task frame's sentence).
Defining a frame by negating the other frame's mechanisms introduces concepts to readers who would otherwise never meet them — the same disease as a "this no longer exists" tombstone.

## Routing Owns the First Hop Only

The router dispatches by mechanically readable keys — the brief's state, write-versus-read, a trigger phrase — never by judgment.
It carries routing only — load directives, dispatch keys, and the skills trigger table: the harness injects it even for the trivial frame, and a trivial prompt does nothing but route, so a statement beyond routing serves no frame the router alone reaches.
Dispatch never moves the other way, behind an instructed read: an injected file is guaranteed present, while a mandated read can quietly not happen — and a skipped routing read fails invisibly, taking the frame assembly with it.
The always-loaded methodology is the closed set `../system/ai-context/methodology/startup/`, bulk-named by the router: membership is the directory listing, with no manifest to keep honest, and a conditionally loaded file never lives there.
Each first-hop document names its own second hops, each with its load condition; a hop named without a condition is not routing, and a rule reachable only through three or more hops is unreachable in practice — hops counted from the document loaded and operative when the rule fires, not summed across the load chain that reached it.
The router restates nothing a mandated load delivers; absence of a rule from the router is the design, not a gap.

## Pointers Declare One Behavior

An explicit file or section reference in agent-facing operational text either names the operand of the present action, or locates a section within the same file, or declares exactly one of three reader behaviors, each flagged by its own reserved word or marker:
- A **context pointer** (`read`, or its synonym `load`) adds the target to the reader's load set: state the condition or action it precedes at the site or in the enclosing procedure step (`Before <action>, read <target>, <section>.`).
- A **handoff pointer** (`follow`) transfers execution to the target procedure or section: state the trigger at the site or in the enclosing procedure step (`At <trigger>, follow <target>, <section>.`).
- A **provenance pointer** (`defined in <target>`) leaves the local statement sufficient to act on and declares who owns it — the sanctioned copy or preview of Duplication Is Sanctioned Only When Declared, or a bare ownership claim deferring to the owner; provenance never implies loading the target.

A path that is the operand of the present action — record in it, create it, update it, copy it, compare it, delete it — is not a pointer and takes no pointer marker: its governing verb already states the behavior.
A same-file **locator** is navigation inside content already present in the active load set: it declares no behavior, takes no marker, and reserves no wording of its own.
Authority, definition, decision detail, and recognition criteria are reasons a context pointer may need to load, not additional pointer kinds.
Relatedness, traceability, and maintainer convenience alone do not justify a pointer in operational text.
A `read` or `load` whose target is already in the load set at the point it fires is removed.

## Wording Conventions Are Owned by the Payload

The conventions for writing and maintaining durable text are stated in `../system/ai-context/methodology/authoring.md`, loaded by drafting agents at authoring time.
Audits read it as criteria alongside this file; this document does not restate them.

## A Template Is a Blueprint; Its Stubs Describe

A template is the instantiated artifact with its variable content marked: copy it, resolve every slot, and what remains is the file.
It carries no prose aimed at whoever fills it — no banner of standing rules, no how-to-fill guidance.
Guidance about producing or maintaining the artifact belongs to its owner, reached from the frames that produce it; where the need fires before that owner loads, a `startup/` preview carries it (`../system/ai-context/methodology/startup/previews.md`), never a line frozen into the template.

A bracketed stub names the content its section will hold, in the descriptive register — a noun phrase, not an imperative aimed at a reader.
A bare imperative binds (`../system/ai-context/methodology/authoring.md`), so a stub worded as one — "State the goal…", "Move an item out of this list only through a deliberate decision" — is read by the agent that loads the template as a rule to obey rather than as a description of what to write.
The exception is a section that holds agent-facing rules — a safety rail, a convention, an anti-pattern — whose stub may state or exemplify them in binding form, because there the modality is the content and not guidance about it.
A behavioral rule a methodology document owns is never paraphrased into a stub to begin with (the unmarked-paraphrase defect above).

Two markers, by the shape of the fill: `<...>` slots a value into fixed surrounding structure — a title in a heading, a value after a field label, an inline slot in a fixed-format row — and the line survives around it; `[...]` is a standalone prompt the filler replaces wholesale, a section's prose or a freely-authored list.
A General template is `[...]` throughout; a task template keeps `<...>` for its scalar fields and the inline slots of fixed-format rows — a validation row, or a digest bullet whose backticked target and colon frame the statement — taking `[...]` only where a bullet or section is authored freely.
`[...]` therefore always marks a placeholder, never literal punctuation a template preserves.

The only prose a General template keeps beyond its stubs is the frontmatter `description`, which may fold in a reader-caveat a human meeting the instantiated file cold would otherwise miss — that `stack.md` is a cache the tree owns, that a `safety.md` rail is obeyed rather than enforced.
The test is the reader's misreading, not the writer's convenience: it earns the `description` only where the file's own content would otherwise be taken for more than it is, because the always-loaded rules that carry the caveat for an agent do not reach a human reading the file alone.

## When Editing, in Practice

- Retired concepts are deleted, not guarded: promote any still-live lesson into present-tense guidance, then delete fully — no "X no longer exists / is not a thing" residue, which reintroduces the dead concept to readers who would otherwise never meet it.
   (The payload holds durable docs to the same discipline: `../system/ai-context/methodology/authoring.md`, Maintaining Durable Docs.)
- Moving text is not exempt from these rules: a verbatim relocation preserves whatever defects the text already carried — audit what you move.
- Consolidating is not mechanical: test each mention against the admission test rather than retargeting or transplanting every clause; rationale that deserved deletion should not survive by relocation.
- A cut and a reword answer to different warrants: **removing** content is warranted only when the in-frame reader does not act on it, or something already in the load set owns it — a co-loaded doc, or the file's own headings — and a human's sense that it reads cleaner is at most a tiebreaker there, never the reason to cut.
  **Restructuring** a run-on or awkwardly built sentence needs only readability as its reason, provided the meaning is unchanged — so density is a reason to reword, not to cut (the restructuring mechanics are defined in `../system/ai-context/methodology/authoring.md`, The Shape of a Statement).
- After any move, sweep for orphans: pointers to the old anchor, restatements that lost their owner, and ownership claims ("X is defined in Y") that the move falsified.
- A worked example restating a payload rule has no owner and no auditor: it is maintainer-facing, so no payload rule reaches it and the upgrade reconcile never sees it.
  `../validation-profiles/` is the standing case — five per-stack files and their `README.md`, restating `../system/ai-context/methodology/validation-policy.md`'s moments, its verify-family primitives, its binding format, and the Cairn-owned paths a formatter must exclude.
  An edit to any of those carries into every profile in the same change, or the examples go on teaching the superseded answer.

## Surface Conventions

These bind all framework text, payload and docs alike — the house style an audit assumes.

- File references are inline-code relative paths from the referencing file's own directory, directories ending in `/`, never Markdown links — except in the human-facing narrative docs (`../README.md`, `../ADOPTING.md`, `../DESIGN.md`, `../CONTRIBUTING.md`, and this `docs/` directory), which may use clickable Markdown links.
- A General template's whole body is the post-instantiation artifact (`../system/ai-context/methodology/frontmatter.md` treats it as a valid General file, generic until instantiated), so relative paths inside it resolve from the instantiated home `ai-context/general/`, never from `templates/general/`; the task templates now do the same, their whole body the instantiated file with paths resolving from `ai-context/operational/`.
- Agent-facing operational docs are lowercase-named, except `AGENTS.md`, `CLAUDE.md`, and `SKILL.md`, whose caps names are fixed by the harnesses that load them; human-facing docs are CAPS.
- Section names are properly capitalized wherever they appear, headings and prose mentions alike.
- Lifecycle phase names (Selection, Definition, Execution, Finalization) are capitalized, and Review is an optional activity within Execution, not a phase.
- Tier names (General, Situational, Operational, Archive) are capitalized when they denote the tier, including attributively; lowercase only for the verb and literal paths.
- Prose is one sentence per line, with a blank line between paragraphs.
