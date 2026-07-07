---
description: Why General is a catalog of subjects instantiated on demand rather than a set of files shipped pre-installed — the de-bureaucratization goal, the convergence argument, and the two axes the subject set is drawn from.
tags: [knowledge-cairn, methodology, general, catalog, ontology, rationale]
load_when: Revisiting the General subject set, adding or retiring a catalog subject, deciding whether a subject ships at install or lazily, or questioning why General is not pre-filled.
---

# The General Catalog Model — Rationale

Cairn ships `../system/ai-context/methodology/startup/general-catalog.md`: a fixed list of the knowledge subjects a project's General tier commonly holds.
Most subjects have no file until the project states something that belongs in one.
The normative convention is in `../system/ai-context/methodology/general-knowledge.md`; this is the reasoning.

## The Problem: The Menacing Ontology

Nobody fills long forms well, least of all guessing at functionality not yet known to be in scope.
Ask a human at install time to write their conventions, their scope, and their glossary and you get three things: blanks, guesses, and resentment — and the guesses are worse than the blanks, because an agent reads them as knowledge.

But those answers do surface, unprompted, the moment the human talks to an AI about real work.
"We always return `Result`."
"Trust the spec, the legacy behavior is wrong."
"Billing's out of scope this quarter."
The missing capability was never elicitation.
It was **recognition** — noticing that a sentence about a feature was actually a statement of a principle, and routing it home before it evaporates.

So the catalog's highest job is to be the recognizer's vocabulary: the shapes an agent matches a passing statement against.
Its `Instantiate When` column is that vocabulary, which is why it carries a condition *and* an example of what the condition sounds like.

The catalog is only half that surface.
It speaks for subjects the project has no file for yet; `../system/ai-context/general/index.md` speaks for the ones it does — a row's `Purpose` is what that file holds, and a statement matching it belongs there.
The index half matters more as a project matures: most durable knowledge eventually belongs to a file that already exists, and some of those are files the project invented for subjects the catalog never named.
A recognizer consulting only the catalog would go blind to exactly the subjects the project cared enough to invent a file for.
Both surfaces are in the startup set for that reason.

Recognition reaches past General as well: `../system/ai-context/situational/index.md`'s Purpose rows are a third surface, catching a statement that belongs to a slice the project already carries.
Situational has no catalog, so only an existing slice is matched there — the not-yet-filed half of recognition, and this model's subject, stays General's.

## Why a Fixed Subject Set at All, if General Is Open

General is open — a project creates a file for anything, and nothing could stop it, since Cairn enforces nothing at runtime.
So the catalog is not a constraint.
Its value is **convergence**.

Two agents, two sessions, two humans, each locally sensible, will file conventions under `conventions.md` or `coding-standards.md` or `style.md`, as one file or three.
Every choice is individually reasonable and collectively divergent.
A more capable agent does not fix this, because the problem is agreement, not capability — the catalog is a Schelling point, and coordination value is precisely what independent intelligence does not produce on its own.

That convergence is also load-bearing rather than cosmetic: methodology text, the templates, and a skill's Required Context reference the catalog files by their fixed paths.
Break the canonical names and every one of those references reads as a subject the project has not stated — silently, since an absent catalog file is a legal steady state.

## The Two Axes the Subject Set Is Drawn from

The subjects come from two different places, and only one of them can be looked up:
- **Human-convergent subjects** — `charter.md`, `scope.md`, `stack.md`, `architecture.md`, `glossary.md`, `safety.md`.
  Independent architecture-knowledge frameworks keep carving these same categories (arc42 lands on introduction/goals, context/scope, solution strategy, constraints, and a literal glossary; DDD independently gives ubiquitous language and bounded context).
  They are table stakes, and they can be grounded by cross-check.
  Note that arc42 separates its solution strategy and its architecture decisions from its building-block view — the shape and the reasons for it are two subjects there too, and `stack.md` and `architecture.md` split along the same seam for the same reason.
- **AI-elevated subjects** — the ones a human team carries *tacitly* and an agent cannot: `evidence.md` above all, and the unwritten half of `conventions.md` — the same tacit gap runs through setup knowledge, which the install routes to a Situational file, not a catalog subject.
  A human team knows "obviously the code wins, except billing lives in the spec" and never writes it down; it knows which system package the build error is really about, while the README says `bundle install` and stops.
  An agent has no tacit channel; it guesses, and guesses differently each session.

The second axis is where a Cairn catalog earns its distinctiveness, and **it cannot be found in the literature at all** — not in PMBOK, which is project-management process rather than knowledge representation, and not in arc42, which is blind to it precisely because it assumes a human reader.
Absence from those frameworks is evidence about their reader, not about the concept's value.

That axis is discovered in the field, by watching an agent guess wrong.
Which is why the subject set is a **shape to field-test, not a proven ontology** — see the caveat below.

## Why Lazy, and Why Three Subjects Are Not

If the catalog's value is the *map* — a subject's file name, its purpose, and what triggers it — then shipping a file per subject materializes that map in the heaviest available way: it litters the tree with forms, and it forces an ownership hybrid on every upgrade (is this unfilled stub framework-owned or project-owned?).

Lazy instantiation keeps the whole convergence value from the map alone and drops the rest.
Presence then means the subject has content, so no upgrade ever has to ask whether an unfilled stub is the framework's or the project's.
Project-stated knowledge is project-owned, while a file declaring code as its source of truth remains a cache whose facts are rederived from the tree.
The same laziness continues inside an instantiated file: a multi-section template is a menu of possible homes, not a form whose untouched headings need answers.
A section backed by content appears, a user-confirmed empty section keeps its heading over the fixed `Confirmed empty.` marker, and an unreached section is omitted rather than filled with a none-marker or prose narrating its absence.

Three subjects are not lazy, and the reason is worth stating because it is easy to mistake for inconsistency.
The test is not importance, and it is not whether the router names the subject.
It is whether the install **already holds the content**, from a source that is not a human staring at a blank form:
- `safety.md` and `charter.md` are filled from the install interview.
  Safety and identity must be real from task one, and the interview is a conversation rather than a form — it drafts from evidence and the user confirms or amends.
- `stack.md` is filled from the survey, and nobody is asked anything: the manifests and the tree already state its technologies, capability shape, major pieces, and layout, and the file is a cache of what they said (`code`) rather than a claim the project is making.
  A subject the install can derive costs the user nothing to have, so laziness would buy nothing and lose the orientation.

The catalog is **not** a load list, and loading never reads it: the router loads every file `../system/ai-context/general/index.md` lists, so a subject stated in year two is always-loaded from the moment its file earns its row — no promotion step, and nobody having to notice it graduated.
The catalog says when a subject *comes to exist*; the index says what *loads*.
Different questions, different files.

## Why the Filename Is the Contract

A catalog subject's file bears the catalog's name — `safety.md`, never a project rename — and every reference to it, from methodology text, the templates, and skill read sets, is that fixed path.
The reservation is what the convergence section above already paid for: the catalog exists so that independent sessions land the same knowledge at the same place, and a name free to drift per project would spend that coordination to buy a freedom with no consumer — the files arrive template-named, so compliance costs the project nothing.
The rest of the payload works the same way (`task-brief.md`, the indexes); General's subjects are not special.

Absence tolerance is a property of the convention, not of any resolution machinery: an absent catalog file means the subject is unstated, and a reader of a catalog path proceeds without it (`../system/ai-context/methodology/general-knowledge.md` owns the rule, previewed in the always-loaded set).
What a fixed path cannot absorb is a rename — a moved subject reads as one never stated.
That failure is deliberate, because it is locatable: the documentation auditor flags its signature, an index row whose Purpose restates a catalog subject under a foreign name.

One subject, one file.
A General file that outgrows its purpose sheds narrow statements by demotion to Situational, or a *different* subject separates into its own catalog-named home — one-file/one-purpose splits subjects apart; it does not split one subject across files, and no shipped reference fans out to plural files.
A God file — every subject in one — is barred twice over: the reservation, and `../system/ai-context/methodology/frontmatter.md`'s one `type` per file, which the subjects' types cannot share.

## Alternatives Cairn Does Not Use

- **A `type` column on the catalog.** The template body already carries the frontmatter its instantiated file keeps, so the type rides along by construction.
  The catalog is always-loaded, so it pays context rent on every non-skill prompt — but the test is derivability, not minimalism: a column recoverable from the template or the file name (the `type`, the template path) is rent for nothing, while `Instantiate When` earns its column precisely because nothing else carries it.
  Without it each project would invent its own load condition for the same subject, and the convergence argument above would fail on the one field that decides whether the file is ever loaded at all.
- **A key between subject and filename.** A `Purpose Key` resolved through the index would tolerate rename, split, and merge behind an indirection.
  Under selective loading the key would also be the selection handle; with the whole tier always loaded, references stop being retrieval at all, and the key's one remaining client is the departure tolerance itself — tolerance for departing from the names the catalog exists to converge on, priced at a resolution rule in every reader's path.
  And it serves only a user who does not need it: a rename made without maintaining the key column reads as legal absence, silent exactly where the fixed path fails loud.
- **Shipping `evidence.md` with an operative default order.** It reads as the counterexample to laziness — five rungs correct for most projects, so omitting the file would delete a working default.
  But the test above is whether the *install* holds the content, and here the *framework* does: a default true of any project is methodology, not project knowledge.
  So the default lives in `../system/ai-context/methodology/startup/evidence-hierarchy.md`, always loaded, and the General subject holds only the project's own departures from it — lazily, like the rest.
  Lazy instantiation and a working default are exclusive only if the default has to live in the General file.

## The Standing Caveat

`evidence.md` is the model case for the AI-elevated axis, and it is **unvalidated**: it comes from a single project — a shadow reimplementation of a legacy system, where source-of-truth conflict was the daily work — and neither its concept boundary nor its call-out placement has been tested elsewhere.

Its count of references inside this framework measures the author's commitment, not its correctness.
Citation inside the corpus is circular evidence.

The same holds for the subject set as a whole.
`open-questions.md`'s "`type` Vocabulary: Open vs Controlled" entry states the sharpest objection — a vocabulary designed before the corpus exists mis-fits it — and it applies here with full force, because this ships a vocabulary of subjects.
The honest answer is not that the objection is wrong; it is that the human-convergent half is cross-checkable and the AI-elevated half is only discoverable in the field.
So the set ships as a starting shape, the catalog is open at the edges, and field use is the instrument.

This is a shape to field-test, not an ontology to defend.
