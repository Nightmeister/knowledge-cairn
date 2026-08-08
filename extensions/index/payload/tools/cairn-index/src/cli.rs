use crate::cli_args::{
    parse_search_options, reject_args, take_flag, take_positional, take_usize, take_value,
    take_values,
};
use crate::cli_output::{
    build_json, compact_escape, format_search, is_test_path, json_array, optional_json_string,
    relative, result_json,
};
use crate::cli_tools::{
    command_bench, command_eval, command_feedback, command_metrics, command_session,
};
use crate::config::{discover_root, Config};
use crate::eval;
use crate::ingest::tokenize;
use crate::model::{SearchOptions, Tier, SCHEMA_VERSION};
use crate::store::{self, IndexPaths};
use crate::telemetry;
use crate::util::{atomic_write, contained_path, json_escape, valid_relative_path, AppResult};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::time::Instant;

pub(crate) struct Invocation {
    pub(crate) args: Vec<String>,
    pub(crate) root: std::path::PathBuf,
    pub(crate) config: Config,
    pub(crate) json: bool,
    pub(crate) session_id: Option<String>,
}

struct FileRoute {
    path: String,
    score: f64,
    locations: Vec<crate::model::SearchResult>,
}

struct IntentRequest {
    command: &'static str,
    brief: Option<String>,
    targets: Vec<String>,
    archive: bool,
    max_files: usize,
    locations_per_file: usize,
    ensure_current: bool,
}

pub fn run(raw: Vec<String>) -> AppResult<()> {
    if raw.len() <= 1 || raw.iter().any(|arg| arg == "--help" || arg == "-h") {
        print_help();
        return Ok(());
    }
    let mut args = raw.into_iter().skip(1).collect::<Vec<_>>();
    let json = take_flag(&mut args, "--json");
    let root_value = take_value(&mut args, "--root")?;
    let session_id = take_value(&mut args, "--session")?;
    let root = discover_root(root_value.as_deref())?;
    let config = Config::load(&root)?;
    let invocation = Invocation {
        args,
        root,
        config,
        json,
        session_id,
    };
    dispatch(invocation)
}

fn dispatch(mut invocation: Invocation) -> AppResult<()> {
    let command = invocation
        .args
        .first()
        .cloned()
        .ok_or_else(|| "missing command".to_string())?;
    invocation.args.remove(0);
    match command.as_str() {
        "init" => command_init(&invocation),
        "build" => command_build(&invocation),
        "update" => command_update(&mut invocation),
        "compact" => command_compact(&invocation),
        "status" => command_status(&invocation),
        "verify" => command_verify(&invocation),
        "clean" => command_clean(&invocation),
        "search" => command_search(&mut invocation),
        "get" => command_get(&mut invocation),
        "context" => command_context(&mut invocation),
        "task-context" => command_task_context(&mut invocation),
        "before-edit" => command_before_edit(&mut invocation),
        "related" => command_related(&mut invocation),
        "session" => command_session(&mut invocation),
        "metrics" => command_metrics(&mut invocation),
        "feedback" => command_feedback(&mut invocation),
        "eval" => command_eval(&mut invocation),
        "bench" => command_bench(&mut invocation),
        "version" | "--version" | "-V" => {
            println!(
                "cairn-index {}",
                option_env!("CARGO_PKG_VERSION").unwrap_or("0.1.0")
            );
            Ok(())
        }
        _ => Err(format!("unknown command: {command}").into()),
    }
}

fn command_init(invocation: &Invocation) -> AppResult<()> {
    let cairn = invocation.root.join(".cairn");
    fs::create_dir_all(&cairn).map_err(|error| format!("create {}: {error}", cairn.display()))?;
    let config_path = cairn.join("index.toml");
    let mut created = Vec::new();
    if !config_path.exists() {
        atomic_write(&config_path, Config::template().as_bytes())?;
        created.push(".cairn/index.toml");
    }
    let ignore_path = cairn.join(".gitignore");
    let ignore = fs::read_to_string(&ignore_path).unwrap_or_default();
    if !ignore.lines().any(|line| line.trim() == "index/") {
        let content = if ignore.is_empty() {
            "index/\n".to_string()
        } else {
            format!(
                "{}{}index/\n",
                ignore,
                if ignore.ends_with('\n') { "" } else { "\n" }
            )
        };
        atomic_write(&ignore_path, content.as_bytes())?;
        created.push(".cairn/.gitignore");
    }
    let eval_path = eval::eval_init(&invocation.root)?;
    if invocation.json {
        println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"init\",\"created\":[{}],\"eval_corpus\":\"{}\",\"next\":\"cairn-index build\"}}",
            created.iter().map(|path| format!("\"{}\"", path)).collect::<Vec<_>>().join(","), json_escape(&relative(&invocation.root, &eval_path)));
    } else {
        println!("Initialized cairn-index configuration.");
        for path in created {
            println!("  created: {path}");
        }
        println!(
            "  evaluation corpus: {}",
            relative(&invocation.root, &eval_path)
        );
        println!("Next: cairn-index build");
    }
    Ok(())
}

fn command_build(invocation: &Invocation) -> AppResult<()> {
    let start = Instant::now();
    let metrics = store::full_build(&invocation.root, &invocation.config)?;
    let paths = IndexPaths::new(&invocation.root, &invocation.config)?;
    let state = store::load_state(&paths.state)?;
    let session = telemetry::active_session(
        &invocation.root,
        &invocation.config,
        invocation.session_id.as_deref(),
    );
    telemetry::record_command(
        &invocation.root,
        &invocation.config,
        telemetry::CommandEvent {
            command: "build",
            duration_ms: start.elapsed().as_secs_f64() * 1000.0,
            generation: state.generation,
            output_bytes: 0,
            session: session.as_ref(),
            error: None,
        },
    )?;
    if invocation.json {
        println!("{}", build_json("build", state.generation, &metrics));
    } else {
        println!(
            "Built generation {} in {:.2} ms",
            state.generation, metrics.total_ms
        );
        println!(
            "  files: {} indexed / {} scanned",
            metrics.files_indexed, metrics.files_scanned
        );
        println!(
            "  source: {} bytes; chunks: {}",
            metrics.bytes_scanned, metrics.chunks_produced
        );
        println!("  throughput: {:.2} MiB/s", metrics.throughput_mib_s);
        println!(
            "  index size: {} bytes; index/source ratio: {:.3}",
            metrics.output_bytes, metrics.compression_ratio
        );
        println!(
            "  parser/postings/serialization: {:.2}/{:.2}/{:.2} ms",
            metrics.parser_ms, metrics.postings_ms, metrics.serialization_ms
        );
        if let Some(rss) = metrics.peak_rss_kib {
            println!("  peak RSS: {rss} KiB");
        }
    }
    Ok(())
}

fn command_update(invocation: &mut Invocation) -> AppResult<()> {
    let paths = take_values(&mut invocation.args, "--paths")?;
    reject_args(&invocation.args)?;
    let index_paths = IndexPaths::new(&invocation.root, &invocation.config)?;
    let rebuild = !index_paths.state.is_file()
        || !index_paths.base.is_file()
        || !index_paths.delta.is_file()
        || store::load_state(&index_paths.state)
            .map(|state| state.config_hash != invocation.config.hash())
            .unwrap_or(true)
        || store::load_pair(&index_paths).is_err();
    if rebuild {
        let started = Instant::now();
        let metrics = store::full_build(&invocation.root, &invocation.config)?;
        let state = store::load_state(&index_paths.state)?;
        let session = telemetry::active_session(
            &invocation.root,
            &invocation.config,
            invocation.session_id.as_deref(),
        );
        telemetry::record_command(
            &invocation.root,
            &invocation.config,
            telemetry::CommandEvent {
                command: "update",
                duration_ms: started.elapsed().as_secs_f64() * 1000.0,
                generation: state.generation,
                output_bytes: 0,
                session: session.as_ref(),
                error: None,
            },
        )?;
        if invocation.json {
            println!(
                "{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"update\",\"refresh\":\"rebuilt\",\"generation\":{},\"build\":{}}}",
                state.generation,
                build_json("build", state.generation, &metrics)
            );
        } else {
            println!(
                "Rebuilt missing or incompatible index as generation {} in {:.2} ms",
                state.generation, metrics.total_ms
            );
        }
        return Ok(());
    }
    let metrics = store::incremental_update(&invocation.root, &invocation.config, &paths)?;
    let state = store::load_state(&IndexPaths::new(&invocation.root, &invocation.config)?.state)?;
    let session = telemetry::active_session(
        &invocation.root,
        &invocation.config,
        invocation.session_id.as_deref(),
    );
    telemetry::record_command(
        &invocation.root,
        &invocation.config,
        telemetry::CommandEvent {
            command: "update",
            duration_ms: metrics.total_ms,
            generation: state.generation,
            output_bytes: 0,
            session: session.as_ref(),
            error: None,
        },
    )?;
    if invocation.json {
        println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"update\",\"generation\":{},\"duration_ms\":{:.3},\"files\":{{\"added\":{},\"changed\":{},\"deleted\":{},\"renamed\":{}}},\"chunks\":{{\"added\":{},\"changed\":{},\"reused\":{},\"deleted\":{},\"reuse_percent\":{:.6}}},\"io\":{{\"bytes_read\":{},\"bytes_written\":{},\"delta_bytes\":{}}},\"compaction_recommended\":{}}}",
            state.generation, metrics.total_ms, metrics.files_added, metrics.files_changed, metrics.files_deleted, metrics.files_renamed,
            metrics.chunks_added, metrics.chunks_changed, metrics.chunks_reused, metrics.chunks_deleted, metrics.reuse_percent,
            metrics.bytes_read, metrics.bytes_written, metrics.delta_bytes, metrics.compaction_recommended);
    } else {
        println!(
            "Updated generation {} in {:.2} ms",
            state.generation, metrics.total_ms
        );
        println!(
            "  files: +{} ~{} -{} renamed {}",
            metrics.files_added,
            metrics.files_changed,
            metrics.files_deleted,
            metrics.files_renamed
        );
        println!(
            "  chunks: +{} ~{} reused {} -{} ({:.1}% reused)",
            metrics.chunks_added,
            metrics.chunks_changed,
            metrics.chunks_reused,
            metrics.chunks_deleted,
            metrics.reuse_percent
        );
        println!(
            "  read/wrote: {}/{} bytes; delta: {} bytes",
            metrics.bytes_read, metrics.bytes_written, metrics.delta_bytes
        );
        if metrics.compaction_recommended {
            println!("  compaction recommended: run `cairn-index compact`");
        }
    }
    Ok(())
}

fn command_compact(invocation: &Invocation) -> AppResult<()> {
    let start = Instant::now();
    let (chunks, bytes) = store::compact(&invocation.root, &invocation.config)?;
    let state = store::load_state(&IndexPaths::new(&invocation.root, &invocation.config)?.state)?;
    let duration = start.elapsed().as_secs_f64() * 1000.0;
    if invocation.json {
        println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"compact\",\"generation\":{},\"duration_ms\":{duration:.3},\"chunks\":{chunks},\"base_bytes\":{bytes}}}", state.generation);
    } else {
        println!(
            "Compacted {chunks} chunks into generation {} ({bytes} bytes) in {duration:.2} ms",
            state.generation
        );
    }
    Ok(())
}

fn command_status(invocation: &Invocation) -> AppResult<()> {
    let paths = IndexPaths::new(&invocation.root, &invocation.config)?;
    if !paths.state.exists() {
        if invocation.json {
            println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"status\",\"initialized\":false,\"source_state\":\"missing\"}}");
        } else {
            println!("Index is not built. Run `cairn-index build`.");
        }
        return Ok(());
    }
    let state = store::load_state(&paths.state)?;
    let (base, delta) = store::load_pair(&paths)?;
    let effective = store::effective_snapshot_fast(&base, &delta);
    let fresh = state.source_hint == store::source_hint(&invocation.root, &invocation.config);
    let base_bytes = fs::metadata(&paths.base)
        .map(|metadata| metadata.len())
        .unwrap_or(0);
    let delta_bytes = fs::metadata(&paths.delta)
        .map(|metadata| metadata.len())
        .unwrap_or(0);
    if invocation.json {
        println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"status\",\"initialized\":true,\"generation\":{},\"source_state\":\"{}\",\"chunks\":{},\"files\":{},\"base_bytes\":{},\"delta_bytes\":{},\"config_compatible\":{},\"git_head\":\"{}\"}}",
            state.generation, if fresh { "fresh" } else { "stale" }, effective.chunks.len(), effective.files.len(), base_bytes, delta_bytes, state.config_hash == invocation.config.hash(), json_escape(&state.git_head));
    } else {
        println!("Index generation {}", state.generation);
        println!("  source state: {}", if fresh { "fresh" } else { "stale" });
        println!(
            "  files/chunks: {}/{}",
            effective.files.len(),
            effective.chunks.len()
        );
        println!("  base/delta: {base_bytes}/{delta_bytes} bytes");
        println!(
            "  config: {}",
            if state.config_hash == invocation.config.hash() {
                "compatible"
            } else {
                "changed; rebuild required"
            }
        );
    }
    Ok(())
}

fn command_verify(invocation: &Invocation) -> AppResult<()> {
    let report = store::verify(&invocation.root, &invocation.config);
    if invocation.json {
        println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"verify\",\"ok\":{},\"fresh\":{},\"files\":{},\"chunks\":{},\"errors\":[{}],\"warnings\":[{}]}}",
            report.errors.is_empty(), report.fresh, report.files, report.chunks, json_array(&report.errors), json_array(&report.warnings));
    } else {
        println!(
            "Structural integrity: {}",
            if report.errors.is_empty() {
                "OK"
            } else {
                "FAILED"
            }
        );
        println!(
            "  source state: {}",
            if report.fresh { "fresh" } else { "stale" }
        );
        println!("  files/chunks: {}/{}", report.files, report.chunks);
        for error in &report.errors {
            println!("  error: {error}");
        }
        for warning in &report.warnings {
            println!("  warning: {warning}");
        }
    }
    if report.errors.is_empty() {
        Ok(())
    } else {
        Err(format!("verify found {} structural error(s)", report.errors.len()).into())
    }
}

fn command_clean(invocation: &Invocation) -> AppResult<()> {
    store::clean(&invocation.config, &invocation.root)?;
    if invocation.json {
        println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"clean\",\"removed\":\"{}\",\"source_files_changed\":false}}", json_escape(&invocation.config.storage));
    } else {
        println!(
            "Removed {}. Markdown and source files were not changed.",
            invocation.config.storage
        );
    }
    Ok(())
}

fn command_search(invocation: &mut Invocation) -> AppResult<()> {
    let query = take_positional(&mut invocation.args, "search query")?;
    let options = parse_search_options(&mut invocation.args, &invocation.config)?;
    reject_args(&invocation.args)?;
    let response = store::search(&invocation.root, &invocation.config, &query, &options)?;
    let session = telemetry::active_session(
        &invocation.root,
        &invocation.config,
        invocation.session_id.as_deref(),
    );
    let output = format_search(&response, invocation.json);
    telemetry::record_search(
        &invocation.root,
        &invocation.config,
        telemetry::SearchEvent {
            query: &query,
            options: &options,
            response: &response,
            output_bytes: output.len() + 1,
            session: session.as_ref(),
            error: None,
        },
    )?;
    println!("{output}");
    Ok(())
}

fn command_get(invocation: &mut Invocation) -> AppResult<()> {
    let id = take_positional(&mut invocation.args, "result ID")?;
    let query_id = take_value(&mut invocation.args, "--query-id")?;
    reject_args(&invocation.args)?;
    let (chunk, source) = store::get_chunk(&invocation.root, &invocation.config, &id)?;
    let session = telemetry::active_session(
        &invocation.root,
        &invocation.config,
        invocation.session_id.as_deref(),
    );
    let query_id = query_id.unwrap_or_else(|| {
        telemetry::infer_query_id(&invocation.root, &invocation.config, &id, session.as_ref())
    });
    let output = if invocation.json {
        format!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"get\",\"query_id\":\"{}\",\"result_id\":\"{}\",\"path\":\"{}\",\"heading\":\"{}\",\"symbol\":\"{}\",\"start_line\":{},\"end_line\":{},\"content\":\"{}\"}}",
            json_escape(&query_id), chunk.id, json_escape(&chunk.path), json_escape(&chunk.heading), json_escape(&chunk.symbol), chunk.start_line, chunk.end_line, json_escape(&source))
    } else {
        format!(
            "{}:{}-{}{}\n{source}",
            chunk.path,
            chunk.start_line,
            chunk.end_line,
            if chunk.heading.is_empty() {
                String::new()
            } else {
                format!(" [{}]", chunk.heading)
            }
        )
    };
    telemetry::record_get(
        &invocation.root,
        &invocation.config,
        &query_id,
        &id,
        &chunk.path,
        output.len() + 1,
        session.as_ref(),
    )?;
    println!("{output}");
    Ok(())
}

fn command_context(invocation: &mut Invocation) -> AppResult<()> {
    let brief = take_value(&mut invocation.args, "--brief")?
        .ok_or_else(|| "context requires --brief <path>".to_string())?;
    let archive = take_flag(&mut invocation.args, "--archive");
    let max_files = take_usize(&mut invocation.args, "--max-files", 8)?;
    let locations_per_file = take_usize(&mut invocation.args, "--locations-per-file", 2)?;
    reject_args(&invocation.args)?;
    run_intent_context(
        invocation,
        IntentRequest {
            command: "context",
            brief: Some(brief),
            targets: Vec::new(),
            archive,
            max_files,
            locations_per_file,
            ensure_current: false,
        },
    )
}

fn command_task_context(invocation: &mut Invocation) -> AppResult<()> {
    let brief = take_value(&mut invocation.args, "--brief")?
        .unwrap_or_else(|| "ai-context/operational/task-brief.md".to_string());
    let archive = take_flag(&mut invocation.args, "--archive");
    let max_files = take_usize(&mut invocation.args, "--max-files", 8)?;
    let locations_per_file = take_usize(&mut invocation.args, "--locations-per-file", 2)?;
    reject_args(&invocation.args)?;
    run_intent_context(
        invocation,
        IntentRequest {
            command: "task-context",
            brief: Some(brief),
            targets: Vec::new(),
            archive,
            max_files,
            locations_per_file,
            ensure_current: true,
        },
    )
}

fn command_before_edit(invocation: &mut Invocation) -> AppResult<()> {
    let explicit_brief = take_value(&mut invocation.args, "--brief")?;
    let archive = take_flag(&mut invocation.args, "--archive");
    let max_files = take_usize(&mut invocation.args, "--max-files", 8)?;
    let locations_per_file = take_usize(&mut invocation.args, "--locations-per-file", 2)?;
    let targets = invocation.args.drain(..).collect::<Vec<_>>();
    if targets.is_empty() {
        return Err("before-edit requires one or more repository-relative paths".into());
    }
    for target in &targets {
        if !valid_relative_path(target) {
            return Err(format!(
                "before-edit target must be a contained repository-relative path: {target}"
            )
            .into());
        }
        contained_path(&invocation.root, target)?;
    }
    let default_brief = "ai-context/operational/task-brief.md";
    let brief = explicit_brief.or_else(|| {
        invocation
            .root
            .join(default_brief)
            .is_file()
            .then(|| default_brief.to_string())
    });
    run_intent_context(
        invocation,
        IntentRequest {
            command: "before-edit",
            brief,
            targets,
            archive,
            max_files,
            locations_per_file,
            ensure_current: true,
        },
    )
}

fn run_intent_context(invocation: &Invocation, request: IntentRequest) -> AppResult<()> {
    let IntentRequest {
        command,
        brief,
        targets,
        archive,
        max_files,
        locations_per_file,
        ensure_current,
    } = request;
    let started = Instant::now();
    let mut input = String::new();
    if let Some(brief) = &brief {
        let brief_path = contained_path(&invocation.root, brief)?;
        let text = fs::read_to_string(&brief_path)
            .map_err(|error| format!("read {}: {error}", brief_path.display()))?;
        input.push_str(&text);
        input.push('\n');
    }
    for target in &targets {
        input.push_str(target);
        input.push('\n');
    }
    let query = salient_query(&input);
    if query.is_empty() {
        return Err(format!("{command} could not derive retrieval terms from its inputs").into());
    }
    let refresh = if ensure_current {
        ensure_fresh_index(invocation)?
    } else {
        "caller-managed"
    };
    let knowledge_options = SearchOptions {
        limit: max_files,
        scope: Some("knowledge".into()),
        archive,
        methodology: false,
        distinct_files: true,
        locations_per_file,
        ..SearchOptions::default()
    };
    let code_options = SearchOptions {
        limit: max_files,
        scope: Some("code".into()),
        distinct_files: true,
        locations_per_file,
        ..SearchOptions::default()
    };
    let prepared = if ensure_current {
        store::PreparedSearch::open_after_freshness_check(&invocation.root, &invocation.config)?
    } else {
        store::PreparedSearch::open(&invocation.root, &invocation.config)?
    };
    let mut knowledge = prepared.search(&invocation.config, &query, &knowledge_options);
    knowledge.timings.index_open_ms = prepared.index_open_ms();
    knowledge.timings.total_ms += prepared.index_open_ms();
    let code = prepared.search(&invocation.config, &query, &code_options);
    let session = telemetry::active_session(
        &invocation.root,
        &invocation.config,
        invocation.session_id.as_deref(),
    );
    telemetry::record_search(
        &invocation.root,
        &invocation.config,
        telemetry::SearchEvent {
            query: &query,
            options: &knowledge_options,
            response: &knowledge,
            output_bytes: 0,
            session: session.as_ref(),
            error: None,
        },
    )?;
    telemetry::record_search(
        &invocation.root,
        &invocation.config,
        telemetry::SearchEvent {
            query: &query,
            options: &code_options,
            response: &code,
            output_bytes: 0,
            session: session.as_ref(),
            error: None,
        },
    )?;
    let knowledge_query_id = knowledge.query_id.clone();
    let code_query_id = code.query_id.clone();
    let generation = knowledge.generation;
    let source_state = if knowledge.fresh && code.fresh {
        "fresh"
    } else {
        "stale"
    };
    let groups = aggregate_file_routes(knowledge.results.into_iter().chain(code.results), &targets);
    let gaps = context_gaps(&groups, &targets);
    let (groups, file_count, omitted_files) = apply_file_limit(groups, max_files);
    if invocation.json {
        let groups = groups
            .iter()
            .map(|(name, files)| {
                format!(
                    "\"{}\":[{}]",
                    name,
                    files
                        .iter()
                        .map(|file| intent_file_json(file, brief.as_deref(), &targets))
                        .collect::<Vec<_>>()
                        .join(",")
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let output = format!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"{}\",\"authority\":\"routing_hints\",\"result_unit\":\"file\",\"brief\":{},\"targets\":[{}],\"query\":\"{}\",\"query_ids\":[\"{}\",\"{}\"],\"index_generation\":{},\"source_state\":\"{}\",\"refresh\":\"{}\",\"file_limit\":{},\"locations_per_file\":{},\"file_count\":{},\"omitted_files\":{},\"groups\":{{{groups}}},\"gaps\":[{}],\"archive_included\":{archive}}}",
            json_escape(command), optional_json_string(brief.as_deref()), targets.iter().map(|target| format!("\"{}\"", json_escape(target))).collect::<Vec<_>>().join(","),
            json_escape(&query), knowledge_query_id, code_query_id, generation, source_state, refresh, max_files, locations_per_file, file_count, omitted_files, json_array(&gaps));
        telemetry::record_command(
            &invocation.root,
            &invocation.config,
            telemetry::CommandEvent {
                command,
                duration_ms: started.elapsed().as_secs_f64() * 1000.0,
                generation,
                output_bytes: output.len() + 1,
                session: session.as_ref(),
                error: None,
            },
        )?;
        println!("{output}");
    } else {
        let output = format_intent_compact(
            command,
            source_state,
            refresh,
            generation,
            max_files,
            locations_per_file,
            file_count,
            omitted_files,
            brief.as_deref(),
            &targets,
            &query,
            &groups,
            &gaps,
        );
        telemetry::record_command(
            &invocation.root,
            &invocation.config,
            telemetry::CommandEvent {
                command,
                duration_ms: started.elapsed().as_secs_f64() * 1000.0,
                generation,
                output_bytes: output.len() + 1,
                session: session.as_ref(),
                error: None,
            },
        )?;
        println!("{output}");
    }
    Ok(())
}

fn ensure_fresh_index(invocation: &Invocation) -> AppResult<&'static str> {
    let paths = IndexPaths::new(&invocation.root, &invocation.config)?;
    if !paths.state.is_file() || !paths.base.is_file() || !paths.delta.is_file() {
        store::full_build(&invocation.root, &invocation.config)?;
        return Ok("built");
    }
    let state = match store::load_state(&paths.state) {
        Ok(state) => state,
        Err(_) => {
            store::full_build(&invocation.root, &invocation.config)?;
            return Ok("rebuilt");
        }
    };
    if state.config_hash != invocation.config.hash() {
        store::full_build(&invocation.root, &invocation.config)?;
        return Ok("rebuilt");
    }
    if state.source_hint != store::source_hint(&invocation.root, &invocation.config) {
        store::incremental_update(&invocation.root, &invocation.config, &[])?;
        return Ok("updated");
    }
    Ok("none")
}

fn aggregate_file_routes(
    results: impl Iterator<Item = crate::model::SearchResult>,
    targets: &[String],
) -> BTreeMap<&'static str, Vec<FileRoute>> {
    let mut by_file: BTreeMap<(&'static str, String), Vec<crate::model::SearchResult>> =
        BTreeMap::new();
    for result in results {
        let group = match result.chunk.tier {
            Tier::Operational => "operational",
            Tier::General => "general",
            Tier::Situational => "situational",
            Tier::Archive => "archive",
            Tier::Methodology => "methodology",
            Tier::Project if is_test_path(&result.chunk.path) => "tests",
            Tier::Project => "code",
        };
        by_file
            .entry((group, result.chunk.path.clone()))
            .or_default()
            .push(result);
    }
    let mut groups: BTreeMap<&'static str, Vec<FileRoute>> = BTreeMap::new();
    for ((group, path), mut locations) in by_file {
        locations.sort_by(|left, right| {
            right
                .score
                .total_cmp(&left.score)
                .then_with(|| left.chunk.start_line.cmp(&right.chunk.start_line))
        });
        let score = locations
            .iter()
            .take(3)
            .enumerate()
            .map(|(index, location)| {
                location.score
                    * match index {
                        0 => 1.0,
                        1 => 0.10,
                        _ => 0.05,
                    }
            })
            .sum();
        groups.entry(group).or_default().push(FileRoute {
            path,
            score,
            locations,
        });
    }
    for files in groups.values_mut() {
        files.sort_by(|left, right| {
            let left_target = targets.iter().any(|target| target == &left.path);
            let right_target = targets.iter().any(|target| target == &right.path);
            right_target
                .cmp(&left_target)
                .then_with(|| right.score.total_cmp(&left.score))
                .then_with(|| left.path.cmp(&right.path))
        });
    }
    groups
}

fn apply_file_limit(
    mut groups: BTreeMap<&'static str, Vec<FileRoute>>,
    max_files: usize,
) -> (BTreeMap<&'static str, Vec<FileRoute>>, usize, usize) {
    let total_files = groups.values().map(Vec::len).sum::<usize>();
    let mut selected = BTreeMap::new();
    let mut count = 0usize;
    let order = [
        "operational",
        "general",
        "situational",
        "code",
        "tests",
        "archive",
        "methodology",
    ];
    for name in order {
        let Some(files) = groups.get_mut(name) else {
            continue;
        };
        if files.is_empty() || count >= max_files {
            continue;
        }
        selected
            .entry(name)
            .or_insert_with(Vec::new)
            .push(files.remove(0));
        count += 1;
    }
    for name in order {
        let Some(files) = groups.remove(name) else {
            continue;
        };
        for file in files {
            if count >= max_files {
                break;
            }
            selected.entry(name).or_insert_with(Vec::new).push(file);
            count += 1;
        }
    }
    (selected, count, total_files.saturating_sub(count))
}

fn intent_reasons(
    result: &crate::model::SearchResult,
    brief: Option<&str>,
    targets: &[String],
) -> Vec<&'static str> {
    let mut reasons = Vec::new();
    if brief.is_some_and(|brief| result.chunk.path == brief) {
        reasons.push("active_brief");
    }
    if targets.contains(&result.chunk.path) {
        reasons.push("target_path");
    }
    if result.components.field_boost > 0.0 {
        reasons.push("structured_field_match");
    }
    if result.components.path_boost > 0.0 {
        reasons.push("path_match");
    }
    if result.components.lexical > 0.0 {
        reasons.push("content_match");
    }
    if result.components.tier_boost > 0.0 {
        reasons.push("tier_priority");
    }
    if reasons.is_empty() {
        reasons.push("lexical_candidate");
    }
    reasons
}

fn intent_file_json(file: &FileRoute, brief: Option<&str>, targets: &[String]) -> String {
    let first = &file.locations[0];
    let mut file_reasons = BTreeSet::new();
    let locations = file.locations.iter().map(|location| {
        let reasons = intent_reasons(location, brief, targets);
        file_reasons.extend(reasons.iter().copied());
        let match_lines = location.match_lines.iter().take(8).map(u32::to_string).collect::<Vec<_>>().join(",");
        format!("{{\"result_id\":\"{}\",\"heading\":\"{}\",\"symbol\":\"{}\",\"start_line\":{},\"end_line\":{},\"match_lines\":[{}],\"match_line_count\":{},\"score\":{:.6},\"reasons\":[{}]}}",
            location.chunk.id, json_escape(&location.chunk.heading), json_escape(&location.chunk.symbol), location.chunk.start_line, location.chunk.end_line,
            match_lines, location.match_lines.len(), location.score, reasons.into_iter().map(|reason| format!("\"{reason}\"")).collect::<Vec<_>>().join(","))
    }).collect::<Vec<_>>().join(",");
    let reasons = file_reasons
        .into_iter()
        .map(|reason| format!("\"{reason}\""))
        .collect::<Vec<_>>()
        .join(",");
    format!("{{\"path\":\"{}\",\"tier\":\"{}\",\"namespace\":\"{}\",\"source_kind\":\"{}\",\"document_kind\":\"{}\",\"source_of_truth\":\"{}\",\"provisional\":{},\"score\":{:.6},\"reasons\":[{}],\"locations\":[{}]}}",
        json_escape(&file.path), first.chunk.tier.as_str(), if first.chunk.tier == Tier::Methodology { "methodology" } else if first.chunk.kind == crate::model::Kind::Code { "code" } else { "project-knowledge" }, first.chunk.kind.as_str(),
        json_escape(if first.chunk.metadata.doc_type.is_empty() { first.chunk.kind.as_str() } else { &first.chunk.metadata.doc_type }), json_escape(&first.chunk.metadata.source_of_truth), first.chunk.provisional, file.score, reasons, locations)
}

fn context_gaps(groups: &BTreeMap<&str, Vec<FileRoute>>, targets: &[String]) -> Vec<String> {
    let mut gaps = Vec::new();
    if !groups.contains_key("general") && !groups.contains_key("situational") {
        gaps.push("no_relevant_durable_knowledge".to_string());
    }
    if !targets.is_empty() && !groups.contains_key("code") && !groups.contains_key("tests") {
        gaps.push("no_related_code_or_tests".to_string());
    }
    gaps
}

#[allow(clippy::too_many_arguments)]
fn format_intent_compact(
    command: &str,
    source_state: &str,
    refresh: &str,
    generation: u64,
    max_files: usize,
    locations_per_file: usize,
    file_count: usize,
    omitted_files: usize,
    brief: Option<&str>,
    targets: &[String],
    query: &str,
    groups: &BTreeMap<&str, Vec<FileRoute>>,
    gaps: &[String],
) -> String {
    let mut lines = vec![
        format!("CAIRN-ROUTES {SCHEMA_VERSION} {command} routing-hints"),
        format!("state={source_state} refresh={refresh} generation={generation} files={file_count}/{} limit={max_files} locations={locations_per_file} omitted={omitted_files}", file_count + omitted_files),
    ];
    if let Some(brief) = brief {
        lines.push(format!("brief={}", compact_escape(brief)));
    }
    if !targets.is_empty() {
        lines.push(format!(
            "targets={}",
            targets
                .iter()
                .map(|target| compact_escape(target))
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    lines.push(format!("query={}", compact_escape(query)));
    for name in [
        "operational",
        "general",
        "situational",
        "code",
        "tests",
        "archive",
        "methodology",
    ] {
        let Some(files) = groups.get(name) else {
            continue;
        };
        lines.push(String::new());
        lines.push(format!("[{name}]"));
        for file in files {
            let first = &file.locations[0];
            let mut reasons = BTreeSet::new();
            for location in &file.locations {
                reasons.extend(intent_reasons(location, brief, targets));
            }
            let mut fields = vec![
                compact_escape(&file.path),
                format!(
                    "reasons={}",
                    reasons.into_iter().collect::<Vec<_>>().join(",")
                ),
            ];
            if !first.chunk.metadata.source_of_truth.is_empty() {
                fields.push(format!(
                    "source={}",
                    compact_escape(&first.chunk.metadata.source_of_truth)
                ));
            }
            if first.chunk.provisional {
                fields.push("provisional".to_string());
            }
            lines.push(fields.join("\t"));
            for location in &file.locations {
                let mut fields = vec![
                    format!("  {}", location.chunk.id),
                    format!("{}-{}", location.chunk.start_line, location.chunk.end_line),
                ];
                if !location.match_lines.is_empty() {
                    fields.push(format!(
                        "matches={}",
                        location
                            .match_lines
                            .iter()
                            .take(8)
                            .map(u32::to_string)
                            .collect::<Vec<_>>()
                            .join(",")
                    ));
                }
                let label = match (
                    location.chunk.heading.is_empty(),
                    location.chunk.symbol.is_empty(),
                ) {
                    (false, false) => {
                        format!("{} | {}", location.chunk.heading, location.chunk.symbol)
                    }
                    (false, true) => location.chunk.heading.clone(),
                    (true, false) => location.chunk.symbol.clone(),
                    (true, true) => String::new(),
                };
                if !label.is_empty() {
                    fields.push(format!("label={}", compact_escape(&label)));
                }
                lines.push(fields.join("\t"));
            }
        }
    }
    if !gaps.is_empty() {
        lines.push(String::new());
        lines.push("[gaps]".to_string());
        lines.extend(gaps.iter().map(|gap| compact_escape(gap)));
    }
    lines.join("\n")
}

fn command_related(invocation: &mut Invocation) -> AppResult<()> {
    let input = take_value(&mut invocation.args, "--input")?
        .ok_or_else(|| "related requires --input <markdown-file>".to_string())?;
    reject_args(&invocation.args)?;
    let path = contained_path(&invocation.root, &input)?;
    let text =
        fs::read_to_string(&path).map_err(|error| format!("read {}: {error}", path.display()))?;
    let query = salient_query(&text);
    if query.is_empty() {
        return Err("related could not derive retrieval terms from its input".into());
    }
    let refresh = ensure_fresh_index(invocation)?;
    let mut response = store::search(
        &invocation.root,
        &invocation.config,
        &query,
        &SearchOptions {
            limit: 20,
            scope: Some("knowledge".into()),
            tiers: [Tier::General, Tier::Situational].into_iter().collect(),
            ..SearchOptions::default()
        },
    )?;
    let session = telemetry::active_session(
        &invocation.root,
        &invocation.config,
        invocation.session_id.as_deref(),
    );
    telemetry::record_search(
        &invocation.root,
        &invocation.config,
        telemetry::SearchEvent {
            query: &query,
            options: &SearchOptions {
                limit: 20,
                scope: Some("knowledge".into()),
                tiers: [Tier::General, Tier::Situational].into_iter().collect(),
                ..SearchOptions::default()
            },
            response: &response,
            output_bytes: 0,
            session: session.as_ref(),
            error: None,
        },
    )?;
    response.results.retain(|result| result.chunk.path != input);
    response.results.truncate(10);
    if invocation.json {
        println!("{{\"schema_version\":{SCHEMA_VERSION},\"command\":\"related\",\"query_id\":\"{}\",\"input\":\"{}\",\"query\":\"{}\",\"refresh\":\"{}\",\"changes_applied\":false,\"candidate_tiers\":[\"general\",\"situational\"],\"candidates\":[{}]}}",
            response.query_id, json_escape(&input), json_escape(&query), refresh, response.results.iter().map(|result| result_json(result, false)).collect::<Vec<_>>().join(","));
    } else {
        println!(
            "Potentially related durable sections for {input} (refresh={refresh}; routing candidates only; no files changed):"
        );
        for result in response.results {
            println!(
                "  {:.3} {}:{}-{} {}",
                result.score,
                result.chunk.path,
                result.chunk.start_line,
                result.chunk.end_line,
                result.chunk.heading
            );
        }
    }
    Ok(())
}

fn salient_query(text: &str) -> String {
    const STOP: &[&str] = &[
        "the",
        "and",
        "for",
        "with",
        "from",
        "that",
        "this",
        "into",
        "when",
        "what",
        "where",
        "must",
        "should",
        "task",
        "scope",
        "included",
        "objective",
    ];
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for token in tokenize(text) {
        if token.len() >= 3 && !STOP.contains(&token.as_str()) {
            *counts.entry(token).or_default() += 1;
        }
    }
    let mut terms: Vec<_> = counts.into_iter().collect();
    terms.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    terms
        .into_iter()
        .take(16)
        .map(|(term, _)| term)
        .collect::<Vec<_>>()
        .join(" ")
}

fn print_help() {
    println!(
        r#"cairn-index 0.1.0
Local disposable lexical index for Knowledge Cairn repositories.

Usage: cairn-index [--root PATH] [--json] [--session ID] <command>

Commands:
  init | build | update [--paths PATH...] | compact | status | verify | clean
  search QUERY [--scope knowledge|code] [--tier LIST] [--archive] [--methodology] [--snippets]
               [--under PATH] [--limit N]
  get RESULT_ID [--query-id ID]
  task-context [--brief PATH] [--archive] [--max-files N] [--locations-per-file N]
  before-edit PATH... [--brief PATH] [--archive] [--max-files N] [--locations-per-file N]
  context --brief PATH [--archive] [--max-files N] [--locations-per-file N]
  related --input MARKDOWN
  session start --task ID [--mode indexed] | session finish
  metrics report [--session ID] [--task ID] [--format json|markdown] | metrics reset
  feedback --query-id ID [--used RESULT...] [--missed PATH...]
  eval init | eval run
  bench build [--chunks 1000|10000|100000] | bench search | bench compare

Agent intent commands and search return compact line-oriented output by default; pass --json for the versioned JSON schema.
"#
    );
}
