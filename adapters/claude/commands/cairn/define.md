---
description: Define a Cairn task from a candidate slug (enters Definition)
argument-hint: [slug]
disable-model-invocation: true
---

Resolve the slug `$ARGUMENTS` against `ai-context/operational/candidates.md`.
If its entry names a pickup procedure to follow (as the knowledge-seeding interview does), follow that — it may keep the work ad-hoc `do` rather than opening a task.
Otherwise enter the Cairn Definition phase: follow Definition in `ai-context/methodology/task-lifecycle.md`.
If `$ARGUMENTS` is empty, present the candidate list via the `task-selection-advisor`'s **list** mode (`.agents/skills/task-selection-advisor/SKILL.md`, Modes) and ask which slug to define.
