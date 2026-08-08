# Knowledge Cairn Index Testing

The Index has separate checks for executable correctness, canonical extension lifecycle behavior, and retrieval outcomes.
None substitutes for the others.
These are maintainer checks and never part of Install, Repair, or Upgrade.

## Executable Checks

Run the Rust checks from the framework repository root:

```bash
cargo fmt --manifest-path extensions/index/payload/tools/cairn-index/Cargo.toml -- --check
cargo clippy --manifest-path extensions/index/payload/tools/cairn-index/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path extensions/index/payload/tools/cairn-index/Cargo.toml --locked
```

## Extension Lifecycle Acceptance

Run `python3 extensions/index/tests/extension_lifecycle.py` from the framework repository root.

The harness creates disposable adopted repositories from `../../system/` and exercises the canonical seam contract in `README.md`.
It verifies a fresh packaged-source build that installs no source tree, first-use `related` and `update` rebuilds, an idempotent second install, repair of a missing binary, guide, core seam, and ignore entry, preservation of user configuration, evaluation gold, and unrelated ignore entries during repair, the active-writer stop, clean uninstall, optional retention of user-authored evaluation gold, and an ambiguous-anchor stop before any write.
The harness separately runs the installed binary's `version`, first-use `related`, first-use `update`, `verify`, and `eval run` commands inside the disposable repository.

This harness proves behavior against pristine core and the deliberately introduced fixture drift it names.
It does not prove that an AI installer will classify every possible user rewrite correctly; arbitrary semantic drift remains a field acceptance case governed by `../README.md`.

## Retrieval Evaluation

Follow `EVALUATION.md` for performance, retrieval quality, local workflow correlation, and the controlled task-level comparison.
Passing the executable and lifecycle checks confirms the implementation and canonical seam behavior, but it does not establish an end-to-end productivity claim.
