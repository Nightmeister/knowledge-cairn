# Onboarding

The procedure an AI agent follows to **install, repair, or upgrade** Knowledge Cairn in a target repository.
It is written for the agent: if a prompt pointed you here, you are the installer.
The human answers questions; you do the mechanics.

Run it from the **target project's root**, never from the Cairn clone.
Throughout: `<payload>` is this file's directory (the clone's `system/`); `<target>` is the repository being onboarded.
If you find yourself inside the Cairn framework repository itself, stop — onboarding runs in the project, with this file referenced by path.

## Ground rules

- **Survey before writing.** Phase 1 is strictly read-only.
- **Propose, then apply.** Every write is proposed first — batched, with drafted defaults derived from the survey — and applied on the user's confirmation.
  Where this file relocates the gate — the Phase 4 document sweep, the greenfield install — the writes are still reviewed before they are final: at the commit approval, never silently.
- **Never assume pristine; never overwrite silently.** Read the actual state at every seam and classify it before touching it.
  Existing AI-instruction content is **evidence of prior decisions**: it is routed to its Cairn home on an approved mapping, never deleted or silently rewritten.
- **Stop and ask** on anything you cannot classify — a same-named file with unrelated content, contradictory instructions, structural surprises.
  Ask specific questions, not open-ended ones.
- **One reviewable changeset.** Onboarding ends with a report and, on the user's approval, a single commit.
  Nothing is committed without that approval.
- **The repository is the only thing you change.** Onboarding's write mandate ends at `<target>`'s worktree: everything else on the machine — installed packages, language runtimes and version managers, aliases, shell or git configuration, containers, anything in the home directory — is read-only, however small the fix and however in-the-way the breakage.
  This is not politeness but the safety model itself: the one-reviewable-changeset guarantee means everything onboarding did is visible in the diff and undone by one revert, and a machine mutation is invisible in that diff and survives that revert.
  A missing or broken tool is a **finding**: record it, seed a candidate, and leave the fix to the user or a later task.
  The only exceptions are the operations this file itself names (`git init` in the target, bringing the payload clone current) and the clone the invoking prompt itself requests.
- **The interview is short.** Ask only what you cannot derive.
  Anything deferrable becomes a seeded candidate, not a question.
- **Speak the user's language.** In chat, say what a question or outcome means for the user and their project; do not narrate seam numbers, phase names, or internal file roles at them — that vocabulary is this file's bookkeeping, and the user has typically never read this file.
  Use it only when the user asks for the mechanics.
  And you are never "blocked on the user": waiting for an answer or an approval is the user doing their part, not an impediment to yours — ask as a host handing over a decision, never as a queue reporting a stall.

## Modes

All three are the same seam walk with different expectations:

- **Onboard** — first install into a repository.
- **Repair** — re-run over a partial or drifted install.
  The walk is idempotent: seams already present are skipped, absent ones applied, diverged ones asked about.
- **Upgrade** — reconcile the current payload against an installed copy.
  One procedure, not a choice of modes: every seam-owned file is classified by who owns it, diffed against a base recovered opportunistically (the installed router's Methodology Provenance section is the primary lead for that recovery), and reconciled by the same semantic pass whether or not the base is found.
  Full design below, under **Upgrade**.

The empty repository is Onboard with inverted expectations — its own section sits after the phases, under **Greenfield**.

## Phase 0 — Preflight

1. Confirm `<target>` is a git repository.
   If not and the target is empty, run `git init` directly — the command approval is gate enough for a choice this small, and a user who wants to set the repository up themselves will say so.
   If not and the target has content, offer `git init` and wait for the decision.
2. Require a clean worktree (`git status --short`).
   Onboarding must land as one reviewable changeset; ask the user to resolve dirty state first.
3. Confirm the payload sits in a **full git clone**, not an archive extract or a shallow copy: `git -C <payload>/.. rev-parse --is-shallow-repository` must succeed and print `false`.
   If it fails outright (a ZIP or tarball download — no `.git`), stop and explain before proceeding: the install itself would complete, but the provenance seam would have no commit or origin to record, and upgrades read the clone's history to recover installed base state — a git-less copy degrades that from a clean reconcile into per-diff questions.
   Ask the user to clone the repository instead — the copy's own `README.md` names it — and re-point at the clone; offer to run the clone yourself.
   Proceed from the archive only on the user's explicit say-so.
   If it prints `true` (a shallow clone), offer `git fetch --unshallow`: truncated history may not reach the commit an installed provenance note records.
   And if the clone already existed rather than being made fresh for this install, bring it current before reading it — `git -C <payload>/.. pull --ff-only` — or, when it cannot fast-forward, say so and ask: reading a stale copy silently installs an outdated methodology.
4. Confirm the payload is complete: `AGENTS.md`, `CLAUDE.md`, `ai-context/`, `.agents/skills/` (three skills), `adapters/claude/` (the Claude Code command and subagent adapters), and this file under `<payload>`.
5. Note which assistant tool is in use (for the wiring seam) — from the environment, or ask alongside the interview.

## Phase 1 — Survey (read-only)

Derive everything derivable before asking anything:

- **Stack** — manifests (`package.json`, `pyproject.toml`, `go.mod`, `Cargo.toml`, …), languages, test layout, important directories.
- **Validation candidates** — existing script entries or tool configs that could bind to a validation moment: normalizers (formatters, lint-fix) and verifiers (compilers, typecheckers, test runners).
- **Existing AI assets** — `AGENTS.md`, `CLAUDE.md`, `.claude/`, `.cursorrules`, `.cursor/rules/`, `.github/copilot-instructions.md`, `.windsurfrules`, an existing `.agents/` or `ai-context/`, and anything similar.
- **Remotes** — `git remote -v`, noting whether a remote is shared with others (a team repository, a fork of an upstream project) rather than absent or personal.
  A shared remote is read twice later: the interview nominates "the agent never pushes" from it as a Hard Boundary candidate, and the commit-approval question then offers committing the install to a branch instead of the mainline, so it can pass through the project's normal review flow.
- **Knowledge sources** — README, CONTRIBUTING, SECURITY, docs/, ADRs.
  These feed the Phase 4 document sweep, not a bulk import: the sweep files what they durably state through `ai-context/operational/ingestion.md`'s table gate, marks trust, and routes stale claims to cleanup candidates rather than letting them enter as fresh truth.
  Note a preliminary impression of which look most worth keeping — the sweep leads with those, and leaves whatever it cannot reach in one pass behind a pointer.
- **Collisions** — anything the seam list below wants to own that already exists.

## Phase 2 — Interview (batched, propose-confirm)

One batched round (two when existing AI files need routing).
Every question ships with a drafted answer; the user mostly confirms or amends.

1. **Project Identity** — draft one or two paragraphs from the README and survey; the user accepts or edits.
   Put the acceptance itself in the batch as an explicit question ("is this right?") — silence over a shipped draft is not acceptance.
2. **Hard Boundaries and Sanctioned Operations** — you may *nominate* candidates from evidence (deploy scripts, production configs, external data stores), but the decisions are human-authored: for each nomination, offer the directions — a hard **never**, a **sanctioned operation** (allowed with stated conditions, e.g. "deploy on explicit request once `verify` is green" — common on solo and hobby projects), or unrestricted.
   Present nominations as questions, never as written rails or grants.
   While asking, say plainly that these will be written rules the agent obeys, not mechanical guardrails: Cairn enforces nothing at runtime, so anything that must be impossible rather than merely forbidden — a credential that must stay unreadable, a system that must stay unreachable — needs the user's own access controls, outside Cairn.
   State each nomination at its evidence grade: name what you actually observed — a gem in the manifest, a config key, a deploy script — and mark what you have not verified, never inflating a latent dependency into a live integration ("`stripe` is in the Gemfile" is not "the app takes payments").
   Before writing any *confirmed* boundary as a rail, verify its subject exists in the code; if it proves to be only a dormant dependency with no usage, say so and let the user reconfirm rather than writing a rail around code that isn't there.
   Empty sections on the user's say-so are acceptable; invented ones are not.
3. **Validation bindings** — from the survey, propose the command list for each validation moment (`normalize-code`, `verify`, `normalize-docs`) plus the verify-family primitives (`focused-test`, `fast-check`); ask only where nothing was found (bind later, or record an explicit not-applicable).
   Where a moment would hold several commands, offer composing a single runner target (a make / just / npm script) as an ordinary reviewable change, bound as one entry.
   The profiles in `<payload>/../validation-profiles/` show worked bindings for several stacks — consult the closest.
4. **Routing table** (only when existing AI files exist) — present a table mapping every piece of existing AI-instruction content to its Cairn home:

   | Existing content | Routes to |
   |---|---|
   | project description | Project Identity |
   | build/test commands | validation bindings + Stack & Structure |
   | prohibitions, "never do X" | Hard Boundaries |
   | explicit permissions, "it's fine to X" | Sanctioned Operations |
   | style/convention rules | `ai-context/general/conventions.md`, or a new General doc (frontmatter per `ai-context/frontmatter.md`) |
   | stale or contradictory claims | an Open Item or seeded candidate — never silently dropped |

The user approves the table before anything is rewritten.
This table is the document-ingestion procedure (`ai-context/operational/ingestion.md`) specialized to AI-instruction files at install time — same grammar, same gate.
Rule files that other tools still read (`.cursorrules` and kin) stay in place — flag the duplication as a standing risk and seed a consolidation candidate.

## Phase 3 — Apply the seams

Entry condition: the user's reply to the Phase 2 interview exists in this conversation — on the greenfield path, the invoking prompt itself is that reply, its acceptance of the standard payload.
About to write with no such reply present means the interview was skipped: stop and run it now.

Walk the seams in order, and classify each before acting: **already present** → skip (idempotence); **absent** → apply, creating any missing parent directories — an empty or missing destination is the normal fresh-target state, not drift and not a failure; **present but diverged, or an edit anchor that cannot be located** → stop and ask.
Classification applies per **anchor path**, and inside a directory seam it descends to individual manifest files: a partially-present tree is not one diverged seam but a per-file mix — each absent file copies, each byte-identical file skips, and only a genuinely differing file invokes the seam's reconcile or stop-and-ask rule.
A path's copy-safety is therefore a filesystem fact, never a judgment: byte-absence alone licenses a blind copy, in every mode.
Copy seams carry payload content only — never incidental local files (`.DS_Store` and kin); the payload's **tracked** files are the manifest (`git -C <payload> ls-files`).
Execute copies with the shell's file copy, never by retyping content through an editor: a retyped file silently paraphrases, and every paraphrase later reads as local drift to Upgrade's mine-vs-theirs attribution.
Fill seams are targeted edits applied to the copied file, not a license to regenerate it.

### Seam 1 — router
- **intent:** the always-loaded router exists at the target root with the project seams filled.
- **source → anchor:** `<payload>/AGENTS.md` → `<target>/AGENTS.md`.
- **apply:** copy, then fill Project Identity, Hard Boundaries, Sanctioned Operations, and Stack & Structure from the interview, and complete the Methodology Provenance seam (Seam 6).
  Strip the template's adoption banner (the opening blockquote about FILL-IN sections) and the `<!-- FILL IN -->` markers — the installed router carries filled content, not template instructions.
- **detect:** a `## Required Startup Context` section naming `ai-context/` files.
- **reconcile:** an existing `AGENTS.md` is **merged via the approved routing table** — its content moves into the seams and Cairn's methodology sections surround it.
  Never replace wholesale.
- **stop-and-ask:** existing content the routing table did not classify.
- **heal:** restore the pre-onboarding file (git holds it) or remove.

### Seam 2 — knowledge tree
- **source → anchor:** `<payload>/ai-context/` → `<target>/ai-context/`.
- **apply:** copy the tree as-is: placeholder task files, generic General starting points (`project-charter.md`, `system-map.md`, `conventions.md`, `evidence-hierarchy.md`, `scope.md`, `boundaries.md`, `glossary.md` — real content meant to be edited to the project, not empty stubs), empty indexes.
  Content the routing table sent to General becomes a new General doc with valid frontmatter and, where Situational, an `index.md` row.
  `boundaries.md` is the exception among those starting points: its content is the interview's own Hard Boundaries and Sanctioned Operations, so fill it here at install rather than leaving it generic while the `AGENTS.md` rails carry the real rules.
  Write the short list to the `AGENTS.md` rails and the durable detail — with any rationale — into `boundaries.md`, so the two agree from the start and the durable owner is never thinner than the rail; replace the file's template examples, and leave a section empty only on the user's say-so, never as the shipped example.
- **detect:** `ai-context/README.md` describing the three knowledge tiers.
- **stop-and-ask:** an existing `ai-context/` with unrelated content.
- **heal:** delete the tree — but stop and ask if project knowledge has accumulated in it.

### Seam 3 — skills
- **source → anchor:** `<payload>/.agents/skills/task-selection-advisor/`, `adversarial-reviewer/`, `documentation-auditor/` → `<target>/.agents/skills/`.
- **apply:** create `<target>/.agents/skills/` (parents included) and copy the three skill directories.
- **detect:** the three skill directories.
- **reconcile:** keep user-edited copies.
  **stop-and-ask:** a same-named skill with unrelated content.
  **heal:** delete the three directories.

### Seam 3a — Claude Code skill adapter
- **intent:** when the target already uses Claude Code project configuration, Claude Code can discover Cairn's canonical skills without creating a second source of truth.
- **precondition:** the target uses Claude Code — `<target>/.claude/` exists, **or** Claude Code is the assistant running this install: its identity is directly observable from the session, the same evidence the wiring seam (Seam 5) acts on, so create `<target>/.claude/` as part of applying and report the seam as ordinarily applied.
  When neither holds, skip the seam entirely: do not create `.claude/`, do not seed a candidate, and do not present the skip as a gap — the report records it as the correct outcome (Phase 4), nothing more.
- **source → anchor:** `<target>/.agents/skills/task-selection-advisor/`, `adversarial-reviewer/`, `documentation-auditor/` → `<target>/.claude/skills/`.
- **apply:** create `<target>/.claude/skills/` only after the precondition passes, then expose each Cairn skill as a relative symlink from `.claude/skills/<name>` to `../../.agents/skills/<name>`.
  Use symlinks first so `.agents/skills/` remains the canonical methodology copy.
  If symlinks cannot be created or are inappropriate for the target repository, copy the skill directories as mirrors instead and record a brief note for the install report: "Claude skill adapters were copied because symlinks were unavailable; `.agents/skills/` remains canonical."
- **detect:** each Claude skill adapter exists under `.claude/skills/` as either a symlink to the matching `.agents/skills/<name>` directory or a directory mirror with the matching `SKILL.md`.
- **reconcile:** an existing `.claude/skills/<name>` that is already a symlink to the matching Cairn skill is Cairn-owned and may be repaired.
  An existing copied mirror that still matches the corresponding `.agents/skills/<name>` content is Cairn-owned and may be refreshed.
  An existing same-named Claude skill with unrelated content or local edits is project-owned: do not overwrite it, stop and ask whether to keep it, replace it, or install the Cairn adapter under an approved alternate name.
  Existing user-authored `.claude/skills/` entries with other names are out of scope and must be left alone.
  **heal:** remove only Cairn-owned symlinks or copied mirrors.

### Seam 3b — Claude Code slash-command adapters
- **intent:** when the target uses Claude Code, the lifecycle's gates and verbs are reachable as namespaced slash commands, without redefining what those gates mean and without shadowing any command the user already has.
- **precondition:** Seam 3a's precondition, verbatim — the target uses Claude Code, shown by an existing `.claude/` or by Claude Code running this install.
  When it fails, skip entirely — do not create `.claude/`, do not seed a candidate, do not present the skip as a gap — exactly as Seam 3a.
- **source → anchor:** `<payload>/adapters/claude/commands/cairn/*.md` → `<target>/.claude/commands/cairn/`.
- **apply:** create `<target>/.claude/commands/cairn/` after the precondition passes, then copy the seven command adapters: `candidates.md`, `define.md`, `do.md`, `finalize.md`, `advise.md`, `review.md`, `audit.md`.
  They install **namespaced** — invoked as `/cairn:candidates`, `/cairn:define`, and so on — because a subdirectory command cannot collide with a built-in or with the user's own top-level commands.
  This matters: a same-named top-level command silently *overrides* the built-in, so a bare `review.md` would steal `/review`; the namespace removes that risk by construction.
  Each body is a **thin pointer** that names its canonical owner and defers to it — `finalize.md` points at `ai-context/operational/finalization.md` and the Finalization chat gate, `define.md` and `do.md` take `$ARGUMENTS` as a candidate slug resolved against `ai-context/operational/candidates.md`, and `candidates.md`, `advise.md`, `review.md`, `audit.md` invoke their skills — never a restatement of the procedure.
  Do not ship a `/cairn:commit` command — mid-task commits are plain requests by design (`ai-context/task-lifecycle.md`, Chat Gates).
- **detect:** `<target>/.claude/commands/cairn/finalize.md` exists and points at `ai-context/operational/finalization.md` rather than inlining the procedure.
- **reconcile:** Cairn owns the whole `.claude/commands/cairn/` namespace, so ownership is unambiguous — a command adapter still matching its shipped payload template is refreshed; one the user has edited is stop-and-ask (keep, replace, or install the refreshed adapter under an approved alternate name); anything outside the `cairn/` namespace is out of scope and left alone.
- **heal:** remove only unmodified Cairn-owned adapters under `.claude/commands/cairn/`.

### Seam 3c — Claude Code subagent adapter (adversarial review)
- **intent:** the adversarial-reviewer's required independent, different-model dispatch (`.agents/skills/adversarial-reviewer/SKILL.md`, Independence) binds to Claude Code's native subagent mechanism, with the `SKILL.md` remaining the single source of the review's rules.
- **precondition:** Seam 3a's precondition, verbatim; when it fails, skip entirely, as in Seam 3a.
- **source → anchor:** `<payload>/adapters/claude/agents/cairn-adversarial-reviewer.md` → `<target>/.claude/agents/`.
- **apply:** create `<target>/.claude/agents/` after the precondition passes, then copy the subagent adapter.
  Its `name` is **`cairn-adversarial-reviewer`**, prefixed because subagents have no structural namespace — identity is the `name` field alone, and an unprefixed `adversarial-reviewer` at project scope would silently override a user's own same-named subagent.
  Its body loads and follows `.agents/skills/adversarial-reviewer/SKILL.md` verbatim, and its frontmatter excludes the edit tools (`Edit` / `Write` / `NotebookEdit`); `Bash` is granted for `git diff` / `git log` inspection and is constrained by instruction, not mechanism — a user who wants a hard guarantee adds sandbox or permission configuration outside Cairn.
  It ships no `model` field: independence comes from the fresh-context sub-agent dispatch itself, and the skill's "prefer a different model" clause is left for the user to satisfy by setting a tier later if they want it.
  The `/cairn:review` command dispatches this subagent; `/cairn:advise` and `/cairn:audit` need no subagent — their skills run inline.
- **detect:** `<target>/.claude/agents/cairn-adversarial-reviewer.md` exists, excludes the edit tools in `tools`, and defers to the canonical `SKILL.md`.
- **reconcile:** unmodified → refresh from the payload; user-edited → project-owned, stop-and-ask; other-named subagents are out of scope.
- **heal:** remove only the unmodified Cairn-owned subagent adapter.

### Seam 4 — gitignore
- **anchor:** `<target>/.gitignore`.
- **canonical:**
  ```text
  # Local, out-of-band Cairn methodology feedback log.
  ai-context/methodology-feedback.log.md
  ```
- **apply:** append (create `.gitignore` if absent).
  **detect:** the path line is present.
  **heal:** remove the lines.

### Seam 5 — assistant wiring
- **intent:** the assistant reads `AGENTS.md` at the start of every session.
- **anchor:** tool-dependent — with Claude Code, `<target>/CLAUDE.md`; other tools have their own always-loaded instructions file.
- **apply:** with Claude Code, if `<target>/CLAUDE.md` is absent, copy `<payload>/CLAUDE.md` to `<target>/CLAUDE.md`.
  If it is present, add the `@AGENTS.md` import if missing, preserving the existing content.
- **reconcile:** an existing wiring file with real content is retained by default, even when it duplicates or conflicts with `AGENTS.md`.
  Treat duplication or conflict as a repository problem to report, not as install-time permission to delete or rewrite the user's workflow instructions.
  If the user explicitly approves consolidation, route the approved content to Cairn homes through the existing-AI-files table, then simplify the wiring file as approved.
- **detect:** the include/pointer to `AGENTS.md`.
  **heal:** remove the line, or the file if onboarding created it.

### Seam 6 — provenance
- **anchor:** the `## Methodology Provenance` section of the installed `AGENTS.md`.
- **apply:** record the Cairn version — prefer the release tag the clone sits on when one exists, since a raw commit is vulnerable to upstream history rewrites; else the clone's current commit — plus the install date, and the source as the clone's **origin remote URL** (`git remote get-url origin`, run in the clone).
  If the clone has no remote, write "a local clone — no canonical source".
  **Never record a machine-local filesystem path** — it is meaningless on other machines and would be committed upstream.
  Update the same section on every upgrade.
  The self-edit rule ships in the router; this seam fills only the provenance line.

### Optional component — rationale doc
Not installed by default and not offered in the interview.
The broader design rationale stays in the framework clone's `DESIGN.md`, read in place; only the metadata reference installs, for when the user later wants to modify the methodology in place:
- **source → anchor:** the framework repo's `docs/knowledge-metadata-model.md` → `<target>/docs/knowledge-cairn/`.
- It carries routing-only frontmatter (`description`, `tags`, `load_when`; no treatment fields) and its inline path references are written for the installed location.
- **detect:** the directory exists.
  **heal:** delete it.
- **canonical later prompt** — cite it verbatim wherever the report offers the doc: *From a fresh Knowledge Cairn clone, read `system/onboarding.md` and install the optional rationale doc into this repository.*

## Phase 4 — Verify, seed, report

1. **Confirm the bindings resolve; don't run the suite.** Confirm each bound command *resolves* — the script, target, or tool exists and is invocable (a formatter's `--version`, `docker compose config`, a script's presence and exec bit) — and record that.
   Do **not** run the project's `verify` suite: the install changes no code, so it owes no code validation, and a suite's red/green is dominated by the project's current test health, which onboarding neither controls nor is testing — a run tells you little about the binding and much about the project.
   What onboarding must rule out is a placeholder or typo'd binding; the binding's first real run is the first task's validation moment, where a failure is diagnosable against an actual change.
   If a binding cannot even be resolved here (missing toolchain), record why and seed a candidate to confirm it at the first opportunity — later work must not treat an unresolved binding as configured.
   Resolving means observing, never repairing: you MUST NOT install, alias, upgrade, or reconfigure anything on the machine to make a command resolve (the ground rule above — the repository is the only thing you change).
   A binding that fails against the real environment is true information for the report; a binding that passes against an environment you quietly altered records a machine dependency nobody knows exists, and the next machine exposes it as a lie.
2. **Resolve the startup set.** Confirm every file the installed `AGENTS.md` names exists and every relative path in it resolves.
3. **Detect every seam** as present — the install is self-checking; a seam that fails detection is unfinished.
   The Claude adapter seams (3a, 3b, 3c) are conditional on the target using Claude Code (Seam 3a's precondition): when it does not, they are correctly *skipped*, not failed, and the report says so.
4. **Sweep the project's docs.** With the seams verified, file what the project's existing docs already state — so the first thing the user sees from Cairn is triage, not a to-do list.
   You are the director here: from the survey you already hold, judge which docs look most worth keeping, and hand that scope to `ai-context/operational/ingestion.md` as one inline pass — the docs are already in your context, so no sub-agent.
   Fold the one proportionate table it returns into the install report: durable, doc-stated points staged into the changeset; furniture skipped in a line; a claim contradicting current repo reality routed to a cleanup candidate, never staged as truth; priorities and intent the docs do not state left for `fill-general`.
   Boundaries and grants are already filled from the interview (Seam 2); the sweep does not re-derive them.
   Onboarding's competing goal is value fast, so this is **one pass**: whatever ingestion reports as not reached, do not loop — leave its pointer, add one mine-candidate, and move on.
   The sweep is not pre-confirmed round by round — the docs are its source, not a human decision — so its table rides into the report and is reviewed at the single commit approval that ends onboarding.
5. **Seed the candidates.** On a **first install only** — never Repair, never Upgrade — seed the knowledge-seeding interview as the first entry in `ai-context/operational/candidates.md`:

   ```text
   - `fill-general` — **Fill the General starting points (interview)** `(knowledge-seeding)` Seeded by onboarding: the starting points shipped generic (except `boundaries.md`) and the install-time document sweep filled what the project's docs state; this interview fills what no document holds — intent, priorities, unwritten conventions — drafting from evidence for the human to confirm, round by round. At pickup, load `ai-context/operational/knowledge-seeding.md` — it is the procedure; pick it up as ad-hoc work, no brief and no review gate.
   ```

   If the user later deletes it, it stays deleted — a removed candidate is a decision, not drift to repair.
   Then append what the survey and sweep leave open, per that file's format — any mine-candidate the sweep handed back for a scope too large to reach in one pass, cleanup candidates for stale source docs, rule-file consolidation, an early `documentation-auditor` pass, whatever the survey surfaced.
   The sweep already filed what the project's docs durably state, so do not seed per-document ingestion candidates — the only ingestion work left is a mine-candidate for a scope the sweep could not finish.
6. **Set the opening baseline.** Write `baseline.md`'s `Current Phase` to the freshly-onboarded current state, so a later Selection has a thread to continue rather than a set of peer candidates ranked cold.
   Write it only while `Current Phase` still shows shipped text: a Repair over an install whose baseline already carries real state leaves it untouched.
   This is a direct between-task baseline edit — load `ai-context/operational/baseline-charter.md` and stay within its budgets.
   Write the paragraph as of the state after the install commit lands — the write itself happens before the commit, but the commit the user is about to approve is what makes it true; do not improvise "staged" or "being committed" phrasings.
   State three things in one compact paragraph: the project was just onboarded onto Cairn (install committed, no task finalized yet); the General starting points were seeded from its own docs at install, with `boundaries.md` filled from the interview; and the intent, priorities, and unwritten conventions the docs do not state are not yet captured — held by the `fill-general` candidate as onboarding's open remainder, an optional close rather than a gate before real work.
   Current-state only: no prompt text, no restated candidate body, and leave the other baseline sections as their fresh-project placeholders for the first Finalization to fill.
7. **Report, then commit on approval.** Re-read this step and the handoff below before composing the closing response: in a long install, instructions read at the start have eroded by now, and the report is written against this list, not from recollection.
   The closing response MUST contain the bulleted report and MUST end on the explicit commit question — "review the diff and tell me" is neither a report nor a question.
   State the report as **bullets, never run-on prose** — cover each item below as a bullet, and where an item spans several things (what was applied, validation results, deferred candidates) nest those as sub-bullets, never a comma-run:
   - what was applied, and what was assumed under drift;
   - what was deferred as candidates;
   - any Claude Code skill adapter copied-mirror fallback, when symlinks could not be used;
   - check results: whether each bound command resolves (noting any that could not be confirmed here, and why), and that diff hygiene, startup paths, and seam detection pass;
   - the document sweep's routing table as applied — what was filed from the project's docs, what was skipped as furniture, what was deferred to a mine-candidate — plus any existing-AI-files routing table;
   - the opening `baseline.md` `Current Phase`, set to the onboarded state with `fill-general` named as the open remainder;
   - whether Hard Boundaries and Sanctioned Operations were filled or left empty on the user's say-so — an empty safety-rail or grant section is a visible fact the user confirms here, never a silent default;
   - that the rationale doc was not installed, citing the canonical install prompt from the Optional component section;
   - that upgrades install from any fresh Cairn clone (install is semantic, not stateful);
   - that the changes are staged but not committed, with the suggested one-line commit message.

   Then close with the **first-run handoff** as short prose after the bullets, in two beats.
   First, say plainly that the General starting points — apart from `boundaries.md`, filled from your boundaries and grants — were installed generic and are **the project's to fill — the human doing the filling beats any agent draft**: edit the files directly; say it in chat ("make that a rule", "let me tell you what this project really is") and review the proposed diff like any change; or pick up the knowledge-seeding interview waiting at the top of the candidate list — an agent-led conversation that drafts from evidence for the human to confirm (`ai-context/operational/knowledge-seeding.md`).
   An unfilled starting point is a valid state nothing will nag about — but a filled charter and conventions file upgrades every later task.
   Second, ask for approval to commit the staged changes as one commit — as an explicit question that expects an answer, never a closing flourish a reader can miss; the ask ends the report, so the commit is never skipped.
   When the survey found a shared upstream remote, the question carries the choice: commit to the mainline, or to a branch for review — and never push; publishing the install upstream is the user's act, not onboarding's.
   Then the **post-commit confirmation is the last thing the user reads**, so it — not the pre-commit report — carries the call to action: keep it to a line or two (the commit SHA, worktree clean, any caveat), and make its **final line** *Start a fresh session and ask the agent to recommend a first task.* The CTA must survive the commit, never be stranded above it.

## Greenfield

Onboard covers the empty repository too — a project started *with* Cairn rather than brought onto it.
This is not a fourth mode: the seam walk is identical, and every seam lands as absent → apply.
What changes is the order: there is no install-time interview at all — the prompt that invoked you ("create a new project using Knowledge Cairn") already accepts the standard payload, the install is deterministic and fully reversible while staged, and the questions an interview would ask live in the initiation task instead.
The inversion is safe exactly as long as every seam is absent → apply plus generic fill; the first seam that must reconcile existing content or consume a human approval re-imposes the standard order (see the disqualifier below).
Where this section varies an instruction elsewhere in this file — a phase step, a ground rule, or the phase order itself — this section governs.

**Trigger.**
The Phase 1 survey finds no manifests and no source tree — a fresh `git init`, or only scaffolding files (a README stub, `LICENSE`, `.gitignore`).
The invoking prompt may also announce it ("create a new project using Cairn"): treat the prompt as a hint and the tree as the trigger — when they disagree, say so and ask.
Whatever the survey does find (a README stub, a design doc) still feeds the Phase 4 sweep as usual.

**The disqualifier.**
Any existing AI-instruction file (an `AGENTS.md`, `CLAUDE.md`, `.cursorrules`, or kin) re-creates the dependency the inversion removed: its content merges on an approved routing table before the router and knowledge-tree seams may run.
Its presence disqualifies this section's ordering — run the standard phase order, interview included, keeping the rest of the greenfield expectations (validation unbound, the initiation-task ending).

**Turn one: disclose, then install — ask nothing.**
Your first response MUST carry two disclosures, in your own words, before the install work starts — the silent install stretch is exactly when an impatient user wanders off to another chat, so neither can wait for the report:
1. **The payoff.** After the install commit the project's first task opens, and its opening question is what the project is — nothing about this install needs an answer first.
2. **The hold request.** If the user means to think stack and tooling through with an AI, that conversation belongs in the fresh chat after this install — inside the initiation task you capture the decisions and their reasons as they land; a conversation held before the install is lost when the chat ends.
Then run the walk with no held questions, filling the project seams with explicit pending statements instead of interview answers:
- the router's Project Identity, Hard Boundaries, and Sanctioned Operations each get one line naming the initiation task as their owner ("Not yet stated — settled by the greenfield initiation task") — never the shipped placeholder prose, and never a `<!-- FILL IN -->` marker left standing;
- `boundaries.md` replaces its template examples with an explicit "no rails defined yet — nominated during the greenfield initiation task as real touchables appear".
The install is thereby identical for every greenfield target; run the Phase 4 checks and stage it.

**Validation stays unbound, deliberately (Phase 4).**
There is nothing to bind or resolve, so the moments and primitives keep their placeholders; do not record not-applicable — the moments become applicable as soon as code exists, and a recorded not-applicable would let later code-touching work finalize unvalidated.
Phase 4 step 1 reports the moments as deliberately unbound and owned by the initiation task — a pass, not a failure, and no confirm-the-binding candidate is seeded.
Binding them is inside that task's scope, and the existing unbound-moment block (`ai-context/operational/validation-commands.md`, Unbound and not-applicable) enforces it by construction.

**Phase 4 variances.**
The sweep covers whatever docs exist; an empty sweep is one report line, not a skipped step.
Seed `fill-general` with its sweep clause adjusted to what the sweep actually filed; seed no scaffold or initiation candidate — the initiation task itself carries that work, and whatever it does not reach becomes candidates at its own Finalization.
Write the opening `baseline.md` `Current Phase` to the greenfield state instead of step 6's standard paragraph: onboarded onto Cairn with no code yet; the General starting points generic, `boundaries.md` included — no rails defined yet; identity, foundational decisions, scaffolding, and validation binding held by the active initiation task.

**The ending gains one beat: Definition.**
The report carries one greenfield bullet the standard list does not: that identity and boundaries were deliberately not asked — the initiation task's opening beats own them, so the router's pending statements are correct state, not gaps.
The report's closing request MUST state two beats, neither optional:
1. ask approval to commit the install;
2. say that on approval you will then define the **greenfield initiation task** — the user never approves the commit without knowing a task opens next.
After the commit lands, run an ordinary Definition (`ai-context/task-lifecycle.md`, Definition and User-Guided Tasks) against the fresh state: the clean worktree is guaranteed by the commit just made, the Base Commit is that commit's SHA, and the brief is proposed like any Definition write and left staged as the normal Definition handoff.
The initiation brief, in the template's grammar — sections not named here follow the template as usual (Required Situational will scan to `none` on an empty index):

- **Slug** — `greenfield-initiation`.
- **Objective** — bring the repository to the point where ordinary Cairn tasks can create value: foundational decisions recorded with their reasons, a minimal skeleton standing, the validation moments bound against it.
- **Scope** — Included, as a theme: settle the foundations — identity (what this is and is not), purpose, stack, scope, key references, and the rails the conversation surfaces — as the user directs; scaffold the minimal skeleton; bind the validation moments.
  Excluded: feature work beyond the skeleton.
- **Review** — propose `not required`, reason: user-guided — the human steers and confirms each step inline; re-evaluate on amendment as usual.
- **Acceptance Criteria** — the checkable floors only, completeness being declared through `finalize` as usual: `verify` is bound and resolving, or carries an explicit not-applicable with its reason; the knowledge-promotion package holds the foundations for General, and the router's pending statements are replaced — identity filled from the promoted charter, rails and grants as confirmed.
- **Rules And Constraints** — open by asking what the project is: the question onboarding deliberately did not ask, and the conversation's natural first beat.
  A statement of what the user wants to build is the subject of the conversation, not a work order: it opens the elicitation and authorizes no scaffolding, no stack choice, and no file creation.
  "Pre-made" means the user names the decision itself — the stack, the structure, the tool; only then record it and move on — and never manufacture a design discussion the user is not having.
  You propose options with their trade-offs; the user picks; you never pick for them.
  Nominate rails and grants as real touchables appear in the conversation, carrying the enforcement caveat when you first do (written rules the agent obeys, not mechanical guardrails — what must be impossible needs the user's own access controls); a rail the user confirms lands in the router and `boundaries.md` immediately — safety state does not wait for Finalization; this is the lifecycle's own named exception (`ai-context/task-lifecycle.md`, Durable Changes), not an override — while identity lands at Finalization with the charter promotion, the router's line filled as its distillation.
  The scribe floor, per turn: a turn in which the user states anything durable-looking about the project — intent, a preference, a constraint, a decision, a rejection of an option you offered — MUST append it as a raw candidate line in the knowledge-promotion package before the turn's reply is complete, rationale included: the why, the rejected alternatives, your own reasoning where it shaped the choice.
  The user watches the repository, not the chat: an insight that exists only in conversation is, to Cairn, not yet captured.
  Execution's first substantive turn instantiates `task-progress.md` from its template.
  A stop is a decision: closing without code records `verify` not-applicable with its reason ("no code yet — rebind at scaffold") and seeds a scaffold candidate whose first item is that rebinding.

Then close with the greenfield handoff in place of the standard closing CTA: the initiation task is open — **start a fresh session and tell it what's on your mind; its first question back is what you're building, and it will keep the notes and file the reasons.**
Declining the Definition, or abandoning the task later, is a decision, not drift: a Repair over the install must not re-open it.

## Upgrade

Reconcile the current payload (`<payload>`) against the installed copy — every seam-owned file already in `<target>`.
This is one procedure, not a choice between modes: the same semantic pass runs every time, and a recovered **base** — the payload state as of the target's last install or upgrade — only upgrades that pass's attribution from inferred to observed.
Where a base is recovered, the pass tells **mine** (the target's local edit) apart from **theirs** (the payload's own movement) with certainty; where it cannot, every installed-vs-current diff is contested by default and goes straight to the fork rubric below.
Either way the goal is the same: apply what the methodology changed, preserve what the project owns, and never silently pick one when both touch the same place.

A seam entirely absent from the installed copy needs no reconciling — apply the current payload fresh, exactly as Repair would.
Everything below governs seams that already exist, reading the anchors and detect signatures Phase 3 defines.
It supersedes Phase 3's per-seam `reconcile` / `stop-and-ask` guidance for Upgrade specifically — Onboard and Repair still follow that guidance as written.

### Preconditions

Beyond Phase 0's preflight (git repository, clean worktree, full-history clone, complete payload):

- **Between tasks only.** `ai-context/operational/task-brief.md` and `ai-context/operational/task-progress.md` must be at their placeholders, the same discipline Definition and Finalization already hold to.
  An upgrade is unrelated to any in-flight task: it must not land inside the task's changeset, and its own rewrites must not collide with active task state.
- **Mainline checkout.** Run from the repository's mainline branch.
- **One reviewable commit**, per the Ground rules above.
- **Provenance updated last.** Seam 6 is the changeset's final write, made only once every other seam has landed — it records that the upgrade completed, not that it was attempted.
  If a late correction lands after the provenance write but before the commit, re-verify that the provenance content still holds rather than ritually rewriting it — the rule protects what provenance records, not write order for its own sake.

### Ownership taxonomy

Every seam-owned file falls into exactly one class, which sets the upgrade unit and default disposition:

- **Class A — methodology-owned, expected pristine.** `ai-context/task-lifecycle.md`, `ai-context/operational/finalization.md`, `ai-context/operational/knowledge-seeding.md`, `ai-context/operational/ingestion.md`, `ai-context/frontmatter.md`, `ai-context/operational/baseline-charter.md`, the three skills, and the templates.
  Upgrade unit is the whole file: a local edit here is drift to reconcile against the current payload, not content to auto-preserve.
  Reconcile is a judgment, not an erasure: a material local edit at a spot the payload did not materially touch survives, rewoven into the upgraded file and named in the report as standing local drift — re-attributed as mine at every future upgrade; only a contested spot goes to the fork rubric.
- **Class B — mixed seam files.** The router (methodology sections upgrade; Project Identity, Hard Boundaries, Sanctioned Operations, and Stack & Structure preserved verbatim), `ai-context/operational/validation-commands.md` (structure upgrades; the project's moment command-lists preserved), and the tier READMEs (doctrine sections upgrade; within a `Files` or index section, an entry naming a payload-shipped file upgrades and every other entry is project-owned, preserved verbatim).
  Upgrade unit is the named section, not the file.
- **Class C — project-owned, never materially touched.** `ai-context/operational/baseline.md`, the task files (`ai-context/operational/task-brief.md`, `ai-context/operational/task-progress.md`, `ai-context/operational/task-knowledge-promotion.md`, and `ai-context/operational/payload/`), `ai-context/operational/candidates.md`, `ai-context/archive/` and `ai-context/situational/` (their `README.md`s excepted — tier READMEs are Class B), and each `ai-context/general/` starting point once the project has filled it — upstream improvements to a filled starting point are FYI-only in the report, never applied.
  A starting point still at its shipped generic — unfilled, its `[bracket]` prompts intact — is instead methodology-owned like Class A: refresh it to the current generic so an install that never filled it still receives doctrine improvements, and the first project edit flips it to project-owned Class C.
  The same rule covers every other Class C file: one still at its shipped placeholder — a task file between tasks, or a `ai-context/operational/baseline.md`, `ai-context/operational/candidates.md`, or section index that still holds only shipped text — is pure methodology text and refreshes like Class A; any project content keeps it Class C (onboarding itself writes project content into the baseline and candidates, so for them this is the rare repair-shaped case, not the normal one).
- **Class D — install-time adaptations.** Re-applied fresh to the upgraded copy, never diffed or preserved as inherited text: the Claude Code adapter seams (Seam 3a skills, Seam 3b commands, Seam 3c subagent) and the assistant-wiring seam (Seam 5).
  For the command and subagent adapters, "fresh" carries each seam's own edit guard: an adapter the user has edited flips to project-owned and goes to stop-and-ask rather than being overwritten.

A Class B file can also gain a brand-new `<!-- FILL IN -->` section since the target's last install or upgrade — the router template might add something like Sanctioned Operations that an older install never had.
Route it through Phase 2's Interview discipline: ask, offer directions from whatever evidence exists, and never invent or silently leave it blank without the user's explicit say-so.
An upgrade-time FILL IN differs from an install-time one only in when it's asked.

Seam 4's gitignore line is fixed text, applied if absent — nothing to reconcile.
Seam 6 (Methodology Provenance) is not part of Class B's preserved set above: it is rewritten fresh every upgrade (see Report and commit) and is never diffed.

### Base recovery

Recover the base opportunistically, in order, and cross-check when both succeed:

1. **The recorded commit, from any full clone.** The router's Methodology Provenance section (Seam 6) names the commit or release the target is running.
   A full Cairn clone is a version archive of every payload state: `git show <recorded-commit>:<path>` reconstructs a seam-owned file's exact base content without checking that commit out.
2. **The target's own history.** The commit that last touched the Methodology Provenance section is the onboarding or last-upgrade commit — Seam 6 updates it on every install and upgrade, so it is findable by content, not by a commit-message convention.
   The state of every seam-owned file at that commit is the base; the diff from there to `HEAD` is the local edits since (attribute to mine); the diff from that content to the current payload is upstream movement (attribute to theirs).

If only one recovers, use it — cross-checking is a bonus when both are available, not a requirement.
When both recover and disagree, treat the disagreement itself as a stop-and-ask — don't silently pick one.
When both fail — no reachable history for the recorded commit, and no provenance-touching commit in the target's own history, as with a pre-provenance install or squashed history — fall back to asking about every installed-vs-current diff individually.
This is a footnote for archaeological cases, not a mode of its own: most installs carry both.

### Reconciling

With a base in hand, split each file or named section three ways: unchanged on both sides is a no-op; changed on one side only applies cleanly — theirs alone moves forward, mine alone survives untouched — and needs no judgment.
What changed on **both** sides is contested, and gets the semantic pass below, governed by a fork rubric:

- **Compatible drift proceeds.** Additive rules, extended sections, and rewording that carries the same meaning: apply the current payload's version and note the local phrasing it replaced.
- **Fork signals stop.** A local edit that contradicts an upstream rule, a renamed or restructured core concept, a removed subsystem, or a wholesale Class A rewrite: stop and produce a recommendation — either a cherry-pick list (which upstream deltas are safe to take as-is, and exactly what conflicts in the rest) or, when the fork is too entangled to cherry-pick, a recommendation to deliberately re-align.
  Never apply a partial upgrade: if anything trips a fork signal, hold the whole changeset for the user's decision before applying or committing any of it, clean seams included.

**Materiality** filters every diff before it's judged, in the three-way split and the fork rubric alike: apply behavior-changing deltas, and treat wording or formatting that carries the same meaning as unchanged, listing what was filtered in the report only and nowhere else — it is re-derivable from the current payload and would simply be re-offered at the next upgrade, so storing it would only store what is already derivable.
The filter reads both sides: a local rewording that carries the base's meaning dissolves into the current payload's phrasing the same way, listed in the report like any other filtered delta.
Inside a Class A diff, a normative keyword (`MUST`, never, required), a gate name, or a phase name is always material, however small the surrounding rewording looks.

When the current payload retires a piece entirely, remove it and heal every reference to it — no hole, and no "no longer used" residue standing in for it.
This is the always-current scrub (`ai-context/task-lifecycle.md`, Always-Current) applied to a retired methodology piece.

### Extensions

If an installed extension's seam signatures are present, re-walk that extension's own seam list from its `README.md` under the same classification: its skills and docs are Class A, text it has woven into core files upgrades with whatever class that host file already carries, and its own Class D adaptations are re-applied fresh rather than carried forward.

An upgrade verifies its **own** integrity — every seam still detects, the startup paths the router names resolve, the changeset's own diff is clean — but it does not run or resolve the project's validation: it changes no code and does not touch the bindings (`ai-context/operational/validation-commands.md` upgrades its structure, the project's command-lists preserved), so the project's test health is neither its concern nor its signal.

### Report and commit

State the report as **bullets, never run-on prose** — one bullet per item, nesting sub-items rather than a comma-run:

- which base-recovery method succeeded, or that it fell back to per-hunk and why;
- the disposition of every seam — no-op, applied, preserved as project-owned, preserved as standing local drift, or Class D re-applied;
- every contested item and its fork-rubric verdict, including anything stopped for the user's decision;
- the deltas materiality skipped;
- that Seam 6 was the changeset's last write — or, if a late correction followed it, what the correction was and that the provenance content was re-verified against it.

Then stage and, on the user's approval, commit as one commit — same as Onboard and Repair.

Close on the outcome, not a caveat. The final line states the upgrade is complete and the methodology updated in place — the user just resumes; an upgrade kicks off nothing and asks nothing further (unlike a first install's handoff). Put any caveat — a seam held for the user's decision, a contested fork, an optional later prompt such as installing the rationale doc — above that line, never last. What changed is the upgrade commit's diff; name the commit so anyone who wants the specifics can read it.
