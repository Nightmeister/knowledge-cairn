use crate::config::Config;
use crate::store::{effective_snapshot_fast, load_pair, load_state, source_fresh, IndexPaths};
use crate::util::valid_relative_path;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct VerifyReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub chunks: usize,
    pub files: usize,
    pub fresh: bool,
}

pub fn verify(root: &Path, config: &Config) -> VerifyReport {
    let mut report = VerifyReport::default();
    let paths = match IndexPaths::new(root, config) {
        Ok(paths) => paths,
        Err(error) => {
            report.errors.push(error.to_string());
            return report;
        }
    };
    let state = match load_state(&paths.state) {
        Ok(state) => state,
        Err(error) => {
            report.errors.push(error.to_string());
            return report;
        }
    };
    if state.config_hash != config.hash() {
        report
            .errors
            .push("state config hash differs from current configuration".to_string());
    }
    let (base, delta) = match load_pair(&paths) {
        Ok(pair) => pair,
        Err(error) => {
            report.errors.push(error.to_string());
            return report;
        }
    };
    if base.generation > state.generation || delta.generation > state.generation {
        report
            .errors
            .push("snapshot generation is newer than state".to_string());
    }
    let base_ids: BTreeSet<_> = base.chunks.iter().map(|chunk| chunk.id.as_str()).collect();
    let mut base_unique = BTreeSet::new();
    for chunk in &base.chunks {
        if !base_unique.insert(chunk.id.as_str()) {
            report
                .errors
                .push(format!("stable-ID collision: {}", chunk.id));
        }
    }
    let mut delta_unique = BTreeSet::new();
    for chunk in &delta.chunks {
        if !delta_unique.insert(chunk.id.as_str()) {
            report
                .errors
                .push(format!("stable-ID collision: {}", chunk.id));
        }
        if base_unique.contains(chunk.id.as_str()) && !delta.tombstones.contains(&chunk.id) {
            report
                .errors
                .push(format!("stable-ID collision: {}", chunk.id));
        }
    }
    for id in &delta.tombstones {
        if !base_ids.contains(id.as_str()) {
            report
                .errors
                .push(format!("tombstone does not reference base chunk: {id}"));
        }
    }
    let effective = effective_snapshot_fast(&base, &delta);
    report.chunks = effective.chunks.len();
    report.files = effective.files.len();
    let mut ids = BTreeSet::new();
    let mut logical = BTreeSet::new();
    for chunk in &effective.chunks {
        if !ids.insert(&chunk.id) {
            report
                .errors
                .push(format!("stable-ID collision: {}", chunk.id));
        }
        if !logical.insert(&chunk.logical_key) {
            report
                .warnings
                .push(format!("duplicate logical key: {}", chunk.logical_key));
        }
        if !valid_relative_path(&chunk.path) {
            report
                .errors
                .push(format!("result path escapes repository: {}", chunk.path));
        }
        if chunk.start_line == 0 || chunk.end_line < chunk.start_line {
            report.errors.push(format!(
                "invalid line range: {}:{}-{}",
                chunk.path, chunk.start_line, chunk.end_line
            ));
        }
        let source_path = root.join(&chunk.path);
        if !source_path.is_file() {
            report
                .warnings
                .push(format!("source file is missing: {}", chunk.path));
        } else if fs::canonicalize(&source_path)
            .ok()
            .zip(fs::canonicalize(root).ok())
            .is_some_and(|(source, canonical_root)| !source.starts_with(canonical_root))
        {
            report.errors.push(format!(
                "result path resolves outside repository: {}",
                chunk.path
            ));
        }
        if let Ok(text) = fs::read_to_string(&source_path) {
            let source_lines = text.lines().count() as u32;
            if chunk.end_line > source_lines {
                report.errors.push(format!(
                    "line range exceeds current source: {}:{}-{}",
                    chunk.path, chunk.start_line, chunk.end_line
                ));
            }
        }
        if chunk.provisional != chunk.tier.provisional() {
            report.errors.push(format!(
                "provisional marker disagrees with tier: {}",
                chunk.id
            ));
        }
    }
    let mut paths_seen = BTreeSet::new();
    for path in effective.files.keys() {
        if !paths_seen.insert(path) {
            report
                .errors
                .push(format!("duplicate document path: {path}"));
        }
        if !valid_relative_path(path) {
            report
                .errors
                .push(format!("file state path escapes repository: {path}"));
        }
    }
    report.fresh = source_fresh(root, config, &effective).unwrap_or(false);
    if !report.fresh {
        report
            .warnings
            .push("source tree differs from the indexed content hashes".to_string());
    }
    report
}
