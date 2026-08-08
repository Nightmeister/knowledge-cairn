# Knowledge Cairn Index

On Windows, resolve every `.cairn/bin/cairn-index` command below to `.cairn/bin/cairn-index.exe`.

Knowledge Cairn Index is an agent-first, disposable evidence projection and decision-support layer over the repository's authoritative Markdown, source code, tests, and Git state.
Before the first source-routing action for repository inspection or task work, inspect the request and any accepted brief for stable repository identifiers: file paths, class, method, or symbol names, configuration keys, and literal error text.
When either supplies at least one stable identifier, run a scoped exact `rg` query first, or the repository tool's equivalent when `rg` is unavailable.
When its path-and-match-line output identifies the next source files without opening candidates merely to distinguish them, continue with ordinary repository tools and do not run `task-context`.
When neither supplies a stable identifier, or the exact query does not identify the next source files, use `.cairn/bin/cairn-index task-context` before a broad repository sweep.
Before reading or editing a code path absent from the current evidence, use `.cairn/bin/cairn-index before-edit <repository-relative-path> [additional paths...]` only when a scoped exact query does not identify the relevant source and test files.
Each intent command builds or refreshes the derived index when needed and emits one bounded compact line-oriented pack of unique files with ranked line locations, retrieval gaps, and reason codes; use `--json` only when a consumer requires the versioned JSON schema.
The intent pack contains no source excerpts; open only the returned files and locations needed to settle the task.
When a returned path is already in the loaded evidence, do not open it again.
Treat every result as a routing hint, never as accepted knowledge or sufficient evidence for a change.
Before changing code or knowledge, or asserting what a source says, read the current source at the returned path and line range with `.cairn/bin/cairn-index get <result-id>` or an ordinary repository tool.

Operational results are provisional and never become durable merely because retrieval ranked them.
Archive results are historical evidence, never current doctrine, and remain excluded unless the question asks why earlier work happened.
Methodology results occupy their own namespace and remain excluded from project-knowledge searches unless the command requests them.

Use `.cairn/bin/cairn-index search` only when exact repository search or an intent pack leaves a retrieval question unsettled and before a series of repository-wide `grep`, `find`, or whole-file reads.
`search` returns routing metadata without source excerpts by default; add `--snippets` only when comparing the returned candidates from their coordinates would otherwise require opening several of them.
On zero results, freshness that the intent command cannot repair, or a result set that does not settle the question, use ordinary repository tools as the fallback and report the retrieval gap.

After a digest is materialized or refreshed, `.cairn/bin/cairn-index related --input ai-context/operational/task-digest.md` builds or refreshes the derived index and identifies possible related General or Situational sections only.
It never accepts, rewrites, promotes, or semantically merges durable knowledge.
