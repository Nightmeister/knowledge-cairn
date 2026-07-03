---
description: Define a Cairn task from a candidate slug (enters Definition)
argument-hint: [slug]
---

Enter the Cairn Definition phase for the candidate `$ARGUMENTS`.
Resolve the slug against `ai-context/operational/candidates.md`, then follow Definition in `ai-context/task-lifecycle.md`.
Definition requires a clean worktree — check `git status --short` before writing the brief, and stop if it is dirty.
If `$ARGUMENTS` is empty, run `/cairn:candidates` first to pick a slug.
