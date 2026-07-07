# Adopting Knowledge Cairn

What onboarding will do to your repository, what you will be asked, and how to stay in control.
The mechanics live in `onboarding.md` — your assistant follows that procedure; this page is for you.

## The Short Version

1. Clone Knowledge Cairn somewhere next to your project.
2. Open your AI assistant in **your project's root** and paste:

   > Read `<path-to-cairn-clone>/onboarding.md` and onboard Knowledge Cairn into this repository.

3. Answer one short round of questions.
   Review the proposed changes.
   Approve the commit.

## What It Will Do

The agent works under fixed ground rules: it surveys your repository read-only first, proposes changes for your review, stops to ask about anything it cannot classify, and commits nothing without your approval.
Everything lands as **one commit**, so undo is one revert.

It installs:
- `AGENTS.md` — the always-loaded router, shipped as-is.
  It names what to read and which of your knowledge files load every session, and holds none of that knowledge itself, so your answers live in files you can read and diff on their own.
- `ai-context/knowledge-cairn.md` — the installed Cairn version and its canonical source, never a local path.
- `ai-context/` — the knowledge system.
  It lands with placeholder task files, a project charter whose identity section holds your confirmed answer, a `safety.md` filled from the confirmed rails and grants, and a `stack.md` whose technologies, capability shape, and layout are read straight off your manifests and your tree.
  The indexes are empty apart from those three files' rows, and fill as work produces durable knowledge.
  Nothing else lands in `ai-context/general/`, because a file for knowledge you have not stated yet is a form rather than knowledge.
  The other subjects — conventions, the architecture and why it is shaped that way, scope, a glossary, which source wins when your sources disagree — wait as templates, and get a file the moment you say something that belongs in one.
  (On a greenfield install even the first three wait: `ai-context/general/` starts empty, and the foundation task creates each file as you settle its content.)
- `.agents/skills/` — four read-only skills (task selection advisor, adversarial reviewer, documentation auditor, knowledge digester).
- Claude Code adapters — when your repository already has `.claude/`, or when Claude Code is the assistant doing the onboarding.
  Claude Code then sees the same Cairn skills through `.claude/skills/` symlinks to `.agents/skills/`, namespaced `/cairn:*` slash commands for lifecycle controls and skills, and read-only adversarial-review and digest subagents.
  Each is a thin pointer to the canonical methodology, added only for Claude Code and never a second source of truth; if the skill symlinks are unavailable, onboarding uses copied mirrors instead and says so in the report.
- a `.gitignore` line for the local methodology-feedback log.
- assistant wiring so the router loads every session.
  With Claude Code, onboarding creates `CLAUDE.md` as `@AGENTS.md` when it is absent, or adds that import while preserving existing content when the file already exists.

Then, before onboarding finishes, it **files the highest-value knowledge your existing docs state** — your README, CONTRIBUTING, SECURITY, a `docs/` tree.
One bounded pass sweeps them into that knowledge system, presented as a single table you review in the report, so you come out of onboarding already oriented instead of facing a blank charter.
Whatever that pass cannot reach stays behind an explicit pointer plus one mining candidate, never silently filed.
It files only what a doc actually says.
A claim your code contradicts becomes a cleanup follow-up rather than fresh truth, and a requirement the code fails is put to you instead, to keep or retire.
What your docs never cover — intent, priorities, the unwritten rules — is left for you.

It does **not** install extensions; each installs separately, on explicit request.

## What You Will Be Asked

On an existing project, prepare these — especially the second:
- **Project identity** — what the project is, and what it deliberately is not where your docs already say so.
  Drafted for you from your README; you confirm or edit.
- **Hard Boundaries** — what an agent must never touch: read-only systems, data that must not be mutated, anything production.
  The agent may *suggest* candidates from evidence, but boundaries are yours to author — an agent obeys what is written, not what was assumed.
  They are written rules, not mechanical guardrails: Cairn enforces nothing at runtime, so anything that must be *impossible* rather than forbidden still needs your own access controls — permissions, sandboxes, separate credentials.
  Think about this one before you start.
- **Sanctioned Operations** — the flip side: things you *want* done without ceremony (a hobby project deploying to production from this machine, say), written as explicit grants with conditions so the agent neither refuses nor re-asks.
  Also yours to author; also fine to leave empty.
- **Validation commands** — your typecheck / test / lint / format commands, proposed from your project's own scripts; you confirm the bindings.
  This is you defining, once, what "done" means: from then on the agent's green is measured by your commands, not by its own confidence.
  Onboarding verifies its own install by resolving those bindings.
- **Routing decisions** — only if you already have AI-instruction files (see below).

You are not handed a chore list.
The highest-value knowledge your docs state is filed during onboarding itself.
What remains is captured into `ai-context/operational/candidates.md` — an interview to fill in intent and priorities, a mining candidate when one pass could not exhaust a doc-heavy tree, and genuine follow-ups like a stale-doc cleanup or another tool's rule files to consolidate.
So your first "what should we work on?" session starts oriented, with real material and no busywork.

## If Your Project Already Has AI Files

Existing `AGENTS.md`, `CLAUDE.md`, `.cursorrules`, or similar content is treated as **evidence of prior decisions, not clutter**.
The agent presents a routing table — each piece of existing content and the Cairn home it moves to (identity, boundaries, validation bindings, a General doc, or an open item) — and rewrites nothing until you approve the mapping.
Rule files that other tools still read stay in place; the duplication is flagged and a consolidation candidate is seeded.
Existing Claude-specific instructions stay in `CLAUDE.md` by default.
If `CLAUDE.md` and `AGENTS.md` conflict, onboarding reports the conflict as a repo problem or follow-up; it does not resolve the conflict by deleting your instructions.

## Claude Code Memory

Claude Code auto memory is useful for local convenience, but it does not automatically become Cairn knowledge.

Leave it in Claude memory when it is personal, local, or preference-shaped: editor habits, favorite commands, local URLs, machine setup, or temporary debugging notes.
Ingest it into Cairn when it should guide future work by any contributor or assistant: project rules, safety boundaries, sanctioned operations, validation commands, architecture decisions, domain facts, recurring implementation conventions, external-system behavior, risks, or open questions.

Ingestion happens only when you ask for it.
When Claude shows that it saved or used a memory, or when `/memory` reveals an entry that looks project-relevant, tell the assistant:

> Ingest this Claude memory entry into Cairn if it belongs there.

The assistant should then route it through Cairn's normal ingestion or task-finalization flow.
It should not copy memory into `ai-context/` silently, and Cairn should not try to sync with Claude memory automatically.

## Starting Greenfield

Cairn installs into an empty repository too, and it is at its best installed **before** the first decision is made.

> Read `<path-to-cairn-clone>/onboarding.md` and create a new project here using Knowledge Cairn.

The files are installed and staged, and committed on your approval.
The assistant then sets up the project's first piece of work — the **foundation task** — where you settle what you are building, its intended surface and smallest useful boundary, and the stack with any reasons that shape the choice.
That task deliberately stops before scaffolding: what comes next — a skeleton, a spike, a design doc, nothing yet — is yours to name, and a next move you name is captured as the next piece of work.

Next time you open a chat, Cairn is ready to discuss what you are going to build.
Think aloud or dictate — argue the stack out with the assistant, or state what you already know.
Each decision is captured with its reasoning and the rejected alternatives, so nothing lives only in the chat.
When you say `finalize`, a required read-back lets you review that capture before it lands in the knowledge base.
Boundaries are nominated as real touchables appear in the conversation — yours to author, fine to keep empty.
Validation commands remain unbound during the foundation task and bind once there is code and tooling to run them against; finalizing code work is blocked until they do — a designed backstop.
One thing not to do: do not have the stack-and-tooling conversation elsewhere before onboarding finishes.
Outside the foundation task nothing captures it, and the reasoning is lost when the chat ends.
You can stop anywhere: a next move you named stays captured as a candidate, a material foundation decision you explicitly defer becomes its own follow-up, and abandoning the task outright is a decision Cairn respects, not drift it will repair.

## Reviewing and Undoing

Onboarding is one commit: inspect it like any PR, and revert it to undo it while that commit is still the last thing you did.
Once you have worked in the repository, the revert is no longer the way out — your tasks have written knowledge that landed on top of the install, and reverting takes the wiring without them.
Uninstalling is the way out from there.

## Uninstalling

> Read `<path-to-cairn-clone>/onboarding.md` and uninstall Knowledge Cairn from this repository.

It asks one question: keep the knowledge, or remove it?
Keeping it leaves `ai-context/` exactly as it stands — your knowledge, your task history, the methodology they were written against — as an archive nothing points at any more; removing it takes the tree too.
The skills, the commands, and the router go either way.
Your own files are never touched: a skill or command you wrote stays, a section you added to `AGENTS.md` stays, and your `CLAUDE.md` keeps everything of yours, losing the one-line import Cairn put in it only when no `AGENTS.md` is left standing for it to load.
Keeping Cairn leaves the local feedback log where it is; removing asks whether to delete it or keep it, since it is untracked — deleting it is irreversible and invisible to git.
It lands as one commit, like everything else.

## Repairing and Upgrading

The onboarding procedure re-run against the clone you installed from is a **repair** — it skips what is present and restores what is missing at the version you installed: a piece of the methodology from the clone, a file of your own from your repo's history.
Your own edits to the methodology are left standing and named in the report, not asked about one by one.

Pointing at a **newer clone** runs an **upgrade** instead — one reconcile pass, not a separate mode per file.
Same idea as the short version above, pointed at the new clone and asking for an upgrade by name:

> Read `<path-to-cairn-clone>/onboarding.md` and upgrade Knowledge Cairn in this repository against that clone.

The agent classifies every installed piece by who owns it.
Your project content — identity, boundaries, validation bindings, your own knowledge files, task history — is never touched.
The methodology's own files (the lifecycle, the skills, the templates) upgrade to the new version; a local edit to one of those survives where upstream left that spot alone, rewoven and reported as standing local drift.
Where it can, the agent recovers what your copy looked like right after the last install or upgrade — from `ai-context/knowledge-cairn.md`'s provenance note, from your repo's own history, or by matching your files against the framework's release history.
That is how it tells "you changed this" apart from "the methodology changed this", instead of guessing from a single snapshot.
A genuine conflict between the two — your edit and an upstream change to the same rule — is always shown to you with a recommendation, never resolved silently and never left half-applied.

Any fresh clone works, because install is semantic rather than stateful.
A full clone beats a shallow one, and a ZIP download will not do at all: repairs and upgrades read the clone's git history to recover the payload state your repo recorded at install.

## First Run

On an existing project, `ai-context/general/` starts sparse on purpose.
It holds the rails and identity you confirmed, the stack read off your own tree, and whatever your existing docs already stated — and nothing else, because a file for knowledge you have not stated yet is a form to fill rather than knowledge to load.
It fills as you work.
State something durable about the project and ask for it to be filed, and it lands in the file it belongs in, for you to review as a diff like any other change.
The agent also watches for durable statements you did not flag and offers those once — pass, and it is not raised again in that conversation.
Nothing is owed, nothing nags, and no file sits waiting on you.
If you would rather settle it in one sitting than let it accumulate, the fill-in interview is waiting in your candidate list — it drafts from evidence and you confirm, round by round.

In a fresh session, ask the agent what to work on first (`/cairn:advise`) — on a greenfield install the foundation task is already open (unless you declined it at install), so just start talking.
Every fresh session loads the whole General tier; where code exists, its code-owned stack cache supplies system-shape orientation, and an active task resumes from its brief plus progress log.
From there the cycle is:
- **define** a task — the agent writes the brief;
- **execute** it — the agent works, keeps its notes current, verifies the result, drafts its durable-knowledge digest, and optionally recommends an independent Review;
- **finalize** it — the agent proceeds directly to applying the digest, archiving the record, resetting, and committing.

Not everything needs that cycle: a small fix is **ad-hoc** — validated and committed, no paperwork — and the agent will tell you when a request is big enough to deserve a brief.
Follow-ups the work surfaces collect as **candidates**: "save this for later" is enough, `do <slug>` picks an entry up as ad-hoc work, and `define <slug>` turns it into a task.
[README.md](README.md), Candidates, describes how that list maintains itself; nothing in the lifecycle requires ever picking one up.
That cycle, plus ad-hoc for everything small, is the whole system.

## Manual Fallback

If you prefer your own hands, the seam list in `onboarding.md` doubles as a checklist.
Copy what it names from `system/` into your repo root; `AGENTS.md` needs no editing, it ships ready.
Then, by hand, do what the install would have:
- Instantiate the three General files — copy each template to its target, fill it, and give each its `ai-context/general/index.md` row:
  - `ai-context/methodology/templates/general/charter.template.md` → `ai-context/general/charter.md`
  - `ai-context/methodology/templates/general/safety.template.md` → `ai-context/general/safety.md`
  - `ai-context/methodology/templates/general/stack.template.md` → `ai-context/general/stack.md`
- Bind your test commands in `ai-context/operational/validation.md`, in the format `ai-context/methodology/validation-policy.md` defines (see [validation-profiles/](validation-profiles/) for worked profiles per stack).
- Append the `.gitignore` line.
- Wire your assistant to read `AGENTS.md` — for Claude Code, add the `@AGENTS.md` import to `CLAUDE.md`; a tool that reads `AGENTS.md` natively needs nothing more, and any other tool needs its own wrapper.
