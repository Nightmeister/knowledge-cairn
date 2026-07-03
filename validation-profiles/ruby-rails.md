# Ruby on Rails

Teaches the **honest no-typecheck case**: Ruby has no default static check, so `fast-check` is `not applicable`, and RuboCop's autocorrect is the `normalize-code` pass.
Fills `../system/ai-context/operational/validation-commands.md` — replace the commands with your project's own.

### `normalize-code` — may rewrite code

1. `autocorrect` — `bundle exec rubocop -A`

### `verify` — read-only; the point of no return

1. `lint` — `bundle exec rubocop`
2. `test` — `bundle exec rspec`

### `normalize-docs` — may rewrite docs only

`not applicable` — no Markdown tooling in this project.

### Verify-family primitives

| Primitive | Command |
|---|---|
| **focused-test** | `bundle exec rspec <path>` |
| **fast-check** | `not applicable` — Ruby has no default static check; bind `bundle exec srb tc` if the project uses Sorbet |
| **diff-hygiene** | `git diff --check` |
