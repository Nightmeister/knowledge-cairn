# Operational Index

Operational's resident files — the current working state for planning and implementation.
This is a fixed, framework-owned manifest (the tier's file set does not grow per project).
The lifecycle policy that reads and writes these files lives in `../methodology/task-lifecycle.md`.

| File | Purpose |
|---|---|
| `candidates.md` | the standing list of candidates (follow-ups discovered in Cairn-tracked work), captured functionally — advisory Selection input, not the project's authoritative backlog |
| `task-brief.md` | the accepted task definition, or a placeholder when no bounded task is active |
| `task-progress.md` | living execution notes for the task brief, or a placeholder when no task is active |
| `task-digest.md` | the durable-knowledge digest, drafted at the Execution → Finalization boundary, or a placeholder when no task is active |
| `validation.md` | the project's validation bindings — the commands bound to each moment and verify-family primitive; the contracts and binding format live in `../methodology/validation-policy.md` |
| `digest-annex/` | directory for whole files pending promotion |
