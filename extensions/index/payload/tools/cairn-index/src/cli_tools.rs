use crate::cli::Invocation;
use crate::cli_args::{reject_args, take_positional, take_value, take_values};
use crate::cli_output::{
    build_json, optional_bool, optional_f64, optional_ratio, optional_usize, relative,
};
use crate::eval;
use crate::model::SCHEMA_VERSION;
use crate::store::{self, IndexPaths};
use crate::telemetry;
use crate::util::{atomic_write, json_escape, AppResult};
use std::fs;

pub(crate) fn command_session(invocation: &mut Invocation) -> AppResult<()> {
    let action = take_positional(&mut invocation.args, "session action")?;
    match action.as_str() {
        "start" => {
            let task = take_value(&mut invocation.args, "--task")?
                .ok_or_else(|| "session start requires --task <task-id>".to_string())?;
            let mode = take_value(&mut invocation.args, "--mode")?
                .unwrap_or_else(|| "indexed".to_string());
            reject_args(&invocation.args)?;
            let session =
                telemetry::session_start(&invocation.root, &invocation.config, &task, &mode)?;
            if invocation.json {
                println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"session start\",\"session_id\":\"{}\",\"task_id\":\"{}\",\"mode\":\"{}\",\"environment\":\"CAIRN_INDEX_SESSION={}\"}}", session.id, json_escape(&task), json_escape(&session.mode), session.id);
            } else {
                println!(
                    "Started session {} for task {task} ({}).",
                    session.id, session.mode
                );
                println!(
                    "Export CAIRN_INDEX_SESSION={} or pass --session {}.",
                    session.id, session.id
                );
            }
        }
        "finish" => {
            reject_args(&invocation.args)?;
            let session = telemetry::session_finish(
                &invocation.root,
                &invocation.config,
                invocation.session_id.as_deref(),
            )?;
            if invocation.json {
                println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"session finish\",\"session_id\":\"{}\",\"task_id\":\"{}\"}}", session.id, json_escape(&session.task));
            } else {
                println!("Finished session {} for task {}.", session.id, session.task);
            }
        }
        _ => return Err(format!("unknown session action: {action}").into()),
    }
    Ok(())
}

pub(crate) fn command_metrics(invocation: &mut Invocation) -> AppResult<()> {
    let action = take_positional(&mut invocation.args, "metrics action")?;
    match action.as_str() {
        "report" => {
            let session_filter = take_value(&mut invocation.args, "--session")?
                .or_else(|| invocation.session_id.clone());
            let task_filter = take_value(&mut invocation.args, "--task")?;
            let format = take_value(&mut invocation.args, "--format")?.unwrap_or_else(|| {
                if invocation.json {
                    "json".into()
                } else {
                    "human".into()
                }
            });
            reject_args(&invocation.args)?;
            print_metrics(
                invocation,
                session_filter.as_deref(),
                task_filter.as_deref(),
                &format,
            )
        }
        "reset" => {
            reject_args(&invocation.args)?;
            telemetry::reset_metrics(&invocation.root, &invocation.config)?;
            if invocation.json {
                println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"metrics reset\",\"usage_events_removed\":true}}")
            } else {
                println!("Removed local usage events; index and source files were not changed.")
            }
            Ok(())
        }
        _ => Err(format!("unknown metrics action: {action}").into()),
    }
}

fn print_metrics(
    invocation: &Invocation,
    session: Option<&str>,
    task: Option<&str>,
    format: &str,
) -> AppResult<()> {
    let paths = IndexPaths::new(&invocation.root, &invocation.config)?;
    let state = store::load_state(&paths.state)?;
    let fresh = state.source_hint == store::source_hint(&invocation.root, &invocation.config);
    let usage = telemetry::metrics(&invocation.root, &invocation.config, session, task)?;
    let evaluation_text = fs::read_to_string(paths.telemetry.join("eval-last.json")).ok();
    let evaluation = evaluation_text.as_deref().and_then(|text| {
        Some((
            store::json_f64(text, "recall_at_1")?,
            store::json_f64(text, "recall_at_5")?,
            store::json_f64(text, "mrr")?,
        ))
    });
    let base_bytes = fs::metadata(&paths.base)
        .map(|value| value.len())
        .unwrap_or(0);
    let delta_bytes = fs::metadata(&paths.delta)
        .map(|value| value.len())
        .unwrap_or(0);
    if format == "json" {
        let build = state
            .last_build
            .as_ref()
            .map(|metrics| {
                format!(
                    "{{\"duration_ms\":{:.3},\"throughput_mib_s\":{:.6},\"chunks\":{}}}",
                    metrics.total_ms, metrics.throughput_mib_s, metrics.chunks_produced
                )
            })
            .unwrap_or_else(|| "null".to_string());
        let update = state.last_update.as_ref().map(|metrics| format!("{{\"duration_ms\":{:.3},\"changed_files\":{},\"reused_chunks_percent\":{:.6}}}", metrics.total_ms, metrics.files_changed, metrics.reuse_percent)).unwrap_or_else(|| "null".to_string());
        let latency = usage.search_p50_ms.map(|p50| format!("{{\"count\":{},\"min_ms\":{:.3},\"p50_ms\":{:.3},\"p95_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}", usage.searches, usage.search_min_ms.unwrap_or(p50), p50, usage.search_p95_ms.unwrap_or(p50), usage.search_p99_ms.unwrap_or(p50), usage.search_max_ms.unwrap_or(p50))).unwrap_or_else(|| "null".to_string());
        let evaluation_json = evaluation.map(|(recall_1, recall_5, mrr)| format!("{{\"recall_at_1\":{recall_1:.6},\"recall_at_5\":{recall_5:.6},\"mrr\":{mrr:.6}}}")).unwrap_or_else(|| "null".to_string());
        println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"metrics report\",\"index_health\":{{\"generation\":{},\"source_state\":\"{}\",\"base_bytes\":{},\"delta_bytes\":{}}},\"build\":{},\"update\":{},\"usage\":{{\"searches\":{},\"zero_result_rate\":{},\"gets\":{},\"search_to_get_rate\":{},\"median_first_get_ms\":{},\"unopened_searches\":{},\"average_opened_results\":{},\"unique_files\":{},\"output_bytes\":{},\"snippet_bytes\":{},\"stale_attempts\":{},\"errors\":{},\"rebuilds\":{}}},\"search_latency\":{},\"evaluation\":{}}}",
            state.generation, if fresh { "fresh" } else { "stale" }, base_bytes, delta_bytes, build, update, usage.searches,
            optional_ratio(usage.zero_results, usage.searches), usage.gets, optional_ratio(usage.converted_searches, usage.searches), optional_f64(usage.median_first_get_ms), usage.unopened_searches,
            optional_f64(usage.average_opened_results), usage.unique_files, usage.output_bytes, usage.snippet_bytes, usage.stale_attempts, usage.errors, usage.rebuilds, latency, evaluation_json);
        return Ok(());
    }
    let markdown = format == "markdown";
    let heading = |name: &str| {
        if markdown {
            format!("## {name}")
        } else {
            name.to_string()
        }
    };
    println!("{}", heading("Index health"));
    println!("  generation: {}", state.generation);
    println!("  source state: {}", if fresh { "fresh" } else { "stale" });
    println!("  base size: {base_bytes} bytes");
    println!("  delta size: {delta_bytes} bytes");
    if let Some(build) = state.last_build {
        println!("\n{}", heading("Build"));
        println!("  last full build: {:.2} ms", build.total_ms);
        println!("  throughput: {:.2} MiB/s", build.throughput_mib_s);
    }
    if let Some(update) = state.last_update {
        println!("\n{}", heading("Updates"));
        println!("  last update: {:.2} ms", update.total_ms);
        println!("  changed files: {}", update.files_changed);
        println!("  reused chunks: {:.1}%", update.reuse_percent);
    }
    if usage.searches > 0 || usage.gets > 0 {
        println!("\n{}", heading("Usage"));
        println!("  searches: {}", usage.searches);
        if usage.searches > 0 {
            println!(
                "  zero results: {:.1}%",
                usage.zero_results as f64 * 100.0 / usage.searches as f64
            );
            println!(
                "  search -> get: {:.1}%",
                usage.converted_searches as f64 * 100.0 / usage.searches as f64
            );
        }
        if let Some(value) = usage.median_first_get_ms {
            println!("  median time to first get: {value:.0} ms");
        }
        println!("  returned output: {} bytes", usage.output_bytes);
        println!("  snippets: {} bytes", usage.snippet_bytes);
    }
    if let Some(p50) = usage.search_p50_ms {
        println!("\n{}", heading("Search latency"));
        println!("  p50: {p50:.2} ms");
        println!("  p95: {:.2} ms", usage.search_p95_ms.unwrap_or(p50));
        println!("  p99: {:.2} ms", usage.search_p99_ms.unwrap_or(p50));
        println!("  count: {}", usage.searches);
    }
    if let Some((recall_1, recall_5, mrr)) = evaluation {
        println!("\n{}", heading("Evaluation"));
        println!("  Recall@1: {recall_1:.3}");
        println!("  Recall@5: {recall_5:.3}");
        println!("  MRR: {mrr:.3}");
    }
    Ok(())
}

pub(crate) fn command_feedback(invocation: &mut Invocation) -> AppResult<()> {
    let query_id = take_value(&mut invocation.args, "--query-id")?
        .ok_or_else(|| "feedback requires --query-id".to_string())?;
    let used = take_values(&mut invocation.args, "--used")?;
    let missed = take_values(&mut invocation.args, "--missed")?;
    reject_args(&invocation.args)?;
    let session = telemetry::active_session(
        &invocation.root,
        &invocation.config,
        invocation.session_id.as_deref(),
    );
    telemetry::feedback(
        &invocation.root,
        &invocation.config,
        &query_id,
        &used,
        &missed,
        session.as_ref(),
    )?;
    if invocation.json {
        println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"feedback\",\"query_id\":\"{}\",\"used_count\":{},\"missed_count\":{}}}", json_escape(&query_id), used.len(), missed.len());
    } else {
        println!("Recorded local feedback for query {query_id}.");
    }
    Ok(())
}

pub(crate) fn command_eval(invocation: &mut Invocation) -> AppResult<()> {
    let action = take_positional(&mut invocation.args, "eval action")?;
    reject_args(&invocation.args)?;
    match action.as_str() {
        "init" => {
            let path = eval::eval_init(&invocation.root)?;
            if invocation.json {
                println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"eval init\",\"path\":\"{}\"}}", json_escape(&relative(&invocation.root, &path)));
            } else {
                println!("Evaluation corpus: {}", relative(&invocation.root, &path));
            }
        }
        "run" => {
            let report = eval::eval_run(&invocation.root, &invocation.config)?;
            let json = eval::report_json(&report);
            let paths = IndexPaths::new(&invocation.root, &invocation.config)?;
            fs::create_dir_all(&paths.telemetry)
                .map_err(|error| format!("create telemetry: {error}"))?;
            atomic_write(
                &paths.telemetry.join("eval-last.json"),
                format!("{json}\n").as_bytes(),
            )?;
            if invocation.json {
                println!("{json}");
            } else {
                println!(
                    "Evaluation corpus {} ({} queries)",
                    report.corpus_path, report.overall.queries
                );
                println!(
                    "  Recall@1/3/5/10: {:.3}/{:.3}/{:.3}/{:.3}",
                    report.overall.recall_1,
                    report.overall.recall_3,
                    report.overall.recall_5,
                    report.overall.recall_10
                );
                println!(
                    "  MRR: {:.3}; zero-result rate: {:.3}",
                    report.overall.mrr, report.overall.zero_result_rate
                );
                for (category, metrics) in report.categories {
                    println!(
                        "  {category}: n={} R@5={:.3} MRR={:.3}",
                        metrics.queries, metrics.recall_5, metrics.mrr
                    );
                }
                if !report.missing_categories.is_empty() {
                    println!("  corpus gaps: {}", report.missing_categories.join(", "));
                }
                if !report.failures.is_empty() {
                    println!("  failed Recall@5: {}", report.failures.join(", "));
                }
            }
        }
        _ => return Err(format!("unknown eval action: {action}").into()),
    }
    Ok(())
}

pub(crate) fn command_bench(invocation: &mut Invocation) -> AppResult<()> {
    let action = take_positional(&mut invocation.args, "bench action")?;
    match action.as_str() {
        "build" => {
            let chunks = take_value(&mut invocation.args, "--chunks")?
                .and_then(|value| value.parse().ok())
                .unwrap_or(1_000);
            reject_args(&invocation.args)?;
            if ![1_000, 10_000, 100_000].contains(&chunks) {
                return Err("--chunks must be 1000, 10000, or 100000".into());
            }
            let (metrics, one_update, ten_update, environment) = eval::bench_build(chunks)?;
            if invocation.json {
                println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"bench build\",\"synthetic_chunks_requested\":{chunks},\"environment\":\"{}\",\"metrics\":{},\"one_file_update\":{{\"duration_ms\":{:.3},\"reuse_percent\":{:.6},\"bytes_read\":{},\"bytes_written\":{}}},\"ten_file_update\":{{\"duration_ms\":{:.3},\"reuse_percent\":{:.6},\"bytes_read\":{},\"bytes_written\":{}}}}}", json_escape(&environment), build_json("bench build", 1, &metrics), one_update.total_ms, one_update.reuse_percent, one_update.bytes_read, one_update.bytes_written, ten_update.total_ms, ten_update.reuse_percent, ten_update.bytes_read, ten_update.bytes_written);
            } else {
                println!("Synthetic build target: {chunks} chunks");
                println!(
                    "  duration: {:.2} ms; produced: {} chunks; throughput: {:.2} MiB/s",
                    metrics.total_ms, metrics.chunks_produced, metrics.throughput_mib_s
                );
                println!(
                    "  one-file update: {:.2} ms ({:.1}% reused)",
                    one_update.total_ms, one_update.reuse_percent
                );
                println!(
                    "  ten-file update: {:.2} ms ({:.1}% reused)",
                    ten_update.total_ms, ten_update.reuse_percent
                );
                println!("  environment: {environment}");
            }
        }
        "search" => {
            reject_args(&invocation.args)?;
            let report = eval::bench_search(&invocation.root, &invocation.config)?;
            if invocation.json {
                println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"bench search\",\"marker\":\"warm-after-one-unmeasured-pass\",\"first_open_cache_state\":\"unknown\",\"first_open_ms\":{:.3},\"count\":{},\"min_ms\":{:.3},\"p50_ms\":{:.3},\"p95_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3},\"environment\":\"{}\"}}", report.first_open_ms, report.count, report.min_ms, report.p50_ms, report.p95_ms, report.p99_ms, report.max_ms, json_escape(&report.environment));
            } else {
                println!(
                    "First open: {:.2} ms (filesystem cache state unknown)",
                    report.first_open_ms
                );
                println!("Warm search after one unmeasured pass (n={})", report.count);
                println!(
                    "  min/p50/p95/p99/max: {:.2}/{:.2}/{:.2}/{:.2}/{:.2} ms",
                    report.min_ms, report.p50_ms, report.p95_ms, report.p99_ms, report.max_ms
                );
                println!("  environment: {}", report.environment);
            }
        }
        "compare" => {
            reject_args(&invocation.args)?;
            let rows = eval::bench_compare(&invocation.root, &invocation.config)?;
            if invocation.json {
                println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"bench compare\",\"environment\":\"{}\",\"rows\":[{}]}}", json_escape(&eval::environment()), rows.iter().map(|row| format!("{{\"id\":\"{}\",\"mode\":\"{}\",\"index_ms\":{:.3},\"index_time_to_first_expected_ms\":{},\"index_hit\":{},\"index_returned_files\":{},\"index_returned_bytes\":{},\"index_irrelevant_before_expected\":{},\"baseline_ms\":{},\"baseline_time_to_first_expected_ms\":{},\"baseline_hit\":{},\"baseline_candidate_files\":{},\"baseline_bytes\":{},\"baseline_irrelevant_before_expected\":{}}}", json_escape(&row.id), json_escape(&row.mode), row.index_ms, optional_f64(row.index_time_to_first_expected_ms), row.index_hit, row.index_returned_files, row.index_returned_bytes, optional_usize(row.index_irrelevant_before_expected), optional_f64(row.baseline_ms), optional_f64(row.baseline_time_to_first_expected_ms), optional_bool(row.baseline_hit), optional_usize(row.baseline_candidate_files), optional_usize(row.baseline_bytes), optional_usize(row.irrelevant_before_expected))).collect::<Vec<_>>().join(","));
            } else {
                println!("Index versus repository-search baseline");
                for row in rows {
                    println!(
                        "  {} [{}]: index {:.2} ms hit={}; baseline {} ms hit={} files={}",
                        row.id,
                        row.mode,
                        row.index_ms,
                        row.index_hit,
                        row.baseline_ms
                            .map(|v| format!("{v:.2}"))
                            .unwrap_or_else(|| "n/a".into()),
                        row.baseline_hit
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "n/a".into()),
                        row.baseline_candidate_files
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "n/a".into())
                    );
                }
                println!("Natural-language queries without authored patterns are not run as raw rg baselines.");
            }
        }
        _ => return Err(format!("unknown bench action: {action}").into()),
    }
    Ok(())
}
