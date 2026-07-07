# Ruby on Rails

Teaches the **honest no-typecheck case**: Ruby has no default static check, so `static-check` is `not applicable`, and RuboCop's autocorrect is the `normalize` pass.
Fills `../system/ai-context/operational/validation.md` — replace the commands with your project's own.

## Moments

- `normalize`:
  1. `autocorrect` — `bundle exec rubocop -A`
- `verify`:
  1. `lint` — `bundle exec rubocop`
  2. `test` — `bundle exec rspec`

## Primitives

- `focused-test` — `bundle exec rspec <path>`
- `static-check` — `not applicable` — Ruby has no default static check; bind `bundle exec srb tc` if the project uses Sorbet
