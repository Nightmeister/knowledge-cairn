---
description: Pick up a Cairn candidate as ad-hoc work (no brief)
argument-hint: [slug]
disable-model-invocation: true
---

Pick up the candidate `$ARGUMENTS` as ad-hoc work, following `ai-context/methodology/ad-hoc.md`.
Resolve the slug against `ai-context/operational/candidates.md`; do not open a task brief.
If `$ARGUMENTS` is empty, present the candidate list via the `task-selection-advisor`'s **list** mode (`.agents/skills/task-selection-advisor/SKILL.md`, Modes) and ask which slug to pick up.
