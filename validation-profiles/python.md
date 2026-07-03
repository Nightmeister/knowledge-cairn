# Python

Teaches **one tool serving two roles** — Ruff formats in `normalize-code` and lints in `verify` — and a **typecheck that may or may not apply**.
Fills `../system/ai-context/operational/validation-commands.md` — replace the commands with your project's own.

### `normalize-code` — may rewrite code

1. `format` — `ruff format .`
2. `lint-fix` — `ruff check --fix .`

### `verify` — read-only; the point of no return

1. `typecheck` — `mypy .`
2. `lint` — `ruff check .`
3. `test` — `pytest`

### `normalize-docs` — may rewrite docs only

`not applicable` — no Markdown tooling in this project.
Bind a docs formatter here (for example `mdformat`) if you add one.

### Verify-family primitives

| Primitive | Command |
|---|---|
| **focused-test** | `pytest -k <expr>` |
| **fast-check** | `mypy .` — or `not applicable` on an untyped project |
| **diff-hygiene** | `git diff --check` |
