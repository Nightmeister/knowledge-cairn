use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA_VERSION: u32 = 1;
pub const FORMAT_VERSION: u32 = 2;
pub const PARSER_VERSION: &str = "markdown-blocks-v1";
pub const CHUNKER_VERSION: &str = "section-code-v1";
pub const TERM_INDEXER_VERSION: &str = "identifier-definitions-v2";

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Tier {
    Operational,
    General,
    Situational,
    Archive,
    Methodology,
    Project,
}

impl Tier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Operational => "operational",
            Self::General => "general",
            Self::Situational => "situational",
            Self::Archive => "archive",
            Self::Methodology => "methodology",
            Self::Project => "project",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "operational" => Some(Self::Operational),
            "general" => Some(Self::General),
            "situational" => Some(Self::Situational),
            "archive" => Some(Self::Archive),
            "methodology" => Some(Self::Methodology),
            "project" | "none" => Some(Self::Project),
            _ => None,
        }
    }

    pub fn provisional(self) -> bool {
        self == Self::Operational
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Kind {
    Knowledge,
    Markdown,
    Code,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Knowledge => "knowledge",
            Self::Markdown => "markdown",
            Self::Code => "code",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Field {
    Title,
    Description,
    LoadWhen,
    Tags,
    DocType,
    SourceOfTruth,
    Heading,
    Body,
    Path,
    Identifier,
}

impl Field {
    pub const ALL: [Field; 10] = [
        Field::Title,
        Field::Description,
        Field::LoadWhen,
        Field::Tags,
        Field::DocType,
        Field::SourceOfTruth,
        Field::Heading,
        Field::Body,
        Field::Path,
        Field::Identifier,
    ];

    pub fn ordinal(self) -> usize {
        match self {
            Self::Title => 0,
            Self::Description => 1,
            Self::LoadWhen => 2,
            Self::Tags => 3,
            Self::DocType => 4,
            Self::SourceOfTruth => 5,
            Self::Heading => 6,
            Self::Body => 7,
            Self::Path => 8,
            Self::Identifier => 9,
        }
    }

    pub fn boost(self) -> f64 {
        match self {
            Self::Title => 3.0,
            Self::Description => 2.5,
            Self::LoadWhen => 3.2,
            Self::Tags => 2.4,
            Self::DocType => 1.4,
            Self::SourceOfTruth => 1.2,
            Self::Heading => 2.8,
            Self::Body => 1.0,
            Self::Path => 1.7,
            Self::Identifier => 3.4,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Metadata {
    pub title: String,
    pub description: String,
    pub load_when: String,
    pub tags: Vec<String>,
    pub doc_type: String,
    pub source_of_truth: String,
}

#[derive(Clone, Debug)]
pub struct Chunk {
    pub id: String,
    pub logical_key: String,
    pub content_hash: String,
    pub path: String,
    pub heading: String,
    pub symbol: String,
    pub start_line: u32,
    pub end_line: u32,
    pub tier: Tier,
    pub kind: Kind,
    pub provisional: bool,
    pub metadata: Metadata,
    pub text: String,
    pub field_lengths: [u32; 10],
}

#[derive(Clone, Debug)]
pub struct Posting {
    pub doc: u32,
    pub field_tfs: [u16; 10],
}

#[derive(Clone, Debug, Default)]
pub struct FileState {
    pub path: String,
    pub content_hash: String,
    pub size: u64,
    pub modified_hint: u64,
    pub chunk_ids: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub generation: u64,
    pub chunks: Vec<Chunk>,
    pub postings: BTreeMap<String, Vec<Posting>>,
    pub files: BTreeMap<String, FileState>,
    pub tombstones: BTreeSet<String>,
    pub deleted_files: BTreeSet<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Timings {
    pub total_ms: f64,
    pub index_open_ms: f64,
    pub query_parse_ms: f64,
    pub postings_lookup_ms: f64,
    pub ranking_ms: f64,
    pub materialization_ms: f64,
}

#[derive(Clone, Debug, Default)]
pub struct ScoreComponents {
    pub lexical: f64,
    pub field_boost: f64,
    pub tier_boost: f64,
    pub path_boost: f64,
}

impl ScoreComponents {
    pub fn total(&self) -> f64 {
        self.lexical + self.field_boost + self.tier_boost + self.path_boost
    }
}

#[derive(Clone, Debug)]
pub struct SearchResult {
    pub chunk: Chunk,
    pub score: f64,
    pub components: ScoreComponents,
    pub snippet: String,
    pub match_lines: Vec<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct SearchOptions {
    pub limit: usize,
    pub scope: Option<String>,
    pub tiers: BTreeSet<Tier>,
    pub archive: bool,
    pub methodology: bool,
    pub under: Option<String>,
    pub distinct_files: bool,
    pub locations_per_file: usize,
    pub snippets: bool,
}

#[derive(Clone, Debug)]
pub struct SearchResponse {
    pub query_id: String,
    pub generation: u64,
    pub fresh: bool,
    pub candidate_count: usize,
    pub returned_snippet_bytes: usize,
    pub timings: Timings,
    pub results: Vec<SearchResult>,
}

#[derive(Clone, Debug, Default)]
pub struct BuildMetrics {
    pub total_ms: f64,
    pub files_scanned: usize,
    pub files_indexed: usize,
    pub bytes_scanned: u64,
    pub chunks_produced: usize,
    pub throughput_mib_s: f64,
    pub output_bytes: u64,
    pub source_bytes: u64,
    pub compression_ratio: f64,
    pub peak_rss_kib: Option<u64>,
    pub parser_ms: f64,
    pub postings_ms: f64,
    pub serialization_ms: f64,
}

#[derive(Clone, Debug, Default)]
pub struct UpdateMetrics {
    pub total_ms: f64,
    pub files_added: usize,
    pub files_changed: usize,
    pub files_deleted: usize,
    pub files_renamed: usize,
    pub chunks_added: usize,
    pub chunks_changed: usize,
    pub chunks_reused: usize,
    pub chunks_deleted: usize,
    pub bytes_read: u64,
    pub bytes_written: u64,
    pub delta_bytes: u64,
    pub reuse_percent: f64,
    pub compaction_recommended: bool,
}

#[derive(Clone, Debug, Default)]
pub struct State {
    pub generation: u64,
    pub config_hash: String,
    pub git_head: String,
    pub source_hint: String,
    pub updated_unix_ms: u128,
    pub last_build: Option<BuildMetrics>,
    pub last_update: Option<UpdateMetrics>,
}
