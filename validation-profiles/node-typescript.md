# Node / TypeScript

Teaches the **full multi-tool split**: a formatter and a linter as separate `normalize` entries, and a typechecker that verifies separately from the tests.
Fills `../system/ai-context/operational/validation.md` — replace the commands with your project's own.

## Moments

- `normalize`:
  1. `format` — `npx prettier --write .`
  2. `lint-fix` — `npx eslint --fix .`
- `verify`:
  1. `typecheck` — `npx tsc --noEmit`
  2. `test` — `npx vitest run`

## Primitives

- `focused-test` — `npx vitest run <path>`
- `static-check` — `npx tsc --noEmit`

## Scoping the Formatter

Prettier over `.` reformats the Cairn tree too; keep a `.prettierignore` excluding Cairn's own paths so it never rewrites Cairn's docs:

```text
ai-context/
AGENTS.md
CLAUDE.md
.agents/
.claude/commands/cairn/
.claude/agents/cairn-*.md
.claude/skills/adversarial-reviewer/
.claude/skills/documentation-auditor/
.claude/skills/knowledge-digester/
.claude/skills/task-selection-advisor/
```

The `.claude/skills/` entries bite only where the install copied skill mirrors because symlinks were unavailable; a symlinked mirror resolves into `.agents/`, already excluded.
Everything else under `.claude/` is the project's own and stays in scope for the formatter.
