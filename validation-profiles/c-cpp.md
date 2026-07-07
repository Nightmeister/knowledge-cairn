# C / C++

Teaches the **build-system-native** shape: no script-runner, so the commands are build-system targets, and `static-check` is the compiler itself.
This is the natural home of the **runner-target form** — when a moment would hold several commands, bind it to one target instead (see the note below).
Fills `../system/ai-context/operational/validation.md` — replace the commands with your project's own.

## Moments

- `normalize`:
  1. `format` — `clang-format -i $(git ls-files '*.c' '*.h' '*.cpp' '*.hpp')`
- `verify`:
  1. `build` — `cmake --build build`
  2. `test` — `ctest --test-dir build`

`cmake --build build` writes the `build/` tree; keep `build/` in `.gitignore` — the binding depends on it (`verify` may write only ignored artifacts).

## Primitives

- `focused-test` — `ctest --test-dir build -R <name>`
- `static-check` — `cmake --build build` — the compiler is the check

## The Runner-Target Form

When a moment would hold several commands, the recommended form is a single target that your build system owns, bound as one entry.
For example, a project with a `check` target binds `verify` to it:
- `verify`:
  1. `check` — `cmake --build build --target check`

The target sequences the build and the tests; the moment stays a single, honest entry.
