use crate::config::Config;
use crate::ingest::scan_sources;
use crate::model::{Chunk, Posting, Snapshot};
use crate::util::{hash_bytes, hash_str, AppResult};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub use crate::store_codec::{read_snapshot, write_snapshot};
pub use crate::store_search::{get_chunk, search, PreparedSearch};
pub use crate::store_state::{
    json_bool, json_f64, json_string, json_u128, json_u64, load_state, write_state,
};
pub use crate::store_update::{compact, full_build, incremental_update};
pub use crate::store_verify::verify;

#[derive(Clone, Debug)]
pub struct IndexPaths {
    pub storage: PathBuf,
    pub base: PathBuf,
    pub delta: PathBuf,
    pub state: PathBuf,
    pub lock: PathBuf,
    pub telemetry: PathBuf,
}

impl IndexPaths {
    pub fn new(root: &Path, config: &Config) -> AppResult<Self> {
        let storage = config.storage_path(root)?;
        Ok(Self {
            base: storage.join("base.cidx"),
            delta: storage.join("delta.cidx"),
            state: storage.join("state.json"),
            lock: storage.join("write.lock"),
            telemetry: storage.join("telemetry"),
            storage,
        })
    }
}

pub fn git_head(root: &Path) -> String {
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_default()
}

pub fn source_hint(root: &Path, config: &Config) -> String {
    if root.join(".git").exists() {
        if let Ok(output) = Command::new("git")
            .args(["status", "--porcelain=v1", "-z", "--untracked-files=all"])
            .current_dir(root)
            .output()
        {
            if output.status.success() {
                let storage = config.storage.trim_end_matches('/');
                let mut fingerprint = git_head(root).into_bytes();
                fingerprint.push(0);
                for entry in output
                    .stdout
                    .split(|byte| *byte == 0)
                    .filter(|entry| !entry.is_empty())
                {
                    let text = String::from_utf8_lossy(entry);
                    let status_path =
                        (entry.len() >= 4 && entry[2] == b' ').then(|| text.get(3..).unwrap_or(""));
                    let path = status_path.unwrap_or(text.as_ref());
                    if path == storage || path.starts_with(&format!("{storage}/")) {
                        continue;
                    }
                    fingerprint.extend_from_slice(entry);
                    fingerprint.push(0);
                    let Some(path) = status_path else { continue };
                    let source = root.join(path);
                    match fs::metadata(&source) {
                        Ok(metadata)
                            if metadata.is_file() && metadata.len() <= config.max_file_size =>
                        {
                            if let Ok(bytes) = fs::read(&source) {
                                fingerprint.extend_from_slice(hash_bytes(&bytes).as_bytes());
                            }
                        }
                        Ok(metadata) => fingerprint
                            .extend_from_slice(format!("size:{}", metadata.len()).as_bytes()),
                        Err(_) => fingerprint.extend_from_slice(b"missing"),
                    }
                    fingerprint.push(0);
                }
                return hash_bytes(&fingerprint);
            }
        }
    }
    let mut hints = Vec::new();
    if let Ok((sources, _, _)) = scan_sources(root, config, &[]) {
        for source in sources {
            hints.push(format!(
                "{}:{}:{}",
                source.path, source.size, source.content_hash
            ));
        }
    }
    hash_str(&hints.join("\n"))
}

pub fn empty_snapshot(generation: u64) -> Snapshot {
    Snapshot {
        generation,
        ..Snapshot::default()
    }
}

pub fn load_pair(paths: &IndexPaths) -> AppResult<(Snapshot, Snapshot)> {
    Ok((read_snapshot(&paths.base)?, read_snapshot(&paths.delta)?))
}

pub fn effective_snapshot(base: &Snapshot, delta: &Snapshot) -> Snapshot {
    let mut result = effective_snapshot_fast(base, delta);
    result.postings = remap_postings(&[base, delta], &result.chunks, Some(delta));
    result
}

pub(crate) fn remap_postings(
    sources: &[&Snapshot],
    target_chunks: &[Chunk],
    base_filter: Option<&Snapshot>,
) -> BTreeMap<String, Vec<Posting>> {
    let ordinals: HashMap<_, _> = target_chunks
        .iter()
        .enumerate()
        .map(|(ordinal, chunk)| (chunk.id.as_str(), ordinal as u32))
        .collect();
    let mut postings: BTreeMap<String, Vec<Posting>> = BTreeMap::new();
    for (source_index, snapshot) in sources.iter().enumerate() {
        for (term, source_postings) in &snapshot.postings {
            let target = postings.entry(term.clone()).or_default();
            for posting in source_postings {
                let Some(chunk) = snapshot.chunks.get(posting.doc as usize) else {
                    continue;
                };
                if source_index == 0
                    && base_filter.is_some_and(|delta| {
                        delta.tombstones.contains(&chunk.id)
                            || delta.deleted_files.contains(&chunk.path)
                    })
                {
                    continue;
                }
                if let Some(&doc) = ordinals.get(chunk.id.as_str()) {
                    target.push(Posting {
                        doc,
                        field_tfs: posting.field_tfs,
                    });
                }
            }
        }
    }
    for source_postings in postings.values_mut() {
        source_postings.sort_by_key(|posting| posting.doc);
        source_postings.dedup_by(|right, left| {
            if left.doc != right.doc {
                return false;
            }
            for (left_tf, right_tf) in left.field_tfs.iter_mut().zip(right.field_tfs) {
                *left_tf = (*left_tf).max(right_tf);
            }
            true
        });
    }
    postings
}

pub fn effective_snapshot_fast(base: &Snapshot, delta: &Snapshot) -> Snapshot {
    let mut chunks: BTreeMap<String, Chunk> = base
        .chunks
        .iter()
        .filter(|chunk| {
            !delta.tombstones.contains(&chunk.id) && !delta.deleted_files.contains(&chunk.path)
        })
        .cloned()
        .map(|chunk| (chunk.id.clone(), chunk))
        .collect();
    for chunk in &delta.chunks {
        chunks.insert(chunk.id.clone(), chunk.clone());
    }
    let mut files = base.files.clone();
    for path in &delta.deleted_files {
        files.remove(path);
    }
    for (path, state) in &delta.files {
        files.insert(path.clone(), state.clone());
    }
    let chunks: Vec<_> = chunks.into_values().collect();
    Snapshot {
        generation: delta.generation.max(base.generation),
        postings: BTreeMap::new(),
        chunks,
        files,
        tombstones: BTreeSet::new(),
        deleted_files: BTreeSet::new(),
    }
}

pub fn source_fresh(root: &Path, config: &Config, effective: &Snapshot) -> AppResult<bool> {
    let (sources, _, _) = scan_sources(root, config, &[])?;
    if sources.len() != effective.files.len() {
        return Ok(false);
    }
    Ok(sources.iter().all(|source| {
        effective
            .files
            .get(&source.path)
            .is_some_and(|file| file.content_hash == source.content_hash)
    }))
}

pub fn clean(config: &Config, root: &Path) -> AppResult<()> {
    let paths = IndexPaths::new(root, config)?;
    if paths.storage.exists() {
        fs::remove_dir_all(&paths.storage)
            .map_err(|error| format!("remove {}: {error}", paths.storage.display()))?;
    }
    Ok(())
}
