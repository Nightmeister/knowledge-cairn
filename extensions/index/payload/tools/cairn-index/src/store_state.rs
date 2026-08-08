use crate::model::{
    BuildMetrics, State, UpdateMetrics, CHUNKER_VERSION, FORMAT_VERSION, PARSER_VERSION,
    SCHEMA_VERSION, TERM_INDEXER_VERSION,
};
use crate::util::{atomic_write, json_escape, AppResult};
use std::fs;
use std::path::Path;

pub fn write_state(path: &Path, state: &State) -> AppResult<()> {
    let build = state.last_build.as_ref().map(|metrics| format!(
        "{{\"total_ms\":{:.3},\"files_scanned\":{},\"files_indexed\":{},\"bytes_scanned\":{},\"chunks_produced\":{},\"throughput_mib_s\":{:.6},\"output_bytes\":{},\"source_bytes\":{},\"compression_ratio\":{:.6},\"peak_rss_kib\":{},\"parser_ms\":{:.3},\"postings_ms\":{:.3},\"serialization_ms\":{:.3}}}",
        metrics.total_ms, metrics.files_scanned, metrics.files_indexed, metrics.bytes_scanned, metrics.chunks_produced, metrics.throughput_mib_s,
        metrics.output_bytes, metrics.source_bytes, metrics.compression_ratio, metrics.peak_rss_kib.map(|v| v.to_string()).unwrap_or_else(|| "null".to_string()),
        metrics.parser_ms, metrics.postings_ms, metrics.serialization_ms
    )).unwrap_or_else(|| "null".to_string());
    let update = state.last_update.as_ref().map(|metrics| format!(
        "{{\"total_ms\":{:.3},\"files_added\":{},\"files_changed\":{},\"files_deleted\":{},\"files_renamed\":{},\"chunks_added\":{},\"chunks_changed\":{},\"chunks_reused\":{},\"chunks_deleted\":{},\"bytes_read\":{},\"bytes_written\":{},\"delta_bytes\":{},\"reuse_percent\":{:.6},\"compaction_recommended\":{}}}",
        metrics.total_ms, metrics.files_added, metrics.files_changed, metrics.files_deleted, metrics.files_renamed, metrics.chunks_added, metrics.chunks_changed,
        metrics.chunks_reused, metrics.chunks_deleted, metrics.bytes_read, metrics.bytes_written, metrics.delta_bytes, metrics.reuse_percent, metrics.compaction_recommended
    )).unwrap_or_else(|| "null".to_string());
    let json = format!(
        "{{\n  \"schema_version\": {SCHEMA_VERSION},\n  \"format_version\": {FORMAT_VERSION},\n  \"parser_version\": \"{PARSER_VERSION}\",\n  \"chunker_version\": \"{CHUNKER_VERSION}\",\n  \"term_indexer_version\": \"{TERM_INDEXER_VERSION}\",\n  \"generation\": {},\n  \"config_hash\": \"{}\",\n  \"git_head\": \"{}\",\n  \"source_hint\": \"{}\",\n  \"updated_unix_ms\": {},\n  \"last_build\": {build},\n  \"last_update\": {update}\n}}\n",
        state.generation, json_escape(&state.config_hash), json_escape(&state.git_head), json_escape(&state.source_hint), state.updated_unix_ms
    );
    atomic_write(path, json.as_bytes())
}

pub fn load_state(path: &Path) -> AppResult<State> {
    let text =
        fs::read_to_string(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    let format = json_u64(&text, "format_version")
        .ok_or_else(|| "state lacks format_version".to_string())? as u32;
    if format != FORMAT_VERSION {
        return Err(format!("state format {format} is unsupported").into());
    }
    let parser = json_string(&text, "parser_version").unwrap_or_default();
    if parser != PARSER_VERSION {
        return Err(
            format!("state parser version {parser} is incompatible with {PARSER_VERSION}").into(),
        );
    }
    let chunker = json_string(&text, "chunker_version").unwrap_or_default();
    if chunker != CHUNKER_VERSION {
        return Err(format!(
            "state chunker version {chunker} is incompatible with {CHUNKER_VERSION}"
        )
        .into());
    }
    let term_indexer = json_string(&text, "term_indexer_version").unwrap_or_default();
    if term_indexer != TERM_INDEXER_VERSION {
        return Err(format!(
            "state term indexer version {term_indexer} is incompatible with {TERM_INDEXER_VERSION}"
        )
        .into());
    }
    let last_build = object_slice(&text, "last_build").map(|object| BuildMetrics {
        total_ms: json_f64(object, "total_ms").unwrap_or(0.0),
        files_scanned: json_u64(object, "files_scanned").unwrap_or(0) as usize,
        files_indexed: json_u64(object, "files_indexed").unwrap_or(0) as usize,
        bytes_scanned: json_u64(object, "bytes_scanned").unwrap_or(0),
        chunks_produced: json_u64(object, "chunks_produced").unwrap_or(0) as usize,
        throughput_mib_s: json_f64(object, "throughput_mib_s").unwrap_or(0.0),
        output_bytes: json_u64(object, "output_bytes").unwrap_or(0),
        source_bytes: json_u64(object, "source_bytes").unwrap_or(0),
        compression_ratio: json_f64(object, "compression_ratio").unwrap_or(0.0),
        peak_rss_kib: json_u64(object, "peak_rss_kib"),
        parser_ms: json_f64(object, "parser_ms").unwrap_or(0.0),
        postings_ms: json_f64(object, "postings_ms").unwrap_or(0.0),
        serialization_ms: json_f64(object, "serialization_ms").unwrap_or(0.0),
    });
    let last_update = object_slice(&text, "last_update").map(|object| UpdateMetrics {
        total_ms: json_f64(object, "total_ms").unwrap_or(0.0),
        files_added: json_u64(object, "files_added").unwrap_or(0) as usize,
        files_changed: json_u64(object, "files_changed").unwrap_or(0) as usize,
        files_deleted: json_u64(object, "files_deleted").unwrap_or(0) as usize,
        files_renamed: json_u64(object, "files_renamed").unwrap_or(0) as usize,
        chunks_added: json_u64(object, "chunks_added").unwrap_or(0) as usize,
        chunks_changed: json_u64(object, "chunks_changed").unwrap_or(0) as usize,
        chunks_reused: json_u64(object, "chunks_reused").unwrap_or(0) as usize,
        chunks_deleted: json_u64(object, "chunks_deleted").unwrap_or(0) as usize,
        bytes_read: json_u64(object, "bytes_read").unwrap_or(0),
        bytes_written: json_u64(object, "bytes_written").unwrap_or(0),
        delta_bytes: json_u64(object, "delta_bytes").unwrap_or(0),
        reuse_percent: json_f64(object, "reuse_percent").unwrap_or(0.0),
        compaction_recommended: json_bool(object, "compaction_recommended").unwrap_or(false),
    });
    Ok(State {
        generation: json_u64(&text, "generation")
            .ok_or_else(|| "state lacks generation".to_string())?,
        config_hash: json_string(&text, "config_hash").unwrap_or_default(),
        git_head: json_string(&text, "git_head").unwrap_or_default(),
        source_hint: json_string(&text, "source_hint").unwrap_or_default(),
        updated_unix_ms: json_u128(&text, "updated_unix_ms").unwrap_or(0),
        last_build,
        last_update,
    })
}

pub fn json_string(text: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\"");
    let rest = text.get(text.find(&marker)? + marker.len()..)?.trim_start();
    let rest = rest.strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let mut value = String::new();
    let mut escaped = false;
    for character in rest.chars() {
        if escaped {
            value.push(match character {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => other,
            });
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else if character == '"' {
            return Some(value);
        } else {
            value.push(character);
        }
    }
    None
}

pub fn json_u64(text: &str, key: &str) -> Option<u64> {
    json_number(text, key)?.parse().ok()
}
pub fn json_u128(text: &str, key: &str) -> Option<u128> {
    json_number(text, key)?.parse().ok()
}
pub fn json_f64(text: &str, key: &str) -> Option<f64> {
    json_number(text, key)?.parse().ok()
}
pub fn json_bool(text: &str, key: &str) -> Option<bool> {
    match json_number(text, key)? {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn json_number<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let marker = format!("\"{key}\"");
    let rest = text
        .get(text.find(&marker)? + marker.len()..)?
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    let end = rest
        .find(|character: char| character == ',' || character == '}' || character.is_whitespace())
        .unwrap_or(rest.len());
    Some(&rest[..end])
}

fn object_slice<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let marker = format!("\"{key}\"");
    let rest = text
        .get(text.find(&marker)? + marker.len()..)?
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    if rest.starts_with("null") || !rest.starts_with('{') {
        return None;
    }
    let end = rest.find('}')?;
    Some(&rest[..=end])
}
