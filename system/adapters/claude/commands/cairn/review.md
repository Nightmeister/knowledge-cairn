---
description: Adversarial pre-Finalization review of the active Cairn task
---

Run an adversarial review of the active task by dispatching the `cairn-adversarial-reviewer` subagent — independent, read-only, preferably a different model (`.agents/skills/adversarial-reviewer/SKILL.md`).
It scopes the whole task delta from the brief's Base Commit (`ai-context/task-lifecycle.md`, Review Gate) and reports only — no edits, no Finalization.
If sub-agent dispatch is unavailable, follow the skill's inline fallback: notify the user and offer an explicitly marked inline review, never a silent skip.
