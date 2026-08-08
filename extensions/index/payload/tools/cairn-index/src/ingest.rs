use crate::config::{glob_match, Config};
use crate::model::{Chunk, Field, FileState, Kind, Metadata, Posting, Snapshot, Tier};
use crate::util::{hash_bytes, hash_str, AppResult};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant, UNIX_EPOCH};

const MAX_MARKDOWN_SECTION_LINES: usize = 160;
const MAX_CODE_CHUNK_LINES: usize = 120;

#[derive(Clone, Debug)]
pub struct SourceFile {
    pub path: String,
    pub bytes: Vec<u8>,
    pub content_hash: String,
    pub size: u64,
    pub modified_hint: u64,
}

pub trait SourceParser {
    fn parse(&self, file: &SourceFile) -> AppResult<Vec<Chunk>>;
}

pub struct MarkdownParser;
pub struct GenericCodeParser;

#[derive(Clone, Debug)]
struct HeadingNode {
    level: usize,
    title: String,
    line: usize,
}

#[derive(Clone, Debug, Default)]
struct MarkdownAst {
    headings: Vec<HeadingNode>,
    fenced_ranges: Vec<(usize, usize)>,
}

struct ChunkSpec {
    metadata: Metadata,
    heading: String,
    symbol: String,
    start_line: usize,
    end_line: usize,
    tier: Tier,
    kind: Kind,
    text: String,
}

pub fn scan_sources(
    root: &Path,
    config: &Config,
    restrict: &[String],
) -> AppResult<(Vec<SourceFile>, usize, u64)> {
    let candidates = discover_paths(root, config.respect_gitignore)?;
    let mut sources = Vec::new();
    let mut scanned = 0usize;
    let mut bytes_scanned = 0u64;
    for relative in candidates {
        scanned += 1;
        if !restrict.is_empty()
            && !restrict
                .iter()
                .any(|prefix| relative == *prefix || relative.starts_with(&format!("{prefix}/")))
        {
            continue;
        }
        let knowledge = is_knowledge_path(&relative);
        let included = if knowledge {
            matches_any(&config.knowledge_include, &relative)
                && !matches_any(&config.knowledge_exclude, &relative)
        } else {
            matches_any(&config.code_include, &relative)
                && !matches_any(&config.code_exclude, &relative)
        };
        if !included {
            continue;
        }
        let path = root.join(&relative);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_file() => metadata,
            _ => continue,
        };
        if metadata.len() > config.max_file_size {
            continue;
        }
        let bytes = fs::read(&path).map_err(|error| format!("read {}: {error}", path.display()))?;
        bytes_scanned += bytes.len() as u64;
        if is_binary(&bytes) {
            continue;
        }
        let content_hash = hash_bytes(&bytes);
        let modified_hint = metadata
            .modified()
            .ok()
            .and_then(|value| value.duration_since(UNIX_EPOCH).ok())
            .unwrap_or(Duration::ZERO)
            .as_millis() as u64;
        sources.push(SourceFile {
            path: relative,
            size: bytes.len() as u64,
            bytes,
            content_hash,
            modified_hint,
        });
    }
    sources.sort_by(|a, b| a.path.cmp(&b.path));
    Ok((sources, scanned, bytes_scanned))
}

fn discover_paths(root: &Path, respect_gitignore: bool) -> AppResult<Vec<String>> {
    if respect_gitignore && root.join(".git").exists() {
        if let Ok(output) = Command::new("git")
            .args([
                "ls-files",
                "-z",
                "--cached",
                "--others",
                "--exclude-standard",
            ])
            .current_dir(root)
            .output()
        {
            if output.status.success() {
                return Ok(output
                    .stdout
                    .split(|byte| *byte == 0)
                    .filter(|bytes| !bytes.is_empty())
                    .map(|bytes| String::from_utf8_lossy(bytes).replace('\\', "/"))
                    .collect());
            }
        }
    }
    let mut paths = Vec::new();
    walk(root, root, &mut paths)?;
    Ok(paths)
}

fn walk(root: &Path, directory: &Path, paths: &mut Vec<String>) -> AppResult<()> {
    let mut entries: Vec<_> = fs::read_dir(directory)
        .map_err(|error| format!("read directory {}: {error}", directory.display()))?
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let file_type = entry
            .file_type()
            .map_err(|error| format!("file type: {error}"))?;
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        let name = entry.file_name();
        if file_type.is_dir() {
            if name == ".git"
                || name == "target"
                || name == "node_modules"
                || name == "vendor"
                || name == ".cairn"
            {
                continue;
            }
            walk(root, &path, paths)?;
        } else if file_type.is_file() {
            let relative = path
                .strip_prefix(root)
                .map_err(|_| "path escaped root".to_string())?;
            paths.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

fn matches_any(patterns: &[String], path: &str) -> bool {
    patterns.iter().any(|pattern| glob_match(pattern, path))
}

fn is_binary(bytes: &[u8]) -> bool {
    if bytes.iter().take(8192).any(|byte| *byte == 0) {
        return true;
    }
    std::str::from_utf8(bytes).is_err()
}

pub fn is_knowledge_path(path: &str) -> bool {
    path.ends_with(".md") && (path.starts_with("ai-context/") || path.contains("/ai-context/"))
}

pub fn tier_for_path(path: &str) -> Tier {
    let normalized = format!("/{path}");
    if normalized.contains("/ai-context/operational/") {
        Tier::Operational
    } else if normalized.contains("/ai-context/general/") {
        Tier::General
    } else if normalized.contains("/ai-context/situational/") {
        Tier::Situational
    } else if normalized.contains("/ai-context/archive/") {
        Tier::Archive
    } else if normalized.contains("/ai-context/methodology/") {
        Tier::Methodology
    } else {
        Tier::Project
    }
}

pub fn parse_source(file: &SourceFile) -> AppResult<Vec<Chunk>> {
    if file.path.ends_with(".md") {
        MarkdownParser.parse(file)
    } else {
        GenericCodeParser.parse(file)
    }
}

impl SourceParser for MarkdownParser {
    fn parse(&self, file: &SourceFile) -> AppResult<Vec<Chunk>> {
        let text =
            std::str::from_utf8(&file.bytes).map_err(|error| format!("{}: {error}", file.path))?;
        let lines: Vec<&str> = text.lines().collect();
        let metadata = parse_frontmatter(&lines);
        let ast = parse_markdown_ast(&lines);
        let tier = tier_for_path(&file.path);
        let kind = if is_knowledge_path(&file.path) {
            Kind::Knowledge
        } else {
            Kind::Markdown
        };
        let mut title = metadata.title.clone();
        let mut headings: Vec<String> = Vec::new();
        let mut sections: Vec<(usize, usize, String)> = Vec::new();
        let mut section_start = frontmatter_end(&lines).unwrap_or(0);
        let mut breadcrumb = String::new();
        for node in ast.headings {
            let index = node.line;
            let level = node.level;
            let heading = node.title;
            if index > section_start {
                sections.push((section_start, index - 1, breadcrumb.clone()));
            }
            if level == 1 && title.is_empty() {
                title = heading.clone();
            }
            headings.truncate(level.saturating_sub(1));
            headings.push(heading);
            breadcrumb = headings.join(" > ");
            section_start = index;
        }
        if section_start < lines.len() {
            sections.push((section_start, lines.len().saturating_sub(1), breadcrumb));
        }
        if sections.is_empty() && !lines.is_empty() {
            sections.push((0, lines.len() - 1, String::new()));
        }

        let mut chunks = Vec::new();
        for (start, end, heading) in sections {
            for (part_start, part_end) in split_markdown_section(&lines, start, end) {
                let body = lines[part_start..=part_end].join("\n");
                if body.trim().is_empty() {
                    continue;
                }
                chunks.push(make_chunk(
                    file,
                    ChunkSpec {
                        metadata: metadata_with_title(&metadata, &title),
                        heading: heading.clone(),
                        symbol: String::new(),
                        start_line: part_start + 1,
                        end_line: part_end + 1,
                        tier,
                        kind,
                        text: body,
                    },
                ));
            }
        }
        Ok(chunks)
    }
}

fn parse_markdown_ast(lines: &[&str]) -> MarkdownAst {
    let mut ast = MarkdownAst::default();
    let mut fence_start = None;
    for (line, text) in lines.iter().enumerate() {
        let trimmed = text.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            if let Some(start) = fence_start.take() {
                ast.fenced_ranges.push((start, line));
            } else {
                fence_start = Some(line);
            }
            continue;
        }
        if fence_start.is_none() {
            if let Some((level, title)) = parse_heading(text) {
                ast.headings.push(HeadingNode {
                    level,
                    title: title.to_string(),
                    line,
                });
            }
        }
    }
    if let Some(start) = fence_start {
        ast.fenced_ranges
            .push((start, lines.len().saturating_sub(1)));
    }
    ast
}

impl SourceParser for GenericCodeParser {
    fn parse(&self, file: &SourceFile) -> AppResult<Vec<Chunk>> {
        let text =
            std::str::from_utf8(&file.bytes).map_err(|error| format!("{}: {error}", file.path))?;
        let lines: Vec<&str> = text.lines().collect();
        let mut chunks = Vec::new();
        for start in (0..lines.len()).step_by(MAX_CODE_CHUNK_LINES) {
            let end = (start + MAX_CODE_CHUNK_LINES).min(lines.len());
            let body = lines[start..end].join("\n");
            if body.trim().is_empty() {
                continue;
            }
            let symbol = heuristic_symbol(&lines[start..end]);
            chunks.push(make_chunk(
                file,
                ChunkSpec {
                    metadata: Metadata::default(),
                    heading: String::new(),
                    symbol,
                    start_line: start + 1,
                    end_line: end,
                    tier: Tier::Project,
                    kind: Kind::Code,
                    text: body,
                },
            ));
        }
        Ok(chunks)
    }
}

fn frontmatter_end(lines: &[&str]) -> Option<usize> {
    if lines.first().map(|line| line.trim()) != Some("---") {
        return None;
    }
    lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| line.trim() == "---")
        .map(|(index, _)| index + 1)
}

fn parse_frontmatter(lines: &[&str]) -> Metadata {
    let mut metadata = Metadata::default();
    let Some(end) = frontmatter_end(lines) else {
        return metadata;
    };
    for line in &lines[1..end.saturating_sub(1)] {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim().trim_matches('"').trim_matches('\'');
        match key.trim() {
            "title" => metadata.title = value.to_string(),
            "description" => metadata.description = value.to_string(),
            "load_when" => metadata.load_when = value.to_string(),
            "tags" => {
                metadata.tags = value
                    .trim_matches(['[', ']'])
                    .split(',')
                    .map(|item| item.trim().trim_matches('"').to_string())
                    .filter(|item| !item.is_empty())
                    .collect()
            }
            "type" => metadata.doc_type = value.to_string(),
            "source_of_truth" => metadata.source_of_truth = value.to_string(),
            _ => {}
        }
    }
    metadata
}

fn metadata_with_title(metadata: &Metadata, title: &str) -> Metadata {
    let mut result = metadata.clone();
    result.title = title.to_string();
    result
}

fn parse_heading(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim_start();
    let level = trimmed.bytes().take_while(|byte| *byte == b'#').count();
    if level == 0 || level > 6 || trimmed.as_bytes().get(level) != Some(&b' ') {
        return None;
    }
    Some((level, trimmed[level + 1..].trim()))
}

fn split_markdown_section(lines: &[&str], start: usize, end: usize) -> Vec<(usize, usize)> {
    if end.saturating_sub(start) < MAX_MARKDOWN_SECTION_LINES {
        return vec![(start, end)];
    }
    let mut blocks = Vec::new();
    let mut block_start = start;
    let mut in_fence = false;
    for (index, line) in lines.iter().enumerate().take(end + 1).skip(start) {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
        }
        if !in_fence && line.trim().is_empty() && index > block_start {
            blocks.push((block_start, index));
            block_start = index + 1;
        }
    }
    if block_start <= end {
        blocks.push((block_start, end));
    }
    let mut result = Vec::new();
    let mut current: Option<(usize, usize)> = None;
    for block in blocks {
        match current {
            None => current = Some(block),
            Some((chunk_start, chunk_end))
                if block.1 - chunk_start < MAX_MARKDOWN_SECTION_LINES =>
            {
                current = Some((chunk_start, block.1))
            }
            Some(chunk) => {
                result.push(chunk);
                current = Some(block);
            }
        }
    }
    if let Some(chunk) = current {
        result.push(chunk);
    }
    result
}

fn heuristic_symbol(lines: &[&str]) -> String {
    lines
        .iter()
        .take(20)
        .find_map(|line| declared_symbol(line))
        .unwrap_or_default()
}

fn declared_symbol(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    for prefix in [
        "fn ",
        "pub fn ",
        "pub(crate) fn ",
        "async fn ",
        "pub async fn ",
        "const fn ",
        "pub const fn ",
        "func ",
        "class ",
        "pub class ",
        "struct ",
        "pub struct ",
        "enum ",
        "pub enum ",
        "trait ",
        "pub trait ",
        "def ",
        "function ",
        "export function ",
        "interface ",
        "export interface ",
        "type ",
        "pub type ",
        "export type ",
    ] {
        let Some(rest) = trimmed.strip_prefix(prefix) else {
            continue;
        };
        let symbol = rest
            .chars()
            .take_while(|character| character.is_alphanumeric() || *character == '_')
            .collect::<String>();
        if !symbol.is_empty() {
            return Some(symbol);
        }
    }
    None
}

fn declared_symbols(value: &str) -> Vec<String> {
    value.lines().filter_map(declared_symbol).collect()
}

fn make_chunk(file: &SourceFile, spec: ChunkSpec) -> Chunk {
    let ChunkSpec {
        metadata,
        heading,
        symbol,
        start_line,
        end_line,
        tier,
        kind,
        text,
    } = spec;
    let logical_key = format!("{}#{}#{}", file.path, start_line, heading);
    let content_hash = hash_str(&text);
    let id = hash_str(&format!(
        "{}\0{}\0{}\0{}",
        file.path, heading, start_line, content_hash
    ));
    let mut chunk = Chunk {
        id,
        logical_key,
        content_hash,
        path: file.path.clone(),
        heading,
        symbol,
        start_line: start_line as u32,
        end_line: end_line as u32,
        tier,
        kind,
        provisional: tier.provisional(),
        metadata,
        text,
        field_lengths: [0; 10],
    };
    chunk.field_lengths = field_values(&chunk).map(|(_, value)| tokenize(&value).len() as u32);
    chunk
}

pub fn tokenize(value: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for character in value.chars() {
        if character.is_alphanumeric() || character == '_' {
            current.push(character);
        } else if !current.is_empty() {
            push_search_terms(&mut tokens, &current);
            current.clear();
        }
    }
    if !current.is_empty() {
        push_search_terms(&mut tokens, &current);
    }
    tokens
}

fn push_search_terms(tokens: &mut Vec<String>, raw: &str) {
    let whole = raw.to_lowercase();
    tokens.push(whole.clone());
    for underscore_part in raw.split('_').filter(|part| !part.is_empty()) {
        for part in camel_parts(underscore_part) {
            let normalized = part.to_lowercase();
            if normalized != whole {
                tokens.push(normalized);
            }
        }
    }
}

fn camel_parts(value: &str) -> Vec<&str> {
    let characters = value.char_indices().collect::<Vec<_>>();
    if characters.len() < 2 {
        return vec![value];
    }
    let mut starts = vec![0usize];
    for index in 1..characters.len() {
        let previous = characters[index - 1].1;
        let current = characters[index].1;
        let next = characters.get(index + 1).map(|(_, character)| *character);
        let case_boundary = current.is_uppercase()
            && (previous.is_lowercase() || next.is_some_and(char::is_lowercase));
        let digit_boundary = current.is_numeric() != previous.is_numeric();
        if case_boundary || digit_boundary {
            starts.push(characters[index].0);
        }
    }
    starts.push(value.len());
    starts
        .windows(2)
        .filter_map(|range| value.get(range[0]..range[1]))
        .filter(|part| !part.is_empty())
        .collect()
}

pub(crate) fn identifier_components(value: &str) -> Vec<String> {
    value
        .split('_')
        .filter(|part| !part.is_empty())
        .flat_map(camel_parts)
        .map(str::to_lowercase)
        .collect()
}

fn exact_identifiers(value: &str) -> Vec<String> {
    value
        .split(|character: char| !(character.is_alphanumeric() || character == '_'))
        .filter(|token| {
            !token.is_empty()
                && (token.contains('_')
                    || token.chars().any(char::is_uppercase)
                    || token.chars().next().is_some_and(|c| c.is_alphabetic()))
        })
        .map(|token| format!("={token}"))
        .collect()
}

fn definition_identifiers(value: &str) -> Vec<String> {
    value
        .split_whitespace()
        .filter_map(|symbol| {
            let components = identifier_components(symbol);
            (!components.is_empty()).then(|| format!("~{}", components.join("_")))
        })
        .collect()
}

fn field_values(chunk: &Chunk) -> [(Field, String); 10] {
    [
        (Field::Title, chunk.metadata.title.clone()),
        (Field::Description, chunk.metadata.description.clone()),
        (Field::LoadWhen, chunk.metadata.load_when.clone()),
        (Field::Tags, chunk.metadata.tags.join(" ")),
        (Field::DocType, chunk.metadata.doc_type.clone()),
        (Field::SourceOfTruth, chunk.metadata.source_of_truth.clone()),
        (Field::Heading, chunk.heading.clone()),
        (Field::Body, chunk.text.clone()),
        (Field::Path, chunk.path.replace(['/', '.', '-'], " ")),
        (Field::Identifier, declared_symbols(&chunk.text).join(" ")),
    ]
}

pub fn build_postings(chunks: &[Chunk]) -> BTreeMap<String, Vec<Posting>> {
    let mut terms: BTreeMap<String, BTreeMap<u32, [u16; 10]>> = BTreeMap::new();
    for (doc, chunk) in chunks.iter().enumerate() {
        for (field, value) in field_values(chunk) {
            let mut local: BTreeMap<String, u16> = BTreeMap::new();
            let mut tokens = tokenize(&value);
            if field == Field::Identifier {
                tokens.extend(exact_identifiers(&value));
                tokens.extend(definition_identifiers(&value));
            }
            for token in tokens {
                *local.entry(token).or_default() =
                    local.get(&token).copied().unwrap_or(0).saturating_add(1);
            }
            for (term, count) in local {
                terms
                    .entry(term)
                    .or_default()
                    .entry(doc as u32)
                    .or_insert([0; 10])[field.ordinal()] = count;
            }
        }
    }
    terms
        .into_iter()
        .map(|(term, docs)| {
            let postings = docs
                .into_iter()
                .map(|(doc, field_tfs)| Posting { doc, field_tfs })
                .collect();
            (term, postings)
        })
        .collect()
}

pub fn snapshot_from_sources(
    sources: &[SourceFile],
    generation: u64,
) -> AppResult<(Snapshot, Duration, Duration)> {
    let parser_start = Instant::now();
    let mut chunks = Vec::new();
    let mut files = BTreeMap::new();
    for source in sources {
        let parsed = parse_source(source)?;
        let chunk_ids = parsed.iter().map(|chunk| chunk.id.clone()).collect();
        files.insert(
            source.path.clone(),
            FileState {
                path: source.path.clone(),
                content_hash: source.content_hash.clone(),
                size: source.size,
                modified_hint: source.modified_hint,
                chunk_ids,
            },
        );
        chunks.extend(parsed);
    }
    chunks.sort_by(|a, b| (&a.path, a.start_line, &a.id).cmp(&(&b.path, b.start_line, &b.id)));
    let parser_time = parser_start.elapsed();
    let postings_start = Instant::now();
    let postings = build_postings(&chunks);
    let postings_time = postings_start.elapsed();
    Ok((
        Snapshot {
            generation,
            chunks,
            postings,
            files,
            tombstones: BTreeSet::new(),
            deleted_files: BTreeSet::new(),
        },
        parser_time,
        postings_time,
    ))
}

pub fn source_map(sources: &[SourceFile]) -> BTreeMap<String, SourceFile> {
    sources
        .iter()
        .cloned()
        .map(|source| (source.path.clone(), source))
        .collect()
}
