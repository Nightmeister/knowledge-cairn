# Knowledge Cairn Index CLI

`cairn-index` is the optional, offline lexical retrieval engine for the Knowledge Cairn Index extension.
Markdown and source code remain authoritative; `.cairn/index/` is a disposable derived artifact.
The primary interface is agent-first: intent commands combine freshness, query derivation, file ranking, and precise match locations in one process invocation.

## Build and Install

The extension install uses Rust 1.75 or newer with Cargo to compile this packaged source in a temporary directory outside the target project.
From this package directory, run:

```bash
cargo build --manifest-path Cargo.toml --locked --release
```

The crate has no third-party Rust dependencies.
The extension procedure that supplied this package copies only the resulting executable under `.cairn/bin/` and requires no network access beyond the supplying Cairn clone for this path.
For constrained development environments, its current source also compiles directly:

```bash
rustc --edition=2021 -O src/main.rs -o cairn-index
```

## Start

After the extension install, use scoped exact repository search first when the task supplies stable file, symbol, configuration, or error identifiers.
When that search cannot identify the next evidence, use the repository-local binary's intent commands:

```bash
.cairn/bin/cairn-index init
.cairn/bin/cairn-index task-context
.cairn/bin/cairn-index before-edit src/payments/refund.rs
.cairn/bin/cairn-index search "situational routing" --scope knowledge --methodology
.cairn/bin/cairn-index verify
```

Every command accepts `--root <repository-root>`.
Agent retrieval commands emit a compact line-oriented format by default.
Commands producing data accept `--json`, with `schema_version: 1` at the response root, for machine integrations.
`task-context` reads `ai-context/operational/task-brief.md` by default.
`before-edit` accepts more than one target path and uses the active brief when it exists.
Both commands build a missing index, refresh stale state, and report what refresh occurred.
Their freshness hint is content-sensitive for dirty, staged, and untracked files even when repeated edits leave the same Git porcelain status.
Within one intent invocation, knowledge and code retrieval share one decoded index and effective snapshot.
Their results are unique files with ranked line locations, compact reason codes, and no source excerpts.
The default pack contains at most eight files and two ranked locations per file.
`--max-files` and `--locations-per-file` override those bounds.
`search` also omits source excerpts by default; `--snippets` opts into them when candidate comparison needs text before a source read.
`related --input <markdown-file>` accepts only a repository-contained path, refreshes missing or stale state, and returns only General and Situational candidates.
`update` performs an incremental refresh when compatible state exists and a full rebuild when that state is missing, corrupt, or configuration-incompatible.

`.cairn/index.toml` accepts the documented sections and keys, quoted strings, booleans, integers, and inline or multiline arrays of quoted strings.
Unknown sections, unknown keys, duplicate keys, malformed values, and unsupported syntax are errors rather than silently ignored configuration.

## Compact Output

Intent output starts with `CAIRN-ROUTES <schema> <command> routing-hints`, followed by one state line, request inputs, tier groups, ranked files, and their indented result locations.
Search output starts with `CAIRN-SEARCH <schema>` and writes one tab-delimited result per ranked route.
Each result retains the full result ID for `get`, repository-relative source coordinates, tier, matching lines, and a heading or symbol label when available.
Repeated JSON property names, score components, and empty metadata fields are absent from the compact form.
Tabs, newlines, carriage returns, and backslashes inside values use `\t`, `\n`, `\r`, and `\\` escapes.

```text
CAIRN-ROUTES 1 task-context routing-hints
state=fresh refresh=none generation=42 files=3/12 limit=8 locations=2 omitted=9
brief=ai-context/operational/task-brief.md
query=jackson marshal metrics

[code]
components/jackson/JacksonDataFormat.java	reasons=content_match,path_match
  c39d…	84-133	matches=91,117	label=JacksonDataFormat
```

## Test

With Cargo:

```bash
cargo test --manifest-path Cargo.toml
```

Without Cargo:

```bash
rustc --edition=2021 --test src/main.rs -o /tmp/cairn-index-tests
/tmp/cairn-index-tests
```

Keep the default parallel test execution enabled; the fixture allocator is tested for concurrent uniqueness.

Heavy synthetic build benchmarks are explicit:

```bash
.cairn/bin/cairn-index bench build --chunks 1000
.cairn/bin/cairn-index bench build --chunks 10000
.cairn/bin/cairn-index bench build --chunks 100000
```

They do not run as part of the unit-test command.
