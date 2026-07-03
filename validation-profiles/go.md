# Go

Teaches **the compiler is the check**: `fast-check` is a build, `gofmt` is the one builtin formatter, and there is no separate linter — `go vet` verifies.
Fills `../system/ai-context/operational/validation-commands.md` — replace the commands with your project's own.

### `normalize-code` — may rewrite code

1. `format` — `gofmt -w .`

### `verify` — read-only; the point of no return

1. `vet` — `go vet ./...`
2. `test` — `go test ./...`

### `normalize-docs` — may rewrite docs only

`not applicable` — no Markdown tooling in this project.

### Verify-family primitives

| Primitive | Command |
|---|---|
| **focused-test** | `go test ./<pkg>/` |
| **fast-check** | `go build ./...` |
| **diff-hygiene** | `git diff --check` |
