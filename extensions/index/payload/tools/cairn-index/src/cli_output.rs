use crate::json::JsonObject;
use crate::model::{BuildMetrics, Kind, SearchResponse, SearchResult, Tier, SCHEMA_VERSION};
use crate::util::json_escape;
use std::path::Path;

pub(crate) fn format_search(response: &SearchResponse, json: bool) -> String {
    if json {
        return search_json(response);
    }
    let mut lines = vec![format!(
        "CAIRN-SEARCH {SCHEMA_VERSION} state={} generation={} results={} candidates={} query={}",
        if response.fresh { "fresh" } else { "stale" },
        response.generation,
        response.results.len(),
        response.candidate_count,
        response.query_id
    )];
    for result in &response.results {
        let route_kind = if result.chunk.kind == Kind::Code {
            if is_test_path(&result.chunk.path) {
                "test"
            } else {
                "code"
            }
        } else {
            result.chunk.tier.as_str()
        };
        let mut fields = vec![
            result.chunk.id.clone(),
            format!(
                "{}:{}-{}",
                compact_escape(&result.chunk.path),
                result.chunk.start_line,
                result.chunk.end_line
            ),
            route_kind.to_string(),
        ];
        if result.chunk.provisional {
            fields.push("provisional".to_string());
        }
        if !result.match_lines.is_empty() {
            fields.push(format!(
                "matches={}",
                result
                    .match_lines
                    .iter()
                    .take(8)
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        let label = if !result.chunk.heading.is_empty() {
            &result.chunk.heading
        } else {
            &result.chunk.symbol
        };
        if !label.is_empty() {
            fields.push(format!("label={}", compact_escape(label)));
        }
        lines.push(fields.join("\t"));
        if !result.snippet.is_empty() {
            lines.push(format!("  snippet={}", compact_escape(&result.snippet)));
        }
    }
    lines.join("\n")
}

fn search_json(response: &SearchResponse) -> String {
    let mut timings = JsonObject::new();
    timings
        .raw("total", &format!("{:.3}", response.timings.total_ms))
        .raw(
            "index_open",
            &format!("{:.3}", response.timings.index_open_ms),
        )
        .raw(
            "query_parse",
            &format!("{:.3}", response.timings.query_parse_ms),
        )
        .raw(
            "postings_lookup",
            &format!("{:.3}", response.timings.postings_lookup_ms),
        )
        .raw("ranking", &format!("{:.3}", response.timings.ranking_ms))
        .raw(
            "materialization",
            &format!("{:.3}", response.timings.materialization_ms),
        );
    let results = response
        .results
        .iter()
        .map(|result| result_json(result, !result.snippet.is_empty()))
        .collect::<Vec<_>>()
        .join(",");

    let mut output = JsonObject::new();
    output
        .value("schema_version", SCHEMA_VERSION)
        .string("command", "search")
        .string("query_id", &response.query_id)
        .value("index_generation", response.generation)
        .string(
            "source_state",
            if response.fresh { "fresh" } else { "stale" },
        )
        .value("candidate_chunks", response.candidate_count)
        .value("result_count", response.results.len())
        .value("returned_snippet_bytes", response.returned_snippet_bytes)
        .raw("timings_ms", &timings.finish())
        .raw("results", &format!("[{results}]"));
    output.finish()
}

pub(crate) fn compact_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\r', "\\r")
        .replace('\n', "\\n")
}

pub(crate) fn result_json(result: &SearchResult, include_snippet: bool) -> String {
    let match_lines = result
        .match_lines
        .iter()
        .take(8)
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let mut score = JsonObject::new();
    score
        .raw("lexical", &format!("{:.6}", result.components.lexical))
        .raw(
            "field_boost",
            &format!("{:.6}", result.components.field_boost),
        )
        .raw(
            "tier_boost",
            &format!("{:.6}", result.components.tier_boost),
        )
        .raw(
            "path_boost",
            &format!("{:.6}", result.components.path_boost),
        );
    let namespace = if result.chunk.tier == Tier::Methodology {
        "methodology"
    } else if result.chunk.kind == Kind::Code {
        "code"
    } else {
        "project-knowledge"
    };
    let document_kind = if result.chunk.metadata.doc_type.is_empty() {
        result.chunk.kind.as_str()
    } else {
        &result.chunk.metadata.doc_type
    };
    let mut output = JsonObject::new();
    output
        .string("result_id", &result.chunk.id)
        .string("path", &result.chunk.path)
        .string("heading", &result.chunk.heading)
        .string("symbol", &result.chunk.symbol)
        .value("start_line", result.chunk.start_line)
        .value("end_line", result.chunk.end_line)
        .raw("match_lines", &format!("[{match_lines}]"))
        .value("match_line_count", result.match_lines.len())
        .string("tier", result.chunk.tier.as_str())
        .string("namespace", namespace)
        .string("source_kind", result.chunk.kind.as_str())
        .string("document_kind", document_kind)
        .string("source_of_truth", &result.chunk.metadata.source_of_truth)
        .value("provisional", result.chunk.provisional)
        .raw("score", &format!("{:.6}", result.score))
        .raw("score_components", &score.finish());
    if include_snippet {
        output.string("snippet", &result.snippet);
    }
    output.finish()
}

pub(crate) fn build_json(command: &str, generation: u64, metrics: &BuildMetrics) -> String {
    let mut output = JsonObject::new();
    output
        .value("schema_version", SCHEMA_VERSION)
        .string("command", command)
        .value("generation", generation)
        .raw("duration_ms", &format!("{:.3}", metrics.total_ms))
        .value("files_scanned", metrics.files_scanned)
        .value("files_indexed", metrics.files_indexed)
        .value("bytes_scanned", metrics.bytes_scanned)
        .value("chunks_produced", metrics.chunks_produced)
        .raw(
            "throughput_mib_s",
            &format!("{:.6}", metrics.throughput_mib_s),
        )
        .value("output_bytes", metrics.output_bytes)
        .value("source_bytes", metrics.source_bytes)
        .raw(
            "compression_ratio",
            &format!("{:.6}", metrics.compression_ratio),
        )
        .raw("peak_rss_kib", &optional_u64(metrics.peak_rss_kib))
        .raw("parser_ms", &format!("{:.3}", metrics.parser_ms))
        .raw("postings_build_ms", &format!("{:.3}", metrics.postings_ms))
        .raw(
            "serialization_ms",
            &format!("{:.3}", metrics.serialization_ms),
        );
    output.finish()
}

pub(crate) fn is_test_path(path: &str) -> bool {
    path.starts_with("tests/")
        || path.contains("/tests/")
        || path.contains("_test.")
        || path.contains(".test.")
        || path.contains(".spec.")
}

pub(crate) fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

pub(crate) fn json_array(values: &[String]) -> String {
    values
        .iter()
        .map(|value| format!("\"{}\"", json_escape(value)))
        .collect::<Vec<_>>()
        .join(",")
}

pub(crate) fn optional_json_string(value: Option<&str>) -> String {
    value
        .map(|value| format!("\"{}\"", json_escape(value)))
        .unwrap_or_else(|| "null".to_string())
}

pub(crate) fn optional_f64(value: Option<f64>) -> String {
    value
        .map(|value| format!("{value:.6}"))
        .unwrap_or_else(|| "null".to_string())
}

pub(crate) fn optional_ratio(numerator: usize, denominator: usize) -> String {
    if denominator == 0 {
        "null".to_string()
    } else {
        format!("{:.6}", numerator as f64 / denominator as f64)
    }
}

pub(crate) fn optional_usize(value: Option<usize>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "null".to_string())
}

pub(crate) fn optional_u64(value: Option<u64>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "null".to_string())
}

pub(crate) fn optional_bool(value: Option<bool>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "null".to_string())
}
