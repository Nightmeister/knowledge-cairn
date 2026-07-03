# Validation Profiles

Worked validation bindings for common stacks — the fill-in counterpart to the blank template in `../system/ai-context/operational/validation-commands.md`.

These are reference sheets, not part of the installed system: nothing here is copied into an adopted project.
During onboarding your assistant reads the closest profile from this clone to propose your bindings; you copy the nearest one, adjust the commands to what your project actually runs, and record an explicit `not applicable` wherever a moment or primitive does not fit — an explicit not-applicable beats a guess.

Each profile fills the same three moments (`normalize-code` → `verify` → `normalize-docs`) and the verify-family primitives (`focused-test`, `fast-check`, `diff-hygiene`), and each is chosen to teach one decision:

- `node-typescript.md` — the full multi-tool split: a formatter and a linter as separate normalize entries, a typechecker separate from the tests.
- `python.md` — one tool serving two roles, and a typecheck that may or may not apply.
- `ruby-rails.md` — the honest no-typecheck case: `fast-check` is not applicable, and autocorrect is the normalizer.
- `go.md` — the compiler is the check: `fast-check` is a build, with one builtin formatter and no separate linter.
- `c-cpp.md` — build-system-native: the natural home of the runner-target form, where a moment binds a single `make`/`ctest` target.
