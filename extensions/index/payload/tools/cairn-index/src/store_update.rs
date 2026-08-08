use crate::config::Config;
use crate::ingest::{build_postings, parse_source, scan_sources, source_map, SourceFile};
use crate::model::{BuildMetrics, Chunk, FileState, Snapshot, State, UpdateMetrics};
use crate::store::{
    effective_snapshot, empty_snapshot, git_head, load_pair, load_state, remap_postings,
    source_hint, write_snapshot, write_state, IndexPaths,
};
use crate::util::{now_ms, peak_rss_kib, AppResult, WriteLock};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

pub fn full_build(root: &Path, config: &Config) -> AppResult<BuildMetrics> {
    let total_start = Instant::now();
    let paths = IndexPaths::new(root, config)?;
    let _lock = WriteLock::acquire(paths.lock.clone())?;
    let generation = load_state(&paths.state)
        .map(|state| state.generation + 1)
        .unwrap_or(1);
    let (sources, scanned, bytes_scanned) = scan_sources(root, config, &[])?;
    let (snapshot, parser_time, postings_time) =
        crate::ingest::snapshot_from_sources(&sources, generation)?;
    let serialization_start = Instant::now();
    let base_bytes = write_snapshot(&paths.base, &snapshot)?;
    let delta_bytes = write_snapshot(&paths.delta, &empty_snapshot(generation))?;
    let serialization_time = serialization_start.elapsed();
    let total = total_start.elapsed();
    let source_bytes: u64 = sources.iter().map(|source| source.size).sum();
    let output_bytes = base_bytes + delta_bytes;
    let metrics = BuildMetrics {
        total_ms: total.as_secs_f64() * 1000.0,
        files_scanned: scanned,
        files_indexed: sources.len(),
        bytes_scanned,
        chunks_produced: snapshot.chunks.len(),
        throughput_mib_s: if total.as_secs_f64() > 0.0 {
            bytes_scanned as f64 / 1_048_576.0 / total.as_secs_f64()
        } else {
            0.0
        },
        output_bytes,
        source_bytes,
        compression_ratio: if source_bytes > 0 {
            output_bytes as f64 / source_bytes as f64
        } else {
            0.0
        },
        peak_rss_kib: peak_rss_kib(),
        parser_ms: parser_time.as_secs_f64() * 1000.0,
        postings_ms: postings_time.as_secs_f64() * 1000.0,
        serialization_ms: serialization_time.as_secs_f64() * 1000.0,
    };
    let state = State {
        generation,
        config_hash: config.hash(),
        git_head: git_head(root),
        source_hint: source_hint(root, config),
        updated_unix_ms: now_ms(),
        last_build: Some(metrics.clone()),
        last_update: None,
    };
    write_state(&paths.state, &state)?;
    Ok(metrics)
}

pub fn incremental_update(
    root: &Path,
    config: &Config,
    restrict: &[String],
) -> AppResult<UpdateMetrics> {
    let start = Instant::now();
    let paths = IndexPaths::new(root, config)?;
    let _lock = WriteLock::acquire(paths.lock.clone())?;
    let (base, old_delta) = load_pair(&paths)?;
    let old_effective = effective_snapshot(&base, &old_delta);
    let old_state = load_state(&paths.state)?;
    if old_state.config_hash != config.hash() {
        return Err("configuration changed; run `cairn-index build`".into());
    }
    let generation = old_state.generation + 1;
    let (sources, _, bytes_read) = scan_sources(root, config, restrict)?;
    let current_scanned = source_map(&sources);
    let mut target_files = old_effective.files.clone();
    let mut target_chunks: BTreeMap<String, Vec<Chunk>> = chunks_by_path(&old_effective.chunks);
    let in_scope = |path: &str| {
        restrict.is_empty()
            || restrict
                .iter()
                .any(|prefix| path == prefix || path.starts_with(&format!("{prefix}/")))
    };
    let deleted_paths: Vec<String> = old_effective
        .files
        .keys()
        .filter(|path| in_scope(path) && !current_scanned.contains_key(*path))
        .cloned()
        .collect();
    let added_paths: Vec<String> = current_scanned
        .keys()
        .filter(|path| !old_effective.files.contains_key(*path))
        .cloned()
        .collect();
    let mut rename_from: HashMap<String, Vec<String>> = HashMap::new();
    for path in &deleted_paths {
        if let Some(file) = old_effective.files.get(path) {
            rename_from
                .entry(file.content_hash.clone())
                .or_default()
                .push(path.clone());
        }
    }
    let mut rename_pairs = BTreeMap::new();
    for path in &added_paths {
        if let Some(source) = current_scanned.get(path) {
            if let Some(candidates) = rename_from.get_mut(&source.content_hash) {
                if let Some(old_path) = candidates.pop() {
                    rename_pairs.insert(path.clone(), old_path);
                }
            }
        }
    }

    let mut metrics = UpdateMetrics {
        bytes_read,
        ..UpdateMetrics::default()
    };
    let renamed_old: HashSet<_> = rename_pairs.values().cloned().collect();
    for path in deleted_paths
        .iter()
        .filter(|path| !renamed_old.contains(*path))
    {
        if let Some(chunks) = target_chunks.remove(path) {
            metrics.chunks_deleted += chunks.len();
        }
        target_files.remove(path);
        metrics.files_deleted += 1;
    }

    for (path, source) in &current_scanned {
        if let Some(old) = old_effective.files.get(path) {
            if old.content_hash == source.content_hash {
                metrics.chunks_reused += old.chunk_ids.len();
                continue;
            }
            metrics.files_changed += 1;
            let parsed = parse_source(source)?;
            count_chunk_changes(
                target_chunks.get(path).map(Vec::as_slice).unwrap_or(&[]),
                &parsed,
                &mut metrics,
            );
            target_chunks.insert(path.clone(), parsed.clone());
            target_files.insert(path.clone(), file_state(source, &parsed));
        } else if let Some(old_path) = rename_pairs.get(path) {
            metrics.files_renamed += 1;
            target_chunks.remove(old_path);
            let renamed_chunks = parse_source(source)?;
            metrics.chunks_reused += renamed_chunks.len();
            target_files.remove(old_path);
            target_files.insert(path.clone(), file_state(source, &renamed_chunks));
            target_chunks.insert(path.clone(), renamed_chunks);
        } else {
            metrics.files_added += 1;
            let parsed = parse_source(source)?;
            metrics.chunks_added += parsed.len();
            target_files.insert(path.clone(), file_state(source, &parsed));
            target_chunks.insert(path.clone(), parsed);
        }
    }

    let all_chunks: Vec<Chunk> = target_chunks.into_values().flatten().collect();
    let parsed_chunks: Vec<Chunk> = all_chunks
        .iter()
        .filter(|chunk| !chunk.text.is_empty())
        .cloned()
        .collect();
    let parsed_snapshot = Snapshot {
        chunks: parsed_chunks.clone(),
        postings: build_postings(&parsed_chunks),
        ..Snapshot::default()
    };
    let target_postings = remap_postings(&[&old_effective, &parsed_snapshot], &all_chunks, None);
    let target = Snapshot {
        generation,
        chunks: all_chunks,
        postings: target_postings,
        files: target_files,
        tombstones: BTreeSet::new(),
        deleted_files: BTreeSet::new(),
    };
    let delta = derive_delta(&base, &target, generation);
    let written = write_snapshot(&paths.delta, &delta)?;
    metrics.bytes_written = written;
    metrics.delta_bytes = written;
    let considered = metrics.chunks_reused
        + metrics.chunks_added
        + metrics.chunks_changed
        + metrics.chunks_deleted;
    metrics.reuse_percent = if considered > 0 {
        metrics.chunks_reused as f64 * 100.0 / considered as f64
    } else {
        100.0
    };
    let base_size = fs::metadata(&paths.base)
        .map(|meta| meta.len())
        .unwrap_or(0);
    metrics.compaction_recommended =
        written > base_size / 4 || delta.tombstones.len() > base.chunks.len() / 5;
    metrics.total_ms = start.elapsed().as_secs_f64() * 1000.0;
    let state = State {
        generation,
        config_hash: config.hash(),
        git_head: git_head(root),
        source_hint: source_hint(root, config),
        updated_unix_ms: now_ms(),
        last_build: old_state.last_build,
        last_update: Some(metrics.clone()),
    };
    write_state(&paths.state, &state)?;
    Ok(metrics)
}

fn file_state(source: &SourceFile, chunks: &[Chunk]) -> FileState {
    FileState {
        path: source.path.clone(),
        content_hash: source.content_hash.clone(),
        size: source.size,
        modified_hint: source.modified_hint,
        chunk_ids: chunks.iter().map(|chunk| chunk.id.clone()).collect(),
    }
}

fn chunks_by_path(chunks: &[Chunk]) -> BTreeMap<String, Vec<Chunk>> {
    let mut result: BTreeMap<String, Vec<Chunk>> = BTreeMap::new();
    for chunk in chunks {
        result
            .entry(chunk.path.clone())
            .or_default()
            .push(chunk.clone());
    }
    result
}

fn count_chunk_changes(old: &[Chunk], new: &[Chunk], metrics: &mut UpdateMetrics) {
    let old_hashes: BTreeMap<(&str, &str), usize> = old
        .iter()
        .enumerate()
        .map(|(index, chunk)| ((chunk.heading.as_str(), chunk.content_hash.as_str()), index))
        .collect();
    for chunk in new {
        if old_hashes.contains_key(&(chunk.heading.as_str(), chunk.content_hash.as_str())) {
            metrics.chunks_reused += 1;
        } else {
            metrics.chunks_changed += 1;
        }
    }
    let new_hashes: BTreeSet<_> = new
        .iter()
        .map(|chunk| (&chunk.heading, &chunk.content_hash))
        .collect();
    metrics.chunks_deleted += old
        .iter()
        .filter(|chunk| !new_hashes.contains(&(&chunk.heading, &chunk.content_hash)))
        .count();
}

fn derive_delta(base: &Snapshot, target: &Snapshot, generation: u64) -> Snapshot {
    let base_by_path = chunks_by_path(&base.chunks);
    let target_by_path = chunks_by_path(&target.chunks);
    let mut delta_chunks = Vec::new();
    let mut delta_files = BTreeMap::new();
    let mut tombstones = BTreeSet::new();
    let mut deleted_files = BTreeSet::new();
    let all_paths: BTreeSet<_> = base
        .files
        .keys()
        .chain(target.files.keys())
        .cloned()
        .collect();
    for path in all_paths {
        match (base.files.get(&path), target.files.get(&path)) {
            (Some(base_file), Some(target_file))
                if base_file.content_hash == target_file.content_hash => {}
            (base_file, Some(target_file)) => {
                if let Some(chunks) = base_by_path.get(&path) {
                    tombstones.extend(chunks.iter().map(|chunk| chunk.id.clone()));
                }
                if let Some(chunks) = target_by_path.get(&path) {
                    delta_chunks.extend(chunks.clone());
                }
                delta_files.insert(path.clone(), target_file.clone());
                let _ = base_file;
            }
            (Some(_), None) => {
                if let Some(chunks) = base_by_path.get(&path) {
                    tombstones.extend(chunks.iter().map(|chunk| chunk.id.clone()));
                }
                deleted_files.insert(path);
            }
            (None, None) => {}
        }
    }
    delta_chunks
        .sort_by(|a, b| (&a.path, a.start_line, &a.id).cmp(&(&b.path, b.start_line, &b.id)));
    let postings = remap_postings(&[target], &delta_chunks, None);
    Snapshot {
        generation,
        chunks: delta_chunks,
        postings,
        files: delta_files,
        tombstones,
        deleted_files,
    }
}

pub fn compact(root: &Path, config: &Config) -> AppResult<(usize, u64)> {
    let paths = IndexPaths::new(root, config)?;
    let _lock = WriteLock::acquire(paths.lock.clone())?;
    let (base, delta) = load_pair(&paths)?;
    let mut effective = effective_snapshot(&base, &delta);
    effective.generation = delta.generation.max(base.generation) + 1;
    let chunks = effective.chunks.len();
    let bytes = write_snapshot(&paths.base, &effective)?;
    write_snapshot(&paths.delta, &empty_snapshot(effective.generation))?;
    let mut state = load_state(&paths.state)?;
    state.generation = effective.generation;
    state.updated_unix_ms = now_ms();
    write_state(&paths.state, &state)?;
    Ok((chunks, bytes))
}
