---
description: Recommend what Cairn task to work on next
argument-hint: [quick win | cleanup | verify]
disable-model-invocation: true
---

Invoke the `task-selection-advisor` skill (`.agents/skills/task-selection-advisor/SKILL.md`).
Ask what to work on next, passing `$ARGUMENTS` as part of the request: the skill reads its mode and its ranking lens from what the request asks for (`.agents/skills/task-selection-advisor/SKILL.md`, Modes).
