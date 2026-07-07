# Python

Teaches **one tool serving two roles** — Ruff formats in `normalize` and lints in `verify` — and a **typecheck that may or may not apply**.
Fills `../system/ai-context/operational/validation.md` — replace the commands with your project's own.

## Moments

- `normalize`:
  1. `format` — `ruff format .`
  2. `lint-fix` — `ruff check --fix .`
- `verify`:
  1. `typecheck` — `mypy .`
  2. `lint` — `ruff check .`
  3. `test` — `pytest`

`mypy`, `ruff`, and `pytest` each keep a cache in the worktree (`.mypy_cache/`, `.ruff_cache/`, `.pytest_cache/`); keep them in `.gitignore` — the binding depends on it (`verify` may write only ignored artifacts).

## Primitives

- `focused-test` — `pytest -k <expr>`
- `static-check` — `mypy .`, or `not applicable` on an untyped project
