# Go

Teaches **the compiler is the check**: `static-check` is a build, `gofmt` is the one builtin formatter, and there is no separate linter — `go vet` verifies.
Fills `../system/ai-context/operational/validation.md` — replace the commands with your project's own.

## Moments

- `normalize`:
  1. `format` — `gofmt -w .`
- `verify`:
  1. `vet` — `go vet ./...`
  2. `test` — `go test ./...`

## Primitives

- `focused-test` — `go test ./<pkg>/`
- `static-check` — `go build ./...`
