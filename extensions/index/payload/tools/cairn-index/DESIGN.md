# Knowledge Cairn Index Design

## Authority Boundary

Markdown, source code, and Git are the source of truth.
The index is an agent-first, disposable evidence projection and decision-support layer.
It minimizes the commands, repository reads, returned context, and time an agent needs to reach current evidence, but has no command that accepts, promotes, rewrites, or semantically merges durable knowledge.
`get` resolves a result ID to its indexed coordinates and reads those lines from the current source file rather than returning the indexed copy.

## Agent Intent Interface

`task-context` and `before-edit` are the agent interface when scoped exact repository search cannot identify the next evidence.
They emit a compact line-oriented response by default and retain the versioned JSON response behind `--json` for machine integrations.
Each operation checks the derived state, builds or incrementally refreshes it when needed, derives retrieval terms from the active brief and requested paths, performs tier-aware knowledge and code searches, and returns one bounded file-routing pack.
An intent invocation opens and decodes the base and delta once, constructs one effective snapshot and result-ID map, computes freshness once, and reuses that prepared search state across its knowledge and code queries.
The response groups unique project-knowledge, code, and test files, identifies retrieval gaps, and attaches ranked locations and deterministic reason codes derived from the scoring components and request inputs.
Source excerpts remain out of the intent response: internal chunks support scoring and line localization, but the agent-facing result unit is the file.
`search`, `status`, `update`, and `context --brief` remain lower-level controls and compatibility surfaces.
Ordinary `search` responses contain routing metadata and source coordinates without snippets; `--snippets` explicitly opts into bounded excerpts.
The compact protocol uses a versioned header, grouped file routes, indented result locations, tab-delimited fields, and escaped control characters.
Ranking is represented by line order, so raw scores and score components remain in JSON rather than repeating in agent context.

`--max-files` limits unique files and `--locations-per-file` limits the ranked places within each file.
Their intent-command defaults are eight and two respectively.
Tier and source coordinates remain visible after limiting so compact output does not erase provenance.

## Vertical Slice

The CLI discovers the repository from Git or `--root`, reads `.cairn/index.toml` when present, and uses zero-configuration defaults otherwise.
Git file discovery respects `.gitignore`; the non-Git fallback rejects symlinks, binary input, configured generated/vendor directories, and files over the configured size.

The Markdown parser recognizes frontmatter, heading hierarchy, fenced blocks, and paragraph boundaries.
Heading sections are the primary chunks; only sections above 160 lines split at paragraph boundaries, preserving list, table, and fenced-block runs where a blank boundary does not separate them.
The generic code parser produces line-bounded chunks and heuristic symbol labels while the `SourceParser` trait leaves language-aware parsing open for a later Tree-sitter implementation.
Heuristic labels are never represented as a definition/reference graph.

Each chunk carries its source path, heading breadcrumb or heuristic symbol, line range, tier, document kind, metadata fields, logical key, content hash, and stable result ID.
Stable IDs derive from source coordinates and content, so an updated section receives a new ID while unchanged sections retain theirs.

## Lexical Index

Tokenization uses Rust's Unicode character classification and lowercase normalization.
Compound identifiers retain their normalized whole form and also emit `snake_case`, `camelCase`, and `PascalCase` component terms, so natural-language task wording reaches code identifiers without losing exact-name retrieval.
Declared identifiers retain an additional case-sensitive exact term prefixed inside the term dictionary, while references and ordinary words use normalized terms.
Declared compound identifiers also emit a definition-only normalized compound term so adjacent natural-language words can favor the declaration without treating references as definitions.
The term dictionary is sorted, each posting list is sorted by chunk ordinal, document ordinals are delta encoded, and integers use project-owned varint encoding.
Postings carry term frequency by field.

Ranking uses a BM25-like saturation and length normalization per field.
Title, `description`, `load_when`, tags, heading, path, and exact-identifier fields receive explicit boosts over body text.
General and Situational receive positive tier components, Operational remains unboosted and marked provisional, Archive remains excluded by default, and Methodology requires explicit inclusion.
Equal scores break by path, start line, and stable result ID.
JSON results expose lexical, field, tier, and path score components.

Phrase matching is not implemented in format version 2, but term positions can be added as a new checksummed section in a later format.

## Storage and Publication

`base.cidx` is an immutable snapshot and `delta.cidx` holds replacement chunks, new chunks, deleted-file records, and tombstones for base chunks.
Both files use the same versioned container: magic, format version, payload length, payload checksum, then project-owned binary sections for chunks, file manifests, tombstones, and postings.
Format version 2 stores retrieval metadata and postings but omits source text that can be read from the repository after ranking.
Changing the binary layout invalidates the disposable index and requires a rebuild rather than a migration.
The binary format version belongs to the index header and state rather than user configuration, so an older config cannot block that rebuild.

Writers acquire `.cairn/index/write.lock`, write a sibling temporary file, sync it, and publish with atomic rename.
Readers do not take the writer lock.
`state.json` records format, parser, chunker, term-indexer, configuration, generation, Git, content-processing, and last-operation metadata.
Every configured storage path and command-supplied source path is resolved through the repository containment boundary, including existing symlink ancestors and Windows path components.

Format version 2 reads containers into memory instead of mapping them.
The section ordering and immutable base/delta split preserve the path to memory-mapped dictionary and postings readers without changing retrieval semantics.

## Incremental Processing

Every update hashes the content of every source in its requested path set; modification time and Git status are hints, never content authority.
Only added or content-changed files are parsed.
Within a changed file, unchanged heading chunks are counted as reused by heading and content hash.
A same-content rename is parsed from the source already read during the update so the index does not retain source text solely to optimize rare renames.

The writer derives a fresh cumulative delta relative to the immutable base, publishes it atomically, and advances state.
Search filters tombstoned base chunks, merges delta chunks, deduplicates by ID, ranks the effective corpus, and applies a deterministic tie-breaker.
Prepared search state keeps the decoded base, delta, effective snapshot, and ID-to-ordinal map for a group of queries, while a standalone `search` creates one prepared state for its single query.
Candidate accumulation uses numeric query-term ordinals rather than cloning term strings per posting, and field-length averages are computed in one pass over allowed chunks.
Result materialization reads source text only after ranking and caches each selected file for multiple locations.
Compaction explicitly rewrites the effective corpus as a new base and publishes an empty delta.

Search and `status` compare a recorded Git/worktree fingerprint as a fast freshness hint.
In a Git worktree, the fingerprint combines `HEAD` with status and content hashes for dirty, staged, and untracked files, so another edit remains visible even when its porcelain status does not change.
In a non-Git tree, the fallback fingerprint uses the content hashes already produced by source scanning rather than modification time.
`update` and `verify` compare content hashes and remain the authoritative freshness operations.
`update` converts missing, corrupt, or configuration-incompatible derived state into a full rebuild before reporting success.

## Integrity

`verify` checks container versions and checksums, parser/chunker/term-indexer/config compatibility, posting references, tombstones, duplicate IDs and logical keys, line ranges, provisional/tier agreement, source containment, missing files, and source content freshness.
Structural failures are errors.
Knowledge similarity and possible duplication remain warnings or candidates for human review and are not semantic integrity failures.

## Measurement Boundary

Build, update, and query timings are measured inside the CLI and stay local.
Sessions correlate searches and source reads through query and result IDs.
Usage telemetry records the complete bytes emitted by direct search, intent, and source-get commands separately from opt-in snippet bytes.
Raw query text is absent from telemetry unless `.cairn/index.toml` explicitly enables it.
Retrieval quality uses hand-authored expected targets, never generated answers or model similarity.

The intended future retrieval stack is:

```text
lexical BM25
    +
optional flat f16 vector scan
    +
rank fusion
```

Embeddings remain out of scope until the lexical corpus and controlled task experiment expose a specific recall gap.
HNSW remains out of scope until a benchmark shows that flat vector scanning is inadequate.

## Format 2 Limits

- Container sections are read into memory; the immutable layout is mmap-friendly, but the reader does not yet use `mmap`.
- Chunk metadata repeats some strings across sections and remains a candidate for table-based deduplication if measurements show that decoding those strings is material.
- Content hashes and checksums use project-owned deterministic non-cryptographic hashes; collision checks make duplicate stable IDs structural errors, but a later format may move to BLAKE3.
- Markdown frontmatter supports the Cairn scalar fields and inline tag arrays, not the full YAML language.
- Markdown retrieval has no phrase operator, and code parsing has heuristic chunk labels rather than confirmed language definitions or references.
- Search benchmark first-open timing reports filesystem cache state as unknown because the CLI does not flush operating-system caches.
- The bundled corpus is deliberately small and proves only its recorded targets; it is not a substitute for project-specific gold queries or the controlled task protocol.
