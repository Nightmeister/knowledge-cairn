# General Knowledge

## The Index and the Catalog

The General index — one row per file, with its Purpose — lives in `../general/index.md`; the router loads every file it lists, and an unlisted file is invisible to routing.

A General file exists only where the project holds the knowledge it carries.
An absent General file means the project has not stated that knowledge — never a gap, drift, or error: work that reads a catalog file's path and finds nothing proceeds without it, never treating the reference as stale, reading the subject's template in its place, or instantiating the file to close the gap.

Consult `startup/general-catalog.md` before creating a General file:
- knowledge whose subject the catalog names creates that subject's file (the catalog row's File) from the template of the same stem under `templates/general/`: instantiation copies the template file (a shell copy), fills its brackets, then prunes sections as `authoring.md` (No Invented Empty Sections) prescribes — never a retype, which silently drops the template's frontmatter and standing rules;
- knowledge that shares a listed file's single purpose belongs in that file instead — "shares the purpose" is the one-file/one-purpose test (`authoring.md`);
- knowledge matching neither creates a file named for what it holds.

Every General file is read in every frame, and each statement that rarely fires there crowds the ones that must.
So a statement that wears a leading condition most work does not meet is Situational even when a General file's purpose covers it: it lands in the Situational file whose Use When covers the condition, where `../situational/index.md` lists one.
Where none exists, keep the statement in the General file, opened with its condition, until a second statement shares that condition; then create one — named for what it holds, its Use When the shared condition — and move the earlier statement in with it.
A safety rail is exempt and stays in `../general/safety.md` whatever its moment: a missed load of a rail has no ceiling on its cost, and always-loaded redundancy is deliberate there.

Every created file earns a row in `../general/index.md`.
When instantiating from the catalog, take that row's Purpose from the subject's catalog row, so the same subject reads the same across projects; when the file matches no subject, describe its row from what it holds.
After instantiation, a row's Purpose is the project's to edit once the file says something more particular than the subject does.
A catalog subject's file keeps its catalog name — never renamed, never merged with another subject: methodology and skill text reference these files by fixed paths, and a subject moved from its name reads everywhere as one the project has not stated.

## The Size Budget

The tier carries a budget of **40,000 characters** over the files `../general/index.md` lists, verified by exact count (for example `wc -c`), never estimation.
Finalization counts it after applying the digest (`finalization.md`); a between-task write that grows the tier checks it the same way.
Over budget, the move is demotion, never compression: seed a candidate naming the statements with the narrowest leading conditions for the routing test above — trimming wording to satisfy the count leaves every statement competing for the frame's attention all the same.

## Promotion Rules

Promote information into General only when it is stable across tasks **and broadly applicable** — the working test is every-frame benefit: would most work gain from having this always loaded?
Purpose, broadly-binding rules, boundaries, and terminology clear it; anything only one slice or activity needs is Situational, not General.

When promoting information into General, include brief rationale when omitting it would make future agents likely to reverse, rediscover, or misapply the rule.
General rationale explains why the rule exists, not repeating detailed evidence.
Keep it concise: normally 1–3 sentences or a short `Rationale:` paragraph.

General routes by responsibility, evidence hierarchy, safety boundary, and decision boundary.
Do not use General as a live code inventory: current files, runtime values, module contents, and implementation status are owned by the source tree, generated schemas, and tests.
When implementation detail is directly recoverable from code or executable artifacts, General points to the owner and records the durable reason or constraint instead of restating the detail.

A **cache** is the one exception, and it is declared rather than argued: a file carrying `source_of_truth: code` (`frontmatter.md`) mirrors code-owned fact on purpose, because re-deriving orientation every session costs more than overwriting it when it lags.
It buys orientation and nothing else — it owns nothing, and a reason never lives in one, because the next refresh cannot tell a reason from a stale fact and takes both.
Reach for it only where the mirror is what the reader needs; everywhere else the rule above stands, and a pointer to the owner beats a copy of it.
When work changes a fact an existing cache mirrors, refresh the smallest affected cache from the code in the same change.
The first code in a greenfield project instantiates `../general/stack.md`; later changes to technologies, major capabilities or pieces, or code/test placement refresh that cache rather than creating another orientation file.

Put detailed evidence, source traces, alternatives considered, mappings, and verbose reasoning in Situational instead.
Link or refer to the relevant Situational file when the rationale depends on detailed discovery.

Keep these out of General:
- task brief plans;
- one-off task progress or Archive evidence;
- endpoint-level or schema-level discoveries;
- field-level payload mappings;
- sampled artifact findings;
- temporary implementation notes.

Those belong in Operational, Situational, or Archive.

General is also not the home for **user-facing orientation or repo furniture** — license, contribution and community process, funding, badges, homepage links, how an end-user installs or backs up.
These are about the project but no coding task gains from loading them: mine such a doc for any developer-facing rule it carries, and skip the rest.
