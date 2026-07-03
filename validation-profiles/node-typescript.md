# Node / TypeScript

Teaches the **full multi-tool split**: a formatter and a linter as separate `normalize-code` entries, and a typechecker that verifies separately from the tests.
Fills `../system/ai-context/operational/validation-commands.md` — replace the commands with your project's own.

### `normalize-code` — may rewrite code

1. `format` — `npx prettier --write .`
2. `lint-fix` — `npx eslint --fix .`

### `verify` — read-only; the point of no return

1. `typecheck` — `npx tsc --noEmit`
2. `test` — `npx vitest run`

### `normalize-docs` — may rewrite docs only

1. `format-docs` — `npx prettier --write "**/*.md"`

### Verify-family primitives

| Primitive | Command |
|---|---|
| **focused-test** | `npx vitest run <path>` |
| **fast-check** | `npx tsc --noEmit` |
| **diff-hygiene** | `git diff --check` |
