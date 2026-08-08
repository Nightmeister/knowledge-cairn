use crate::config::Config;
use crate::model::{SearchOptions, SearchResponse, SCHEMA_VERSION};
use crate::store::{json_bool, json_f64, json_string, json_u128, json_u64, IndexPaths};
use crate::util::{atomic_write, hash_str, json_escape, now_ms, percentile, AppResult};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct Session {
    pub id: String,
    pub task: String,
    pub mode: String,
}

pub(crate) struct SearchEvent<'a> {
    pub(crate) query: &'a str,
    pub(crate) options: &'a SearchOptions,
    pub(crate) response: &'a SearchResponse,
    pub(crate) output_bytes: usize,
    pub(crate) session: Option<&'a Session>,
    pub(crate) error: Option<&'a str>,
}

pub(crate) struct CommandEvent<'a> {
    pub(crate) command: &'a str,
    pub(crate) duration_ms: f64,
    pub(crate) generation: u64,
    pub(crate) output_bytes: usize,
    pub(crate) session: Option<&'a Session>,
    pub(crate) error: Option<&'a str>,
}

pub fn active_session(root: &Path, config: &Config, explicit: Option<&str>) -> Option<Session> {
    if let Some(id) = explicit {
        let task = read_active(root, config)
            .filter(|session| session.id == id)
            .map(|session| session.task)
            .unwrap_or_default();
        return Some(Session {
            id: id.to_string(),
            task,
            mode: "indexed".to_string(),
        });
    }
    if let Ok(id) = std::env::var("CAIRN_INDEX_SESSION") {
        let task = read_active(root, config)
            .filter(|session| session.id == id)
            .map(|session| session.task)
            .unwrap_or_default();
        return Some(Session {
            id,
            task,
            mode: "indexed".to_string(),
        });
    }
    read_active(root, config)
}

fn read_active(root: &Path, config: &Config) -> Option<Session> {
    let paths = IndexPaths::new(root, config).ok()?;
    let text = fs::read_to_string(paths.telemetry.join("active-session.json")).ok()?;
    Some(Session {
        id: json_string(&text, "session_id")?,
        task: json_string(&text, "task_id").unwrap_or_default(),
        mode: json_string(&text, "mode").unwrap_or_else(|| "indexed".to_string()),
    })
}

pub fn session_start(root: &Path, config: &Config, task: &str, mode: &str) -> AppResult<Session> {
    let paths = IndexPaths::new(root, config)?;
    fs::create_dir_all(&paths.telemetry)
        .map_err(|error| format!("create telemetry directory: {error}"))?;
    let session = Session {
        id: hash_str(&format!(
            "session\0{}\0{}\0{}",
            now_ms(),
            task,
            std::process::id()
        )),
        task: task.to_string(),
        mode: mode.to_string(),
    };
    let json = format!("{{\"schema_version\":{SCHEMA_VERSION},\"session_id\":\"{}\",\"task_id\":\"{}\",\"mode\":\"{}\",\"started_ms\":{}}}\n",
        json_escape(&session.id), json_escape(task), json_escape(mode), now_ms());
    atomic_write(
        &paths.telemetry.join("active-session.json"),
        json.as_bytes(),
    )?;
    append_event(root, config, &format!("{{\"schema_version\":{SCHEMA_VERSION},\"event_type\":\"session_start\",\"timestamp_ms\":{},\"session_id\":\"{}\",\"task_id\":\"{}\",\"mode\":\"{}\"}}",
        now_ms(), json_escape(&session.id), json_escape(task), json_escape(mode)))?;
    Ok(session)
}

pub fn session_finish(root: &Path, config: &Config, explicit: Option<&str>) -> AppResult<Session> {
    let session = active_session(root, config, explicit)
        .ok_or_else(|| "no active session; pass --session or start one".to_string())?;
    append_event(root, config, &format!("{{\"schema_version\":{SCHEMA_VERSION},\"event_type\":\"session_finish\",\"timestamp_ms\":{},\"session_id\":\"{}\",\"task_id\":\"{}\"}}",
        now_ms(), json_escape(&session.id), json_escape(&session.task)))?;
    let paths = IndexPaths::new(root, config)?;
    let active = paths.telemetry.join("active-session.json");
    if active.exists() {
        fs::remove_file(active).map_err(|error| format!("remove active session: {error}"))?;
    }
    Ok(session)
}

pub fn record_search(root: &Path, config: &Config, event: SearchEvent<'_>) -> AppResult<()> {
    if !config.telemetry_enabled {
        return Ok(());
    }
    let SearchEvent {
        query,
        options,
        response,
        output_bytes,
        session,
        error,
    } = event;
    let ids = response
        .results
        .iter()
        .map(|result| format!("\"{}\"", json_escape(&result.chunk.id)))
        .collect::<Vec<_>>()
        .join(",");
    let filters = format!(
        "scope={};tiers={};archive={};methodology={};under={};snippets={}",
        options.scope.as_deref().unwrap_or("all"),
        options
            .tiers
            .iter()
            .map(|tier| tier.as_str())
            .collect::<Vec<_>>()
            .join(","),
        options.archive,
        options.methodology,
        options.under.as_deref().unwrap_or(""),
        options.snippets
    );
    let query_text = if config.store_query_text {
        format!("\"{}\"", json_escape(query))
    } else {
        "null".to_string()
    };
    let event = format!("{{\"schema_version\":{SCHEMA_VERSION},\"event_type\":\"query\",\"timestamp_ms\":{},\"session_id\":\"{}\",\"task_id\":\"{}\",\"command\":\"search\",\"duration_ms\":{:.3},\"query_id\":\"{}\",\"query_hash\":\"{}\",\"query_text\":{},\"filters\":\"{}\",\"result_count\":{},\"result_ids\":[{}],\"snippet_bytes\":{},\"output_bytes\":{},\"generation\":{},\"fresh\":{},\"error\":{}}}",
        now_ms(), json_escape(session.map(|value| value.id.as_str()).unwrap_or("")), json_escape(session.map(|value| value.task.as_str()).unwrap_or("")),
        response.timings.total_ms, json_escape(&response.query_id), hash_str(query), query_text, json_escape(&filters), response.results.len(), ids,
        response.returned_snippet_bytes, output_bytes, response.generation, response.fresh,
        error.map(|value| format!("\"{}\"", json_escape(value))).unwrap_or_else(|| "null".to_string()));
    append_event(root, config, &event)
}

pub fn record_get(
    root: &Path,
    config: &Config,
    query_id: &str,
    result_id: &str,
    path: &str,
    output_bytes: usize,
    session: Option<&Session>,
) -> AppResult<()> {
    if !config.telemetry_enabled {
        return Ok(());
    }
    append_event(root, config, &format!("{{\"schema_version\":{SCHEMA_VERSION},\"event_type\":\"get\",\"timestamp_ms\":{},\"session_id\":\"{}\",\"task_id\":\"{}\",\"command\":\"get\",\"query_id\":\"{}\",\"result_id\":\"{}\",\"path\":\"{}\",\"output_bytes\":{}}}",
        now_ms(), json_escape(session.map(|value| value.id.as_str()).unwrap_or("")), json_escape(session.map(|value| value.task.as_str()).unwrap_or("")),
        json_escape(query_id), json_escape(result_id), json_escape(path), output_bytes))
}

pub fn infer_query_id(
    root: &Path,
    config: &Config,
    result_id: &str,
    session: Option<&Session>,
) -> String {
    let Ok(paths) = IndexPaths::new(root, config) else {
        return String::new();
    };
    let Ok(text) = fs::read_to_string(paths.telemetry.join("events.jsonl")) else {
        return String::new();
    };
    text.lines()
        .rev()
        .find_map(|line| {
            if json_string(line, "event_type").as_deref() != Some("query") {
                return None;
            }
            if let Some(session) = session {
                if json_string(line, "session_id").as_deref() != Some(session.id.as_str()) {
                    return None;
                }
            }
            if !line.contains(&format!("\"{}\"", result_id)) {
                return None;
            }
            json_string(line, "query_id")
        })
        .unwrap_or_default()
}

pub fn feedback(
    root: &Path,
    config: &Config,
    query_id: &str,
    used: &[String],
    missed: &[String],
    session: Option<&Session>,
) -> AppResult<()> {
    let used = used
        .iter()
        .map(|value| format!("\"{}\"", json_escape(value)))
        .collect::<Vec<_>>()
        .join(",");
    let missed = missed
        .iter()
        .map(|value| format!("\"{}\"", json_escape(value)))
        .collect::<Vec<_>>()
        .join(",");
    append_event(root, config, &format!("{{\"schema_version\":{SCHEMA_VERSION},\"event_type\":\"feedback\",\"timestamp_ms\":{},\"session_id\":\"{}\",\"task_id\":\"{}\",\"query_id\":\"{}\",\"used\":[{}],\"missed\":[{}]}}",
        now_ms(), json_escape(session.map(|value| value.id.as_str()).unwrap_or("")), json_escape(session.map(|value| value.task.as_str()).unwrap_or("")), json_escape(query_id), used, missed))
}

pub fn record_command(root: &Path, config: &Config, event: CommandEvent<'_>) -> AppResult<()> {
    if !config.telemetry_enabled {
        return Ok(());
    }
    let CommandEvent {
        command,
        duration_ms,
        generation,
        output_bytes,
        session,
        error,
    } = event;
    append_event(root, config, &format!("{{\"schema_version\":{SCHEMA_VERSION},\"event_type\":\"command\",\"timestamp_ms\":{},\"session_id\":\"{}\",\"task_id\":\"{}\",\"command\":\"{}\",\"duration_ms\":{:.3},\"generation\":{},\"output_bytes\":{},\"error\":{}}}",
        now_ms(), json_escape(session.map(|value| value.id.as_str()).unwrap_or("")), json_escape(session.map(|value| value.task.as_str()).unwrap_or("")),
        json_escape(command), duration_ms, generation, output_bytes, error.map(|value| format!("\"{}\"", json_escape(value))).unwrap_or_else(|| "null".to_string())))
}

fn append_event(root: &Path, config: &Config, event: &str) -> AppResult<()> {
    let paths = IndexPaths::new(root, config)?;
    fs::create_dir_all(&paths.telemetry)
        .map_err(|error| format!("create telemetry directory: {error}"))?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(paths.telemetry.join("events.jsonl"))
        .map_err(|error| format!("open telemetry events: {error}"))?;
    Ok(writeln!(file, "{event}").map_err(|error| format!("append telemetry event: {error}"))?)
}

#[derive(Clone, Debug, Default)]
pub struct UsageReport {
    pub searches: usize,
    pub zero_results: usize,
    pub gets: usize,
    pub converted_searches: usize,
    pub unopened_searches: usize,
    pub median_first_get_ms: Option<f64>,
    pub average_opened_results: Option<f64>,
    pub unique_files: usize,
    pub snippet_bytes: u64,
    pub output_bytes: u64,
    pub stale_attempts: usize,
    pub errors: usize,
    pub rebuilds: usize,
    pub search_min_ms: Option<f64>,
    pub search_p50_ms: Option<f64>,
    pub search_p95_ms: Option<f64>,
    pub search_p99_ms: Option<f64>,
    pub search_max_ms: Option<f64>,
}

pub fn metrics(
    root: &Path,
    config: &Config,
    session_filter: Option<&str>,
    task_filter: Option<&str>,
) -> AppResult<UsageReport> {
    let paths = IndexPaths::new(root, config)?;
    let text = match fs::read_to_string(paths.telemetry.join("events.jsonl")) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("read events: {error}").into()),
    };
    let mut report = UsageReport::default();
    let mut query_times = BTreeMap::new();
    let mut opened: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut first_get = BTreeMap::new();
    let mut files = BTreeSet::new();
    let mut latencies = Vec::new();
    for line in text.lines() {
        if session_filter
            .is_some_and(|filter| json_string(line, "session_id").as_deref() != Some(filter))
        {
            continue;
        }
        if task_filter.is_some_and(|filter| json_string(line, "task_id").as_deref() != Some(filter))
        {
            continue;
        }
        match json_string(line, "event_type").as_deref() {
            Some("query") => {
                report.searches += 1;
                if json_u64(line, "result_count") == Some(0) {
                    report.zero_results += 1;
                }
                if json_bool(line, "fresh") == Some(false) {
                    report.stale_attempts += 1;
                }
                if line.contains("\"error\":\"") {
                    report.errors += 1;
                }
                report.snippet_bytes += json_u64(line, "snippet_bytes")
                    .or_else(|| json_u64(line, "result_bytes"))
                    .unwrap_or(0);
                report.output_bytes += json_u64(line, "output_bytes").unwrap_or(0);
                if let Some(duration) = json_f64(line, "duration_ms") {
                    latencies.push(duration);
                }
                if let (Some(id), Some(timestamp)) = (
                    json_string(line, "query_id"),
                    json_u128(line, "timestamp_ms"),
                ) {
                    query_times.insert(id, timestamp);
                }
            }
            Some("get") => {
                report.gets += 1;
                report.output_bytes += json_u64(line, "output_bytes").unwrap_or(0);
                if let Some(path) = json_string(line, "path") {
                    files.insert(path);
                }
                if let (Some(query), Some(result), Some(timestamp)) = (
                    json_string(line, "query_id"),
                    json_string(line, "result_id"),
                    json_u128(line, "timestamp_ms"),
                ) {
                    opened.entry(query.clone()).or_default().insert(result);
                    first_get.entry(query).or_insert(timestamp);
                }
            }
            Some("command") => {
                report.output_bytes += json_u64(line, "output_bytes").unwrap_or(0);
                if line.contains("\"error\":\"") {
                    report.errors += 1;
                }
                if json_string(line, "command").as_deref() == Some("build") {
                    report.rebuilds += 1;
                }
            }
            _ => {}
        }
    }
    report.converted_searches = opened
        .keys()
        .filter(|id| query_times.contains_key(*id))
        .count();
    report.unopened_searches = report.searches.saturating_sub(report.converted_searches);
    report.unique_files = files.len();
    if report.converted_searches > 0 {
        report.average_opened_results = Some(
            opened.values().map(BTreeSet::len).sum::<usize>() as f64
                / report.converted_searches as f64,
        );
    }
    let mut delays: Vec<f64> = first_get
        .iter()
        .filter_map(|(id, timestamp)| {
            query_times
                .get(id)
                .map(|start| timestamp.saturating_sub(*start) as f64)
        })
        .collect();
    report.median_first_get_ms = percentile(&mut delays, 0.5);
    if !latencies.is_empty() {
        report.search_min_ms = latencies.iter().copied().min_by(f64::total_cmp);
        report.search_max_ms = latencies.iter().copied().max_by(f64::total_cmp);
        report.search_p50_ms = percentile(&mut latencies.clone(), 0.50);
        report.search_p95_ms = percentile(&mut latencies.clone(), 0.95);
        report.search_p99_ms = percentile(&mut latencies, 0.99);
    }
    Ok(report)
}

pub fn reset_metrics(root: &Path, config: &Config) -> AppResult<()> {
    let paths = IndexPaths::new(root, config)?;
    let events = paths.telemetry.join("events.jsonl");
    if events.exists() {
        fs::remove_file(events).map_err(|error| format!("remove events: {error}"))?;
    }
    Ok(())
}
