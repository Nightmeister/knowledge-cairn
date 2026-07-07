# AGENTS.md

This repository uses Knowledge Cairn: `ai-context/` is the durable operating manual for AI-assisted work.

This file is the always-loaded router, and it carries routing only — load directives, dispatch keys, and the skills trigger table.
Knowledge, conventions, and previews of rules owned elsewhere live in the files it routes to, never here.
The methodology here applies as written.

## Required Startup Context

For every non-trivial prompt — a **trivial** one cannot lead to planning, repository inspection, or a file change (a bare acknowledgment, a pure meta-question) — read these first, the brief before the rest:
- `ai-context/operational/task-brief.md` — the active task, or a placeholder; if it holds an active task, weigh the user's message against the brief (is it that task's work, or not?) and act in that frame, not as if no task were open.
- `ai-context/operational/task-progress.md` — in-flight execution notes, or a placeholder.
- every file in `ai-context/methodology/startup/` — the always-loaded methodology: the knowledge model, the evidence hierarchy, the General catalog, and the previews of rules whose owners load later.
- `ai-context/general/index.md` — the General knowledge the project has.

Then load every General file `ai-context/general/index.md` lists — the whole always-loaded tier — before any selection.

Then select durable context on top of them:
- an active brief's Required Context — read each file it names;
- for work beyond the brief, or with no active task, load the Situational files whose Use When matches — read `ai-context/situational/index.md` which is the selection surface;
- never bulk-load `ai-context/situational/` or `ai-context/archive/`.

Then route by frame — the brief read above decides:
- an active task — or `define` opening one — → also load `ai-context/methodology/task-lifecycle.md` — the lifecycle (Selection → Definition → Execution → Finalization) and its chat gates; off-brief requests during a task are its guard's case (Off-Brief Requests);
- no active task, file-changing work — including `do <slug>` picking up a candidate — → also load `ai-context/methodology/ad-hoc.md`;
- filing a handed-over document → also load `ai-context/methodology/ingestion.md`, in either frame;
- a skill trigger phrase → the Skills table below; each `SKILL.md` carries its own read set;
- otherwise trivial or read-only → nothing further.

`do <slug>` / `define <slug>` resolve against `ai-context/operational/candidates.md`, from any chat; matching no stored slug, that shortcut is ordinary language, not an invocation — but a prompt that describes new work to take up still routes by intent to Definition or ad-hoc.

## Project Knowledge

This file routes; the project's own knowledge lives in the always-loaded `ai-context/general/` and loaded by selection `ai-context/situational/`; a statement worth keeping belongs there rather than here.
When a validation moment or verify-family primitive runs, read `ai-context/methodology/validation-policy.md` for the moment's contract and `ai-context/operational/validation.md` for the build/test command bound to it.

## Skills

Local repo skills live under `.agents/skills/`.
Invoke a skill on its trigger phrases; each skill's full guardrails and read-only constraints live in its `SKILL.md`.
Invoking or dispatching one requires reading its `SKILL.md` first — the invoker's own duties (dispatch contents, report handling) live there too.
A dispatched skill runs in its own frame: it follows only its `SKILL.md`'s Required Context, which names every file that frame needs — it does not re-run Required Startup Context, and reading `AGENTS.md` there supplies the routing, not the project's knowledge.

| Skill | Invoke when the user says… | Role | Note |
|---|---|---|---|
| `task-selection-advisor` | `cairn:advise`, or advise on / recommend / review / analyze candidates, or what to work on next | read-only Selection evidence review; does not define a task or mutate operational files | Runs only on explicit request. |
| `adversarial-reviewer` | `cairn:review`, or adversarial review / pre-finalization review / review this before Finalization | read-only adversarial review; report only, no edits | User-invoked: only the user's explicit request dispatches it, including one made from the post-digest actual-delta recommendation (defined in `ai-context/methodology/adversarial-review.md`). |
| `knowledge-digester` | `cairn:digest`, or draft / produce the durable-knowledge digest before finalize | read-only, fresh-context pass that drafts the digest (capture / supersede / contradict) and reports only | — |
| `documentation-auditor` | `cairn:audit`, or audit documentation / check docs against code / find documentation discrepancies | out-of-cycle doc-integrity audit; distinct from Finalization | Runs only on explicit request. |
