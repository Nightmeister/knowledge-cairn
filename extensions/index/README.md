# Knowledge Cairn Index

Knowledge Cairn Index is an optional, repository-local lexical index for project knowledge and source code, designed first for AI-agent use through `cairn-index`.
It is an agent-first, disposable evidence projection and decision-support layer that minimizes the commands, repository reads, returned context, and time an agent needs to reach current evidence.
Its intent commands provide fast, explainable routing while Markdown, source code, and Git remain authoritative.

The extension never accepts, promotes, rewrites, or semantically merges durable knowledge.
Deleting `.cairn/index/` removes only derived data and loses no project knowledge.

Target-project path resolution is defined in `../README.md`.
Paths under `payload/` and `assets/` identify source files inside this extension directory.

## Prerequisites

- Installation requires Rust 1.75 or newer with Cargo and builds the executable from this extension package in a temporary build directory.
- Git is recommended for repository discovery and ignore handling, but indexing and updates also work in a non-Git working tree.
- The target project has an installed Knowledge Cairn system with the semantic anchors in the Seam List below.
- The installer can add a repository-local binary under `.cairn/bin/`; no service, daemon, database, Docker runtime, or network connection is required after installation.

## Installed Footprint

The install copies `payload/ai-context/methodology/index-extension.md` to target `ai-context/methodology/index-extension.md`.
It installs target `.cairn/index.toml`, `.cairn/.gitignore`, and `.cairn/eval/queries.yaml` from the corresponding files under `assets/` when the target files do not already hold user configuration or evaluation targets.
It builds `payload/tools/cairn-index/` outside the target project and installs only the resulting executable as `.cairn/bin/cairn-index` on Unix or `.cairn/bin/cairn-index.exe` on Windows.
Installed guidance resolves `.cairn/bin/cairn-index` to that platform path without depending on `PATH` configuration.

The installer applies every core edit from the Seam List semantically and additively.
Fresh core remains unaware of this extension because every routed instruction is installed and removed by this package.

## Install

1. Read the full Seam List and the actual target files at every anchor.
2. Follow `../README.md`, Install Procedure, to classify every seam as already present, cleanly applicable, or ambiguous.
3. Run `rustc --version` and `cargo --version` without installing or changing the toolchain.
4. When Rust 1.75 or newer with Cargo is unavailable, ask the user to choose whether to provide or select that toolchain and resume, or leave the extension uninstalled, and wait for the answer before writing extension files or core seams.
5. Copy `payload/ai-context/methodology/index-extension.md` to target `ai-context/methodology/index-extension.md` without overwriting a user-modified installed copy.
6. Before writing `.cairn/index.toml`, inspect the repository's actual source, test, generated, dependency, and vendor roots.
7. Propose the exact `knowledge.include`, `knowledge.exclude`, `code.include`, and `code.exclude` globs, name any directory whose treatment is uncertain, and ask the user to confirm or correct the proposal.
8. Wait for that answer before writing `.cairn/index.toml`; the install request itself does not confirm guessed source coverage.
9. Install the confirmed `.cairn/index.toml`, `.cairn/.gitignore`, and `.cairn/eval/queries.yaml`; merge ignore entries by meaning and preserve existing configuration and gold targets.
10. Create a temporary build directory outside the target project, run `cargo build --manifest-path payload/tools/cairn-index/Cargo.toml --locked --release --target-dir <temporary-build-directory>` from this extension directory, copy the generated executable to `.cairn/bin/cairn-index` on Unix or `.cairn/bin/cairn-index.exe` on Windows, and remove the temporary directory.
11. Apply Seams 2–5 to the actual core text and report every applied seam, the confirmed source coverage, any recognized drift, the Rust build outcome, and any deferred ambiguity.

Source tests, formatters, linters, and retrieval evaluation are maintainer checks, never Install, Repair, or Upgrade steps.
During Install, the Cargo build is the only executable check; do not run the installed binary.

The install is complete only when each detect signature is present exactly once by meaning and the executable built from the packaged source is present at its platform path.
When the local build fails despite Rust 1.75 or newer with Cargo, report the failure and stop.
When the user chooses to leave the extension uninstalled at step 4, stop before changing the target project; Index availability never gates core Cairn.

## Repair

Repair repeats Install against actual state and treats already-present seams as idempotent; its unavailable-toolchain choice leaves the existing installation unrepaired rather than uninstalled.
Rebuild the binary when it is missing, when `.cairn/bin/cairn-index version` cannot run, or when its reported version differs from `payload/tools/cairn-index/Cargo.toml`.
When Rust 1.75 or newer with Cargo is unavailable, ask whether to provide it or leave the existing installation unrepaired.
When `.cairn/index/` is missing or `.cairn/bin/cairn-index verify` reports a structural error, run `.cairn/bin/cairn-index build`; never reconstruct it from telemetry or edit its binary containers.
Preserve user-authored configuration and evaluation targets unless the installed binary rejects their supported schema, in which case stop and ask before replacing them.

## Upgrade

Upgrade semantically reconciles the newer extension package with the installed files and core seams.
Preserve user edits to `.cairn/index.toml` and `.cairn/eval/queries.yaml` when the installed binary accepts their supported schema.
Preserve edits to the installed agent guide when they retain the routing-hint authority boundary, the source-reading requirement, and the exact-search-first route; otherwise stop and ask.
When format, parser, chunker, term-indexer, or configuration compatibility changes, rebuild `.cairn/index/` from the current Markdown and source tree.
Never migrate accepted knowledge through the derived index.
Build the reconciled packaged source in a temporary directory and install only its executable locally.
When Rust 1.75 or newer with Cargo is unavailable, ask whether to provide it or defer Upgrade with the existing extension intact.

## Uninstall

1. Stop any running `cairn-index` writer and inspect `.cairn/index/write.lock`; an active writer is a stop-and-ask condition rather than a file to remove underneath it.
2. Read the Seam List in reverse and sweep the core for every detect signature.
3. Remove or heal Seams 5–2 so the core reads naturally with no dangling Index reference.
4. Remove `ai-context/methodology/index-extension.md` when it matches the extension-owned form; stop and ask before deleting user-modified guidance.
5. Remove `.cairn/bin/cairn-index` or `.cairn/bin/cairn-index.exe`, whichever is installed, and `.cairn/index/`.
6. Compare `.cairn/eval/queries.yaml` with `assets/.cairn/eval/queries.yaml`, and offer to retain it when it contains a query, expected target, baseline, or grading value absent from or changed against the packaged asset; remove it only on the user's answer.
7. Remove `.cairn/index.toml` when it is Index-only, then heal `.cairn/.gitignore` by removing only `index/` and `bin/` entries no other local tool needs.
8. Sweep for `cairn-index`, `index-extension.md`, `.cairn/index`, and `Knowledge Cairn Index` and report any residue not safe to remove.

Removing `.cairn/index/` is always safe for knowledge because it contains only binary snapshots, state, locks, and local telemetry.
Uninstall never deletes General, Situational, Operational, Archive, Methodology, source, or Git history.

## Configuration

`.cairn/index.toml` is the small, versioned project configuration.
Zero-configuration defaults discover both an adopted `ai-context/` tree and ordinary source files, while the installed asset narrows code paths to the project's conventional `src/` and `tests/` roots.
During install, the agent must inspect the actual repository layout, propose include/exclude globs, and receive the user's confirmation before writing this file.
The proposal must cover source and test roots and must identify generated, dependency, build-output, and vendor roots for exclusion.
The parser accepts the documented sections and keys, quoted strings, booleans, integers, and inline or multiline arrays of quoted strings.
It rejects unknown sections or keys, duplicates, malformed values, and unsupported syntax instead of silently changing indexing behavior.
Modification time is only a scan hint; content hashes decide update identity.

## Generated Artifacts

`.cairn/index/base.cidx` is the immutable checksummed base snapshot.
`.cairn/index/delta.cidx` contains replacement chunks, new chunks, deleted-file records, and base tombstones.
`.cairn/index/state.json` records version compatibility, content-processing state, generation, and last operation metrics.
`.cairn/index/write.lock` exists only while a writer owns publication.
`.cairn/index/telemetry/events.jsonl` holds local versioned usage events, and `.cairn/index/telemetry/eval-last.json` holds the last evaluation report.
`.cairn/bin/cairn-index` (or `.exe` on Windows) is the installed generated executable.
Cargo build output exists only in the installer's temporary build directory and is removed after the executable is copied.

`.cairn/.gitignore` excludes `index/` and `bin/` while leaving `.cairn/index.toml` and `.cairn/eval/queries.yaml` versionable.
No telemetry leaves the repository.
Raw query text is absent from events unless `telemetry.store_query_text = true` is explicitly configured.

## Metrics and Evaluation

`.cairn/bin/cairn-index metrics report` combines measured index health, the last measured build/update, and local correlated usage.
It omits values that have not been measured rather than presenting zero as evidence.
`.cairn/bin/cairn-index eval run` reports Recall@1/3/5/10, MRR, zero-result rate, category splits, and nDCG only when the corpus contains graded relevance.
It reports every missing required category as a corpus gap.
`.cairn/bin/cairn-index bench compare` separates exact-query patterns, expert-authored grep patterns, and natural-language index-only retrieval.

For the controlled task-level A/B protocol and the limits of every proxy, follow `EVALUATION.md`.

## Detect Signatures

- The binary name `cairn-index` at the platform path detects the installed executable.
- `ai-context/methodology/index-extension.md` and its heading `Knowledge Cairn Index` detect the installed agent guide.
- `.cairn/index.toml` with `storage = ".cairn/index"` detects configuration.
- `.cairn/eval/queries.yaml` with `schema_version: 1` detects the versioned corpus.
- The phrase `For repository inspection or task work` together with `index-extension.md` detects the router seam.
- The commands `.cairn/bin/cairn-index related --input`, `.cairn/bin/cairn-index update`, and `.cairn/bin/cairn-index verify` detect the lifecycle seams.

## Seam List

### Seam 1 — Extension-Owned Files and Ignore Boundary

- **intent:** install the executable, agent guide, versioned configuration and evaluation inputs, and a Git boundary that excludes only generated Index artifacts.
- **anchor:** the target project roots `ai-context/methodology/` and `.cairn/`, with `.cairn/.gitignore` governing descendants.
- **canonical:** install `payload/ai-context/methodology/index-extension.md` at target `ai-context/methodology/index-extension.md`, install the `assets/` files at their corresponding target paths, build `payload/tools/cairn-index/` in a temporary directory outside the target project, install only its executable under `.cairn/bin/`, remove the temporary directory, and ensure target `.cairn/.gitignore` contains the standalone lines `index/` and `bin/`.
- **detect:** `ai-context/methodology/index-extension.md`, `storage = ".cairn/index"`, the two `.cairn/.gitignore` lines, and an installed executable at the platform path.
- **reconcile:** preserve configuration and evaluation edits accepted by the supported schemas, preserve guide edits that retain the authority and routing boundaries named under Upgrade, merge ignore entries without duplication, rebuild the executable from the packaged source in a temporary directory, and derive proposed source globs from the actual repository rather than copying the asset's example roots blindly.
- **stop-and-ask:**
  - Stop before writing extension files or core seams when Rust 1.75 or newer with Cargo is unavailable.
  - Stop before writing configuration until the user confirms the proposed source/test coverage and exclusions.
  - Stop when an installed file has user changes that conflict with the package's authority boundary or supported schema.
  - Stop when the local build fails with Rust 1.75 or newer with Cargo.
  - Stop when `.cairn/index` resolves outside the repository.
  - Stop when an ignore entry would hide `.cairn/index.toml` or `.cairn/eval/queries.yaml`.
- **heal:** remove unchanged extension-owned files and generated artifacts, retain user-authored evaluation gold only on the user's choice, and remove only ignore lines no remaining local tool needs.

### Seam 2 — Router Load

- **intent:** load the Index routing discipline before repository inspection without placing search policy in the router itself.
- **anchor:** `AGENTS.md`, Required Startup Context, after the selected durable-context bullets and before frame routing.
- **canonical:** `For repository inspection or task work, load \`ai-context/methodology/index-extension.md\` before a broad repository sweep.`
- **detect:** `before a broad repository sweep` together with `index-extension.md`.
- **reconcile:** accept an equivalent mechanically gated load line in Required Startup Context; keep the full search rules in the extension guide, never in `AGENTS.md`.
- **stop-and-ask:** stop when Required Startup Context no longer owns first-hop loads or another installed tool already owns a conflicting broad-search rule.
- **heal:** remove the load line and join the surrounding startup and frame-routing prose without leaving an empty paragraph.

### Seam 3 — Methodology Index Row

- **intent:** make the installed guide discoverable to a human or maintainer browsing methodology files.
- **anchor:** `ai-context/methodology/index.md`, the table of framework files.
- **canonical:** `| \`index-extension.md\` | the installed Knowledge Cairn Index routing discipline and source-reading boundary |`
- **detect:** the `index-extension.md` table row.
- **reconcile:** accept equivalent wording that preserves routing and source-reading intent and keep one row only.
- **stop-and-ask:** stop when the methodology index is no longer a file inventory or the row has been repurposed for another extension.
- **heal:** remove the row without changing adjacent methodology entries.

### Seam 4 — Digest Relatedness Check

- **intent:** surface existing durable sections that may relate to the digest without giving the Index authority to consolidate them.
- **anchor:** `ai-context/methodology/task-lifecycle.md`, Durable Changes, immediately after the description of digest materialization.
- **canonical:** `After materializing or refreshing \`../operational/task-digest.md\`, run \`.cairn/bin/cairn-index related --input ai-context/operational/task-digest.md\` and treat its output only as candidate General or Situational sections; its no-write authority is defined in \`index-extension.md\`.`
- **detect:** `.cairn/bin/cairn-index related --input ai-context/operational/task-digest.md`.
- **reconcile:** accept equivalent placement after every digest materialization or refresh only when the text preserves General/Situational-only candidate treatment and the no-write boundary.
- **stop-and-ask:** stop when the digest input path changed, when relatedness output is being used as an acceptance gate, or when another seam gives the command write authority.
- **heal:** remove the sentence; never remove or rewrite the surrounding durable-change or digest rules.

### Seam 5 — Post-Promotion Refresh

- **intent:** refresh and structurally verify the derived index after durable promotion, Archive creation, and Operational reset without making Index health a knowledge-acceptance decision.
- **anchor:** `ai-context/methodology/finalization.md`, after Reset the task files and before final reporting.
- **canonical:** `After durable promotion, Archive creation, and Operational reset, run \`.cairn/bin/cairn-index update\` and \`.cairn/bin/cairn-index verify\`; \`update\` rebuilds missing or incompatible derived state, and the Index authority boundary is defined in \`index-extension.md\`.`
- **detect:** the paired `.cairn/bin/cairn-index update` and `.cairn/bin/cairn-index verify` commands in Finalization.
- **reconcile:** keep the commands after durable writes and preserve the explicit non-authority clause; an equivalent later post-commit refresh is acceptable when project tooling cannot inspect uncommitted files.
- **stop-and-ask:** stop when the seam would run before knowledge acceptance, when it would become a validation gate for durable content, or when repair would overwrite source Markdown.
- **heal:** remove the Index sentence and leave core Finalization's reset, staging, commit, and reporting order intact.
