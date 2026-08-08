# Knowledge Cairn Index Evaluation

This protocol separates index speed, retrieval quality, correlated usage, and end-to-end task outcomes.
No lower level substitutes for a higher one.

## Level 1 — Index Performance

Run full-build measurements with `.cairn/bin/cairn-index build --json` and incremental measurements with `.cairn/bin/cairn-index update --json`.
The build report includes duration, files scanned/indexed, bytes scanned, chunks, MiB/s, output size, index/source ratio, peak RSS where the platform exposes it, parser time, postings-build time, and serialization time.
The update report includes file and chunk changes, reuse, bytes read/written, delta size, and the explicit compaction recommendation.

Run `.cairn/bin/cairn-index bench search --json` after a build.
It makes one unmeasured pass, labels the measured sample warm, and reports count, min, p50, p95, p99, and max.
Each ordinary query also reports index-open, query-parse, postings-lookup, ranking, materialization, candidates, results, and returned opt-in snippet bytes.

Record the environment string printed by every benchmark.
Run the synthetic build sizes independently:

```bash
.cairn/bin/cairn-index bench build --chunks 1000 --json
.cairn/bin/cairn-index bench build --chunks 10000 --json
.cairn/bin/cairn-index bench build --chunks 100000 --json
```

The 100,000-chunk case is an explicit heavy run and does not belong in ordinary unit-test CI.
Do not turn the development targets into cross-platform pass/fail tests.

## Level 2 — Retrieval Quality

`.cairn/eval/queries.yaml` is versioned, human-authored ground truth.
The extension asset targets installed `ai-context/` paths and leaves project-specific code targets to user-authored additions, while the CLI's development corpus under `payload/tools/cairn-index/eval/` targets this framework repository's `system/ai-context/` payload mirror and packaged source.
Each expected target names a path and may narrow it with a heading, confirmed symbol, or graded relevance.
Never generate gold targets from current search output, an LLM answer, or semantic similarity.

Run:

```bash
.cairn/bin/cairn-index eval run
.cairn/bin/cairn-index eval run --json
```

The report includes Recall@1, Recall@3, Recall@5, Recall@10, MRR, zero-result rate, and nDCG only when graded relevance exists.
It reports exact-identifier, exact-knowledge, natural-language, tier-routing, Archive/history, and code categories separately.
An absent category is a corpus gap and must not disappear inside the overall average.
The human and JSON reports list absent required categories under `corpus gaps` / `corpus_gaps`.
The corpus loader rejects missing or unsupported schema versions, invalid scopes or tiers, duplicate query identifiers, malformed numeric fields, and unknown structured fields.

Review every corpus change as an evaluation change.
Correcting a factually wrong target is legitimate; moving a target merely because the current ranker missed it invalidates comparison with earlier runs.

## Repository-Search Baseline

Run `.cairn/bin/cairn-index bench compare --json` against the same corpus.
For each query, the report records index latency, expected-target hit, compact route-field bytes, and the authored baseline's latency, candidate count, returned bytes, hit, and irrelevant candidates before the first expected target.

An exact query may use the exact term as its `rg` pattern.
A natural-language query receives a grep comparison only when the corpus supplies expert-authored `baseline.rg_patterns`.
Never pass a raw natural-language question to `rg` and call the result a fair baseline.
Rows without authored patterns remain `natural-language-index-only` and make no baseline claim.

## Level 3 — Local Workflow Correlation

Start and finish an indexed session explicitly:

```bash
.cairn/bin/cairn-index session start --task <task-id> --mode indexed
export CAIRN_INDEX_SESSION=<returned-id>
.cairn/bin/cairn-index session finish
```

`.cairn/bin/cairn-index metrics report` derives searches, source reads, search-to-get conversion, time to first get, zero results, unopened searches, opened results per query, unique files, retrieval-command output bytes, opt-in snippet bytes, stale attempts, errors, and rebuilds from local versioned events.
Search-to-get conversion is a proxy for opening routed evidence, not proof that the evidence was relevant or correctly applied.
Raw query text remains absent unless the project explicitly opts in.

Use `.cairn/bin/cairn-index feedback --query-id <id> --used <result-id>... --missed <path>...` only for development or evaluation where explicit judgment is available.
Ordinary workflow does not depend on feedback.

## Controlled Task-Level A/B Protocol

Select at least 8–10 representative tasks or reproducible historical task snapshots.
Include knowledge-heavy routing, exact code navigation, cross-cutting implementation, Archive/why investigation, and a task where the index is expected to add little.

For every task:

1. Create two clean worktrees from the same commit.
2. Use the same model, system instructions, task prompt, token budget, validation commands, timeout, dependency state, and machine class.
3. In the indexed condition, use `.cairn/bin/cairn-index` through the installed extension guidance.
4. In the baseline condition, allow ordinary repository tools and do not expose the generated index or its prior outputs.
5. Randomize which condition runs first for each task and balance the order across tasks.
6. Never carry chat context, retrieved snippets, generated knowledge, telemetry, or working-tree changes between conditions.
7. Capture platform and session logs outside the CLI because the CLI cannot observe every agent action.
8. Run the same validation and human-review procedure on both outputs.
9. Compare medians and distributions across tasks rather than selecting a successful example.

Capture these task-level measures where the platform exposes them:

- time to first relevant source;
- time to first correct implementation edit;
- total task duration;
- shell and tool call count;
- Index invocations required to reach the first relevant source;
- separate freshness, search, and source-open invocations that an intent command could have avoided;
- `rg`, `grep`, `find`, and `cat` calls;
- files opened;
- total source bytes or tokens read;
- context bytes or tokens returned by the index;
- validation attempts and validation success;
- final test status;
- human-review defects;
- missed applicable rules;
- incorrect use of Archive as current truth;
- correctness of the durable-knowledge update;
- Index output bytes from `metrics report`, treated as a transport measure rather than a token count.
- total model input and output tokens where available.

Judge the experiment primarily by these outcomes:

1. Validation success does not worsen.
2. Human-review defects do not increase.
3. Applicable-rule misses decrease.
4. Time to relevant evidence decreases.
5. Broad file reads decrease.
6. Input token consumption decreases, or retrieval quality improves under the same budget.

Predeclare the task set, exclusion rules, timeout treatment, and analysis before running the comparison.
Report per-task results as well as aggregates so a regression class cannot hide behind a median.

## Interpretation Limits

A fast benchmark does not prove improved software development.
High Recall@5 does not prove that an agent applied the retrieved knowledge.
Search-to-get conversion is a proxy, not evidence of correctness.
An end-to-end claim requires the controlled task experiment above.

Until that experiment exists, use this conclusion:

> The index showed measured build/search characteristics and retrieval quality on the evaluation corpus.
> Its effect on end-to-end task execution must be confirmed by a controlled comparison.
