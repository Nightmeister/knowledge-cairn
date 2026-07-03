# Adopting Knowledge Cairn

What onboarding will do to your repository, what you will be asked, and how to stay in control.
The mechanics live in `system/onboarding.md` — your assistant follows that procedure; this page is for you.

## The short version

1. Clone Knowledge Cairn somewhere next to your project.
2. Open your AI assistant in **your project's root** and paste:

   > Read `<path-to-clone>/system/onboarding.md` and onboard Knowledge Cairn into this repository.
   > You drive; ask me what you need.

3. Answer one short round of questions.
   Review the proposed changes.
   Approve the commit.

## Starting greenfield

Cairn installs into an empty repository too, and it is at its best installed **before** the first decision is made.

> Read `<path-to-clone>/system/onboarding.md` and create a new project here using Knowledge Cairn.
> You drive; ask me what you need.

The files are installed and staged, and committed on your approval.
The assistant then sets up the project's first piece of work — Cairn calls it the **initiation task** — where you settle the foundations together: what you are building, on which stack, what the first skeleton looks like.

Next time you open a chat, Cairn is ready to discuss what you are going to build.
Think aloud or dictate — argue the stack out with the assistant, or state what you already know: each decision is captured with its reasoning and the rejected alternatives, so nothing lives only in the chat, and everything lands in the knowledge base in one reviewed step when you say `finalize`.
Boundaries are nominated as real touchables appear in the conversation — yours to author, fine to keep empty.
Validation commands bind inside the task, once there is code to run them against; finalizing code work is blocked until they do — a designed backstop.
One thing not to do: do not have the stack-and-tooling conversation elsewhere before onboarding finishes.
Outside the initiation task nothing captures it, and the reasoning is lost when the chat ends.
You can stop anywhere: whatever the task did not reach becomes follow-up candidates, and abandoning it outright is a decision Cairn respects, not drift it will repair.

## What it will do

The agent works under fixed ground rules: it surveys your repository read-only first, proposes every change before writing it, stops to ask about anything it cannot classify, and commits nothing without your approval.
Everything lands as **one commit**, so undo is one revert.

It installs:

- `AGENTS.md` — the always-loaded router, with your answers filled into its project seams (identity, boundaries, stack) and a provenance note recording the installed Cairn version and its canonical source (never a local path);
- `ai-context/` — the knowledge system: placeholder task files, generic General starting points (a project charter, a system map, conventions, an evidence hierarchy, scope, a glossary — real content you edit to your project, not empty stubs), a `boundaries` file filled from your safety answers, and empty indexes that fill as work produces durable knowledge;
- `.agents/skills/` — three read-only skills (task selection advisor, adversarial reviewer, documentation auditor);
- Claude Code adapters — when your repository already has `.claude/`, or when Claude Code is the assistant doing the onboarding.
  Claude Code then sees the same Cairn skills through `.claude/skills/` symlinks to `.agents/skills/`, namespaced `/cairn:*` slash commands for the lifecycle gates and verbs, and a read-only adversarial-review subagent.
  Each is a thin pointer to the canonical methodology, added only for Claude Code and never a second source of truth; if the skill symlinks are unavailable, onboarding uses copied mirrors instead and says so in the report.
- a `.gitignore` line for the local methodology-feedback log;
- assistant wiring so the router loads every session.
  With Claude Code, onboarding creates `CLAUDE.md` as `@AGENTS.md` when it is absent, or adds that import while preserving existing content when the file already exists.

Then, before onboarding finishes, it **files what your existing docs already state** — your README, CONTRIBUTING, SECURITY, a `docs/` tree — sweeping them into that knowledge system as one table you review in the report, so you come out of onboarding already oriented instead of facing a blank charter.
It files only what a doc actually says; a claim that contradicts your current code becomes a cleanup follow-up, not fresh truth, and what your docs never cover — intent, priorities, the unwritten rules — is left for you.

It does **not** install: the rationale doc (add it later if you ever want to modify the methodology in place — the router's provenance section says where to get it) or any extension (each installs separately, on explicit request).

## What you will be asked

On an existing project, prepare these — especially the second:

- **Project identity** — what the project is and is not.
  Drafted for you from your README; you confirm or edit.
- **Hard boundaries** — what an agent must never touch: read-only systems, data that must not be mutated, anything production.
  The agent may *suggest* candidates from evidence, but boundaries are yours to author — an agent obeys what is written, not what was assumed.
  They are written rules, not mechanical guardrails: Cairn enforces nothing at runtime, so anything that must be *impossible* rather than forbidden still needs your own access controls — permissions, sandboxes, separate credentials.
  Think about this one before you start.
- **Sanctioned operations** — the flip side: things you *want* done without ceremony (a hobby project deploying to production from this machine, say), written as explicit grants with conditions so the agent neither refuses nor re-asks.
  Also yours to author; also fine to leave empty.
- **Validation commands** — your typecheck / test / lint / format commands, proposed from your project's own scripts; you confirm the bindings.
  This is you defining, once, what "done" means: from then on the agent's green is measured by your commands, not by its own confidence.
- **Routing decisions** — only if you already have AI-instruction files (see below).

You are not handed a chore list: what your existing docs state is filed during onboarding itself, and only what no doc covers — an interview to fill in intent and priorities, plus genuine follow-ups like a stale-doc cleanup or another tool's rule files to consolidate — is captured into `ai-context/operational/candidates.md`.
So your first "what should we work on?" session starts oriented, with real material and no busywork.

## If your project already has AI files

Existing `AGENTS.md`, `CLAUDE.md`, `.cursorrules`, or similar content is treated as **evidence of prior decisions, not clutter**.
The agent presents a routing table — each piece of existing content and the Cairn home it moves to (identity, boundaries, validation bindings, a General doc, or an open item) — and rewrites nothing until you approve the mapping.
Rule files that other tools still read stay in place; the duplication is flagged and a consolidation candidate is seeded.
Existing Claude-specific instructions stay in `CLAUDE.md` by default.
If `CLAUDE.md` and `AGENTS.md` conflict, onboarding reports the conflict as a repo problem or follow-up; it does not resolve the conflict by deleting your instructions.

## Claude Code memory

Claude Code auto memory is useful for local convenience, but it does not automatically become Cairn knowledge.

Leave it in Claude memory when it is personal, local, or preference-shaped: editor habits, favorite commands, local URLs, machine setup, or temporary debugging notes.
Ingest it into Cairn when it should guide future work by any contributor or assistant: project rules, safety boundaries, sanctioned operations, validation commands, architecture decisions, domain facts, recurring implementation conventions, external-system behavior, risks, or open questions.

Ingestion happens only when you ask for it.
When Claude shows that it saved or used a memory, or when `/memory` reveals an entry that looks project-relevant, tell the assistant:

> Ingest this Claude memory entry into Cairn if it belongs there.

The assistant should then route it through Cairn's normal ingestion or task-finalization flow.
It should not copy memory into `ai-context/` silently, and Cairn should not try to sync with Claude memory automatically.

## Reviewing, undoing, repairing, upgrading

Onboarding is one commit: inspect it like any PR, revert it to undo it.
The same procedure re-run is a **repair** — it skips what is present, applies what is missing, and asks about what diverged.

Pointing at a **newer clone** runs an **upgrade** instead — one reconcile pass, not a separate mode per file.
Same idea as the short version above, pointed at the new clone and asking for an upgrade by name:

> Read `<path-to-clone>/system/onboarding.md` and upgrade Knowledge Cairn in this repository against that clone.
> You drive; ask me what you need.

The agent classifies every installed piece by who owns it: your project content (identity, boundaries, validation bindings, your own knowledge files, task history) is never touched, while the methodology's own files (the lifecycle, the skills, the templates) upgrade to the new version — and a local edit to one of those is treated as drift to bring back in line, not as content to preserve.
Where it can, the agent recovers what your copy looked like right after the last install or upgrade — from the router's provenance note, or from your repo's own history — so it can tell "you changed this" apart from "the methodology changed this" instead of guessing from a single snapshot.
A genuine conflict between the two — your edit and an upstream change to the same rule — is always shown to you with a recommendation, never resolved silently and never left half-applied.
Any fresh clone works — install is semantic, not stateful — though a full clone is very much preferred to a shallow one or a ZIP download: upgrades read the clone's git history to recover the payload state your repo recorded at install.

## First run

The starting points under `ai-context/general/` install generic, and onboarding's document sweep fills what your existing docs already state; the rest is yours to make true.
The best first hour you can spend is filling in what no doc holds — what this project is really for, how code is actually written here, who wins when sources disagree — by editing the files directly, telling the agent in chat and reviewing the diff, or picking up the fill-in interview waiting in your candidate list.
Nothing forces this, and every file works unfilled — but everything an agent does later is only as oriented as these files make it.

In a fresh session, ask the agent to recommend a first task — on a greenfield install the initiation task is already open, so just start talking.
From there the cycle is: **define** a task (the agent writes the brief), **execute** it (the agent works and keeps its notes current), **finalize** it (say `finalize`; the agent promotes durable knowledge, archives the record, resets, and commits).
Not everything needs that cycle: a small fix is **ad-hoc** — validated and committed, no paperwork — and the agent will tell you when a request is big enough to deserve a brief.
Follow-ups the work surfaces collect as **candidates** — a lightweight list the work itself grows; "save this for later" is enough, and vague is fine, because the agent reconciles each entry against evidence when it next matters.
The list is advisory input for "what should we work on?", not your issue tracker: `do <slug>` picks an entry up as ad-hoc work, `define <slug>` turns it into a task.
The agent prunes the list as work completes — you never tidy it by hand — and deleting a candidate is a decision that sticks.
The whole mechanism is optional: nothing in the lifecycle requires ever picking up a candidate.
That cycle, plus ad-hoc for everything small, is the whole system.

## Manual fallback

No agent, or you prefer your own hands: the seam list in `system/onboarding.md` doubles as a checklist.
Copy what it names from `system/` into your repo root, fill the `<!-- FILL IN -->` sections of `AGENTS.md`, bind your commands in `ai-context/operational/validation-commands.md` (see [validation-profiles/](validation-profiles/) for worked profiles per stack), append the `.gitignore` line, and wire your assistant at `AGENTS.md`.
