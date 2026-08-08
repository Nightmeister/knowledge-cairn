use crate::config::Config;
use crate::ingest::{identifier_components, tokenize};
use crate::model::{
    Chunk, Field, Kind, Posting, ScoreComponents, SearchOptions, SearchResponse, SearchResult,
    Snapshot, Tier, Timings,
};
use crate::store::{effective_snapshot_fast, load_pair, load_state, source_hint, IndexPaths};
use crate::util::{contained_path, hash_str, now_ms, AppResult};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

const DEFINITION_PHRASE_BOOST: f64 = 0.6;

pub struct PreparedSearch {
    root: PathBuf,
    base: Snapshot,
    delta: Snapshot,
    effective: Snapshot,
    ordinal_by_id: HashMap<String, u32>,
    generation: u64,
    fresh: bool,
    index_open_ms: f64,
}

impl PreparedSearch {
    pub fn open(root: &Path, config: &Config) -> AppResult<Self> {
        Self::open_with_freshness(root, config, None)
    }

    pub(crate) fn open_after_freshness_check(root: &Path, config: &Config) -> AppResult<Self> {
        Self::open_with_freshness(root, config, Some(true))
    }

    fn open_with_freshness(
        root: &Path,
        config: &Config,
        known_fresh: Option<bool>,
    ) -> AppResult<Self> {
        let open = Instant::now();
        let paths = IndexPaths::new(root, config)?;
        let (base, delta) = load_pair(&paths)?;
        let state = load_state(&paths.state)?;
        let effective = effective_snapshot_fast(&base, &delta);
        let ordinal_by_id = effective
            .chunks
            .iter()
            .enumerate()
            .map(|(ordinal, chunk)| (chunk.id.clone(), ordinal as u32))
            .collect();
        let index_open_ms = open.elapsed().as_secs_f64() * 1000.0;
        let fresh = known_fresh.unwrap_or_else(|| state.source_hint == source_hint(root, config));
        Ok(Self {
            root: root.to_path_buf(),
            base,
            delta,
            effective,
            ordinal_by_id,
            generation: state.generation,
            fresh,
            index_open_ms,
        })
    }

    pub fn index_open_ms(&self) -> f64 {
        self.index_open_ms
    }

    pub fn search(&self, config: &Config, query: &str, options: &SearchOptions) -> SearchResponse {
        search_prepared(self, config, query, options)
    }
}

pub fn search(
    root: &Path,
    config: &Config,
    query: &str,
    options: &SearchOptions,
) -> AppResult<SearchResponse> {
    let total = Instant::now();
    let prepared = PreparedSearch::open(root, config)?;
    let mut response = prepared.search(config, query, options);
    response.timings.index_open_ms = prepared.index_open_ms();
    response.timings.total_ms = total.elapsed().as_secs_f64() * 1000.0;
    Ok(response)
}

fn search_prepared(
    prepared: &PreparedSearch,
    config: &Config,
    query: &str,
    options: &SearchOptions,
) -> SearchResponse {
    let total = Instant::now();
    let parse = Instant::now();
    let mut query_terms = tokenize(query);
    query_terms.extend(definition_query_terms(query));
    for raw in query.split_whitespace() {
        let clean =
            raw.trim_matches(|character: char| !(character.is_alphanumeric() || character == '_'));
        if !clean.is_empty() && (clean.contains('_') || clean.chars().any(char::is_uppercase)) {
            query_terms.push(format!("={clean}"));
        }
    }
    query_terms.sort();
    query_terms.dedup();
    let query_parse_ms = parse.elapsed().as_secs_f64() * 1000.0;
    let allowed: Vec<bool> = prepared
        .effective
        .chunks
        .iter()
        .map(|chunk| allowed_chunk(chunk, options, config))
        .collect();
    let lookup = Instant::now();
    let mut candidates: HashMap<u32, Vec<(usize, Posting)>> = HashMap::new();
    let mut dfs = Vec::with_capacity(query_terms.len());
    for (term_index, term) in query_terms.iter().enumerate() {
        let mut seen = BTreeSet::new();
        for (snapshot, is_base) in [(&prepared.base, true), (&prepared.delta, false)] {
            if let Some(postings) = snapshot.postings.get(term) {
                for posting in postings {
                    let Some(chunk) = snapshot.chunks.get(posting.doc as usize) else {
                        continue;
                    };
                    if is_base
                        && (prepared.delta.tombstones.contains(&chunk.id)
                            || prepared.delta.deleted_files.contains(&chunk.path))
                    {
                        continue;
                    }
                    let Some(&ordinal) = prepared.ordinal_by_id.get(&chunk.id) else {
                        continue;
                    };
                    if allowed.get(ordinal as usize).copied().unwrap_or(false) {
                        candidates
                            .entry(ordinal)
                            .or_default()
                            .push((term_index, posting.clone()));
                        seen.insert(ordinal);
                    }
                }
            }
        }
        dfs.push(seen.len());
    }
    let postings_lookup_ms = lookup.elapsed().as_secs_f64() * 1000.0;
    let ranking = Instant::now();
    let mut document_count = 0u64;
    let mut field_sums = [0u64; 10];
    for (chunk, is_allowed) in prepared.effective.chunks.iter().zip(&allowed) {
        if !is_allowed {
            continue;
        }
        document_count += 1;
        for (sum, length) in field_sums.iter_mut().zip(chunk.field_lengths) {
            *sum += length as u64;
        }
    }
    let document_count = document_count.max(1) as f64;
    let averages = field_sums.map(|sum| (sum as f64 / document_count).max(1.0));
    let mut ranked = Vec::new();
    for (doc, matches) in candidates.iter() {
        let chunk = &prepared.effective.chunks[*doc as usize];
        let mut components = ScoreComponents::default();
        for (term_index, posting) in matches {
            let df = dfs.get(*term_index).copied().unwrap_or(0) as f64;
            let idf = ((document_count - df + 0.5) / (df + 0.5) + 1.0).ln();
            for field in Field::ALL {
                let tf = posting.field_tfs[field.ordinal()] as f64;
                if tf == 0.0 {
                    continue;
                }
                let length = chunk.field_lengths[field.ordinal()] as f64;
                let bm25 = idf * tf * 2.2
                    / (tf + 1.2 * (0.25 + 0.75 * length / averages[field.ordinal()]));
                if field == Field::Body {
                    components.lexical += bm25;
                } else if field == Field::Path {
                    components.path_boost += bm25 * field.boost();
                } else {
                    let boost = if field == Field::Identifier
                        && query_terms[*term_index].starts_with('~')
                    {
                        DEFINITION_PHRASE_BOOST
                    } else {
                        field.boost()
                    };
                    components.field_boost += bm25 * boost;
                }
            }
        }
        let pre_tier = components.lexical + components.field_boost + components.path_boost;
        components.tier_boost = pre_tier
            * match chunk.tier {
                Tier::General => 0.10,
                Tier::Situational => 0.08,
                Tier::Methodology => 0.04,
                Tier::Operational => 0.0,
                Tier::Archive => -0.05,
                Tier::Project => 0.0,
            };
        ranked.push((*doc, components.total(), components));
    }
    ranked.sort_by(|a, b| {
        b.1.total_cmp(&a.1).then_with(|| {
            let left = &prepared.effective.chunks[a.0 as usize];
            let right = &prepared.effective.chunks[b.0 as usize];
            (&left.path, left.start_line, &left.id).cmp(&(&right.path, right.start_line, &right.id))
        })
    });
    let ranking_ms = ranking.elapsed().as_secs_f64() * 1000.0;
    let materialize = Instant::now();
    let ranked = if options.distinct_files {
        distinct_file_locations(
            &prepared.effective,
            ranked,
            options.limit.max(1),
            options.locations_per_file.max(1),
        )
    } else {
        ranked.into_iter().take(options.limit.max(1)).collect()
    };
    let mut source_cache: HashMap<String, Option<String>> = HashMap::new();
    let results: Vec<_> = ranked
        .into_iter()
        .map(|(doc, score, components)| {
            let chunk = prepared.effective.chunks[doc as usize].clone();
            let source = source_cache
                .entry(chunk.path.clone())
                .or_insert_with(|| current_source_text(&prepared.root, &chunk.path).ok());
            let text = source
                .as_deref()
                .and_then(|source| chunk_text_from_source(source, &chunk))
                .unwrap_or_default();
            let snippet = if options.snippets && !options.distinct_files {
                make_snippet(&text, &query_terms, 360)
            } else {
                String::new()
            };
            let match_lines = matching_lines(&chunk, &text, &query_terms);
            SearchResult {
                chunk,
                score,
                components,
                snippet,
                match_lines,
            }
        })
        .collect();
    let returned_snippet_bytes = results.iter().map(|result| result.snippet.len()).sum();
    let materialization_ms = materialize.elapsed().as_secs_f64() * 1000.0;
    let query_id = hash_str(&format!(
        "{}\0{}\0{}\0{:?}",
        now_ms(),
        query,
        prepared.generation,
        options
    ));
    SearchResponse {
        query_id,
        generation: prepared.generation,
        fresh: prepared.fresh,
        candidate_count: candidates.len(),
        returned_snippet_bytes,
        timings: Timings {
            total_ms: total.elapsed().as_secs_f64() * 1000.0,
            index_open_ms: 0.0,
            query_parse_ms,
            postings_lookup_ms,
            ranking_ms,
            materialization_ms,
        },
        results,
    }
}

fn definition_query_terms(query: &str) -> Vec<String> {
    let identifiers = query
        .split(|character: char| !(character.is_alphanumeric() || character == '_'))
        .filter(|value| !value.is_empty())
        .map(identifier_components)
        .filter(|components| !components.is_empty())
        .collect::<Vec<_>>();
    let mut terms = identifiers
        .iter()
        .filter(|components| components.len() > 1)
        .map(|components| format!("~{}", components.join("_")))
        .collect::<Vec<_>>();
    terms.extend(
        identifiers
            .windows(2)
            .filter_map(|pair| Some(format!("~{}_{}", pair[0].last()?, pair[1].first()?))),
    );
    terms
}

fn distinct_file_locations(
    snapshot: &Snapshot,
    ranked: Vec<(u32, f64, ScoreComponents)>,
    file_limit: usize,
    locations_per_file: usize,
) -> Vec<(u32, f64, ScoreComponents)> {
    let mut files: BTreeMap<&str, Vec<(u32, f64, ScoreComponents)>> = BTreeMap::new();
    for result in ranked {
        let path = snapshot.chunks[result.0 as usize].path.as_str();
        let locations = files.entry(path).or_default();
        if locations.len() < locations_per_file {
            locations.push(result);
        }
    }
    let mut files = files.into_values().collect::<Vec<_>>();
    files.sort_by(|left, right| {
        aggregate_file_score(right)
            .total_cmp(&aggregate_file_score(left))
            .then_with(|| {
                let left_chunk = &snapshot.chunks[left[0].0 as usize];
                let right_chunk = &snapshot.chunks[right[0].0 as usize];
                left_chunk.path.cmp(&right_chunk.path)
            })
    });
    files.into_iter().take(file_limit).flatten().collect()
}

fn aggregate_file_score(locations: &[(u32, f64, ScoreComponents)]) -> f64 {
    locations
        .iter()
        .take(3)
        .enumerate()
        .map(|(index, location)| {
            location.1
                * match index {
                    0 => 1.0,
                    1 => 0.10,
                    _ => 0.05,
                }
        })
        .sum()
}

fn matching_lines(chunk: &Chunk, text: &str, terms: &[String]) -> Vec<u32> {
    let terms = terms
        .iter()
        .filter(|term| !term.starts_with('=') && !term.starts_with('~'))
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    text.lines()
        .enumerate()
        .filter_map(|(index, line)| {
            tokenize(line)
                .into_iter()
                .any(|token| terms.contains(token.as_str()))
                .then_some(chunk.start_line + index as u32)
        })
        .collect()
}

fn current_source_text(root: &Path, relative_path: &str) -> AppResult<String> {
    let path = contained_path(root, relative_path)?;
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("read current source {}: {error}", path.display()))?;
    Ok(text)
}

fn chunk_text_from_source(source: &str, chunk: &Chunk) -> Option<String> {
    let lines: Vec<&str> = source.lines().collect();
    if chunk.start_line == 0
        || chunk.end_line < chunk.start_line
        || chunk.end_line as usize > lines.len()
    {
        return None;
    }
    Some(lines[chunk.start_line as usize - 1..chunk.end_line as usize].join("\n"))
}

fn allowed_chunk(chunk: &Chunk, options: &SearchOptions, config: &Config) -> bool {
    if !options.archive && !config.archive_by_default && chunk.tier == Tier::Archive {
        return false;
    }
    if !options.methodology
        && !config.methodology_by_default
        && chunk.tier == Tier::Methodology
        && !options.tiers.contains(&Tier::Methodology)
    {
        return false;
    }
    if !options.tiers.is_empty() && !options.tiers.contains(&chunk.tier) {
        return false;
    }
    if let Some(scope) = &options.scope {
        match scope.as_str() {
            "knowledge" if chunk.kind == Kind::Code => return false,
            "code" if chunk.kind != Kind::Code => return false,
            _ => {}
        }
    }
    if let Some(under) = &options.under {
        let under = under.trim_end_matches('/');
        if chunk.path != under && !chunk.path.starts_with(&format!("{under}/")) {
            return false;
        }
    }
    true
}

fn make_snippet(text: &str, terms: &[String], max_bytes: usize) -> String {
    let lower = text.to_lowercase();
    let position = terms
        .iter()
        .filter(|term| !term.starts_with('='))
        .filter_map(|term| lower.find(term))
        .min()
        .unwrap_or(0);
    let mut start = position.saturating_sub(max_bytes / 3);
    while start > 0 && !text.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = (start + max_bytes).min(text.len());
    while end > start && !text.is_char_boundary(end) {
        end -= 1;
    }
    let mut snippet = text[start..end]
        .replace('\n', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if start > 0 {
        snippet.insert_str(0, "… ");
    }
    if end < text.len() {
        snippet.push_str(" …");
    }
    snippet
}

pub fn get_chunk(root: &Path, config: &Config, id: &str) -> AppResult<(Chunk, String)> {
    let paths = IndexPaths::new(root, config)?;
    let (base, delta) = load_pair(&paths)?;
    let effective = effective_snapshot_fast(&base, &delta);
    let chunk = effective
        .chunks
        .into_iter()
        .find(|chunk| chunk.id == id)
        .ok_or_else(|| format!("result ID not found in current index: {id}"))?;
    let path = contained_path(root, &chunk.path)?;
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("read current source {}: {error}", path.display()))?;
    let lines: Vec<&str> = text.lines().collect();
    if chunk.start_line == 0
        || chunk.end_line < chunk.start_line
        || chunk.end_line as usize > lines.len()
    {
        return Err(format!(
            "indexed line range {}:{}-{} is stale",
            chunk.path, chunk.start_line, chunk.end_line
        )
        .into());
    }
    Ok((
        chunk.clone(),
        lines[chunk.start_line as usize - 1..chunk.end_line as usize].join("\n"),
    ))
}
