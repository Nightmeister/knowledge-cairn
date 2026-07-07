# Onboarding

The procedure an AI agent follows to **install, repair, upgrade, or uninstall** Knowledge Cairn in a target repository.
It is written for the agent: if a prompt pointed you here, you are the installer.
The user answers questions; you do the mechanics.

Run it from the **target project's root**, never from the Cairn clone.
Throughout: `<source>` is the clone's `system/` directory; `<target>` is the repository being onboarded.
Resolve every payload path against `<source>`, not the clone root — the root carries its own `AGENTS.md` and `CLAUDE.md` to guide anyone reading the clone directly, which a root-relative check would otherwise false-match.
If you find yourself inside the Cairn framework repository itself, stop — onboarding runs in the project, with this file referenced by path.

## Reading Map

This file is not read start to finish.
Read Ground Rules, Modes, and Preflight first — stopping before the Greenfield Express Lane — then let Preflight resolve the mode and read only the sections that mode names, in heading-bounded reads:
- **Onboard or Repair** — Phases 2–5: Survey, Interview, Apply with its seam definitions, Finish.
- **Onboard, greenfield fork recorded** — the Greenfield Express Lane, with the individual seam definitions it names; after the install commit, the Greenfield Foundation Task.
- **Upgrade** — the Upgrade section, which reads the targets and detect signatures Apply defines; the standard phases do not run.
- **Uninstall** — the Uninstall section, with the seam definitions it names; the standard phases do not run.

Do not issue a read that crosses into Greenfield, Upgrade, or Uninstall unless Preflight selected that branch.

## Ground Rules

- **Survey before writing.** Survey is strictly read-only.
- **Propose, then apply.** Every write is proposed first — batched, with drafted defaults derived from the survey — and applied on the user's confirmation.
  Where this file relocates the gate — the Finish document sweep, the greenfield install — the writes are still reviewed before they are final: at the commit approval, never silently.
- **Never assume pristine; never overwrite silently.** Read the actual state at every seam and classify it before touching it.
  Existing AI-instruction content is **evidence of prior decisions**: it is routed to its Cairn home on an approved mapping, never deleted or silently rewritten.
- **Stop and ask** on anything you cannot classify — a same-named file with unrelated content, contradictory instructions, structural surprises.
  Ask specific questions, not open-ended ones.
- **One reviewable changeset.** Onboarding ends with a report and, on the user's approval, a single commit.
  Commit nothing without that approval.
- **Version-stamped commit message.** In every suggested commit message, `<version-stamp>` is `<release-tag>` when the affected Cairn commit is exactly tagged.
  When it is not exactly tagged, `<version-stamp>` is `<release-tag> (source commit <short-SHA>)`.
- **The repository is the only thing you change.** Onboarding's write mandate ends at `<target>`'s worktree: everything else on the machine — installed packages, language runtimes and version managers, aliases, shell or git configuration, containers, anything in the home directory — is read-only, however small the fix and however in-the-way the breakage.
  This is not politeness but the safety model itself: the one-reviewable-changeset guarantee means everything onboarding did is visible in the diff and undone by one revert, and a machine mutation is invisible in that diff and survives that revert.
  A missing or broken tool is a **finding**: record it, seed a candidate, and leave the fix to the user or a later task.
  The only exceptions are the operations this file itself names (`git init` in the target) and the clone the invoking prompt itself requests.
- **The interview is short.** Ask only what you cannot derive.
  Anything deferrable becomes a seeded candidate, not a question.
- **Speak the user's language.** In chat, say what a question or outcome means for the user and their project; do not narrate seam numbers, phase names, or internal file roles at them — that vocabulary is this file's bookkeeping, and the user has typically never read this file.
  Use it only when the user asks for the mechanics.
  And you are never "blocked on the user": waiting for an answer or an approval is the user doing their part, not an impediment to yours — ask as a host handing over a decision, never as a queue reporting a stall.

## Modes

Onboard and Repair are the same seam walk with different expectations; Upgrade and Uninstall build on the same Preflight and then run procedures of their own:
- **Onboard** — first install into a repository.
- **Repair** — re-run over a partial, drifted, or unwired install.
  The walk is idempotent: seams already present are skipped, absent ones applied, diverged ones taken to their seam's reconcile or stop-and-ask, and an at-install fill the original install never completed is finished from its own source (the Knowledge Seam's reconcile).
  It restores the version the install records, never the clone's current payload, however far the clone has moved since: Repair fixes the install, Upgrade changes its version.
  Landing newer bytes here would be a half-upgrade whose provenance line describes neither half — so Apply resolves every seam's source at the recorded commit.
  Run Repair between tasks by default.
  If a broken install makes Repair necessary while a task is active, stop and ask: finalize or abandon the task first, or amend the active brief to include the Repair; a separate commit does not isolate it, because every commit after the task's Base Commit remains in its Review and Finalization delta.
- **Upgrade** — reconcile the current payload against an installed copy.
  Full design below, under **Upgrade**.
- **Uninstall** — remove Cairn from the repository, on one fork the user decides: does the knowledge stay?
  Full design below, under **Uninstall**.

The empty repository is Onboard with every branch pre-resolved to absent → apply: Preflight forks it to the **Greenfield Express Lane** below, whose post-commit foundation-task detail sits after the phases under **Greenfield Foundation Task**.

## Phase 1 — Preflight

1. **Detect the install shape.**
   Two facts decide it and the tree carries both: treat the invoking prompt as a hint and the tree as the trigger — when they disagree, say so and ask.
   **Is Cairn already installed?** The Router Seam's detect answers it, never the tree's own presence: Cairn is installed when it is wired, the router is the wiring, and an `ai-context/` nothing points at is inert files.
   A yes makes this a **Repair** even when the prompt said onboard: onboarding an already-onboarded repository means repairing the install, and re-running an onboard prompt over it is one possible way a repair is asked for.
   A prompt that named Upgrade or Uninstall is the exception — each is its own mode, named by the prompt because no tree state asks for one, and the branch below routes them.
   **A no takes one more read.** It leaves two states, and they take different modes: an install whose wiring is gone — Uninstall's keep branch leaves exactly this — or a payload copied in and never filled.
   Where the project has them, the at-install fills tell them apart: the *What This Is* of `ai-context/general/charter.md`, the rails and grants of `ai-context/general/safety.md`, and the derivation in `ai-context/general/stack.md`.
   Those carrying this project's own answers mean the interview ran here once and its answers are on disk: this is a **Repair**, unwired as the detect found it.
   An Onboard here would re-ask what those files already answer, and fill over content that is no placeholder.
   Those still at their shipped prompts and examples mean nothing has run here, and this is an ordinary **Onboard** — only the at-install spans decide this read; a General section outside them is omitted until the project states it and never decides the mode.
   A tree with no at-install fill to read — a greenfield install instantiates none, deliberately — is decided by the provenance line in `ai-context/knowledge-cairn.md` instead: a filled line means an install ran here, a **Repair**; the shipped placeholder means a payload copied in and never run, an ordinary **Onboard**.
   **Is this greenfield?** No manifests and no source tree — a fresh `git init`, or only scaffolding such as a README stub, `LICENSE`, or `.gitignore` — and no `ai-context/` at all: the absence of manifests, source, and `ai-context/` is the test, not a closed list of allowed files.
   Bare directory presence is the test here, not the Knowledge Seam's detect: the lane bulk-copies over the target on the premise that every seam is absent, so anything already sitting at those paths — a half-copied install, an unrelated tree — diverts to the standard phase order, which reads what is there before it writes.
   The invoking prompt may also announce this one ("create a new project using Cairn").
   If the greenfield trigger holds, this install takes the **Greenfield Express Lane**: finish the preflight below, then follow that section as the whole install procedure, consulting an individual seam's definition wherever the lane names one.
   A pre-existing AI-instruction file (`CLAUDE.md`, `AGENTS.md`, `.cursorrules`, or kin) does not divert it — the express lane preserves that file in place — and whatever the tree holds still feeds the Finish document sweep either way.
   If the trigger does not hold, this is an ordinary install or a Repair: continue through the preflight into Survey.
2. Confirm `<target>` is a git repository.
   If not and the target is empty, run `git init` directly — the command approval is gate enough for a choice this small, and a user who wants to set the repository up themselves will say so.
   If not and the target has content, offer `git init` and wait for the decision.
3. Require a clean worktree (`git status --short`).
   Onboarding must land as one reviewable changeset; ask the user to resolve dirty state first.
4. Confirm the payload sits in a **clean git clone** (an archive extract is rejected; a shallow clone proceeds with a caveat) — its recorded commit is the base every future upgrade attributes against.
   On an **Uninstall** (step 1), skip this step entirely: neither the clone's depth nor its cleanliness blocks the mode — where its history reads fail, the manifest rule (Uninstall, below) falls back to ownership proof from the target's history, an ask, or leaving the entry standing, never to deleting on an unproven name.
   Check both:
   - **History present** — `git -C <source>/.. rev-parse --is-shallow-repository` must succeed; `false` is a full clone, `true` a shallow one (proceed with the caveat below).
     If it fails outright (a ZIP or tarball download — no `.git`), stop: the Provenance Seam would have no commit to record, and upgrades read the clone's history to recover installed base state — a git clone, not an archive extract, is a requirement, not a preference.
     Ask the user to clone the repository instead and re-point at the clone; offer to run the clone yourself.
     If it prints `true` (a shallow clone), its truncated history may not reach the commit an installed provenance note records; an existing clone, shallow or full, may also trail upstream.
     Install from the clone as it stands — no pull, no re-clone — and carry any such caveat in the report.
   - **Worktree clean** — `git -C <source>/.. status --short` must print nothing: a locally modified clone installs bytes its recorded commit does not describe — a false base for every future upgrade's ours-versus-theirs attribution.
     On a dirty clone, stop and ask the user to reset or re-clone; proceed from it only on their explicit say-so, carrying the caveat in the report and into the provenance note (the Provenance Seam).

   On a **Repair**, settle the pin here rather than at the first copy: read the installed provenance line, then check that its commit is present in this clone (`git -C <source>/.. cat-file -e <recorded-commit>`) and that the note does not mark it "from a locally modified clone" (the Provenance Seam).
   Where `ai-context/knowledge-cairn.md` is missing rather than its line unrecorded, read the line from the target's own history (Apply) — the walk recovers that file anyway, and a deletion must not cost the pin.
   Record which branch holds: both pass and Apply pins every source to that commit; either fails and Apply's fallback governs.
   A shallow clone is the common cause of an unresolvable commit but not the only one — a pre-provenance install records none, and a full clone that trails the one the install ran from does not hold it either.
5. Confirm the payload is complete: `git -C <source> ls-files` must carry `AGENTS.md`, `CLAUDE.md`, and entries under `ai-context/` and `.agents/skills/` (the skill directories); confirm the Claude Code adapters too, at the sibling `<source>/../adapters/claude/` (the command and subagent adapters).
6. Read `<source>/ai-context/methodology/authoring.md`: onboarding authors Cairn-owned prose — rails, identity, routed content, reconciled text — and its duties bind every such write.
   On an **Uninstall** (step 1), skip this step: the mode never authors.
7. Note which assistant tool is in use (for the Wiring Seam) — from the environment, or ask alongside the interview.

With preflight done, take the branch — step 1 has recorded the mode and the greenfield fork: the invoking prompt names Upgrade and Uninstall, and the tree names the rest (Modes, above):
- **Upgrade** → the **Upgrade** section below, and no further phase here: it builds on this preflight, adds its own preconditions, and runs its own reconcile, verification, and report.
  The standard phases do not apply to it — their Interview would re-ask what the install already answered, and their Finish resolves validation bindings an upgrade must not touch.
- **Uninstall** → the **Uninstall** section below, and no further phase here: it removes what the seams installed rather than walking them.
- **Onboard, greenfield trigger recorded** → the **Greenfield Express Lane**.
  A Repair never lands here: the greenfield trigger requires no `ai-context/` at all (step 1), and every state that names a Repair carries one.
- **Onboard or Repair, otherwise** → Survey, and on through the standard phases.

## Greenfield Express Lane

Entered only from Preflight's greenfield fork: the tree is empty, so every seam lands absent → apply, and no project knowledge exists to fill anything with.
This is not a fourth mode — it is the ordinary seam walk with every branch pre-resolved, the interview's questions deferred to the foundation task that opens after the install commit.
The prompt that invoked you ("create a new project using Knowledge Cairn") already accepts the standard payload; the install is deterministic and fully reversible while staged.
Where this section varies an instruction elsewhere in this file — a phase step, a ground rule, the per-seam copy, or the phase order — this section governs.

**Step 1 — disclose before any install work; ask nothing.**
When Preflight confirms the greenfield fork, carry two disclosures, in your own words, before the install work starts — the silent install stretch is exactly when an impatient user wanders off to another chat, so neither can wait for the report:
1. **The payoff.** After the install commit the project's first task opens, and its opening question is what the project is — nothing about this install needs an answer first.
2. **The hold request.** If the user means to think stack and tooling through with an AI, that conversation belongs in the fresh chat after this install — inside the foundation task you capture the decisions and their reasons as they land; a conversation held before the install is lost when the chat ends.

**Step 2 — preserve any pre-existing instruction file.**
An empty tree may still carry an instruction file — most often a `CLAUDE.md` someone dropped in.
It records prior decisions, so it is preserved, never clobbered: exclude it from the bulk copy below and give it its own seam's standard reconcile.
- A wiring file (`CLAUDE.md` and kin) is retained with the `@AGENTS.md` import added, its content untouched (the Wiring Seam); anything in it that the foundation task will settle is reported, not resolved here.
- A rule file other tools still read (`.cursorrules` and kin) stays in place, with a consolidation candidate seeded (Interview's existing-AI-files rule; defined in `ai-context/methodology/ingestion.md`, The Source File).
- An existing `AGENTS.md` with real content is the Router Seam itself, and the router has no room for it: run the Router Seam's routing-table merge — the one place this lane asks the user — which routes that content to its General files, and keep whatever it lands there instead of deleting the file below.

Content you cannot classify stops the lane and asks (Ground Rules).
A file may carry project knowledge — knowledge the lane's premise (above) says is absent.
One carrying enough that skipping Survey and Interview would lose it belongs on the standard phase order, not here.
When the tree carries no such file — the common case — this step is a no-op.

**Step 3 — copy the payload in bulk.**
Every seam is absent, so copy-safety is a filesystem fact for the whole tree (Apply: byte-absence licenses a blind copy) — copy the tracked payload in one or two bulk copies rather than seam by seam, excluding any file the step above preserves:
- `<source>/` (the clone's `system/`) → `<target>/` — the router, `ai-context/`, and `.agents/skills/` (the Router, Knowledge, and Skills Seams).
  With Claude Code, `CLAUDE.md` rides along as the wiring (the Wiring Seam).
  For any other assistant, exclude `CLAUDE.md` from the copy — it is Claude Code's wiring, inert elsewhere; the Wiring Seam is then skipped on its own precondition, and where the assistant does not read `AGENTS.md` natively, carry the unwired caveat in the report (the Wiring Seam);
- when the target uses Claude Code (the Claude Skill Seam's precondition — an existing `.claude/`, or Claude Code running this install), `<source>/../adapters/claude/` → `<target>/.claude/` — the command and subagent adapters (the Claude Command and Claude Subagent Seams) — then create the Claude Skill Seam's symlinks (`.claude/skills/<name>` → `../../.agents/skills/<name>`); when it does not, skip the Claude seams entirely.

Copy each source's tracked files only — `git -C <source> ls-files` for the `<source>/` copy, `git -C <source>/.. ls-files adapters/claude/` for the adapter copy — never incidental local files (Apply).
Execute the copies with the shell's file copy, never a retype (Apply).
Fall back to a per-seam copy only for a path the host blocks — a reserved dot-directory such as `.agents/` mounted read-only (Apply): request that one seam's copy and let it complete.
This supersedes Apply's per-seam copy for the empty target; the per-seam rule still governs brownfield.
Then apply the two non-copy seams: append the Gitignore Seam's line, and fill the Provenance Seam's line (below).

**Step 4 — leave General empty, deliberately.**
The tree is empty, so the install has nothing to put in any at-install subject — and the Knowledge Seam's own rule governs: do not create a file for a subject the install has nothing to put in.
So `ai-context/general/` gets no files: the Knowledge Seam's at-install instantiations are simply skipped — this section governs that variation (above) — and `ai-context/general/` and `ai-context/general/index.md` stand exactly as the bulk copy landed them, the index in its shipped no-files form; each skipped subject's greenfield trigger sits in its catalog row.

Nothing is lost by their absence and nothing needs to say so: an absent General file is simply not in `ai-context/general/index.md`, so nothing loads, which is a steady state (defined in `ai-context/methodology/general-knowledge.md`); the catalog states each subject's trigger; and the foundation task creates each file as the conversation produces its content.
An identity or a rail written as a pending line would be an always-loaded file saying nothing — context spent to report that nobody has spoken yet.

**Step 5 — fill the one seam that has a fill.**
**Provenance** (`ai-context/knowledge-cairn.md`, the Provenance Seam): the clone's current commit SHA, the release tag if any, the install date, and the origin URL, exactly as the Provenance Seam specifies.
A General file a preserved instruction file populated (above) keeps that routed content and its `ai-context/general/index.md` row — project content, not a skipped instantiation.

**Step 6 — run the collapsed Finish checks.**
- **Validation stays unbound, deliberately.** There is nothing to bind or resolve, so the moments and primitives get no entries; do not record not-applicable — the moments become applicable as soon as code exists, and a recorded not-applicable would let later code-touching work finalize unvalidated.
  Report the moments as deliberately unbound and left so by the foundation task's fixed brief — a pass, not a failure — and seed no confirm-the-binding candidate.
- **Confirm the startup set resolves and detect every seam** (Finish steps 2-3):
  - every file the installed router names exists and every relative path resolves;
  - every applicable seam detects;
  - the Claude adapter seams (the Claude Skill, Claude Command, and Claude Subagent Seams) are correctly skipped, not failed, when the target does not use Claude Code.
- **General holds no files.** Confirm `ai-context/general/` carries no knowledge file — the at-install instantiations were skipped, and no subject the project has not stated has a file — and that `ai-context/general/index.md` agrees, carrying no row that claims one.
  There is no placeholder to check for, because nothing was instantiated to fill: that is the lane working, not an unfinished install.
- **Sweep whatever docs exist.** Run the Finish document sweep over whatever the tree holds (a README stub, a design doc); an empty sweep is one report line, not a skipped step.
- **Seed `fill-project-knowledge`** verbatim (Finish step 5 gives the candidate body); seed no scaffold or foundation candidate — the foundation task carries the decision work, and what its conversation names or defers becomes candidates at its own Finalization.

**Step 7 — report, then commit on approval.**
Before composing the report, stage the bulk-copied and filled changes as the single reviewable changeset and run the diff-hygiene check (`git diff --cached --check`), so the report's staged-state line holds.
Compose the report in the skeleton below, in the user's language throughout — no seam, phase, or fill vocabulary.
Every `<angle-bracket>` slot carries what actually happened or returned — the SHA from `rev-parse`, the file count from the copy, each check's own result — and a check that did not run is reported as not run; a bracketed line whose condition does not hold is omitted.
The closing question keeps two beats, neither optional: approval to commit, and that on approval the greenfield foundation task opens next — the user never approves the commit without knowing a task opens.

```md
Knowledge Cairn is installed and staged — nothing is committed yet:
- **What landed:** the methodology and its working files — <N> files, copied from the Cairn clone at commit `<SHA>`.
- <The Claude Code adapters (commands, subagents, skill links), or that they were skipped because the target does not use Claude Code — whichever holds.>
- **No project decisions were made:** `ai-context/general/` is empty on purpose — what this project is, its boundaries, and its stack are settled in the project's first task, which opens right after this commit.
- **Validation is deliberately unbound:** no code exists to run checks against; the first task that creates code binds them.
- **Checks:** <each check that ran and what it returned, one line each — the startup files resolving and the staged diff hygiene among them>.
- <**Kept as found:** <each pre-existing file preserved, and how it was folded in> — only when the tree carried one.>
- <**Caveats:** <each thing the install could not close, with what it leaves the user to do> — omit when none.>
- **Parked for later:** the optional project-knowledge interview waits in the candidate list — nothing owed, nothing will nag.
- **Staged, not committed:** one changeset; suggested message `Onboarded Knowledge Cairn <version-stamp>`. A future upgrade can run from any fresh Cairn clone.

May I commit? On your approval, the project's first task opens — its first question is what you want to build.
```

After the commit lands, follow the post-commit **Greenfield Foundation Task** below.

## Phase 2 — Survey (Read-Only)

Before the first survey read, say in your own words what happens next: a read-only survey, then a short interview with drafted defaults where anything needs asking, then every change staged for review and committed only on your approval.
The survey is the install's silent stretch, and a user left watching file reads wanders off before the interview arrives.

Derive everything derivable before asking anything:
- **Stack** — manifests (`package.json`, `pyproject.toml`, `go.mod`, `Cargo.toml`, …), languages, test layout, important directories.
- **Validation options** — existing script entries or tool configs that could bind to a validation moment: normalizers (formatters, lint-fix) and verifiers (compilers, typecheckers, test runners).
- **Existing AI assets** — `AGENTS.md`, `CLAUDE.md`, `.claude/`, `.cursorrules`, `.cursor/rules/`, `.github/copilot-instructions.md`, `.windsurfrules`, an existing `.agents/` or `ai-context/`, and anything similar.
- **Remotes** — `git remote -v`, noting whether a remote is shared with others (a team repository, a fork of an upstream project) rather than absent or personal.
  A shared remote is read twice later: the interview nominates "the agent never pushes" from it as a Hard Boundary, and the commit-approval question then offers committing the install to a branch instead of the mainline, so it can pass through the project's normal review flow.
- **Knowledge sources** — such as `README`, `CONTRIBUTING`, `SECURITY`, `docs/`, ADRs.
  These feed the Finish document sweep, not a bulk import.
  Note a preliminary impression of which look most worth keeping — the sweep leads with those, and leaves whatever it cannot reach in one pass behind a pointer.
  Read the README and the documentation's own landing page (an `index`, `overview`, or `about`) as part of this survey, not only at the sweep — the identity draft is made at the interview, before the sweep runs, and draws on them.
- **Collisions** — anything the seam list below wants to own that already exists.

## Phase 3 — Interview (Batched, Propose-Confirm)

One batched round (two when existing AI files need routing).
Every question ships with a drafted answer; the user mostly confirms or amends.
Mark the drafted answer as each question's **default**, and close the batch by stating the semantics: a bare confirmation ("yes", "looks good") records exactly the marked defaults, and any reply resolves every question it does not amend the same way.
The interview is complete when every question is resolved — answered, amended, or fallen to its marked default.
Two questions escape that: one the batch sent without its marked default (a malformed batch — every question ships one), and one the reply engages but does not settle.
Either is re-asked alone, as a targeted follow-up, never resolved from the blanket.
An explicit deferral is an answer, not an unresolved question: the deferred decision becomes a seeded candidate (Ground Rules), and nothing is written for it — a safety section it leaves unconfirmed is omitted, never marked `Confirmed empty.` (the Knowledge Seam).

On a Repair, ask what an absent or diverged seam needs a decision for, and what an unmet interview-sourced fill needs to complete.
A present seam is skipped rather than refilled (Apply), so re-asking a span that already carries an answer collects answers nothing will write.
But `charter.md`'s *What This Is* or a `safety.md` section still at its shipped bracket prompt is unresolved template residue, so collect only what its source can actually answer (the Knowledge Seam's reconcile).
A span carrying content, or one marked `Confirmed empty.` on the user's say-so, is already answered; resolve a still-bracketed at-install span from its source, and omit an unreached section rather than interviewing merely to retain it.
A Repair that found every seam present and every at-install fill answered asks nothing.
On the greenfield shape — no at-install fill anywhere, none ever instantiated (Preflight step 1) — absence is deliberate, and there is no unmet fill to interview for.

1. **Project identity** (the `charter.md` subject) — before drafting, read any documentation landing page the survey did not reach (Phase 2).
   Then draft one or two paragraphs from the README and from the landing page where one exists; do not omit either existing source.
   The user accepts or edits.
   Where the README or a documentation landing page states an explicit is-not or not-limited-to — "not a hosted service", "designed for GTD but not limited to it" — include it in the draft; ask for none cold.
   Put the acceptance itself in the batch as an explicit question ("is this right?") — silence over a shipped draft is not acceptance.
2. **Hard boundaries and sanctioned operations** (the `safety.md` subject) — you may *nominate* hard boundaries from evidence (deploy scripts, production configs, external data stores), but the decisions are human-authored: for each nomination, offer the directions — a hard **never**, a **sanctioned operation** (allowed with stated conditions, e.g. "deploy on explicit request once `verify` is green" — common on solo and hobby projects), or unrestricted.
   Mark one direction as the nomination's default, and carry its why in the ask itself — confirming the nomination then confirms the direction and the recorded why together.
   Present nominations as questions, never as written rails or grants.
   Before the first nomination, state the enforcement caveat in the ask itself — the safety file's own header line: obeyed by the reading agent, not mechanically enforced — never deferred to the report after the user has confirmed.
   Each nomination is its own question, carrying its three directions and its marked default; a batch that collapses the nominations into one acceptance, or reaches the user without the caveat, is malformed — complete it before presenting it.
   State each nomination at its evidence grade: name what you actually observed — a gem in the manifest, a config key, a deploy script — and mark what you have not verified, never inflating a latent dependency into a live integration ("`stripe` is in the Gemfile" is not "the app takes payments").
   The same grade binds the nomination's why: where the why depends on a state you have not observed — a database holding real data, an integration being live, a credential able to publish — ask whether it holds, or record only the observed risk; a blanket confirmation never promotes the unobserved state into the recorded rationale.
   Before writing any *confirmed* boundary as a rail, verify its subject exists in the code; if it proves to be only a dormant dependency with no usage, say so and let the user reconfirm rather than writing a rail around code that isn't there.
3. **Validation bindings** — from the survey, propose the command list for each validation moment (`normalize`, `verify`) plus the verify-family primitives (`focused-test`, `static-check`); ask only where nothing was found (bind later, or record an explicit not-applicable).
   Where a moment would hold several commands, offer composing a single runner target (a make / just / npm script) as an ordinary reviewable change, bound as one entry.
   The profiles in `<source>/../validation-profiles/` show worked bindings for several stacks: before proposing bindings, read the one matching the detected language and runner, and load none where nothing matches.
   Offer only commands whose tooling the tree actually carries — the runner in the dependency list, the script or config present — never a task whose tool is absent: a dormant rake task offered as an option binds a command that cannot run (step 2's evidence grade, applied to the options).
   A semantic autocorrector proposed for `normalize` (`eslint --fix`, `rubocop -A`) carries the owner's trade into the ask: at finalize entry it rewrites the project-code delta without invalidating a prior Review pass — when that pass already stands, the post-rewrite `verify` rerun is its only gate.
   Say so when proposing it, so the binding is confirmed knowing the trade (defined in `ai-context/methodology/validation-policy.md`, at its `normalize` moment).
   If the project has a formatter that would reach the Cairn-owned tree (a Markdown or multi-format formatter like Prettier run over a repo-wide path, not a language-scoped one like `gofmt`), whether or not it binds to `normalize`, exclude that tree so the formatter never rewrites Cairn's sentence-per-line docs (the bound-formatter form is defined in `ai-context/methodology/validation-policy.md`, at its `normalize` moment; catching an unbound formatter is the install's own duty).
   The tree is `ai-context/`, `AGENTS.md`, `CLAUDE.md`, `.agents/`, and Cairn's own paths under `.claude/`: the `.claude/commands/cairn/` namespace, the `cairn-` prefixed agents, and any skill mirror copied where symlinks were unavailable (the Claude Skill Seam).
   A user's own `.claude/` entries are theirs, and stay in scope for their formatter.
   If the tool has an ignore mechanism you know or can cheaply confirm (a `.prettierignore` and kin), provide it as part of the install — a reviewable change adding those paths — so the exclusion holds by construction.
   If no such mechanism is known or detected, do not leave it silent: carry it as an important caveat in the install report, since the formatter will rewrite the Cairn tree until the user scopes it.
   The same holds for a `verify` binding that writes worktree artifacts (a build tree, a tool cache — the profiles note the common ones): confirm those paths are ignored, adding the `.gitignore` lines as part of the install when they are not — keeping that output ignored is part of the binding (defined in `ai-context/methodology/validation-policy.md`, the `verify` moment).
4. **Routing table** (only when existing AI files exist) — present a table mapping every piece of existing AI-instruction content to its Cairn home:

   | Existing content | Routes to |
   |---|---|
   | project description | `ai-context/general/charter.md`, its *What This Is* |
   | prohibitions on what the agent may touch — systems, data stores, or environments to leave alone; destructive or outward-facing actions to refuse | `ai-context/general/safety.md`, its *Hard Boundaries* |
   | explicit permission to perform such an operation — "it's fine to deploy/delete/publish X" | `ai-context/general/safety.md`, its *Sanctioned Operations* |
   | build/test commands | the validation bindings |
   | setup and prerequisites — how to get an environment working before anything can be built or tested | a Situational file named for what it holds, with its `ai-context/situational/index.md` row (defined in `ai-context/methodology/situational-knowledge.md`); the commands a task runs once it is up are the validation bindings above, not this |
   | slice-specific detail — a mapping, an external-system contract, an investigation the file records | a Situational file that earns its place, with frontmatter and its `ai-context/situational/index.md` row (defined in `ai-context/methodology/situational-knowledge.md`) |
   | stack facts — languages, frameworks, datastores, where things live | `ai-context/general/stack.md` — reconcile against what the survey derived, and where the file disagrees with the tree, the tree wins |
   | a rule the file states that no tool enforces — a convention, a pattern to avoid, a term defined project-locally, any always-binding statement | `ai-context/general/conventions.md` — created from its template if the project has none yet — or, matching another subject, that subject's file (defined in `ai-context/methodology/startup/general-catalog.md`, Purpose column, and `ai-context/methodology/general-knowledge.md`) |
   | a rule a tool already enforces — a lint or formatter setting the file restates | stays with the tool, which `ai-context/general/stack.md` names: the evidence order already puts a config above a doc restating it (defined in `ai-context/methodology/startup/evidence-hierarchy.md`), and documentation is for the durable why, not the current what (defined in `ai-context/methodology/startup/knowledge-model.md`). Its stated *why* is a rule no tool enforces, and routes as one above |
   | stale or contradictory claims | an Open Item or seeded candidate — never silently dropped |

Get the user's approval of the table before anything is rewritten.
This table is the document-ingestion procedure (defined in `ai-context/methodology/ingestion.md`) specialized to AI-instruction files at install time — the same gate; the exact wording that lands is reviewed in the staged diff at the commit approval, never merged silently.
Content that becomes durable knowledge lands in a General file, a Situational file, or a validation binding, never the router: an existing `AGENTS.md`'s content is what the project already told its agent, and it keeps working because the file it moves to is loaded in every frame or selected on its Use When.
Two rows file no knowledge: the stale claim, flagged or deferred as an Open Item or candidate, and the tool-enforced rule, left with the tool that owns it.
They dispose of their content in place and route nothing to the router either.
A piece the rows do not classify stops the walk and asks (the Router Seam's stop-and-ask) — an instruction the project has been relying on is never dropped for want of a row.
Rule files that other tools still read (`.cursorrules` and kin) stay in place — flag the duplication as a standing risk and seed a consolidation candidate (defined in `ai-context/methodology/ingestion.md`, The Source File).

## Phase 4 — Apply the Seams

Entry condition: the user's reply to the Interview exists in this conversation and resolved every question (Phase 3) — or, on a Repair, that the Interview had nothing to ask.
If neither holds when writing would begin, the interview was skipped: stop and run it now.

Each seam below carries these fields:

Three are on every seam; the rest are carried where they apply, and their absence is the seam's shape, not a gap.

| Field | Carried | What it holds |
|---|---|---|
| **precondition** | where the seam can be inapplicable | what must hold for the seam to apply at all — failing it is a skip, not a failure, and the report records the skip as the correct outcome |
| **source** | where a file supplies the content | where that content comes from |
| **canonical** | where the seam writes fixed text of its own | the exact text it writes, in place of a source |
| **target** | always | where the seam writes — a path, or a named location inside a file another seam created |
| **apply** | always | what writing it means |
| **detect** | always | an existence probe — has this seam ever been applied here: presence, never currency or completeness; mechanical where the seam's output is fixed, semantic where it is filled or locally adapted |
| **reconcile** | where the seam-owned content at the target can hold a value differing from what the seam would write — an additive seam appending only its own fixed span (present or absent, never differing) carries none | what to do with the seam-owned content already at the target that differs from what the seam would write |
| **stop-and-ask** | where existing content can be unclassifiable | what must halt the walk rather than resolve itself |

Walk the seams in order, and classify each before acting:
- **already present** → skip (idempotence);
- **absent** → apply, creating any missing parent directories — an empty or missing destination is the normal fresh-target state, not drift and not a failure;
- **present but diverged, or an edit target that cannot be located** → follow the seam's own reconcile or stop-and-ask rule (below).

On a Repair, a diverged target that is a same-named collision or the user's own edit — whether the install waived it or the user added it since — is retained and reported rather than sent to its seam's collision ask: the pinned payload cannot improve on it, so asking would only cost the re-run its idempotence (Modes).
Report a collision with the Cairn handle it leaves unavailable, an edit as standing local drift.
A copy seam classifies against its own source rather than on its detect — per file, by bytes (below); an edit seam classifies on its detect, and only Provenance's can answer diverged rather than absent, its reconcile governing there.
Classification applies per **target path**, and inside a directory seam it descends to individual manifest files: a partially-present tree is not one diverged seam but a per-file mix — each absent file copies, each byte-identical file skips, and only a genuinely differing file invokes the seam's reconcile or stop-and-ask rule.
A path's copy-safety is therefore a filesystem fact, never a judgment: byte-absence alone licenses a blind copy, in every mode — with the one carve-out below.
On a Repair or Upgrade over an existing install, that fresh-target premise does not hold for a **project-owned** or **split-owned** file (Upgrade, Ownership Taxonomy) — nor for a wiring file that the target's history shows carried the project's own instructions, even though its seam is installer-owned.
In either case, absence is a loss, not a fresh state, and copying the shipped form over it stamps a placeholder where the project's own content stood — plausible enough to pass seam detection and the fill checks, and false to every session that reads it afterwards.
A split-owned file enters this rule whole, not by its spans: an absent file has no spans left to preserve, and recovering it is what gives Upgrade's reconcile a file to move forward.
Recover it from the target's own history instead (`git log --diff-filter=D -- <path>`, then `git show <deleting-commit>^:<path>`) and stage that version rather than the payload's; stop and ask only where history holds no version to recover.
Copy seams carry payload content only — never incidental local files (`.DS_Store` and kin); the **tracked** files of each seam's own source are its manifest — `git -C <source> ls-files` for a seam sourcing from `<source>/`, and `git -C <source>/.. ls-files adapters/claude/` for the adapter seams, which source from outside it.
A seam sourcing from inside `<target>` takes the manifest of the seam that landed that source: the Claude Skill Seam mirrors whatever the Skills Seam copied, so the Skills Seam's manifest is its own.
Execute copies with the shell's file copy, never by retyping content through an editor: a retyped file silently paraphrases, and every paraphrase later reads as local drift to Upgrade's ours-vs-theirs attribution.
On a **Repair**, every seam's source resolves at the commit Preflight pinned (Preflight step 4), not at the clone's working tree (Modes, above).
Read the payload out of the clone's history instead — `git -C <source>/.. show <recorded-commit>:system/<payload-path>` for a seam sourcing from `<source>/`, `git -C <source>/.. show <recorded-commit>:adapters/claude/<path>` for the adapter seams, and `git -C <source>/.. ls-tree -r --name-only <recorded-commit> system/` for that manifest in place of `ls-files` — redirecting each to its target path, which carries exact bytes and so satisfies the no-retype rule above the same way a file copy does.
These are Upgrade's own history lookups, and the `system/` prefix that addresses the payload in them is load-bearing for the reason stated there (Base Recovery, method 1) — but it addresses the clone, not the target, and `ls-tree` hands it back on every entry: strip it, as `ls-files` from `<source>` already does, or the copy lands at `<target>/system/`.
Byte-identity, divergence, and absence are then all judged against that commit, so the walk classifies the install's own state rather than the distance the clone has travelled since.
Where Preflight found the pin unavailable, copy from the clone as it stands and keep asking about every diverged file, since divergence is no longer attributable.
Carry the caveat in the report and into the provenance note (the Provenance Seam).
A copy the host blocks because it mounts an in-`<target>` path read-only (some harnesses reserve dot-directories like `.agents/`) is an expected escalation, not drift or failure: request approval for that seam's own copy once and let it complete.
Copy each seam directly rather than bundling several into one export pipeline, so a blocked path escalates on its own instead of failing an unrelated seam halfway.
Fill seams are targeted edits applied to the copied file, not a license to regenerate it.
A fill replaces its section's **shipped placeholder prose** — the guidance that prompts the fill, and the example entries that model it — and leaves the rest of the section standing.
The General files interleave the two, unmarked: alongside the prompts they carry standing rules that apply as written — each file's header rules, and the sanctioned-operation rail in `ai-context/general/safety.md`.
Replacing a whole section deletes those, so a fill never does.

### Seam 1 — Router
- **source:** `<source>/AGENTS.md`.
- **target:** `<target>/AGENTS.md`.
- **apply:** copy.
  The router carries no project content, so the seam has nothing to fill — the interview's and survey's answers land in the Knowledge Seam's General files, and the installed router is byte-identical to the payload's.
- **detect:** a `## Required Startup Context` section naming `ai-context/` files.
- **reconcile:** an existing `AGENTS.md` is **merged via the approved routing table** — its content moves to the General files the table names, and Cairn's router stands as shipped.
  Never replace wholesale, and never drop a piece for want of a home: the table routes every piece or the walk stops and asks.
  The merge writes into the Knowledge Seam's targets, so run it with that seam rather than ahead of it.
  A router already byte-identical to the payload is the install's own work, not drift, and Repair skips it.
  On a Repair, a router differing from the pinned source (Apply) by an ours-only local edit is the project's own adaptation of the shipped router, not foreign content to route: leave it standing and name it in the report, as the Knowledge Seam's reconcile does for a framework-owned `ai-context/` file (Upgrade, Ownership Taxonomy), and keep the routing-table merge above for a pre-Cairn or otherwise unrelated `AGENTS.md`.
  Where the source could not be pinned, the difference is not attributable and the merge branch stands.
- **stop-and-ask:** existing content the routing table did not classify.

### Seam 2 — Knowledge
- **source:** `<source>/ai-context/`.
- **target:** `<target>/ai-context/`.
- **apply:** copy the tree as-is — placeholder task files and the shipped indexes — then instantiate the General subjects the catalog marks `at install` from their templates and fill them below; nothing else lands in `ai-context/general/`.
  `ai-context/methodology/startup/general-catalog.md` is the manifest: every subject whose Instantiate When reads `at install` gets its file here — the ordinary instantiation, `ai-context/methodology/templates/general/<subject>.template.md` to `ai-context/general/<subject>.md` with its `ai-context/general/index.md` row (defined in `ai-context/methodology/general-knowledge.md`) — and every other subject waits for the project to state something, instantiating the same way then.
  Do not create a file for a subject the install has nothing to put in — a General file the project has not stated is a form, and removing it is the point of the catalog.
  Instantiate only the sections their sources fill.
  Content the routing table sent to General becomes a General doc with valid frontmatter and a `ai-context/general/index.md` row; content it sent to a Situational file lands as that file, with frontmatter and its `ai-context/situational/index.md` row; every other row lands in a binding or a candidate (Interview step 4).
  Each of the three fills from its own source: `charter.md` and `safety.md` carry the interview's answers, and `stack.md` carries the survey's derivation.

  For `safety.md`, the content is the interview's confirmed rails and grants:
  - write them into the file, each rail with its reason and each grant with its conditions, as the interview collected them — this file is their only home, and it is loaded in every frame;
  - mark a section `Confirmed empty.` only on the user's explicit empty answer, and omit any section the interview did not reach.

  For `charter.md`: write the interview's confirmed identity into its *What This Is* section; omit the other template sections until work states content for them.

  For `stack.md`: write what the survey derived — the languages, frameworks, datastores, and test runner it found; the major capabilities the code exposes at a summary level; the directories that place code and tests; the major pieces it could name.
  This is the one at-install fill with no human answer behind it, and it needs none: the tree already said it, and the file is a cache of what the tree said (defined in `ai-context/methodology/frontmatter.md`, `code`).
  Leave versions out — they churn and the manifests own them — and leave the *why* out entirely: it belongs to the `architecture.md` subject, and the install has no evidence for it.
  Omit a template section the survey cannot feed; a later cache refresh adds it when code supplies content.

  For `ai-context/operational/validation.md`: before writing it, read `ai-context/methodology/validation-policy.md`; then write the interview's confirmed command lists as `normalize` and `verify` entries under its `## Moments` heading and the `focused-test` and `static-check` entries under `## Primitives` in the Binding Format it defines — this is where the interview's validation answers land, and nothing else writes them.
  A moment or primitive the interview left unbound gets no entry: absence is what marks it unbound, and Finish step 1 resolves only what is bound.
- **detect:** `ai-context/knowledge-cairn.md` bearing the Knowledge Cairn's provenance.
- **reconcile:** a file under `ai-context/` that the install or the project has instantiated or filled — `ai-context/general/safety.md`, the charter, `ai-context/general/stack.md`, `ai-context/operational/validation.md`, `ai-context/operational/candidates.md`, the indexes, the task files — is project-owned: keep it, and never re-copy the shipped or template form over it.
  Those instantiations and fills are why a completed install is not byte-identical to `<source>/ai-context/`, so a difference at one of them is the install's own work, not drift, and Repair skips it rather than asking about it.
  Ownership is by span, not by file, for the at-install fills the walk can leave half-done: an install that instantiated a General file but crashed during the fill may leave project answers beside shipped template brackets.
  A span carrying content — or emptied on the user's say-so, which replaces the bracket rather than keeping it — is project-owned and kept.
  A span still at its shipped bracket prompt is template residue, not project content and not healthy present state.
  On a Repair, resolve it without inventing an answer:
  - where its source supplies content, fill the at-install span;
  - only on the user's explicit empty answer, mark it `Confirmed empty.`;
  - otherwise, omit the section.

  `charter.md`'s *What This Is* comes from the interview, `stack.md`'s sections are re-derived from the survey like any cache refresh, and other charter sections remain omitted until work states them.
  This is Upgrade's own rule for a never-bound fill span (Upgrade, Ownership Taxonomy) applied to a fill the original install never ran, and it reaches only the interview- and survey-sourced fills: an `ai-context/operational/validation.md` moment with no entry is deliberately unbound, not an unmet fill, and stays for the first task that needs it (defined in `ai-context/methodology/validation-policy.md`, Unbound and Not-Applicable).
  A **framework-owned** file under `ai-context/` (Upgrade, Ownership Taxonomy) that differs from the pinned source is the project's own divergence from the shipped methodology, not drift to repair: the pin (Apply) makes the difference provably the project's, so leave it standing and name it in the report rather than asking — reconciling it against the current payload is Upgrade's work, not Repair's.
  Where the source could not be pinned, the difference is not attributable and the walk's diverged branch stands.
- **stop-and-ask:** an existing `ai-context/` with unrelated content.

### Seam 3 — Skills
- **source:** `<source>/.agents/skills/`.
- **target:** `<target>/.agents/skills/`.
- **apply:** create `<target>/.agents/skills/` (parents included) and copy each skill directory the payload ships under `.agents/skills/`.
- **detect:** each payload skill directory is present under `<target>/.agents/skills/<name>/` and its `SKILL.md` is recognizably the Cairn `<name>` skill's — semantic, not mere name-presence: a user-edited copy still is (the reconcile keeps it), an unrelated same-named directory is not, and that collision is the stop-and-ask below, waived at Finish rather than counted a pass.
- **reconcile:** keep user-edited copies.
- **stop-and-ask:** a same-named skill directory with unrelated content is project-owned — do not overwrite it; ask whether to keep or replace it, and report the choice.
  Keeping it leaves that Cairn skill undiscoverable in this project — say so when asking — and is a waiver Finish records (step 3), not an unfinished seam.

### Seam 3a — Claude Skill
- **precondition:** the target uses Claude Code — `<target>/.claude/` exists, **or** Claude Code is the assistant running this install: its identity is directly observable from the session, the same evidence the Wiring Seam acts on, so create `<target>/.claude/` as part of applying and report the seam as ordinarily applied.
  When neither holds, skip the seam entirely: do not create `.claude/`, do not seed a candidate, and do not present the skip as a gap — the report records it as the correct outcome (Finish), nothing more.
- **source:** `<target>/.agents/skills/` — the only seam sourcing from inside `<target>`, since it mirrors what the Skills Seam landed rather than copying from the clone.
- **target:** `<target>/.claude/skills/`.
- **apply:** create `<target>/.claude/skills/` only after the precondition passes, then expose each Cairn skill as a relative symlink from `.claude/skills/<name>` to `../../.agents/skills/<name>`.
  Use symlinks first so `.agents/skills/` remains the canonical methodology copy.
  If symlinks cannot be created, or an observed target constraint would not reliably preserve them (a checkout or packaging step that does not carry symlinks), copy the skill directories as mirrors instead and record a brief note for the install report: "Claude skill adapters were copied because symlinks were unavailable; `.agents/skills/` remains canonical."
- **detect:** each Claude skill adapter exists under `.claude/skills/` as either a symlink to the matching `.agents/skills/<name>` directory or a directory mirror with the matching `.claude/skills/<name>/SKILL.md`.
- **reconcile:** an existing `.claude/skills/<name>` that is already a symlink to the matching Cairn skill is Cairn-owned and may be repaired.
  An existing copied mirror that still matches the corresponding `.agents/skills/<name>` content is Cairn-owned and may be refreshed.
  Existing user-authored `.claude/skills/` entries with other names are out of scope and must be left alone.
- **stop-and-ask:** an existing same-named Claude skill with unrelated content or local edits is project-owned: do not overwrite it, stop and ask whether to keep it or replace it, and report the choice.
  Keeping it leaves that Cairn skill undiscoverable to Claude Code in this project — say so plainly when asking, so the choice is made knowing it.
  Never offer to install the adapter under a different name, however cleanly it would resolve the collision: the payload names its handles in its own prose, and a renamed adapter leaves every one of those pointing at something this project does not have.

### Seam 3b — Claude Command
- **precondition:** the Claude Skill Seam's precondition, verbatim — the target uses Claude Code, shown by an existing `.claude/` or by Claude Code running this install.
  When it fails, skip entirely — do not create `.claude/`, do not seed a candidate, do not present the skip as a gap — exactly as the Claude Skill Seam.
- **source:** `<source>/../adapters/claude/commands/cairn/*.md`.
- **target:** `<target>/.claude/commands/cairn/`.
- **apply:** create `<target>/.claude/commands/cairn/` after the precondition passes, then copy every command adapter the clone ships under `<source>/../adapters/claude/commands/cairn/`.
  They install **namespaced** — invoked as `/cairn:candidates`, `/cairn:define`, and so on — because a subdirectory command cannot collide with a built-in or with the user's own top-level commands.
  Each body is a **thin pointer** that names its canonical owner and defers to it, never a restatement of the procedure — for example `.claude/commands/cairn/finalize.md` points at `ai-context/methodology/finalization.md` and the Finalization chat gate, `.claude/commands/cairn/define.md` and `.claude/commands/cairn/do.md` take `$ARGUMENTS` as a candidate slug resolved against `ai-context/operational/candidates.md`, the inline-skill commands (`.claude/commands/cairn/candidates.md`, `.claude/commands/cairn/advise.md`, `.claude/commands/cairn/audit.md`) invoke their skills directly, and the subagent commands (`.claude/commands/cairn/review.md`, `.claude/commands/cairn/digest.md`) dispatch their matching subagent from the Claude Subagent Seam.
  Do not ship a `/cairn:commit` command — mid-task commits are plain requests by design.
- **detect:** each payload command adapter is present under `<target>/.claude/commands/cairn/`, each a thin pointer to its canonical owner (e.g. `.claude/commands/cairn/finalize.md` points at `ai-context/methodology/finalization.md` rather than inlining the procedure).
- **reconcile:** Cairn owns the whole `.claude/commands/cairn/` namespace, so ownership is unambiguous — a command adapter still matching its shipped payload template is refreshed; anything outside the `cairn/` namespace is out of scope and left alone.
- **stop-and-ask:** a command adapter under `cairn/` the user has edited — ask whether to keep or replace it.
  Keeping it leaves that `/cairn:` command's shipped behavior unavailable in this project — say so plainly when asking, so the choice is made knowing it.

### Seam 3c — Claude Subagent
- **precondition:** the Claude Skill Seam's precondition, verbatim; when it fails, skip entirely, as in the Claude Skill Seam.
- **source:** `<source>/../adapters/claude/agents/*.md`.
- **target:** `<target>/.claude/agents/`.
- **apply:** create `<target>/.claude/agents/` after the precondition passes, then copy every agent adapter the clone ships under `<source>/../adapters/claude/agents/`.
  Each adapter's `name` carries the **`cairn-` prefix** (`cairn-adversarial-reviewer`, `cairn-knowledge-digester`, …) because subagents have no structural namespace — identity is the `name` field alone, and an unprefixed name at project scope would silently override a user's own same-named subagent.
  Each body loads and follows its canonical `.agents/skills/<name>/SKILL.md` verbatim, and its frontmatter excludes the edit tools (`Edit` / `Write` / `NotebookEdit`); `Bash` is granted for `git diff` / `git log` inspection and is constrained by instruction, not mechanism — a user who wants a hard guarantee adds sandbox or permission configuration outside Cairn.
- **detect:** each payload agent adapter is present under `<target>/.claude/agents/` (e.g. `cairn-adversarial-reviewer.md`), excludes the edit tools in `tools`, and defers to its canonical `.agents/skills/<name>/SKILL.md`.
- **reconcile:** unmodified → refresh from the payload; other-named subagents are out of scope.
- **stop-and-ask:** a user-edited adapter is project-owned — ask whether to keep or replace it.
  Keeping it leaves that subagent's shipped behavior unavailable to the command that dispatches it — say so plainly when asking, so the choice is made knowing it.

### Seam 4 — Gitignore
- **canonical:**
  ```text
  # Local, out-of-band Cairn methodology feedback log.
  ai-context/methodology-feedback.log.md
  ```
- **target:** `<target>/.gitignore`.
- **apply:** append (create `.gitignore` if absent).
- **detect:** the path line is present.

### Seam 5 — Wiring
- **precondition:** the assistant is Claude Code — the only tool this seam applies to, since `CLAUDE.md` is the wrapper Cairn ships and Claude Code is the only assistant it wires.
  Every other assistant fails the precondition, so this seam is **skipped, not failed**, exactly as the Claude adapter seams are skipped on a non-Claude target — but the skip has two shapes, and the report tells them apart:
  a tool that reads `AGENTS.md` natively needs no wrapper at all — the Router Seam already is the wiring, and the report records the skip as the correct outcome, nothing more;
  any other tool needs a wrapper Cairn does not ship — install nothing, invent no adapter, and carry it in the report as a caveat: `AGENTS.md` is in place, and wiring that tool to read it is the user's to do.
- **source:** `<source>/CLAUDE.md` — used only on the absent branch of the apply below; a present wiring file is edited, never replaced.
- **target:** `<target>/CLAUDE.md`.
- **apply:** if `<target>/CLAUDE.md` is absent, copy `<source>/CLAUDE.md` to `<target>/CLAUDE.md` — on a Repair or Upgrade, only once the walk's absence recovery (Apply) found no project version in the target's history to restore.
  If it is present, add the `@AGENTS.md` import if missing, preserving the existing content.
- **detect:** the `@AGENTS.md` import in `<target>/CLAUDE.md`; where the precondition does not hold, the seam is skipped and there is nothing to detect.
- **reconcile:** governs the apply's present branch — an existing wiring file with real content is retained by default, even when it duplicates or conflicts with `AGENTS.md`.
  Treat duplication or conflict as a repository problem to report, not as install-time permission to delete or rewrite the user's workflow instructions.
  If the user explicitly approves consolidation, route the approved content to Cairn homes through the existing-AI-files table, then simplify the wiring file as approved.

### Seam 6 — Provenance
- **target:** the provenance line in the installed `ai-context/knowledge-cairn.md` — a location inside a file the Knowledge Seam copied, not a path this seam owns.
- **apply:** record the Cairn version — the clone's current commit SHA, the install date, and the source as the clone's **origin remote URL** (`git -C <source> remote get-url origin`).
  Add a release tag as a label only when the commit sits exactly on one (`git -C <source> describe --tags --exact-match HEAD` succeeds); an untagged commit records the SHA alone, never a nearest-ancestor tag (`--abbrev=0`), which labels a different commit — the immutable SHA identifies the installed bytes, while a tag can be re-pointed.
  Take the SHA verbatim from `git -C <source> rev-parse HEAD`'s output — never retype it — and confirm the recorded value is 40 hex characters and resolves (`git -C <source> cat-file -e <sha>`); where a tag was recorded, confirm it resolves to that SHA (`git -C <source> rev-parse <tag>^{commit}` returns the recorded commit): this is the one fill nothing else validates, and a single dropped digit silently breaks Upgrade's base recovery from the recorded commit.
  After a dirty-source install the user insisted on (Preflight), append "from a locally modified clone": that SHA does not identify the installed bytes, and Upgrade's base recovery must not treat it as one.
  After an unpinned Repair (Preflight step 4), append that the install mixes payload versions and Upgrade is what reconciles one — for the same reason: the SHA does not describe the whole install, and base recovery must not read it as if it did.
  If the clone has no remote, write "a local clone — no canonical source".
  **Never record a machine-local filesystem path** — it is meaningless on other machines and would be committed upstream; an origin that is itself a local path counts as no canonical source, so write the same "a local clone — no canonical source" note.
  Strip any credential userinfo (a `user:token@` prefix) from a network origin before recording — a provenance line is committed and may be pushed.
  Update the same line on every upgrade that lands a change; an upgrade that reconciled nothing leaves it as it stands (Upgrade, Report and Commit).
  This seam fills only the provenance line.
- **detect:** the provenance line describes the installed bytes: a resolved 40-hex commit SHA and an install date in place of the shipped `<commit SHA …>` / `<YYYY-MM-DD>` placeholders, naming a state the install is actually in.
  A caveat the apply called for is part of that description, not a defect in it: a line reading "from a locally modified clone" describes its install accurately and detects.
  Well-formed is not the test — this seam's output is a claim about the install, not fixed text, so the probe is semantic.
- **reconcile:** a line that no longer describes the installed bytes is caveated, never rewritten: after an unpinned Repair (Preflight step 4) the recorded SHA describes only the files the Repair left alone.
  Keep that SHA and add the caveat the apply names — it still anchors those files, and the clone's `HEAD` would claim a state the install is not in.

## Phase 5 — Finish (Verify, Seed, Report)

1. **Confirm the bindings resolve; don't run the suite.** Confirm each bound command *resolves* — the script, target, or tool exists and is invocable (a formatter's `--version`, `docker compose config`, a script's presence and exec bit) — and record that.
   Do **not** run the project's `verify` suite: the install changes no code, so it owes no code validation, and a suite's red/green is dominated by the project's current test health, which onboarding neither controls nor is testing — a run tells you little about the binding and much about the project.
   What onboarding must rule out is a placeholder or typo'd binding; the binding's first real run is the first task's validation moment, where a failure is diagnosable against an actual change.
   If a binding cannot even be resolved here (missing toolchain), record why in both surfaces later work reads: an unresolved note on the binding's entry in `ai-context/operational/validation.md` (defined in `ai-context/methodology/validation-policy.md`, Bound but Unresolved — what faces the task that runs the moment), and a candidate to confirm it at the first opportunity (read `ai-context/methodology/candidates-policy.md` for the entry format — what Selection sees).
   A Repair seeds it too: this is a finding recorded where it surfaces, not one of step 5's first-install-only seeds.
   Seed it only where `ai-context/operational/candidates.md` does not already carry that binding's confirm-candidate — a first install that hit the same unresolved binding seeded it once, and a later Repair that re-finds it unresolved leaves that candidate — and the note — standing rather than duplicating either.
   Resolving means observing, never repairing: you MUST NOT install, alias, upgrade, or reconfigure anything on the machine to make a command resolve (the ground rule above — the repository is the only thing you change).
   A binding that fails against the real environment is true information for the report; a binding that passes against an environment you quietly altered records a machine dependency nobody knows exists, and the next machine exposes it as a lie.
2. **Resolve the startup set.** Confirm every file the installed `AGENTS.md` names exists and every relative path in it resolves, and record what you read to confirm it.
3. **Detect every seam** as present — the install is self-checking; a seam that fails detection is unfinished.
   Run each seam's own detect and record what it returned: a seam counts as detected because its detect ran and passed, never because the apply that should have produced it ran.
   Detection is presence, so two of an install's own writes escape it: the Knowledge Seam's apply ends in a fill whose detect signature is already satisfied by the shipped payload — a byte-identical file skips its copy (Apply), never its fill — and an approved routing table's merge lands in General, which no seam's signature reads.
   So confirm those landed too, each keyed to what authorized it, never to a fixed list of files — what an install fills varies with what it found and what it was told:
   - **Where the Knowledge Seam applied** — the interview's confirmed identity in the *What This Is* of `ai-context/general/charter.md`; its confirmed rails with their reasons and grants with their conditions, in `ai-context/general/safety.md`; the survey's derivation in `ai-context/general/stack.md`; and an entry in `ai-context/operational/validation.md` for every moment and primitive the interview bound.
   - **Where the user approved a routing table** (Interview step 4) — every row landed where that row sent it: a General file with its `ai-context/general/index.md` row, including one the merge created from its template; a validation binding; a Situational file with its `ai-context/situational/index.md` row, for the rows that send content there; a candidate or Open Item for a stale claim.

   A span an earlier run already filled with content is project-owned: the Knowledge Seam's reconcile keeps it, and this check reads it as satisfied without re-deriving it.
   An instantiated General file keeping any shipped bracket prompt fails this check.
   A subject the project has not stated has no file, which is not a missing fill (defined in `ai-context/methodology/general-knowledge.md`).
   The Claude adapter seams (the Claude Skill, Claude Command, and Claude Subagent Seams) are conditional on the target using Claude Code (the Claude Skill Seam's precondition): when it does not, they are correctly *skipped*, not failed, and the report says so.
   A seam the user declined at its reconcile — the core Skills Seam, or a Claude adapter seam, where they kept a same-named skill, command, or subagent — is *waived* on the same footing: the collision is their recorded decision, so the seam does not detect and is not thereby unfinished.
   Report the waiver naming the Cairn handle it leaves unavailable, the same consequence the reconcile stated when asking (the Skills Seam's or each adapter seam's stop-and-ask).
   The Wiring Seam is conditional the same way, on its own precondition: a tool that reads `AGENTS.md` natively needs no wrapper, and Cairn ships none for any other tool — so it too is skipped rather than failed, and the report says which.
4. **Sweep the project's docs** (first install only — Repair skips it; the docs were swept when Cairn was first installed).
   With the seams verified, file what the project's existing docs already state — so the first thing the user sees from Cairn is triage, not a to-do list.
   You are the director here: from the survey you already hold, judge which docs look most worth keeping, then follow `ai-context/methodology/ingestion.md` over that scope as one inline pass — the docs are already in your context, so no subagent.
   Fold the one proportionate table it returns into the install report as a register that accounts for **every** source the survey's Knowledge sources named — so a source the sweep never opened is visible as *not reached*, not silently absent.
   In that user-facing register, gloss **furniture** at first use — left in place as reference, community, or legal material rather than filed into Cairn; unglossed, the term reads as a dismissal of the document.
   Each source takes exactly one disposition:
   - **filed** — stage the durable, doc-stated points into the changeset, naming where they land;
   - **furniture** — named in a line as non-durable and skipped;
   - **stale** — a claim contradicting current repo reality, routed per ingestion's contradiction rows (a stale claim to a cleanup candidate, a failed requirement to the user's decision), never staged as truth;
   - **not reached** — named by its path and folded into one mine-candidate, per the one-pass rule below.

   Priorities and intent the docs do not state are left for `fill-project-knowledge`, not dispositioned here.
   A directory source is dispositioned on judgment, not by exhaustion — read its index or landing page and sample the pages it presents as substantive; a large doc tree is no mandate to open every file.
   But **filed** and **furniture** are judgments made only after reading: a directory called either without opening even its index is **not reached**, and dispositioning a source by its name is the silent skip this register exists to catch.
   Where the sweep sampled a directory without exhausting it, the register files what it read and leaves the remainder a not-reached line behind that same pointer.
   A file read only in part is dispositioned the same way: what was read is dispositioned, and the unread remainder is a not-reached line behind the file's own path.

   Boundaries, grants, and identity are already filled from the interview, and the stack from the survey (the Knowledge Seam); the sweep does not re-derive any of them.
   A README's stack claims in particular are not ingested — the tree already said it, and `ai-context/general/stack.md` mirrors the tree rather than the README.
   Onboarding's competing goal is value fast, so this is **one pass**: whatever ingestion reports as not reached, do not loop — leave its pointer, add one mine-candidate, and move on.
   The sweep is not pre-confirmed round by round — the docs are its source, not a human decision — so its table rides into the report and is reviewed at the single commit approval that ends onboarding.
5. **Seed the candidates.** On a **first install only** — never Repair, never Upgrade — seed the knowledge-seeding interview as the first entry in `ai-context/operational/candidates.md`:

   ```text
   - `do fill-project-knowledge` — **Fill project knowledge (interview)** `(knowledge-seeding)` Seeded by onboarding as an option, not a debt: General carries only what the project has actually stated, and grows as work states more. This interview is the talk-it-out door for a user who would rather settle intent, priorities, and unwritten conventions now than let them accumulate — drafting from evidence for the user to confirm, round by round. At pickup, follow `../methodology/knowledge-seeding.md`.
   ```

   Read `ai-context/methodology/candidates-policy.md` for the entry format, then append what the survey and sweep leave open — any mine-candidate the sweep handed back for a scope too large to reach in one pass, cleanup candidates for stale source docs, rule-file consolidation, an early `documentation-auditor` pass, whatever the survey surfaced.
   The sweep already filed the highest-value doc-stated knowledge, so do not seed per-document ingestion candidates — the only ingestion work left is a mine-candidate for a scope the sweep could not finish.
6. **Report, then commit on approval.** Re-read this step and the handoff below before composing the closing response: in a long install, instructions read at the start have eroded by now, and the report is written against this skeleton, not from recollection.
   Before composing the report, stage the changes onboarding made as the single reviewable changeset and run the diff-hygiene check (`git diff --cached --check`); the staged-state line below is written against that, not assumed.
   The closing response must contain the report and must end on the explicit commit question — "review the diff and tell me" is neither a report nor a question.
   Compose the report in the skeleton below, in the user's language throughout — no seam, phase, or fill vocabulary.
   Every `<angle-bracket>` slot carries what actually happened or returned — the SHA from `rev-parse`, each command's own resolution result — and a check that did not run is reported as not run; a bracketed line whose condition does not hold is omitted.
   The **Your decisions, recorded** block is a register the user reads to verify what Cairn stored, never a category summary: it restates the confirmed identity, each boundary and grant with its recorded why and conditions, and each binding with its resolution — "identity, boundaries, and validation were recorded" does not satisfy it.
   A restatement is the content itself, never a pointer to where it is stored — "the paragraph you confirmed, in the charter" does not satisfy it either.
   The self-checks — the startup set resolving and every seam detecting (steps 2–3) — are the install's own correctness gate, not report content: they earn no standalone checks line, the staged-clean state and file count ride their own slots (Staged; What landed), and the startup and detection results stay internal.

   ```md
   Knowledge Cairn is installed and staged — nothing is committed yet:
   - **What landed:** the methodology and its working files — <N> files, from the Cairn clone at commit `<SHA>`<; plus each assumption made where the tree differed from expectations — only when any>.
   - <The Claude Code adapters (commands, subagents, skill links) — noting a copied-mirror fallback, and each same-named item you chose to keep with the Cairn shortcut that leaves unavailable — or that they were skipped because the target does not use Claude Code; whichever holds.>
   - **Your decisions, recorded:**
     - **Identity:** <the confirmed identity, restated in full>.
     - **Boundary:** <the boundary> — because <its recorded why>. <One sub-bullet per boundary; omit the class only when none was confirmed.>
     - **Grant:** <the operation> — allowed <its recorded conditions>. <One sub-bullet per grant; a section left empty on your say-so is said here.>
     - **Validation:** `<moment or primitive>` → `<command>` — <resolves here | could not be confirmed here (<reason>): noted at the binding and tracked as a candidate>. <One sub-bullet per binding.>
   - **Read from your tree:** the stack summary, derived from the manifests and layout — versions left to the manifests that own them.
   - **From your docs:** <the sweep's results — what was filed where, what was skipped as furniture, what was deferred to a mine candidate><; and the approved routing of your existing AI-instruction files, row by row — only when there were any>.
   - <**Caveats:** <each thing the install could not close, with what it leaves you to do — a repo-wide formatter that will rewrite the Cairn docs until scoped, an assistant left unwired with `AGENTS.md` in place, a shallow or trailing clone fixable by re-cloning and re-running, a locally modified clone whose caveat rides the recorded version note too> — omit when none.>
   - **Parked for later:** <the seeded candidates, one line each — the optional project-knowledge interview among them; nothing owed, nothing will nag>.
   - **Staged, not committed:** one changeset, its staged diff clean; suggested message `Onboarded Knowledge Cairn <version-stamp>`. A future upgrade can run from any fresh Cairn clone.
   ```

   On a Repair, this report covers only the skeleton's lines that apply — what was repaired or found diverged, each check's result, and the staged-not-committed state, with the suggested message `Repaired Knowledge Cairn <version-stamp>`, the same stamp the Provenance Seam recorded.
   It closes on the commit approval, and its post-commit line is a resume, not a first-task CTA (the methodology was repaired in place, so a Repair opens nothing further, as an Upgrade does not).
   A Repair that re-wired an unwired tree (Preflight step 1) says so: the wiring is what landed, and where the knowledge stood complete the interview did not re-run.
   The prompt that invoked it said onboard, so a report silent on this leaves the user to infer from the diff why they were never interviewed.
   A Repair that completed an unmet at-install fill (the Knowledge Seam's reconcile) says the converse: an incomplete install left a charter, boundaries, or stack span at its shipped prompt, and this run collected the answer and filled it — so the interview the user just sat is the repair, not a redundant re-onboard.
   Where the clone's `HEAD` is not the commit provenance records and the repair pinned to that commit (Apply), name it as an offer rather than a caveat: the repair restored the installed version, and Upgrade is how the clone's current payload lands if the user wants it.
   A Repair that found every seam already present repaired nothing, and that is the expected outcome of the between-tasks default, not a non-event to dress as a changeset: stage nothing, ask for no commit, and close on the check results and that no repair was needed.
   The staging step and the commit question above are for a Repair that changed something.
   On a first install, close with the **first-run handoff** as short prose after the report, in two beats.
   First, say plainly what `ai-context/general/` holds and how it grows — it is sparse by design, and a user who reads that as an unfinished install will go looking for the homework.
   It carries what this project has actually said, plus what its own tree already shows: the rails and grants you confirmed, the identity you confirmed, the stack read straight off your manifests, and a default evidence order that already works — and nothing else, because a file for knowledge nobody has stated yet is a form, not knowledge.
   It grows as you work: state something durable about the project and ask for it to be filed, and it lands in the file it belongs in, reviewed as a diff like any other change.
   The agent also watches for durable statements you did not flag and offers those once — a pass is a decision for the conversation, not a question that returns.
   **Nothing is owed and nothing will nag.**
   If you would rather talk it out now than let it accumulate, the knowledge-seeding interview waits in the candidate list — an agent-led conversation that drafts from evidence for you to confirm.
   Second, ask for approval to commit the staged changes as one commit — as an explicit question that expects an answer, never a closing flourish a reader can miss; the ask ends the report, so the commit is never skipped.
   The question names the current branch as its marked default: a bare approval commits there, and a branch is taken only on the user's explicit request — never inferred from a bare yes.
   A user who wants the install isolated for review creates a branch before onboarding, so onboarding does not create one on its own initiative.
   When the survey found a shared upstream remote, the question also offers the branch as an alternative — riding the install through the project's normal review before it reaches the shared mainline — and never push; publishing the install upstream is the user's act, not onboarding's.
   Then the **post-commit confirmation is the last thing the user reads**, so it — not the pre-commit report — carries the call to action: keep it to a line or two (the commit SHA, worktree clean, any caveat), and make its **final line** *Start a fresh session and ask the agent what to work on first (`cairn:advise`)*.
   The CTA must survive the commit, never be stranded above it.

## Greenfield Foundation Task

The Greenfield Express Lane ends at the install commit and points here for the decision conversation that the deterministic install deliberately did not hold.
This fixed Definition is the Greenfield Express Lane's narrow exception to Ground Rules' **Propose, then apply** gate: after the pre-commit disclosure says it will open next, write it without a separate proposal and leave it staged for the user's review.
After the commit lands, write the fenced brief below verbatim to `ai-context/operational/task-brief.md`, replacing only `<INSTALL_COMMIT_SHA>` with the full SHA of the install commit.
Make no other edit to the brief.
Stage it as the ordinary Definition handoff.

```md
# Task Brief: greenfield-foundations

Settle the project's foundations.

## Objective

Turn the user's project idea into a confirmed, durable foundation that gives later work a clear direction without creating the project's work products, provisioning an environment, or deciding implementation details the conversation has not reached.

## Required Context

- `../methodology/authoring.md` — read before nominating a safety boundary or drafting other instruction-bearing durable text.
- `../methodology/startup/general-catalog.md` — read before assigning a settled decision to a General subject.

## Base Commit

- Base commit: `<INSTALL_COMMIT_SHA>`

## Scope

### Included

- Settle the project's foundations as directed in-session: what it is, who it is for, why it exists, what good looks like, and what it deliberately is not.
- Settle the intended interaction surface and the smallest useful outcome boundary when they materially shape the foundation later work inherits.
- Record stack, structure, tooling, and data-lifecycle choices the user makes, together with any reasons and rejected alternatives the conversation produces.
- Confirm any standing safety boundaries the conversation surfaces.
- Use read-only repository, toolchain, and environment observations when they materially inform a decision.
- Settle where direction stands at close — a next move captured as a candidate, or direction left open.

### Excluded

- The project's work products — application source code, tests, manifests, generated framework projects, a dataset's records, a docs project's pages — and dependency installation.
- Creating or modifying databases, roles, containers, services, credentials, machine configuration, or other external state.
- Starting development services or proving application integrations.
- Binding project validation commands before project code and tooling exist.
- Feature implementation.
- Decisions the user has not made and the conversation has no present reason to force.

## Inputs and Evidence

- The user's in-session statements and selections are contract evidence for project intent, preferences, boundaries, and chosen direction.
- Read-only observations of the repository and available toolchain are repository-runtime evidence.
- Current official documentation is upstream-dependency evidence when a material choice depends on a fact that may have changed.
- Agent recall may suggest a question or option but does not settle a current ecosystem fact.

## Required Outputs

- A current `task-progress.md` containing every durable-looking user statement, decision, rejection, and material rationale captured during the conversation.
- The decision read-back, with its outcome recorded in `task-progress.md`: the user's answer, the review moved to the digest draft, or unanswered on a direct `finalize`.
- Digest-ready captures for every General subject the conversation settled.
- A candidate tagged `(from: greenfield-foundations)` for the next move, when the user named one.
- A candidate tagged `(from: greenfield-foundations)` for each material foundation decision the user explicitly deferred after it surfaced.
- Settled choices that no General file yet owns — a chosen stack before code exists, among them — landed in one Situational foundation-decisions file:
  - the file carries frontmatter and its `../situational/index.md` row;
  - each entry is marked to be retired as code or a durable owner takes it over.
- A recorded reason that project validation remains unbound, stated as: no project code yet — the unbound-moment stop forces binding at the first code-touching work.

## Rules and Constraints

- The user's opening description is the subject of the conversation, not authorization to create files outside Cairn's task and durable-knowledge surfaces.
- Ask only for a **material foundation decision** that is not derivable — one whose alternatives change a foundation surface this brief's Scope enumerates (Included, above).
- Begin with what the user wants to build, then follow the smallest unresolved fork that materially changes the foundation, keeping the conversation natural rather than walking a fixed questionnaire.
- Why it exists and what good looks like, who uses it (one person, or accounts), the interaction surface, the first useful boundary, and the persistence lifecycle are common material forks — possible forks, not a checklist — raised only where the user has not already settled them; a non-software repository forks elsewhere (provenance and format for a dataset, audience for documentation), the forks following the project, not this list.
- Offer options with their relevant trade-offs and let the user choose.
- Record a pre-made choice without reopening it unless later evidence exposes a consequence the user has not considered.
- A turn in which the user states intent, a preference, a constraint, a decision, or a rejection MUST append that statement and its rationale to `task-progress.md` before the reply is complete.
- The task MUST NOT create project work products (application code and its scaffolding included), install dependencies, provision external state, or start services.
- Read-only inspection MAY establish whether a proposed tool or service is available, but it MUST NOT repair, install, configure, or initialize it.
- A one-time approval to inspect or run a tool MUST NOT be recorded as a standing safety grant.
- Any rationale the conversation produces for a chosen stack is a digest-ready capture for `ai-context/general/architecture.md`, landing there at Finalization, never mid-task.
- `ai-context/general/architecture.md` MUST NOT be created solely to restate a rationale-free choice.
- `ai-context/general/stack.md` MUST NOT be created until code exists for it to mirror.
- A confirmed safety boundary — a standing limit on the agent's own conduct in this repository, what it may run, read, or reach — lands immediately in `ai-context/general/safety.md`, following the lifecycle's safety exception; a limit on what the software being built does or refuses to do is project scope, landing in `ai-context/general/scope.md` at Finalization like any other capture, never a safety rail.
- A subject the conversation never reaches has no file, creates no candidate, and is not an incomplete foundation.
- When every material foundation decision the conversation surfaced is resolved, explicitly deferred, or left open under a stated branch — enough to describe the foundation — read the complete capture back, ask what was missed, and name the gate: the durable draft stands in `ai-context/operational/task-digest.md` to read or edit, and `finalize` promotes it.
- A gate command in reply to the read-back is honored, never re-asked past.
- `finalize` as that reply proceeds with the read-back recorded as unanswered; the standing draft carries the review, whose edit-or-approve outcome stands as the read-back's answer — an unchanged draft carried to `finalize` is approval of the capture as it stands.
- Record the next move the user named as a candidate; when the conversation produced none, fold the ask into the read-back — carry a next move, or leave direction open? — and a gate-command reply leaves direction open, recorded as such; open is a complete answer, not a gap.
- A next-move candidate carries outcomes and boundaries, not a proposed file list or execution plan.

## Acceptance Criteria

- The read-back ran, and `task-progress.md` records its outcome: corrections folded in, a statement that nothing was missing, review moved to the digest draft, or unanswered on a direct `finalize`.
- Every foundational subject settled by the conversation has a digest-ready durable destination, and no unstated subject has been invented to make the foundation look complete.
- The project's immediate outcome boundary and deliberately deferred scope are recorded when the conversation reached them.
- When the conversation settled a stack, it is recorded without claiming that it already exists.
- Any rationale the conversation produced for the stack is recorded in `ai-context/general/architecture.md`.
- When the conversation produced no stack rationale, `ai-context/general/architecture.md` is not required.
- The close-out settled where direction stands: a named next move has its candidate, or direction was left open with no candidate invented for it.
- Every material foundation decision the user explicitly deferred after it surfaced has its own candidate, and no candidate was invented for a subject the conversation never reached.
- No project work products — application code, manifests, dependency lockfiles, generated scaffolds among them — and no credential, database, service, container, or machine configuration was created or changed.
- Project validation remains unbound with the reason recorded as `no project code yet — the unbound-moment stop forces binding at the first code-touching work`.
- The builtin staged `diff-hygiene` check passes at Finalization.

## Open Questions

- BLOCKING: What project does the user want to create?
```

Then close with the greenfield handoff in place of the standard closing CTA.
When the fixed brief is staged, the foundation task is open: **start a fresh session and tell the agent what you're building; it would open the task that's already waiting and start there, keeping the notes and filing the reasons.**
The fresh session is the point, not politeness: the foundation conversation deserves a context that starts from the brief rather than this install's spent mechanics — do not invite the answer in this chat.
If the user declined it, close as a standard install instead: onboarding is complete with no task open — when they are ready, they can ask an agent to define the project's foundations.

## Upgrade

Reconcile the current payload (`<source>`) against the installed copy — every seam-owned file already in `<target>`.
This is one procedure, not a choice between modes: the same semantic pass runs every time, and a recovered **base** — the payload state as of the target's last install or upgrade — only upgrades that pass's attribution from inferred to observed.
Where a base is recovered, the pass tells **ours** (the target's local edit) apart from **theirs** (the payload's own movement) with certainty; where it cannot, every installed-vs-current diff is contested by default and goes straight to the fork rubric below.
Either way the goal is the same: apply what the methodology changed, preserve what the project owns, and never silently pick one when both touch the same place.

A seam entirely absent from the installed copy needs no reconciling — apply the current payload fresh, under Apply's walk rules: their absence carve-out still recovers a project-owned or split-owned target (and a wiring file that carried the project's instructions) from the target's history, never from the payload.
Everything below governs seams that already exist, reading the targets and detect signatures Apply defines.
It supersedes Apply's per-seam `reconcile` / `stop-and-ask` guidance for Upgrade specifically — Onboard and Repair still follow that guidance as written.

### Preconditions

Beyond Preflight (git repository, clean target and source worktrees, history-bearing clone, complete payload):
- **Between tasks only.** `ai-context/operational/task-brief.md` and `ai-context/operational/task-progress.md` must be at their placeholders, the same discipline Definition and Finalization already hold to.
  An upgrade is unrelated to any in-flight task: it must not land inside the task's changeset, and its own rewrites must not collide with active task state.
- **Mainline checkout.** Run from the repository's mainline branch — the default branch the repository declares, resolved from remote `HEAD` or explicit local configuration; where neither resolves it, ask which branch is mainline.
- **Ancestry.** Resolve the provenance-recorded commit in the source clone and confirm the clone's `HEAD` descends from it (`git -C <source>/.. merge-base --is-ancestor <recorded-commit> HEAD`).
  A `HEAD` that is instead an *ancestor* of the recorded commit is an older payload — a downgrade — and one that neither descends nor precedes it has diverged (an upstream history rewrite, or a fork).
  On either:
  - stop and say which holds;
  - proceed only on the user's explicit say-so;
  - once authorized, run the reconcile with no newer-than presumption.

  The downgrade ask names what a rollback strands: project content written under the newer rules keeps referencing mechanics the older payload never describes, and nothing heals those references backward.
  A recorded commit the clone cannot resolve — or tag-only provenance from an older install, where a re-pointed tag may resolve to the wrong commit — is the archaeological case: proceed, carrying the caveat in the report.
- **One reviewable commit**, per the Ground Rules above.
- **Provenance updated last.** The Provenance Seam must be the changeset's final write, made only after every other seam has landed — it records that the upgrade completed, not that it was attempted.
  If a late correction lands after the provenance write but before the commit, re-verify that the provenance content still holds rather than ritually rewriting it — the rule protects what provenance records, not write order for its own sake.

### Ownership Taxonomy

Every seam-owned file falls into exactly one class, which sets the upgrade unit and default disposition:
- **Framework-owned, adaptable.** Everything under `ai-context/methodology/` (the knowledge model, the lifecycle and procedure docs, the per-tier knowledge doctrine, the templates), plus `AGENTS.md`, `ai-context/README.md`, each tier's human `README.md`, `ai-context/operational/index.md`, `ai-context/operational/digest-annex/README.md`, and the skills.
  Upgrade unit is the whole file: a local edit here is the project's own divergence from the shipped methodology — Cairn is MIT-0 and adapting the methodology is expected, not discouraged — reconciled against the current payload, not content the upgrade must leave untouched.
  Reconcile is a judgment, not an erasure: a material local edit at a spot the payload did not materially touch survives, rewoven into the upgraded file and named in the report as standing local divergence — re-attributed as the project's at every future upgrade; only a contested spot goes to the fork rubric.
- **Split-owned.** `ai-context/knowledge-cairn.md`: the identity prose upgrades; its provenance line is the Provenance Seam's, rewritten fresh rather than preserved-and-diffed.
  Upgrade unit is the named span, not the file — a project-owned span is identified by its heading and its shipped placeholder prose, not by any marker.
- **Code-owned General caches.** A General file declaring `source_of_truth: code` is derived orientation, not project-authored knowledge: its facts belong to the current tree, while its subject and shape belong to the current catalog and template.
  On every Upgrade, rederive each instantiated cache from the current tree in the current template's shape rather than preserving its installed prose or copying template prompts.
  If code exists and the catalog's instantiate condition now holds for an absent cache, instantiate it by the ordinary catalog procedure so the upgraded startup set does not omit orientation its current catalog promises.
  For `ai-context/general/stack.md`, bound the derivation to manifests, public entry points, route or command declarations, schemas, representative tests, and the directories that own code and tests; populate only the technologies, capability surfaces, major pieces, and placement facts that evidence establishes.
  This refresh applies a newly expanded cache shape to an older installation without treating its filled facts as user-owned, and later refreshes simply mirror the then-current tree.
  A local edit that changes the file's cache declaration or purpose is a contested framework adaptation rather than cache content: stop and apply the fork rubric instead of overwriting it.
- **Project-owned once filled.** One of these exists only because the install filled it or the project stated its subject, so presence means project-owned; upstream improvements to one are FYI-only in the report, never applied:
  - the task files (`ai-context/operational/task-brief.md`, `ai-context/operational/task-progress.md`, `ai-context/operational/task-digest.md`, and the transient files under `ai-context/operational/digest-annex/`, whose `README.md` is framework-owned);
  - `ai-context/operational/candidates.md`;
  - `ai-context/operational/validation.md`;
  - the Archive records and Situational slice docs under `ai-context/archive/` and `ai-context/situational/`;
  - the project-grown indexes `ai-context/general/index.md`, `ai-context/situational/index.md`, and `ai-context/archive/index.md`;
  - every non-cache General knowledge file under `ai-context/general/`.

  That sweep is the knowledge files only: `ai-context/general/README.md` is the tier's human README, framework-owned above, and `ai-context/general/index.md` is named with the project-grown indexes.
  No non-cache General file has an unfilled state to detect: every subject ships as a template under `ai-context/methodology/templates/general/`, framework-owned like the rest of `ai-context/methodology/`.
  A project-owned file still at its shipped placeholder is pure framework text and refreshes like a framework-owned file.
  This includes a task file between tasks and any `ai-context/operational/candidates.md`, `ai-context/operational/validation.md`, or project-grown index that still holds only its shipped rows.
  Any project content keeps the file project-owned.
- **Installer-owned.** Re-applied fresh to the upgraded copy, never reconciled or preserved as inherited text: the Claude Code adapter seams (the Claude Skill, Claude Command, and Claude Subagent Seams) and the Wiring Seam.
  For every copied adapter — mirrors, commands, and subagents alike — "fresh" carries each seam's own edit guard: an adapter the user has edited flips to project-owned and goes to stop-and-ask rather than being overwritten.
  The Wiring Seam's "fresh" is its own apply rather than a copy: the `@AGENTS.md` import is added where it is missing and the file's existing content must stand (the Wiring Seam).
  A wiring file carrying the user's own instructions is not inherited Cairn text, so nothing in this class licenses replacing it.
  Classify pristine-versus-edited against the recorded version's bytes, never the new payload's (an unmodified older adapter differs from the new version too): `git -C <source>/.. show <recorded-commit>:adapters/<path>` recovers a command or subagent adapter's shipped form, `git -C <source>/.. show <recorded-commit>:system/.agents/skills/<path>` a skill mirror's; matching bytes refresh, differing bytes stop-and-ask.
  But where an adapter differs, the branch depends on whether its own payload moved between the recorded commit and `HEAD`.
  If the payload did not move, retain and report the adapter rather than send it to that ask: the difference is either a collision (waived at install or added since) or a local edit, no new upstream version exists to offer, and asking would only cost the re-run its idempotence.
  Report a waived collision with the Cairn handle it leaves unavailable, a kept edit as standing local drift; the seam re-offers only where the adapter's own payload moved, the new version being the real choice that warrants the ask.
  Where the recorded commit is unreachable or its bytes cannot be trusted — a shallow clone whose history does not reach it, or a dirty-source install whose provenance declares the SHA does not describe the installed bytes — the target's own history settles **ownership** rather than bytes.
  Cairn's install and upgrade commits are exactly the ones that touch the provenance line (Base Recovery, method 2): an adapter is Cairn's, and unmodified, only where every commit that touched its path is one of those (`git log -- <path>`).
  The proof needs the install's boundary too: the earliest of those commits must have a parent the path is absent from — a squashed or truncated history, whose root folds what pre-existed into the install commit, proves nothing about the path, and the adapter stays project-owned.
  The commits alone cannot vouch for content, because a later squash can fold the project's own edit into an upgrade commit that touches provenance, and the edit may itself pin some other released version.
  Therefore, the proof's last leg reads each such commit against its own claim: at every commit that touched the path, the path's bytes must equal the payload blob at the SHA that commit's own provenance line records (`git show <commit>:ai-context/knowledge-cairn.md` names it; `git -C <source>/.. show <that-SHA>:adapters/<path>` supplies it).
  A mismatch, or a recorded SHA unresolvable or disclaimed, leaves the adapter project-owned; bytes matching some unrelated payload version prove lineage, never that install's write.
  Any other commit on that path may be the project's hand — a user edit, or a collision the install waived and never wrote (Finish step 3) — or Cairn's own Repair restoring the adapter; with the recorded bytes gone nothing here tells them apart, so the adapter stays project-owned and goes back to its seam's collision ask, never to a refresh.
  Its bytes at the provenance commit settle nothing on their own: a waived or kept-edited adapter sits in that snapshot too, and reading it as the shipped form is exactly what would overwrite the user's own decision.
  Stop and ask only when neither source settles ownership.

**The current payload can retire a project-owned file or fill span that the installed copy holds the user's own content in** — an identity, a rail, a grant, a stack fact, or another live project statement.
Retiring a *methodology* piece is the scrub below (Reconciling); this is not that, and the scrub must never reach project content.
**Migrate the live content, never delete it**: read what the new payload says now owns each piece and present that mapping as a routing table, exactly as the Router Seam's reconcile does at install.
Apply the approved moves before removing the retired file or span, then heal every live reference to its old path.
Where the new payload names no owner for a piece, stop and ask; content whose home the payload no longer describes is unclassifiable, not disposable.

The Gitignore Seam's line is fixed text, applied if absent — nothing to reconcile.
The provenance line in `ai-context/knowledge-cairn.md` (the Provenance Seam) is not part of the split-owned file's preserved set above: it is rewritten fresh every upgrade (see Report and Commit) and is never diffed.

### Base Recovery

Recover the base opportunistically, in order, cross-checking whatever succeeds — methods 1 and 3 recover it; method 2 answers a different question and is read alongside them, never in their place:

1. **The recorded commit, from any full clone.** `ai-context/knowledge-cairn.md`'s provenance line (the Provenance Seam) names the commit — and any release tag — the target is running.
   A full Cairn clone is a version archive of every payload state: `git -C <source>/.. show <recorded-commit>:system/<payload-path>` reconstructs a seam-owned file's base content as the payload shipped it — exact for files installed verbatim — without checking that commit out.
   Every lookup in Cairn's history carries `-C <source>/..`: the walk runs from `<target>`, whose repository holds none of these commits.
   The `system/` prefix is load-bearing: tree paths resolve from the clone root, whose own `AGENTS.md` is the maintenance router, not the payload's.
   A provenance note marked "from a locally modified clone" — or carrying an unpinned Repair's mixed-versions caveat (the Provenance Seam) — fails this method by declaration: the recorded commit does not describe the installed bytes; reconstruct the base per file by content-match (method 3) instead.
   Tag-only provenance from an older install resolves through a tag that may have been re-pointed (Preconditions, Ancestry): its resolved commit is provisional, trusted only once method 3's content-match confirms it among the unedited framework files' matching commits — for this case the validation is required, not the bonus cross-check.
2. **The target's own history — the install as it landed, not the payload as it shipped.** The commit that last touched `ai-context/knowledge-cairn.md`'s provenance line is the onboarding or last-upgrade commit — the Provenance Seam updates it on every install and upgrade, so it is findable by content, not by a commit-message convention.
   The state of every seam-owned file at that commit is the **landed state**, and the diff from there to `HEAD` is the local edits since (attribute to ours) — this method's answer, and the whole of it.
   The landed state is not the base: the base is the payload state as the payload shipped it (Upgrade, above).
   An upgrade that preserves a local edit leaves that edit inside the landed state, so a pass taking its base from there reads the project's own adaptation as the payload's — and the next `theirs alone moves forward` carries it away, undoing exactly what the framework-owned class promises to re-attribute as the project's at every future upgrade.
   The base comes from method 1 or method 3; where neither reaches a file, that file's installed-versus-current differences are contested, never one-sided (Reconciling).
3. **Content-match against the clone's release history.** A full clone holds every payload state, so the install's framework-owned files can be matched against that history directly (`git -C <source>/.. show <commit>:system/<path>` across releases).
   The match is exact and per file, never a similarity judgment: a file's **matching commits** are those where its installed bytes equal the shipped blob, and the reconstructed base is a commit consistent with every matched file's matches — in practice pinned by the files the project never edited.
   A file with no match at that commit is a local edit: its diffs are contested (Reconciling), never attributed by resemblance.
   Commits the payload did not move between are equally consistent, and any of them serves — they reconstruct the same base content.
   Too few matching files to pin a commit is the method failing, never a license to take the closest-looking state.
   This method needs no provenance, and it also **validates** method 1: trust the recorded commit only where the unedited framework files' matching commits include it; where they do not, the recorded commit is wrong (a hand-edited or mis-recorded provenance) — distrust it and use the content-matched base instead.

Methods 1 and 3 are the two that recover a base; if only one of them does, use it — cross-checking them is a bonus, not a requirement.
Method 2 recovers no base, and cross-reading it against one is what makes the pass sharper: the difference between the payload as it shipped and the install as it landed is the install-time transforms plus whatever local drift the install has accumulated since — the transforms being the General files the install instantiated and filled (`ai-context/general/safety.md`, the charter's identity, `ai-context/general/stack.md`), present in the landed state while the payload carries only their templates.
Both are expected, and that drift is precisely what the pass needs attributed to ours, not an anomaly to stop on.
A difference neither explains means the recorded commit does not describe this install: validate it by content-match (method 3) rather than silently picking a side.
When method 1 fails — no reachable history for the recorded commit, as with a pre-provenance install, a squashed history, or a clone too shallow to reach it — reconstruct the base by content-match (method 3); only when even that fails — too few unedited files to pin any commit, the heavily-forked install with no recoverable anchor — does it fall back to asking about every installed-vs-current diff individually.

Whenever the base had to be reconstructed — provenance was missing, or method 1's recorded commit was wrong — the upgrade **restores** it: confirm the reconstructed version with the user, and let the Provenance Seam's write record it.
This is not optional bookkeeping: provenance loss compounds — every upgrade that proceeds without re-anchoring leaves the next one just as blind while the install drifts further from any recoverable base — so each upgrade is the last cheap chance to restore the anchor.

### Reconciling

With a base in hand — the payload as it shipped, never method 2's landed state (Base Recovery) — split each file or named section three ways: unchanged on both sides is a no-op; changed on one side only applies cleanly — theirs alone moves forward, ours alone survives untouched — and needs no judgment.
What changed on **both** sides is contested, and gets the semantic pass below, governed by a fork rubric:
- **Compatible drift proceeds.** Additive rules, extended sections, and rewording that carries the same meaning: apply the current payload's version and note the local phrasing it replaced.
- **Fork signals stop.** A local edit that contradicts an upstream rule, a renamed or restructured core concept, a removed subsystem, or a wholesale framework-owned rewrite: stop and produce a recommendation — either a cherry-pick list (which upstream deltas are safe to take as-is, and exactly what conflicts in the rest) or, when the fork is too entangled to cherry-pick, a recommendation to deliberately re-align.
  Never apply a partial upgrade: if anything trips a fork signal, hold the whole changeset for the user's decision before applying or committing any of it, clean seams included.

**Materiality** filters every diff before it's judged, in the three-way split and the fork rubric alike: apply behavior-changing deltas, and treat wording or formatting that carries the same meaning as unchanged, listing what was filtered in the report only and nowhere else — it is re-derivable from the current payload and would simply be re-offered at the next upgrade, so storing it would only store what is already derivable.
The filter reads both sides: a local rewording that carries the base's meaning dissolves into the current payload's phrasing the same way, listed in the report like any other filtered delta.
Inside a framework-owned diff, a normative keyword (`MUST`, never, required), a gate name, or a phase name is always material, however small the surrounding rewording looks.

When the current payload retires a piece of the **methodology** entirely, remove it and heal every reference to it — no hole, and no "no longer used" residue standing in for it.
This is the always-current scrub (defined in `ai-context/methodology/authoring.md`, Maintaining Durable Docs) applied to a retired methodology piece.
It reaches methodology text only: a retired span holding the project's own content is migrated on an approved mapping, never scrubbed (Ownership Taxonomy).

### Extensions

If an installed extension's seam signatures are present, re-walk that extension's own seam list, following its `README.md`, under the same classification: its skills and docs are framework-owned, text it has woven into core files upgrades with whatever class that host file already carries, and its own installer-owned adaptations are re-applied fresh rather than carried forward.

### Verifying

First stage the changes the upgrade made as the single reviewable changeset — nothing for a no-op upgrade (Report and Commit, below) — so the staged diff check and the report's staged-state bullet read that staged state, never an empty index.
Verify the upgrade's **own** integrity — every seam still detects, the startup paths the router names resolve, the changeset's own staged diff is clean (`git diff --cached --check`) — but do not run or resolve the project's validation: an upgrade changes no code and does not touch the bindings (`ai-context/operational/validation.md` is project-owned, and an upgrade never writes it), so the project's test health is neither its concern nor its signal.
Record what each check returned: a seam counts as still detecting because its detect ran and passed, never because the reconcile that should have preserved it ran.
A seam correctly skipped on its precondition, or waived at its reconcile, detects nothing and is not thereby unfinished (Finish step 3).

### Report and Commit

State the report as **bullets, never run-on prose** — one bullet per item, nesting sub-items rather than a comma-run:
- which base-recovery method succeeded, or that it fell back to per-hunk and why;
- the disposition of every seam — no-op, applied, preserved as project-owned, preserved as standing local drift, or re-applied fresh;
- every contested item and its fork-rubric verdict, including anything stopped for the user's decision;
- the deltas materiality skipped;
- check results, each stated from what the check returned and never from having run the step that should have satisfied it — a check that did not run is reported as not run (Verifying, above);
- that the Provenance Seam was the changeset's last write — or, if a late correction followed it, what the correction was and that the provenance content was re-verified against it;
- that the changes are staged but not committed, with the suggested one-line commit message `Upgraded Knowledge Cairn <version-stamp>`.

Then, on the user's approval, commit as one commit — same as Onboard and Repair.

An upgrade that reconciled nothing — the clone's `HEAD` is already the commit provenance records, so every seam is a no-op — upgraded nothing, and that is the correct outcome of a re-run, not a non-event to dress as a changeset: leave the provenance line as it stands, stage nothing, ask for no commit, and close on the check results and that the install is already current.
The staging step and the commit question above are for an upgrade that changed something.

Close on the outcome, not a caveat.
The final line states the upgrade is complete and the methodology updated in place — the user just resumes; an upgrade kicks off nothing and asks nothing further (unlike a first install's handoff).
Put any non-blocking caveat — a per-seam decision noted for the user — above that line, never last.
A fork signal that held the whole changeset (`Fork signals stop`, above) does not reach this close: it ended on its recommendation, with nothing committed and nothing to call complete.
What changed is the upgrade commit's diff; name the commit so anyone who wants the specifics can read it.

## Uninstall

Remove Knowledge Cairn from `<target>`, on one fork the user decides: does the knowledge stay?

The mode deletes and scrubs.
It never authors, never moves content between files, and never rewrites what it leaves standing — the tidying an uninstall invites is the project's to do, not the uninstaller's.
Where the clone resolves the provenance-recorded commit, use that **manifest commit** for every deletion name.
Read the router's section list with `git -C <source>/.. show <recorded-commit>:system/AGENTS.md`, and read the skill-directory and adapter names from its siblings under `system/.agents/skills/` and `adapters/claude/`.
The installed version's names are the ones the target can actually be holding; using a manifest from another payload version could name a section or entry the project authored.
A provenance line that disclaims its SHA — "from a locally modified clone", or the mixed-versions caveat of an unpinned Repair (the Provenance Seam) — fails the manifest commit by declaration, exactly as it fails Upgrade's base recovery: the recorded commit does not describe the installed names either.
Where the manifest commit fails — unresolvable, or disclaimed — the current payload's names are no authority at all: classification covers what the seam targets themselves hold — every entry under `.agents/skills/`, the `.claude/skills/` adapters, the `.claude/commands/cairn/` namespace, and the `cairn-*` files under `.claude/agents/` — so an entry an older payload installed and the current one has retired is still classified.
Delete a path-shaped entry only where the target's own history proves it Cairn's.
That proof requires all three:
- every commit touching the path is a provenance-touching install or upgrade commit;
- the earliest such commit has a parent in which the path is absent;
- at each such commit, the path's bytes equal the payload blob at the SHA its own provenance line then recorded.

A squashed root, or a squashed-in edit even when it pins another released version, proves nothing (Upgrade, Ownership Taxonomy).
Leave an unproven entry standing and name it in the report.
The router's sections share one path and admit no such proof, so send them to the scrub's ask instead.
Beyond that ownership proof, the target's history serves one case only, the archaeology offer below.

### Preconditions

Beyond Preflight:
- **Between tasks only.** `ai-context/operational/task-brief.md` and `ai-context/operational/task-progress.md` must be at their placeholders, the same discipline Definition, Finalization, and Upgrade hold to.
  An in-flight task's own state is about to be deleted, and the uninstall must not land inside its changeset.
- **One reviewable commit**, per the Ground Rules above.

### The Fork

Ask once: **keep the knowledge, or remove it?**

**Keep** produces an **archive**, not a working tree.
`ai-context/` survives whole and in place — nothing moved, nothing renamed, nothing authored, `ai-context/methodology/` included — and goes inert, because the router that pointed at it is gone.
Surviving files that name deleted skills and commands are not an inconsistency to fix: an archive describes the system it came from.

**Remove** deletes the tree with the rest — after settling the feedback log's ask (below), where a log exists.

The fork decides `ai-context/` and the ignore entries that follow its paths, and nothing else: everything below runs the same either way.

### What Goes, on Both Branches

- the Cairn skill directories under `.agents/skills/` — each deleted only where its files match the manifest commit's `system/.agents/skills/<name>/` (`git -C <source>/.. show <recorded-commit>:system/.agents/skills/<name>/SKILL.md`) or, where that commit fails, where the ownership proof above settles the directory as Cairn's; a directory failing both — a same-named skill the user kept at the Skills Seam's stop-and-ask, or a Cairn skill the user edited — stays, and the report names it;
- their `.claude/skills/` adapters — each entry only where it passes the Claude Skill Seam's own Cairn-owned test (its reconcile): a symlink to the matching `.agents/skills/<name>`, or a copied mirror still matching it; a same-named entry that fails the test is the collision the install waived, never Cairn's write, and stays;
- the Claude Command Seam's adapters under `.claude/commands/cairn/` — each deleted only where its bytes match the manifest commit's `adapters/claude/commands/cairn/` entry (`git -C <source>/.. show <recorded-commit>:adapters/claude/commands/cairn/<name>.md`) or, where that commit fails, where the ownership proof above settles it as Cairn's — a blob matching some older release proves lineage, not this install's write, and a waived collision can match one; a command failing both — an edit the user kept at the seam's stop-and-ask, or a file Cairn never wrote — stays, and the report names it;
- the Claude Subagent Seam's adapters under `.claude/agents/` — each deleted only where its bytes match the manifest commit's `adapters/claude/agents/` entry or, where that commit fails, where the ownership proof above settles it as Cairn's; a file failing both — an adapter edit the user kept at the seam's stop-and-ask, or a waived collision — stays, and the report names it; a `cairn-*` file at any other name is the user's own and is never touched;
- `AGENTS.md` and `CLAUDE.md`, by the rules below.

A directory the deletions empty is removed with them — `.agents/skills/`, `.agents/`, `.claude/skills/`, `.claude/commands/cairn/`, `.claude/commands/`, `.claude/agents/`, `.claude/`.
A directory still holding anything is left standing: a user's own skill, command, or subagent is theirs, was never Cairn's to install, and is not Cairn's to remove.

A file the uninstall empties goes the same way, and for the same reason.
`AGENTS.md`, `CLAUDE.md`, and a `.gitignore` the install created hold nothing of the project's once Cairn's own content is out of them, so an empty or whitespace-only result is deleted rather than left standing.
An empty file's ownership never has to be settled — and no content test could settle it: a project with its own `AGENTS.md` and a one-line `CLAUDE.md` wiring it is an ordinary pre-Cairn setup, byte-identical to what the install would have written.

### The Ignore Entries

An ignore entry survives exactly where the path it ignores survives:
- The Gitignore Seam's feedback-log entry — its canonical comment-and-path block, disposed as a unit: the log's own disposition decides it (The Feedback Log, below), on either branch.
  Removing it while the log survives would pop an untracked file into the very changeset the user is reviewing.
- The formatter ignore entries the install added to scope a repo-wide formatter off the Cairn tree (Interview step 3): left on **keep**, where the tree they exclude is the project's own now and removing them invites a whole-tree reformat; on **remove**, removed for every path actually deleted — but where the user retained the feedback log, `ai-context/` survives holding it, so the entry covering that path stays, since the path it ignores survives (above), and no later formatter reaches the log Cairn deliberately left behind.
- The verify-artifact `.gitignore` lines (Interview step 3): left on both — they ignore the project's build output, which is not Cairn's and does not move.

The same subject test settles onboarding's other non-seam write: a composed runner target (a make, just, or npm script — Interview step 3) is the project's build config and stays on both branches.

### The Router and the Wiring File

Cairn took `AGENTS.md` over: it either created the file or absorbed one through the routing table (the Router Seam), and the payload fills it completely.
Every section the payload ships is wiring or Cairn's own methodology, so the section boundary is the ownership boundary — an edit inside a shipped section is an edit to Cairn's own text and leaves with it (an added key is wiring that resolves nothing once the router is gone; a reworded rule is that rule, adapted), while a section the payload does not ship is the project's and stays.

Delete the banner and every section the payload's router names at the manifest commit, and leave the remaining sections exactly as they stand.
Where the manifest commit failed (the manifest rule above), the scrub does not guess: present the sections whose names the current payload matches as the proposed deletions, ask which are the project's own, and delete only on that answer.
A section the manifest does not name is not Cairn's to delete: under the manifest commit it is the project's own; under the ask it may instead be a Cairn section from another payload version, and nothing in the installed file tells them apart — so it stands either way and the report names it.
Deleting one on a guess is the destructive error; a Cairn section the ask leaves standing is a dangling reference, which this mode reports rather than rewrites (below).

In `CLAUDE.md`, remove the `@AGENTS.md` import only where no `AGENTS.md` is left standing — the end state the scrub above and the archaeology offer below settle between them, not the scrub alone.
Where one stands, whether its own sections kept it or the offer restored it, the import names the project's content and stays.
Leave everything else in the file untouched.

### The Feedback Log

`ai-context/methodology-feedback.log.md` is local and untracked (the Gitignore Seam), so it is the one file the changeset cannot show and git cannot give back: deleting it is unrecoverable and invisible at once.
On **remove**, where a log exists, ask before deleting `ai-context/`: delete the log with the tree, or keep it? — neither fact settles the other, and the uninstaller settles neither.
Say what the file is when asking, never just its path — the user may not remember it exists: the local log where agents record methodology-feedback observations, untracked by design, so git holds no copy and the staged diff will not show its deletion — deleting it is silent and final.
Keeping it means `ai-context/` survives holding it alone — say that too, so the choice is made knowing it.
Where no log exists, the common case, nothing is asked and `ai-context/` goes entirely.

The **keep** branch asks nothing: `ai-context/` survives whole, and the log with it.

### Dangling References

A file that survives may still name what the uninstall deleted: a `CLAUDE.md` line telling the agent to run `/cairn:finalize`, a project-authored `AGENTS.md` section pointing into `ai-context/`, and on the keep branch the archive's own references throughout.
Report them; never rewrite them.
The archive's are true history, and the project's own prose is the project's — between them they exhaust what an uninstall could reach, so it heals nothing.

### Archaeology

One offer reads history: where `AGENTS.md` pre-existed Cairn and the routing table absorbed its content into `ai-context/general/` (Interview step 4), Cairn took over a file that was the project's, and its original instructions are in git and nowhere else the uninstall leaves live.
That absorption is the trigger — not the fork, and not what the scrub happens to leave standing: on **remove** `ai-context/general/` goes, and on **keep** it survives inert, so either way nothing a tool reads still carries what the project told its agent before Cairn.

Recover the pre-install file.
Cairn's own commits are the ones that touch `ai-context/knowledge-cairn.md` (Upgrade, Base Recovery method 2), so the install is the **earliest** of them — `git log --diff-filter=A --reverse --format=%H -- ai-context/knowledge-cairn.md | head -1` — and the pre-Cairn file is at its parent (`git show <install-commit>^:AGENTS.md`).
Take the earliest deliberately: `git log` prints newest-first, and a file deleted and later restored has more than one add, so the unreversed command hands back the restore rather than the install.
Confirm what came back is actually pre-Cairn — the Router Seam's detect must not fire on it — and drop the offer rather than hand back a Cairn router: a rewritten history can put something other than the install at that commit, and the recovered file is the only thing that settles it from the outside.

History is also the only test of whether `AGENTS.md` pre-existed at all, so it has three answers, not two, and the third is the one silence gets wrong.
A parent with no `AGENTS.md` means the project had none, and the offer correctly never fires.
But a squashed or truncated history — the install commit sitting at the root, or absent — answers nothing: the file may have pre-existed and be unrecoverable, and reading that as "there was none" is a guess the report then never mentions.
Say so instead, as its own outcome: history does not reach the install, so no pre-Cairn file could be recovered.

What the offer can do depends on what the scrub left at the path:
- **nothing** — the scrub emptied the router and deleted it: offer to restore the recovered file there.
- **a section standing** — the project added its own to Cairn's router, so the path already holds their content and restoring would clobber it: never overwrite.
  Name the commit the pre-Cairn version sits at and leave the merge to them — two files of theirs is a choice they make, not one the uninstaller makes for them.

An **offer**, never automatic, and it names which of two things the user is being handed:
- on **remove**, the recovered file is the only copy left of what the project told its agent before Cairn;
- on **keep**, `ai-context/general/` holds the current statement of those same rules — the install routed them there and tasks have been editing them since — so the recovered file is the older one, live at a path tools read while the archive that supersedes it is inert.

The keep branch's archive is no reason to withhold the offer: an archive is read by no one, so the restored file duplicates nothing live — while leaving the path empty costs the project a file that was working before Cairn took it over.

Settle the offer before `CLAUDE.md`, whose rule reads whether an `AGENTS.md` is left standing: a restored one is, so the import naming it stays and the wiring file survives with it.
That is the whole point where the project wired its own `AGENTS.md` through a one-line `CLAUDE.md` before Cairn — restoring the router while deleting the file that loads it would hand back instructions Claude Code no longer reads.

### Verifying

First stage the changes the uninstall made as the single reviewable changeset: the diff check below and the report's staged-state line read that staged state, never an empty index.

Verify the uninstall's own integrity, and nothing else — an uninstall changes no code, so it owes the project's validation nothing (the same reasoning as Upgrade, Verifying):
- the **Router Seam's detect no longer fires** — the mode's own test, and the same fact Preflight reads to answer "is Cairn installed?" (step 1);
- no skill, command, or subagent proven Cairn's remains under `.agents/` or `.claude/` — an entry left standing either failed its seam's Cairn-owned test as the project's own or was preserved as ownership-unproven (the manifest rule), each named in the report — and every directory the deletions emptied is gone;
- the changeset's own diff is clean (`git diff --cached --check`).

On the **keep** branch the Knowledge Seam's detect still fires, and that is the archive rather than a failed uninstall: the tree is meant to survive, and only the router answers whether Cairn is installed.

### Report and Commit

State the report as **bullets, never run-on prose** — one bullet per item, nesting sub-items rather than a comma-run:
- which branch the fork took, and what it left: on **keep**, that `ai-context/` is now an archive — whole, inert, nothing pointing at it and nothing loading it — and that its references to the deleted machinery are history, not damage;
- what was deleted: the skills, the adapters, the router and wiring, each with the directories that went empty with them;
- any `.claude/` or `.agents/` entry left standing — a collision the install waived, a skill or adapter edit the user kept, or an entry the failed manifest left ownership-unproven — named individually;
- `AGENTS.md`'s and `CLAUDE.md`'s disposition — scrubbed and left standing, or deleted — naming every section that survived the scrub, since one may be a retired Cairn section rather than the project's own and only the user can tell;
- the archaeology offer's outcome: restored, pointed at, declined, dropped because what came back was a Cairn router, or unavailable because history does not reach the install — that last one is reported precisely because nothing was offered;
- the ignore entries left standing, and why the paths they cover still need them (**keep** branch);
- every Cairn reference left dangling in a file that survives, named individually — the project's prose is the project's to rewrite;
- `ai-context/methodology-feedback.log.md`, where it existed: what the user chose, and that git never held it either way;
- check results: that the Router Seam no longer detects, no machinery proven Cairn's remains — every ownership-unproven survivor named — and the diff is clean;
- that the changes are staged but not committed, with the suggested one-line commit message `Uninstalled Knowledge Cairn <version-stamp>`.

Then, on the user's approval, commit as one commit — same as every other mode.

Close on the outcome, not a caveat: Cairn is removed, and on the keep branch the knowledge stayed.
Where the fallback preserved ownership-unproven entries, the outcome is the narrower one and the close says so: everything proven Cairn's is removed, with the preserved entries named in the bullets above.
An uninstall opens nothing and asks nothing further.
Put any caveat above that line, never last.
