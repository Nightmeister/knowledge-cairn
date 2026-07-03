# Archive

This directory contains finalized task-progress evidence for tasks that moved through the accepted `../operational/task-brief.md` lifecycle.

Archive files are not part of the default context-loading set.
Do not load this directory by default for planning or implementation.

Use these files only when investigating why a prior implementation, documentation change, discovery, or project decision happened.
They preserve finalized task-progress evidence after `../operational/task-progress.md` has moved on to a newer accepted task.
They are not default context and they are not doctrine.

Each entry also preserves the finalized task's contract — the objective, scope, acceptance criteria, and Base Commit from `../operational/task-brief.md` — because the live brief is reset at Finalization and may never be committed on its own; the archive entry is that contract's only durable record.

Do not rewrite existing archive entries to match current file names, lifecycle terminology, or documentation conventions.
Entries should preserve the names and wording that were true when the task was completed unless the user explicitly asks to reinterpret or normalize them.

Durable rules belong in `../general/`.
Durable discoveries belong in `../situational/`.
Current planning and task-progress state belongs in `../operational/`.

## File Naming

Create one file per completed accepted `../operational/task-brief.md` lifecycle task using this format:

```text
YYMMDDhhmm-<task-slug>[--<optional-tail>].md
```

Rules:

- Use a two-digit year, month, day, hour, and minute.
- Do not insert a dash between the date and time portions.
- Use `0000` for the time when only a date is known.
- `<task-slug>` is the brief's slug; the timestamp disambiguates recurring slugs.
- The optional tail — separated by a double dash, so the slug stays mechanically extractable — adds a few kebab words of context for humans scanning the directory.
- Keep the whole filename at 80 characters or fewer, so directory listings and index rows do not wrap.
- Use a short semantic task description after the timestamp.
- Use lowercase kebab-case for the semantic description.

Example:

```text
2606281200-add-payments-import-slice.md
```

## Index

The ledger of finalized tasks lives in `index.md`.
Finalization appends one row there per completed task.
Rows are normally newest-last, but row order is not authoritative; the filename timestamp and row contents identify the record.
