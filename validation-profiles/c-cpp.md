# C / C++

Teaches the **build-system-native** shape: no script-runner, so the commands are build-system targets, and `fast-check` is the compiler itself.
This is the natural home of the **runner-target form** — when a moment would hold several commands, bind it to one target instead (see the note below).
Fills `../system/ai-context/operational/validation-commands.md` — replace the commands with your project's own.

### `normalize-code` — may rewrite code

1. `format` — `clang-format -i $(git ls-files '*.c' '*.h' '*.cpp' '*.hpp')`

### `verify` — read-only; the point of no return

1. `build` — `cmake --build build`
2. `test` — `ctest --test-dir build`

### `normalize-docs` — may rewrite docs only

`not applicable` — no Markdown tooling in this project.

### Verify-family primitives

| Primitive | Command |
|---|---|
| **focused-test** | `ctest --test-dir build -R <name>` |
| **fast-check** | `cmake --build build` — the compiler is the check |
| **diff-hygiene** | `git diff --check` |

### The runner-target form

When a moment would hold several commands, the recommended form is a single target that your build system owns, bound as one entry.
For example, a project with a `check` target binds `verify` to it:

1. `check` — `cmake --build build --target check`

The target sequences the build and the tests; the moment stays a single, honest entry.
