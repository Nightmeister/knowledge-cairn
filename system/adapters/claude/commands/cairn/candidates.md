---
description: List the Cairn task candidates (slugs + one-line descriptions) for pickup
---

Invoke the `task-selection-advisor` skill in its **list** mode (`.agents/skills/task-selection-advisor/SKILL.md`, Modes): emit the live candidate slugs from `ai-context/operational/candidates.md` with their one-line descriptions, in file order.
Do not rank and do not verify — that is `/cairn:advise`.
Read-only: never select, define, or write.
