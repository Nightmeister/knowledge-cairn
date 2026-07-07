Read `docs/audit/protocol.md` and follow it throughout.

You are running the mnemonics audit of the Knowledge Cairn framework: names, reference identity, and surface form as cold instincts.
Every file name, section heading, defined term, field name, placeholder, trigger phrase, and `type` value must fire the right instinct in an AI wherever it appears, without its definition in view.
Reader aesthetics are secondary; do not churn names that fire fine.

## Scope

This audit runs against every file in this repository.

## Inventory, Then Test

Inventory names throughout the audited set: file names; section headings that are cross-reference targets; bold-defined terms; frontmatter fields and `type` values; placeholders; seam, phase, mode, and ownership-class labels; the chat verbs and handles (`do`, `define`, `finalize`, `cairn:*`); validation moments and primitives; template field names; and other coined terms.
While the file and heading identities are in hand, inventory every explicit file and section reference throughout the audited set.
Keep the reference-identity inventory mechanical: for test 5, test only the resolution base and whether the named file and section exist.
Test 6 separately judges the occurrence's surface form.
While reading each framework-text file, record the prose lines and reference occurrences checked against the surface conventions; do not build a second file inventory.

Test each six ways:

1. **Cold fire** — met without its definition, does the name evoke the behavior its rules demand?
   A name that evokes an adjacent-but-wrong behavior is worse than an opaque one.
2. **One term, one meaning** — grep the term across the whole repo: does it carry a second load-bearing sense anywhere?
   A collision between payload and installer vocabulary counts.
   Judge each occurrence against its reader's load set, not the repo: a sense defined or enumerated at its use site (`system/ai-context/methodology/authoring.md`, A Threshold Never Stands Bare) or in a co-loaded owner does not collide; flag the occurrence whose reader's load set lacks its sense's definition.
3. **One meaning, one term** — is the same concept named differently in different files (synonym drift)?
4. **Convention consistency** — casing and form: capitalized section-name references vs lowercase concept uses, phase-name capitalization, kebab-case where the payload kebab-cases; flag mixed registers within a single enumeration.
5. **Reference identity** — does every referenced file and section exist, and does each inline path resolve mechanically from the base its surface uses?
   Payload references resolve from their post-install file locations; command and subagent adapter bodies resolve from the adopted repository root.
   Paths in the audit protocol and prompts resolve from the repository root because those files are pasted into a root session.
   A reference targeting a catalog General file — `ai-context/general/` and a File the catalog names — resolves against `system/ai-context/methodology/startup/general-catalog.md`'s manifest rather than the tree: the file exists only once its subject is stated, and that absence is a steady state, not a broken reference.
6. **Surface convention** — does framework prose keep one sentence per physical line with a blank line between paragraphs, and does each file reference use the form its surface permits?
   Exclude code fences, tables, generated data, and non-prose literals from the sentence and paragraph check; punctuation inside an abbreviation, example, or single grammatical sentence does not create a second sentence.
   File references use inline code and `/` on directories; their resolution base follows test 5's surface rules, while ordinary human-facing narrative and `docs/` may instead use clickable Markdown links relative to their source file.
   This test checks form only; test 5 owns whether the reference resolves and the routing or onboarding-prose audits own what the reference makes a reader do.

Also flag a file or section whose name does not evoke an additional behavior its content performs.

## Output Additions

In the template's `Inspection Ledger`, give counts by inventoried name/reference kind and surface, plus framework-text prose-line and reference-form counts by surface.
Use `naming`, `reference identity`, or `surface convention` as the finding's `Defect class`.
For a naming finding, put the wrong instinct it fires — or both quoted senses of a collision — the proposed replacement, and every reference site from the rename grep in `Audit proof`.
For a reference-identity finding, put the resolution base and target or anchor sought in `Audit proof`, and prescribe only the smallest mechanical correction, never a semantic pointer transform.
For a surface-convention finding, put the physical file:line, the exact convention violated, and the smallest form-only correction in `Audit proof`; never combine unrelated form fixes into a semantic rewrite.
In `Intentional-Looking Observations`, list the load-bearing names that match a named test but remain correct, with the design passage that justifies them.
