---
description: Recommend what Cairn task to work on next
argument-hint: [quick win | cleanup | verify]
---

Invoke the `task-selection-advisor` skill (`.agents/skills/task-selection-advisor/SKILL.md`).
Use **fast suggestion** (the default) for a ranked recommendation; switch to **verified selection** when `$ARGUMENTS` asks to verify, reconcile, or clean up, and apply the `quick win` / `cleanup` lens when named.
Read-only: it reports and ranks, but never selects, defines, or writes.
