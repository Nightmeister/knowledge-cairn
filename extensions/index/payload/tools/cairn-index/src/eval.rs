use crate::config::Config;
use crate::model::{SearchOptions, Tier};
use crate::store::{full_build, incremental_update, search, PreparedSearch};
use crate::util::{json_escape, now_ms, percentile, AppResult};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const REQUIRED_CATEGORY_TAGS: [&str; 6] = [
    "exact-identifier",
    "exact-knowledge",
    "natural-language",
    "tier-routing",
    "archive-history",
    "code",
];

#[derive(Clone, Debug, Default)]
pub struct ExpectedTarget {
    pub path: String,
    pub heading: String,
    pub symbol: String,
    pub relevance: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct EvalQuery {
    pub id: String,
    pub query: String,
    pub scope: String,
    pub tiers: Vec<String>,
    pub expected: Vec<ExpectedTarget>,
    pub k: usize,
    pub tags: Vec<String>,
    pub rg_patterns: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct CategoryMetrics {
    pub queries: usize,
    pub recall_1: f64,
    pub recall_3: f64,
    pub recall_5: f64,
    pub recall_10: f64,
    pub mrr: f64,
    pub zero_result_rate: f64,
    pub ndcg: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct EvalReport {
    pub corpus_version: u32,
    pub corpus_path: String,
    pub overall: CategoryMetrics,
    pub categories: BTreeMap<String, CategoryMetrics>,
    pub missing_categories: Vec<String>,
    pub failures: Vec<String>,
}

pub fn corpus_path(root: &Path) -> PathBuf {
    for relative in [
        ".cairn/eval/queries.yaml",
        "extensions/index/payload/tools/cairn-index/eval/queries.yaml",
    ] {
        let candidate = root.join(relative);
        if candidate.exists() {
            return candidate;
        }
    }
    root.join(".cairn/eval/queries.yaml")
}

pub fn eval_init(root: &Path) -> AppResult<PathBuf> {
    let path = root.join(".cairn/eval/queries.yaml");
    if path.exists() {
        return Ok(path);
    }
    let parent = path
        .parent()
        .ok_or_else(|| format!("no parent for {}", path.display()))?;
    fs::create_dir_all(parent).map_err(|error| format!("create {}: {error}", parent.display()))?;
    let sample = r#"schema_version: 1
queries:
  - id: situational-routing
    query: "when should situational knowledge be loaded"
    scope: knowledge
    tiers: [general, situational, methodology]
    expected:
      - path: ai-context/methodology/situational-knowledge.md
    k: 5
    tags: [natural-language, tier-routing]
    baseline:
      rg_patterns: ["Use When", "Situational"]
"#;
    fs::write(&path, sample).map_err(|error| format!("write {}: {error}", path.display()))?;
    Ok(path)
}

pub fn load_corpus(path: &Path) -> AppResult<(u32, Vec<EvalQuery>)> {
    let text =
        fs::read_to_string(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    let schema_values = text
        .lines()
        .filter_map(|line| {
            let line = strip_yaml_comment(line);
            line.trim()
                .strip_prefix("schema_version:")
                .map(str::to_string)
        })
        .collect::<Vec<_>>();
    if schema_values.len() != 1 {
        return Err("evaluation corpus must contain exactly one schema_version".into());
    }
    let version = schema_values[0]
        .trim()
        .parse::<u32>()
        .map_err(|_| "evaluation corpus has an invalid schema_version".to_string())?;
    if version != 1 {
        return Err(format!("unsupported evaluation corpus schema_version: {version}").into());
    }
    let mut queries = Vec::new();
    let mut current: Option<EvalQuery> = None;
    let mut target: Option<ExpectedTarget> = None;
    let mut in_expected = false;
    let mut in_baseline = false;
    for source_line in text.lines() {
        let raw = strip_yaml_comment(source_line);
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let indent = raw.len() - raw.trim_start().len();
        if indent == 2 && trimmed.starts_with("- id:") {
            if let Some(target) = target.take() {
                if let Some(query) = current.as_mut() {
                    query.expected.push(target);
                }
            }
            if let Some(query) = current.take() {
                queries.push(query);
            }
            current = Some(EvalQuery {
                id: scalar(trimmed.trim_start_matches("- id:")),
                k: 5,
                ..EvalQuery::default()
            });
            in_expected = false;
            in_baseline = false;
            continue;
        }
        let Some(query) = current.as_mut() else {
            if indent == 0 && (trimmed == "queries:" || trimmed.starts_with("schema_version:")) {
                continue;
            }
            return Err(format!("unknown evaluation corpus field: {trimmed}").into());
        };
        if indent == 4 && trimmed == "expected:" {
            in_expected = true;
            in_baseline = false;
            continue;
        }
        if indent == 4 && trimmed == "baseline:" {
            in_expected = false;
            in_baseline = true;
            continue;
        }
        if indent == 6 && in_expected && trimmed.starts_with("- path:") {
            if let Some(target) = target.take() {
                query.expected.push(target);
            }
            target = Some(ExpectedTarget {
                path: scalar(trimmed.trim_start_matches("- path:")),
                ..ExpectedTarget::default()
            });
            continue;
        }
        if indent == 6 && in_expected {
            return Err(format!("unknown expected-target entry: {trimmed}").into());
        }
        if indent >= 8 && in_expected {
            if let Some(target) = target.as_mut() {
                if let Some(value) = trimmed.strip_prefix("heading:") {
                    target.heading = scalar(value);
                } else if let Some(value) = trimmed.strip_prefix("symbol:") {
                    target.symbol = scalar(value);
                } else if let Some(value) = trimmed.strip_prefix("relevance:") {
                    target.relevance = Some(
                        value
                            .trim()
                            .parse()
                            .map_err(|_| format!("invalid relevance: {}", value.trim()))?,
                    );
                } else {
                    return Err(format!("unknown expected-target field: {trimmed}").into());
                }
            }
            continue;
        }
        if indent == 6 && in_baseline {
            if let Some(value) = trimmed.strip_prefix("rg_patterns:") {
                query.rg_patterns = array(value)?;
            } else {
                return Err(format!("unknown baseline field: {trimmed}").into());
            }
            continue;
        }
        if indent == 4 {
            in_expected = false;
            in_baseline = false;
            if let Some(value) = trimmed.strip_prefix("query:") {
                query.query = scalar(value);
            } else if let Some(value) = trimmed.strip_prefix("scope:") {
                query.scope = scalar(value);
            } else if let Some(value) = trimmed.strip_prefix("tiers:") {
                query.tiers = array(value)?;
            } else if let Some(value) = trimmed.strip_prefix("k:") {
                query.k = value
                    .trim()
                    .parse()
                    .map_err(|_| format!("invalid k: {}", value.trim()))?;
                if query.k == 0 {
                    return Err("evaluation query k must be greater than zero".into());
                }
            } else if let Some(value) = trimmed.strip_prefix("tags:") {
                query.tags = array(value)?;
            } else {
                return Err(format!("unknown evaluation query field: {trimmed}").into());
            }
            continue;
        }
        return Err(format!("unsupported evaluation corpus line: {trimmed}").into());
    }
    if let Some(target) = target {
        if let Some(query) = current.as_mut() {
            query.expected.push(target);
        }
    }
    if let Some(query) = current {
        queries.push(query);
    }
    if queries.is_empty() {
        return Err("evaluation corpus has no queries".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for query in &queries {
        if query.id.is_empty() || query.query.is_empty() || query.expected.is_empty() {
            return Err(format!(
                "evaluation query {} lacks id, query, or expected target",
                query.id
            )
            .into());
        }
        if !ids.insert(query.id.as_str()) {
            return Err(format!("duplicate evaluation query id: {}", query.id).into());
        }
        if !query.scope.is_empty() && query.scope != "knowledge" && query.scope != "code" {
            return Err(
                format!("invalid evaluation scope for {}: {}", query.id, query.scope).into(),
            );
        }
        for tier in &query.tiers {
            if Tier::parse(tier).is_none() {
                return Err(format!("invalid evaluation tier for {}: {tier}", query.id).into());
            }
        }
    }
    Ok((version, queries))
}

fn scalar(value: &str) -> String {
    value
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_string()
}

fn strip_yaml_comment(line: &str) -> String {
    let mut output = String::new();
    let mut quote = None;
    let mut escaped = false;
    for character in line.chars() {
        if escaped {
            output.push(character);
            escaped = false;
            continue;
        }
        if quote == Some('"') && character == '\\' {
            output.push(character);
            escaped = true;
            continue;
        }
        if let Some(active) = quote {
            output.push(character);
            if character == active {
                quote = None;
            }
            continue;
        }
        match character {
            '"' | '\'' => {
                quote = Some(character);
                output.push(character);
            }
            '#' => break,
            _ => output.push(character),
        }
    }
    output
}

fn array(value: &str) -> AppResult<Vec<String>> {
    let value = value.trim();
    if !value.starts_with('[') || !value.ends_with(']') {
        return Err(format!("expected an inline array, found: {value}").into());
    }
    Ok(value[1..value.len() - 1]
        .split(',')
        .map(scalar)
        .filter(|value| !value.is_empty())
        .collect())
}

#[derive(Clone, Debug, Default)]
struct QueryOutcome {
    recalls: [f64; 4],
    reciprocal_rank: f64,
    zero: bool,
    ndcg: Option<f64>,
}

pub fn eval_run(root: &Path, config: &Config) -> AppResult<EvalReport> {
    let path = corpus_path(root);
    let (version, queries) = load_corpus(&path)?;
    let mut outcomes = Vec::new();
    let mut category_outcomes: BTreeMap<String, Vec<QueryOutcome>> = BTreeMap::new();
    let mut failures = Vec::new();
    let prepared = PreparedSearch::open(root, config)?;
    for query in &queries {
        let options = evaluation_options(query);
        let response = prepared.search(config, &query.query, &options);
        let ranks: Vec<Option<usize>> = query
            .expected
            .iter()
            .map(|expected| {
                response
                    .results
                    .iter()
                    .position(|result| target_matches(expected, result))
            })
            .collect();
        let recalls = [1usize, 3, 5, 10].map(|k| {
            ranks
                .iter()
                .filter(|rank| rank.is_some_and(|rank| rank < k))
                .count() as f64
                / ranks.len() as f64
        });
        let reciprocal_rank = ranks
            .iter()
            .filter_map(|rank| rank.map(|rank| 1.0 / (rank as f64 + 1.0)))
            .max_by(f64::total_cmp)
            .unwrap_or(0.0);
        let ndcg = graded_ndcg(query, &response.results);
        let outcome = QueryOutcome {
            recalls,
            reciprocal_rank,
            zero: response.results.is_empty(),
            ndcg,
        };
        if recalls[2] < 1.0 {
            failures.push(query.id.clone());
        }
        for tag in &query.tags {
            category_outcomes
                .entry(tag.clone())
                .or_default()
                .push(outcome.clone());
        }
        outcomes.push(outcome);
    }
    let categories: BTreeMap<_, _> = category_outcomes
        .into_iter()
        .map(|(tag, outcomes)| (tag, aggregate(&outcomes)))
        .collect();
    let missing_categories = REQUIRED_CATEGORY_TAGS
        .iter()
        .filter(|category| !categories.contains_key(**category))
        .map(|category| (*category).to_string())
        .collect();
    Ok(EvalReport {
        corpus_version: version,
        corpus_path: path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/"),
        overall: aggregate(&outcomes),
        categories,
        missing_categories,
        failures,
    })
}

fn target_matches(target: &ExpectedTarget, result: &crate::model::SearchResult) -> bool {
    if result.chunk.path != target.path {
        return false;
    }
    if !target.heading.is_empty()
        && !result
            .chunk
            .heading
            .to_lowercase()
            .contains(&target.heading.to_lowercase())
    {
        return false;
    }
    if !target.symbol.is_empty() && result.chunk.symbol != target.symbol {
        return false;
    }
    true
}

fn graded_ndcg(query: &EvalQuery, results: &[crate::model::SearchResult]) -> Option<f64> {
    if !query
        .expected
        .iter()
        .any(|target| target.relevance.is_some())
    {
        return None;
    }
    let mut dcg = 0.0;
    for (rank, result) in results.iter().take(query.k).enumerate() {
        let relevance = query
            .expected
            .iter()
            .find(|target| target_matches(target, result))
            .and_then(|target| target.relevance)
            .unwrap_or(0) as f64;
        dcg += (2f64.powf(relevance) - 1.0) / (rank as f64 + 2.0).log2();
    }
    let mut ideal: Vec<_> = query
        .expected
        .iter()
        .map(|target| target.relevance.unwrap_or(0))
        .collect();
    ideal.sort_by(|a, b| b.cmp(a));
    let idcg: f64 = ideal
        .iter()
        .take(query.k)
        .enumerate()
        .map(|(rank, relevance)| (2f64.powf(*relevance as f64) - 1.0) / (rank as f64 + 2.0).log2())
        .sum();
    Some(if idcg > 0.0 { dcg / idcg } else { 0.0 })
}

fn aggregate(outcomes: &[QueryOutcome]) -> CategoryMetrics {
    if outcomes.is_empty() {
        return CategoryMetrics::default();
    }
    let count = outcomes.len() as f64;
    CategoryMetrics {
        queries: outcomes.len(),
        recall_1: outcomes
            .iter()
            .map(|outcome| outcome.recalls[0])
            .sum::<f64>()
            / count,
        recall_3: outcomes
            .iter()
            .map(|outcome| outcome.recalls[1])
            .sum::<f64>()
            / count,
        recall_5: outcomes
            .iter()
            .map(|outcome| outcome.recalls[2])
            .sum::<f64>()
            / count,
        recall_10: outcomes
            .iter()
            .map(|outcome| outcome.recalls[3])
            .sum::<f64>()
            / count,
        mrr: outcomes
            .iter()
            .map(|outcome| outcome.reciprocal_rank)
            .sum::<f64>()
            / count,
        zero_result_rate: outcomes.iter().filter(|outcome| outcome.zero).count() as f64 / count,
        ndcg: {
            let values: Vec<_> = outcomes.iter().filter_map(|outcome| outcome.ndcg).collect();
            (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
        },
    }
}

#[derive(Clone, Debug, Default)]
pub struct SearchBench {
    pub count: usize,
    pub min_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub first_open_ms: f64,
    pub environment: String,
}

pub fn bench_search(root: &Path, config: &Config) -> AppResult<SearchBench> {
    let (_, queries) = load_corpus(&corpus_path(root))?;
    let prepared = PreparedSearch::open(root, config)?;
    let mut timings = Vec::new();
    let first_open_ms = prepared.index_open_ms();
    for round in 0..10 {
        for query in &queries {
            let options = evaluation_options(query);
            let response = prepared.search(config, &query.query, &options);
            if round > 0 {
                timings.push(response.timings.total_ms);
            }
        }
    }
    let min_ms = timings
        .iter()
        .copied()
        .min_by(f64::total_cmp)
        .unwrap_or(0.0);
    let max_ms = timings
        .iter()
        .copied()
        .max_by(f64::total_cmp)
        .unwrap_or(0.0);
    Ok(SearchBench {
        count: timings.len(),
        min_ms,
        p50_ms: percentile(&mut timings.clone(), 0.50).unwrap_or(0.0),
        p95_ms: percentile(&mut timings.clone(), 0.95).unwrap_or(0.0),
        p99_ms: percentile(&mut timings, 0.99).unwrap_or(0.0),
        max_ms,
        first_open_ms,
        environment: environment(),
    })
}

pub fn bench_build(
    chunks: usize,
) -> AppResult<(
    crate::model::BuildMetrics,
    crate::model::UpdateMetrics,
    crate::model::UpdateMetrics,
    String,
)> {
    let root = std::env::temp_dir().join(format!(
        "cairn-index-bench-{}-{}",
        std::process::id(),
        now_ms()
    ));
    fs::create_dir_all(root.join("src"))
        .map_err(|error| format!("create synthetic fixture: {error}"))?;
    let file_count = chunks.div_ceil(10);
    for file in 0..file_count {
        let mut body = String::new();
        for chunk in 0..10 {
            let index = file * 10 + chunk;
            if index >= chunks {
                break;
            }
            for line in 0..120 {
                body.push_str(&format!(
                    "fn synthetic_symbol_{index}_{line}() {{ let retrieval_term = {line}; }}\n"
                ));
            }
        }
        fs::write(root.join("src").join(format!("fixture_{file}.rs")), body)
            .map_err(|error| format!("write fixture: {error}"))?;
    }
    let metrics = full_build(&root, &Config::default())?;
    let one = root.join("src/fixture_0.rs");
    let mut body =
        fs::read_to_string(&one).map_err(|error| format!("read one-file fixture: {error}"))?;
    body.push_str("fn one_file_update_marker() {}\n");
    fs::write(&one, body).map_err(|error| format!("write one-file fixture: {error}"))?;
    let one_update =
        incremental_update(&root, &Config::default(), &["src/fixture_0.rs".to_string()])?;
    let mut ten_paths = Vec::new();
    for file in 0..10.min(file_count) {
        let relative = format!("src/fixture_{file}.rs");
        let path = root.join(&relative);
        let mut body =
            fs::read_to_string(&path).map_err(|error| format!("read ten-file fixture: {error}"))?;
        body.push_str(&format!("fn ten_file_update_marker_{file}() {{}}\n"));
        fs::write(path, body).map_err(|error| format!("write ten-file fixture: {error}"))?;
        ten_paths.push(relative);
    }
    let ten_update = incremental_update(&root, &Config::default(), &ten_paths)?;
    let environment = environment();
    fs::remove_dir_all(&root).map_err(|error| format!("remove synthetic fixture: {error}"))?;
    Ok((metrics, one_update, ten_update, environment))
}

#[derive(Clone, Debug, Default)]
pub struct BaselineRow {
    pub id: String,
    pub mode: String,
    pub index_ms: f64,
    pub baseline_ms: Option<f64>,
    pub index_hit: bool,
    pub index_time_to_first_expected_ms: Option<f64>,
    pub index_returned_files: usize,
    pub index_returned_bytes: usize,
    pub index_irrelevant_before_expected: Option<usize>,
    pub baseline_hit: Option<bool>,
    pub baseline_candidate_files: Option<usize>,
    pub baseline_bytes: Option<usize>,
    pub irrelevant_before_expected: Option<usize>,
    pub baseline_time_to_first_expected_ms: Option<f64>,
}

pub fn bench_compare(root: &Path, config: &Config) -> AppResult<Vec<BaselineRow>> {
    let (_, queries) = load_corpus(&corpus_path(root))?;
    let mut rows = Vec::new();
    for query in queries {
        let options = evaluation_options(&query);
        let response = search(root, config, &query.query, &options)?;
        let index_rank = response.results.iter().take(query.k).position(|result| {
            query
                .expected
                .iter()
                .any(|target| target_matches(target, result))
        });
        let index_hit = index_rank.is_some();
        let index_files = response
            .results
            .iter()
            .map(|result| result.chunk.path.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        if query.rg_patterns.is_empty() {
            rows.push(BaselineRow {
                id: query.id,
                mode: "natural-language-index-only".to_string(),
                index_ms: response.timings.total_ms,
                index_hit,
                index_time_to_first_expected_ms: index_hit.then_some(response.timings.total_ms),
                index_returned_files: index_files,
                index_returned_bytes: routing_bytes(&response),
                index_irrelevant_before_expected: index_rank,
                ..BaselineRow::default()
            });
            continue;
        }
        let start = Instant::now();
        let mut output = Vec::new();
        let mut baseline_time_to_first = None;
        for pattern in &query.rg_patterns {
            let result = Command::new("rg")
                .args(["-n", "--no-heading", "--color", "never", pattern, "."])
                .current_dir(root)
                .output();
            if let Ok(result) = result {
                output.extend_from_slice(&result.stdout);
                if baseline_time_to_first.is_none() {
                    let current = String::from_utf8_lossy(&output);
                    if current.lines().any(|line| {
                        query
                            .expected
                            .iter()
                            .any(|target| line.trim_start_matches("./").starts_with(&target.path))
                    }) {
                        baseline_time_to_first = Some(start.elapsed().as_secs_f64() * 1000.0);
                    }
                }
            }
        }
        let baseline_ms = start.elapsed().as_secs_f64() * 1000.0;
        let text = String::from_utf8_lossy(&output);
        let lines: Vec<_> = text.lines().collect();
        let first_expected = lines.iter().position(|line| {
            query
                .expected
                .iter()
                .any(|target| line.trim_start_matches("./").starts_with(&target.path))
        });
        let candidate_files = lines
            .iter()
            .filter_map(|line| line.split_once(':').map(|(path, _)| path))
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        rows.push(BaselineRow {
            id: query.id,
            mode: if query
                .tags
                .iter()
                .any(|tag| tag == "exact-identifier" || tag == "exact-knowledge")
            {
                "exact-query-baseline".to_string()
            } else {
                "expert-authored-pattern-baseline".to_string()
            },
            index_ms: response.timings.total_ms,
            baseline_ms: Some(baseline_ms),
            index_hit,
            index_time_to_first_expected_ms: index_hit.then_some(response.timings.total_ms),
            index_returned_files: index_files,
            index_returned_bytes: routing_bytes(&response),
            index_irrelevant_before_expected: index_rank,
            baseline_hit: Some(first_expected.is_some()),
            baseline_candidate_files: Some(candidate_files),
            baseline_bytes: Some(output.len()),
            irrelevant_before_expected: first_expected,
            baseline_time_to_first_expected_ms: baseline_time_to_first,
        });
    }
    Ok(rows)
}

fn routing_bytes(response: &crate::model::SearchResponse) -> usize {
    response
        .results
        .iter()
        .map(|result| {
            format!(
                "{}:{}-{}\t{}\t{}\t{:.6}\n",
                result.chunk.path,
                result.chunk.start_line,
                result.chunk.end_line,
                result.chunk.heading,
                result.chunk.symbol,
                result.score
            )
            .len()
        })
        .sum()
}

fn evaluation_options(query: &EvalQuery) -> SearchOptions {
    let mut options = SearchOptions {
        limit: query.k.max(10),
        scope: (!query.scope.is_empty()).then(|| query.scope.clone()),
        archive: query
            .tags
            .iter()
            .any(|tag| tag == "archive" || tag == "history" || tag == "archive-history"),
        ..SearchOptions::default()
    };
    for tier in &query.tiers {
        if let Some(tier) = Tier::parse(tier) {
            options.tiers.insert(tier);
        }
    }
    options
}

pub fn environment() -> String {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let rustc = Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown rustc".to_string());
    let cpu = fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|text| {
            text.lines()
                .find_map(|line| line.strip_prefix("model name\t: ").map(str::to_string))
        })
        .unwrap_or_else(|| "unknown CPU".to_string());
    format!("os={os}; arch={arch}; rust={rustc}; cpu={cpu}")
}

pub fn report_json(report: &EvalReport) -> String {
    let categories = report
        .categories
        .iter()
        .map(|(name, metrics)| format!("\"{}\":{}", json_escape(name), metrics_json(metrics)))
        .collect::<Vec<_>>()
        .join(",");
    format!("{{\"schema_version\":1,\"corpus_version\":{},\"corpus_path\":\"{}\",\"overall\":{},\"categories\":{{{}}},\"corpus_gaps\":[{}],\"failed_recall_at_5\":[{}]}}",
        report.corpus_version, json_escape(&report.corpus_path), metrics_json(&report.overall), categories,
        report.missing_categories.iter().map(|category| format!("\"{}\"", json_escape(category))).collect::<Vec<_>>().join(","),
        report.failures.iter().map(|id| format!("\"{}\"", json_escape(id))).collect::<Vec<_>>().join(","))
}

fn metrics_json(metrics: &CategoryMetrics) -> String {
    format!("{{\"queries\":{},\"recall_at_1\":{:.6},\"recall_at_3\":{:.6},\"recall_at_5\":{:.6},\"recall_at_10\":{:.6},\"mrr\":{:.6},\"zero_result_rate\":{:.6},\"ndcg\":{}}}",
        metrics.queries, metrics.recall_1, metrics.recall_3, metrics.recall_5, metrics.recall_10, metrics.mrr, metrics.zero_result_rate,
        metrics.ndcg.map(|value| format!("{value:.6}")).unwrap_or_else(|| "null".to_string()))
}
