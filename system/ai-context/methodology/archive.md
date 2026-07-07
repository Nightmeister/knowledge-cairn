# Archive

## Purpose

The Archive contains finalized task-progress evidence for tasks that moved through the accepted `../operational/task-brief.md` lifecycle.

Do not load the Archive directory by default for planning or implementation.

Use these files only when investigating why a prior implementation, documentation change, discovery, or project decision happened.
They are not doctrine.

Each entry also preserves the finalized task's contract from `../operational/task-brief.md`: the objective, scope, acceptance criteria, and Base Commit.
The live brief is reset at Finalization and may never be committed on its own, so the Archive entry is that contract's only durable record.

Do not rewrite existing Archive entries to match current file names, lifecycle terminology, or documentation conventions.
Entries preserve the names and wording that were true when the task was completed unless the user explicitly asks to reinterpret or normalize them.

## File Naming

One file per completed accepted `../operational/task-brief.md` lifecycle task, in this format:

```text
YYMMDDhhmm-<task-slug>[--<optional-tail>].md
```

Example:

```text
2606281200-add-payments-import-slice.md
```

The naming rules live in `finalization.md` (the Create the task Archive record step), where the files are created; this format line is the decode key for browsing the directory.

## Index

The ledger of finalized tasks lives in `../archive/index.md`.
Rows are normally newest-last, but row order is not authoritative; the filename timestamp and row contents identify the record.
