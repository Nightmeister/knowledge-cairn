# Validation Profiles

Worked validation bindings for common stacks — fills for `../system/ai-context/operational/validation.md`, in the binding format `../system/ai-context/methodology/validation-policy.md` defines.

These are reference sheets, not part of the installed system: nothing here is copied into an adopted project.
During onboarding your assistant reads the closest profile from this clone to propose your bindings; you copy the nearest one, adjust the commands to what your project actually runs, and record an explicit `not applicable` wherever a moment or primitive does not fit — an explicit not-applicable beats a guess.

Each profile fills the same two moments (`normalize` → `verify`) and the two bindable verify-family primitives (`focused-test`, `static-check`); each is chosen to teach one decision.
The model binding is a single entry per moment — one project-owned runner target — with the multi-entry forms below for projects that have no runner to compose one:
- `node-typescript.md` — the full multi-tool split: a formatter and a linter as separate normalize entries, a typechecker separate from the tests.
- `python.md` — one tool serving two roles, and a typecheck that may or may not apply.
- `ruby-rails.md` — the honest no-typecheck case: `static-check` is not applicable, and autocorrect is the normalizer.
- `go.md` — the compiler is the check: `static-check` is a build, with one builtin formatter and no separate linter.
- `c-cpp.md` — build-system-native: the natural home of the runner-target form, where a moment binds a single `make`/`ctest` target.
