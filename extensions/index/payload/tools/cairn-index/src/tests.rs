use crate::config::Config;
use crate::eval;
use crate::ingest::{build_postings, parse_source, tokenize, SourceFile};
use crate::model::{Field, Kind, SearchOptions, State, Tier, SCHEMA_VERSION};
use crate::store;
use crate::telemetry;
use crate::util::{
    contained_path, get_varint, hash_bytes, now_ms, put_varint, valid_relative_path,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static FIXTURE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let sequence = FIXTURE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "cairn-index-test-{}-{}-{sequence}",
            std::process::id(),
            now_ms()
        ));
        fs::create_dir(&root).unwrap();
        Self { root }
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn knowledge(description: &str, heading: &str, body: &str, situational: bool) -> String {
    format!("---\ndescription: {description}\ntype: guide\nsource_of_truth: here\n{}---\n\n# {heading}\n\n{body}\n", if situational { "load_when: when testing retrieval\n" } else { "" })
}

#[test]
fn tokenizer_is_unicode_aware_and_case_normalized() {
    assert_eq!(
        tokenize("Cairn ΔΟΚΙΜΉ Привет_Мир"),
        vec!["cairn", "δοκιμή", "привет_мир", "привет", "мир"]
    );
    assert_eq!(
        tokenize("RefundRetryPolicy refund_retry_policy"),
        vec![
            "refundretrypolicy",
            "refund",
            "retry",
            "policy",
            "refund_retry_policy",
            "refund",
            "retry",
            "policy"
        ]
    );
}

#[test]
fn parallel_fixtures_receive_distinct_directories() {
    let handles: Vec<_> = (0..64)
        .map(|_| std::thread::spawn(|| Fixture::new().root.clone()))
        .collect();
    let paths: std::collections::BTreeSet<_> = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();
    assert_eq!(paths.len(), 64);
}

#[test]
fn content_hash_is_stable_and_content_sensitive() {
    assert_eq!(hash_bytes(b"same"), hash_bytes(b"same"));
    assert_ne!(hash_bytes(b"same"), hash_bytes(b"different"));
}

#[test]
fn config_hash_changes_with_behavior() {
    let first = Config::default();
    let mut second = first.clone();
    second.default_limit += 1;
    assert_ne!(first.hash(), second.hash());
}

#[test]
fn config_template_indexes_conventional_project_code_roots() {
    let template = Config::template();
    assert!(template.contains("include = [\"src/**\", \"tests/**\"]"));
    assert!(!template.contains("format_version"));
}

#[test]
fn config_accepts_multiline_arrays_and_hashes_inside_strings() {
    let fixture = Fixture::new();
    fixture.write(
        ".cairn/index.toml",
        r#"[index]
storage = ".cairn/index#local"

[code]
include = [
  "src/**",
  "tests/**",
]
"#,
    );
    let config = Config::load(&fixture.root).unwrap();
    assert_eq!(config.storage, ".cairn/index#local");
    assert_eq!(config.code_include, ["src/**", "tests/**"]);
}

#[test]
fn config_rejects_unknown_duplicate_and_malformed_entries() {
    for text in [
        "[index]\nunknown = true\n",
        "[search]\ndefault_limit = 8\ndefault_limit = 9\n",
        "[code]\ninclude = [\"src/**\"\n",
    ] {
        let fixture = Fixture::new();
        fixture.write(".cairn/index.toml", text);
        assert!(Config::load(&fixture.root).is_err());
    }
}

#[test]
fn legacy_config_format_version_does_not_block_a_rebuild() {
    let fixture = Fixture::new();
    fixture.write(
        ".cairn/index.toml",
        "[index]\nstorage = \".cairn/index\"\nformat_version = 1\n",
    );
    assert_eq!(Config::load(&fixture.root).unwrap().storage, ".cairn/index");
}

#[test]
fn git_source_hint_changes_across_clean_commits() {
    let fixture = Fixture::new();
    if !Command::new("git")
        .args(["init", "-q"])
        .current_dir(&fixture.root)
        .status()
        .is_ok_and(|status| status.success())
    {
        return;
    }
    fixture.write("src/lib.rs", "fn first() {}\n");
    assert!(Command::new("git")
        .args(["add", "src/lib.rs"])
        .current_dir(&fixture.root)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args([
            "-c",
            "user.name=Cairn Test",
            "-c",
            "user.email=cairn@example.invalid",
            "commit",
            "-qm",
            "first"
        ])
        .current_dir(&fixture.root)
        .status()
        .unwrap()
        .success());
    let first = store::source_hint(&fixture.root, &Config::default());
    fixture.write("src/lib.rs", "fn second() {}\n");
    assert!(Command::new("git")
        .args(["add", "src/lib.rs"])
        .current_dir(&fixture.root)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args([
            "-c",
            "user.name=Cairn Test",
            "-c",
            "user.email=cairn@example.invalid",
            "commit",
            "-qm",
            "second"
        ])
        .current_dir(&fixture.root)
        .status()
        .unwrap()
        .success());
    let second = store::source_hint(&fixture.root, &Config::default());
    assert_ne!(first, second);
}

#[test]
fn git_source_hint_changes_when_dirty_content_changes_without_a_status_transition() {
    let fixture = Fixture::new();
    if !Command::new("git")
        .args(["init", "-q"])
        .current_dir(&fixture.root)
        .status()
        .is_ok_and(|status| status.success())
    {
        return;
    }
    fixture.write("src/lib.rs", "fn clean() {}\n");
    assert!(Command::new("git")
        .args(["add", "src/lib.rs"])
        .current_dir(&fixture.root)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args([
            "-c",
            "user.name=Cairn Test",
            "-c",
            "user.email=cairn@example.invalid",
            "commit",
            "-qm",
            "clean"
        ])
        .current_dir(&fixture.root)
        .status()
        .unwrap()
        .success());
    fixture.write("src/lib.rs", "fn amber() {}\n");
    let amber = store::source_hint(&fixture.root, &Config::default());
    fixture.write("src/lib.rs", "fn topaz() {}\n");
    let topaz = store::source_hint(&fixture.root, &Config::default());
    assert_ne!(amber, topaz);

    assert!(Command::new("git")
        .args(["add", "src/lib.rs"])
        .current_dir(&fixture.root)
        .status()
        .unwrap()
        .success());
    let staged_topaz = store::source_hint(&fixture.root, &Config::default());
    fixture.write("src/lib.rs", "fn amber() {}\n");
    assert!(Command::new("git")
        .args(["add", "src/lib.rs"])
        .current_dir(&fixture.root)
        .status()
        .unwrap()
        .success());
    let staged_amber = store::source_hint(&fixture.root, &Config::default());
    assert_ne!(staged_topaz, staged_amber);

    fixture.write("src/new.rs", "fn amber() {}\n");
    let untracked_amber = store::source_hint(&fixture.root, &Config::default());
    fixture.write("src/new.rs", "fn topaz() {}\n");
    let untracked_topaz = store::source_hint(&fixture.root, &Config::default());
    assert_ne!(untracked_amber, untracked_topaz);
}

#[test]
fn varint_round_trip_property() {
    let mut seed = 0x1234_5678_9abc_def0u64;
    for _ in 0..20_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut encoded = Vec::new();
        put_varint(seed, &mut encoded);
        let mut cursor = 0;
        assert_eq!(get_varint(&encoded, &mut cursor).unwrap(), seed);
        assert_eq!(cursor, encoded.len());
    }
}

#[test]
fn malformed_varint_is_rejected() {
    let mut cursor = 0;
    assert!(get_varint(&[0x80; 11], &mut cursor).is_err());
}

#[test]
fn paths_reject_traversal_and_absolute_forms() {
    assert!(valid_relative_path("src/lib.rs"));
    assert!(!valid_relative_path("../secret"));
    assert!(!valid_relative_path("/etc/passwd"));
    assert!(!valid_relative_path("src/../secret"));
}

#[cfg(unix)]
#[test]
fn contained_paths_reject_existing_symlink_ancestors_outside_the_repository() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new();
    let outside = Fixture::new();
    fixture.write(".cairn/keep", "fixture");
    symlink(&outside.root, fixture.root.join(".cairn/external")).unwrap();
    assert!(contained_path(&fixture.root, ".cairn/external/index").is_err());
}

#[test]
fn evaluation_schema_rejects_invalid_tiers_and_reports_category_gaps() {
    let invalid = Fixture::new();
    invalid.write(
        ".cairn/eval/queries.yaml",
        "schema_version: 1\nqueries:\n  - id: invalid\n    query: test\n    scope: knowledge\n    tiers: [unknown]\n    expected:\n      - path: ai-context/general/rules.md\n",
    );
    assert!(eval::load_corpus(&invalid.root.join(".cairn/eval/queries.yaml")).is_err());

    let fixture = Fixture::new();
    fixture.write(
        "ai-context/general/rules.md",
        &knowledge("Routing rules", "Routing", "Use amber routing.", false),
    );
    fixture.write(
        ".cairn/eval/queries.yaml",
        "schema_version: 1\nqueries:\n  - id: routing\n    query: amber routing\n    scope: knowledge\n    tiers: [general]\n    expected:\n      - path: ai-context/general/rules.md\n    k: 5\n    tags: [natural-language]\n",
    );
    store::full_build(&fixture.root, &Config::default()).unwrap();
    let report = eval::eval_run(&fixture.root, &Config::default()).unwrap();
    assert!(report
        .missing_categories
        .contains(&"exact-identifier".to_string()));
    assert!(eval::report_json(&report).contains("\"corpus_gaps\""));
}

#[test]
fn markdown_chunk_has_stable_id_and_valid_lines() {
    let text = knowledge("Routing rules", "Routing", "Load the right context.", false);
    let file = SourceFile {
        path: "ai-context/general/routing.md".into(),
        content_hash: hash_bytes(text.as_bytes()),
        size: text.len() as u64,
        modified_hint: 0,
        bytes: text.into_bytes(),
    };
    let first = parse_source(&file).unwrap();
    let second = parse_source(&file).unwrap();
    assert_eq!(first[0].id, second[0].id);
    assert!(first
        .iter()
        .all(|chunk| chunk.start_line > 0 && chunk.end_line >= chunk.start_line));
    assert!(first.iter().all(|chunk| chunk.tier == Tier::General));
}

#[test]
fn posting_serialization_round_trip_preserves_delta_lists() {
    let fixture = Fixture::new();
    let source = SourceFile {
        path: "src/lib.rs".into(),
        content_hash: hash_bytes(b"fn alpha() {}\nfn beta() {}"),
        size: 30,
        modified_hint: 0,
        bytes: b"fn alpha() {}\nfn beta() {}".to_vec(),
    };
    let chunks = parse_source(&source).unwrap();
    let snapshot = crate::model::Snapshot {
        generation: 7,
        postings: build_postings(&chunks),
        chunks,
        ..Default::default()
    };
    let path = fixture.root.join("roundtrip.cidx");
    store::write_snapshot(&path, &snapshot).unwrap();
    let encoded = fs::read(&path).unwrap();
    assert!(!encoded
        .windows(b"fn alpha() {}".len())
        .any(|window| window == b"fn alpha() {}"));
    let decoded = store::read_snapshot(&path).unwrap();
    assert_eq!(decoded.generation, 7);
    assert!(decoded.chunks.iter().all(|chunk| chunk.text.is_empty()));
    assert!(decoded.postings.contains_key("alpha"));
    assert!(decoded.postings.contains_key("=alpha"));
}

#[test]
fn exact_identifier_postings_distinguish_declarations_from_references() {
    let definition = SourceFile {
        path: "src/source.rs".into(),
        content_hash: hash_bytes(b"pub fn source_hint() {}"),
        size: 23,
        modified_hint: 0,
        bytes: b"pub fn source_hint() {}".to_vec(),
    };
    let references = SourceFile {
        path: "tests/source.rs".into(),
        content_hash: hash_bytes(b"fn git_source_hint_changes() { source_hint(); source_hint(); }"),
        size: 63,
        modified_hint: 0,
        bytes: b"fn git_source_hint_changes() { source_hint(); source_hint(); }".to_vec(),
    };
    let mut chunks = parse_source(&definition).unwrap();
    chunks.extend(parse_source(&references).unwrap());
    let postings = build_postings(&chunks);

    let exact = postings.get("=source_hint").unwrap();
    assert_eq!(exact.len(), 1);
    assert_eq!(chunks[exact[0].doc as usize].path, "src/source.rs");
    assert!(exact[0].field_tfs[Field::Identifier.ordinal()] > 0);
    let definition = postings.get("~source_hint").unwrap();
    assert_eq!(definition.len(), 1);
    assert_eq!(chunks[definition[0].doc as usize].path, "src/source.rs");
    assert_eq!(postings.get("source_hint").unwrap().len(), 2);
}

#[test]
fn identifier_queries_rank_the_declaration_above_references() {
    let fixture = Fixture::new();
    fixture.write(
        "src/source.rs",
        "/// Calculates the source hint for repository changes.\npub fn source_hint() {}\n",
    );
    fixture.write(
        "tests/source.rs",
        "fn check() { source_hint(); source_hint(); source_hint(); source_hint(); }\n",
    );
    let config = Config::default();
    store::full_build(&fixture.root, &config).unwrap();
    let options = SearchOptions {
        limit: 5,
        scope: Some("code".into()),
        ..SearchOptions::default()
    };

    for query in [
        "source_hint",
        "Where does the index calculate the source hint for repository changes?",
    ] {
        let response = store::search(&fixture.root, &config, query, &options).unwrap();
        assert_eq!(response.results[0].chunk.path, "src/source.rs", "{query}");
    }
}

#[test]
fn empty_snapshot_encoding_is_byte_stable() {
    let fixture = Fixture::new();
    let path = fixture.root.join("empty.cidx");
    store::write_snapshot(&path, &store::empty_snapshot(7)).unwrap();
    assert_eq!(
        fs::read(path).unwrap(),
        vec![
            0x43, 0x41, 0x49, 0x52, 0x4e, 0x49, 0x44, 0x58, 0x02, 0x00, 0x00, 0x00, 0x06, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x92, 0x1e, 0xc8, 0x5f, 0x61, 0xd0, 0x21, 0x42,
            0x07, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]
    );
}

#[test]
fn state_json_shape_and_escaping_are_stable() {
    let fixture = Fixture::new();
    let path = fixture.root.join("state.json");
    let state = State {
        generation: 3,
        config_hash: "cfg\"\\\n".to_string(),
        git_head: "head".to_string(),
        source_hint: "hint".to_string(),
        updated_unix_ms: 42,
        last_build: None,
        last_update: None,
    };
    store::write_state(&path, &state).unwrap();
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        concat!(
            "{\n",
            "  \"schema_version\": 1,\n",
            "  \"format_version\": 2,\n",
            "  \"parser_version\": \"markdown-blocks-v1\",\n",
            "  \"chunker_version\": \"section-code-v1\",\n",
            "  \"term_indexer_version\": \"identifier-definitions-v2\",\n",
            "  \"generation\": 3,\n",
            "  \"config_hash\": \"cfg\\\"\\\\\\n\",\n",
            "  \"git_head\": \"head\",\n",
            "  \"source_hint\": \"hint\",\n",
            "  \"updated_unix_ms\": 42,\n",
            "  \"last_build\": null,\n",
            "  \"last_update\": null\n",
            "}\n",
        )
    );
    let loaded = store::load_state(&path).unwrap();
    assert_eq!(loaded.generation, state.generation);
    assert_eq!(loaded.config_hash, state.config_hash);
    assert_eq!(loaded.git_head, state.git_head);
    assert_eq!(loaded.source_hint, state.source_hint);
    assert_eq!(loaded.updated_unix_ms, state.updated_unix_ms);
}

#[test]
fn tombstones_remove_base_chunks() {
    let source = SourceFile {
        path: "src/lib.rs".into(),
        content_hash: hash_bytes(b"fn alpha() {}"),
        size: 13,
        modified_hint: 0,
        bytes: b"fn alpha() {}".to_vec(),
    };
    let chunks = parse_source(&source).unwrap();
    let mut base = crate::model::Snapshot {
        chunks: chunks.clone(),
        postings: build_postings(&chunks),
        ..Default::default()
    };
    base.files.insert(
        "src/lib.rs".into(),
        crate::model::FileState {
            path: "src/lib.rs".into(),
            content_hash: source.content_hash,
            size: source.size,
            modified_hint: 0,
            chunk_ids: vec![chunks[0].id.clone()],
        },
    );
    let mut delta = crate::model::Snapshot::default();
    delta.tombstones.insert(chunks[0].id.clone());
    delta.deleted_files.insert("src/lib.rs".into());
    assert!(store::effective_snapshot_fast(&base, &delta)
        .chunks
        .is_empty());
}

fn populate(fixture: &Fixture) {
    fixture.write(
        "ai-context/operational/task-brief.md",
        "# Task Brief\n\nImplement provisional quartz routing.\n",
    );
    fixture.write(
        "ai-context/general/rules.md",
        &knowledge(
            "Quartz project authority",
            "Rules",
            "Quartz routing is the broad authority.",
            false,
        ),
    );
    fixture.write(
        "ai-context/situational/routing.md",
        &knowledge(
            "Quartz routing details",
            "Situational Routing",
            "Use quartz routing for a matching slice.",
            true,
        ),
    );
    fixture.write(
        "ai-context/archive/old.md",
        "# Old Task\n\nQuartz was rejected in history.\n",
    );
    fixture.write(
        "ai-context/methodology/tiers.md",
        "# Tier Methodology\n\nSituational loads when relevant.\n",
    );
    fixture.write("src/lib.rs", "pub fn quartz_router() -> bool { true }\n");
    fixture.write(".gitignore", ".cairn/index/\n");
}

#[test]
fn prepared_search_matches_standalone_results_and_distinguishes_scopes() {
    let fixture = Fixture::new();
    populate(&fixture);
    let config = Config::default();
    store::full_build(&fixture.root, &config).unwrap();
    let knowledge_options = SearchOptions {
        limit: 10,
        scope: Some("knowledge".into()),
        ..Default::default()
    };
    let code_options = SearchOptions {
        limit: 10,
        scope: Some("code".into()),
        ..Default::default()
    };
    let standalone = store::search(&fixture.root, &config, "quartz", &knowledge_options).unwrap();
    let prepared = store::PreparedSearch::open(&fixture.root, &config).unwrap();
    let knowledge = prepared.search(&config, "quartz", &knowledge_options);
    let code = prepared.search(&config, "quartz", &code_options);
    assert_eq!(
        standalone
            .results
            .iter()
            .map(|result| &result.chunk.id)
            .collect::<Vec<_>>(),
        knowledge
            .results
            .iter()
            .map(|result| &result.chunk.id)
            .collect::<Vec<_>>()
    );
    assert!(knowledge
        .results
        .iter()
        .all(|result| result.chunk.kind != Kind::Code));
    assert!(code
        .results
        .iter()
        .all(|result| result.chunk.kind == Kind::Code));
    assert_ne!(knowledge.query_id, code.query_id);
}

#[test]
fn repeated_updates_preserve_postings_from_the_cumulative_delta() {
    let fixture = Fixture::new();
    populate(&fixture);
    let config = Config::default();
    store::full_build(&fixture.root, &config).unwrap();
    fixture.write(
        "src/lib.rs",
        "pub fn first_delta_marker() -> bool { true }\n",
    );
    store::incremental_update(&fixture.root, &config, &[]).unwrap();
    fixture.write(
        "ai-context/general/rules.md",
        &knowledge("Second delta", "Rules", "second delta marker", false),
    );
    store::incremental_update(&fixture.root, &config, &[]).unwrap();
    let options = SearchOptions {
        limit: 10,
        scope: Some("code".into()),
        ..Default::default()
    };
    let response = store::search(&fixture.root, &config, "first_delta_marker", &options).unwrap();
    assert!(response
        .results
        .iter()
        .any(|result| result.chunk.path == "src/lib.rs"));
}

#[test]
fn integration_build_search_get_update_delete_rename_compact_and_stale() {
    let fixture = Fixture::new();
    populate(&fixture);
    let config = Config::default();
    let build = store::full_build(&fixture.root, &config).unwrap();
    assert!(build.files_indexed >= 6);
    let search_options = SearchOptions {
        limit: 20,
        ..Default::default()
    };
    let first = store::search(&fixture.root, &config, "quartz", &search_options).unwrap();
    assert!(!first.results.is_empty());
    assert!(first
        .results
        .iter()
        .all(|result| result.chunk.tier != Tier::Archive));
    let operational = first
        .results
        .iter()
        .find(|result| result.chunk.tier == Tier::Operational)
        .unwrap();
    assert!(operational.chunk.provisional);
    let code_first = store::search(
        &fixture.root,
        &config,
        "quartz_router",
        &SearchOptions {
            limit: 10,
            scope: Some("code".into()),
            ..Default::default()
        },
    )
    .unwrap();
    let result = code_first
        .results
        .iter()
        .find(|result| result.chunk.path == "src/lib.rs")
        .unwrap();
    let (_, source) = store::get_chunk(&fixture.root, &config, &result.chunk.id).unwrap();
    assert!(source.contains("quartz_router"));

    fixture.write(
        "ai-context/situational/routing.md",
        &knowledge(
            "Quartz routing details",
            "Situational Routing",
            "Use quartz routing and the changed topaz rule.",
            true,
        ),
    );
    let changed = store::incremental_update(&fixture.root, &config, &[]).unwrap();
    assert_eq!(changed.files_changed, 1);
    assert!(store::search(
        &fixture.root,
        &config,
        "topaz",
        &SearchOptions {
            limit: 10,
            methodology: true,
            ..Default::default()
        }
    )
    .unwrap()
    .results
    .iter()
    .any(|result| result.chunk.path == "ai-context/situational/routing.md"));

    fs::remove_file(fixture.root.join("ai-context/general/rules.md")).unwrap();
    let deleted = store::incremental_update(&fixture.root, &config, &[]).unwrap();
    assert_eq!(deleted.files_deleted, 1);
    assert!(
        !store::search(&fixture.root, &config, "authority", &search_options)
            .unwrap()
            .results
            .iter()
            .any(|result| result.chunk.path == "ai-context/general/rules.md")
    );

    fs::rename(
        fixture.root.join("src/lib.rs"),
        fixture.root.join("src/router.rs"),
    )
    .unwrap();
    let renamed = store::incremental_update(&fixture.root, &config, &[]).unwrap();
    assert_eq!(renamed.files_renamed, 1);
    assert!(renamed.chunks_reused >= 1);
    let before = store::search(
        &fixture.root,
        &config,
        "quartz_router",
        &SearchOptions {
            limit: 10,
            scope: Some("code".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(before.results[0].chunk.path, "src/router.rs");
    let ordering: Vec<_> = before
        .results
        .iter()
        .map(|result| result.chunk.id.clone())
        .collect();
    store::compact(&fixture.root, &config).unwrap();
    let after = store::search(
        &fixture.root,
        &config,
        "quartz_router",
        &SearchOptions {
            limit: 10,
            scope: Some("code".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        ordering,
        after
            .results
            .iter()
            .map(|result| result.chunk.id.clone())
            .collect::<Vec<_>>()
    );

    fixture.write(
        "src/router.rs",
        "pub fn quartz_router() -> bool { false }\n",
    );
    let paths = store::IndexPaths::new(&fixture.root, &config).unwrap();
    let state = store::load_state(&paths.state).unwrap();
    assert_ne!(
        state.source_hint,
        store::source_hint(&fixture.root, &config)
    );
    assert!(!store::verify(&fixture.root, &config).fresh);
}

#[test]
fn filters_and_field_and_tier_boosts_are_applied() {
    let fixture = Fixture::new();
    fixture.write(
        "ai-context/general/title.md",
        &knowledge("needle authority", "Needle", "short body", false),
    );
    fixture.write(
        "ai-context/situational/body.md",
        &knowledge("routing details", "Body", "needle needle needle", true),
    );
    fixture.write("src/code.rs", "fn needle_identifier() {}\n");
    let config = Config::default();
    store::full_build(&fixture.root, &config).unwrap();
    let all = store::search(
        &fixture.root,
        &config,
        "needle",
        &SearchOptions {
            limit: 10,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(all.results[0].chunk.path, "ai-context/general/title.md");
    let code = store::search(
        &fixture.root,
        &config,
        "needle_identifier",
        &SearchOptions {
            limit: 10,
            scope: Some("code".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(code
        .results
        .iter()
        .all(|result| result.chunk.kind == Kind::Code));
    let tiers = store::search(
        &fixture.root,
        &config,
        "needle",
        &SearchOptions {
            limit: 10,
            tiers: [Tier::Situational].into_iter().collect(),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(tiers
        .results
        .iter()
        .all(|result| result.chunk.tier == Tier::Situational));
}

#[test]
fn natural_language_identifier_terms_route_to_code_files() {
    let fixture = Fixture::new();
    fixture.write("src/refund.rs", "pub struct RefundRetryPolicy {}\n");
    fixture.write(
        "tests/refund_retry_policy_test.rs",
        "fn refund_retry_policy_is_stable() {}\n",
    );
    let config = Config::default();
    store::full_build(&fixture.root, &config).unwrap();
    let results = store::search(
        &fixture.root,
        &config,
        "refund retry policy",
        &SearchOptions {
            limit: 10,
            scope: Some("code".into()),
            distinct_files: true,
            locations_per_file: 2,
            ..Default::default()
        },
    )
    .unwrap();
    let paths = results
        .results
        .iter()
        .map(|result| result.chunk.path.as_str())
        .collect::<BTreeSet<_>>();
    assert!(paths.contains("src/refund.rs"));
    assert!(paths.contains("tests/refund_retry_policy_test.rs"));
    assert!(results
        .results
        .iter()
        .filter(|result| result.chunk.path == "src/refund.rs")
        .all(|result| result.match_lines == vec![1]));
}

#[test]
fn distinct_file_search_keeps_multiple_precise_locations_without_spending_file_slots() {
    let fixture = Fixture::new();
    let mut lines = vec!["amber_router();".to_string()];
    lines.extend((2..=120).map(|line| format!("let filler_{line} = {line};")));
    lines.push("amber_router();".to_string());
    fixture.write("src/multi.rs", &format!("{}\n", lines.join("\n")));
    fixture.write("src/other.rs", "fn amber_router() {}\n");
    let config = Config::default();
    store::full_build(&fixture.root, &config).unwrap();
    let results = store::search(
        &fixture.root,
        &config,
        "multi amber router",
        &SearchOptions {
            limit: 1,
            scope: Some("code".into()),
            distinct_files: true,
            locations_per_file: 2,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        results
            .results
            .iter()
            .map(|result| result.chunk.path.as_str())
            .collect::<BTreeSet<_>>()
            .len(),
        1
    );
    assert_eq!(results.results[0].chunk.path, "src/multi.rs");
    assert_eq!(results.results.len(), 2);
    let mut match_lines = results
        .results
        .iter()
        .flat_map(|result| result.match_lines.iter().copied())
        .collect::<Vec<_>>();
    match_lines.sort_unstable();
    assert_eq!(match_lines, vec![1, 121]);
}

#[test]
fn corruption_and_stable_id_collision_are_structural_errors() {
    let fixture = Fixture::new();
    populate(&fixture);
    let config = Config::default();
    store::full_build(&fixture.root, &config).unwrap();
    let paths = store::IndexPaths::new(&fixture.root, &config).unwrap();
    let original = fs::read(&paths.base).unwrap();
    let mut corrupted = original.clone();
    let last = corrupted.len() - 1;
    corrupted[last] ^= 0xff;
    fs::write(&paths.base, corrupted).unwrap();
    assert!(!store::verify(&fixture.root, &config).errors.is_empty());
    fs::write(&paths.base, original).unwrap();

    let (mut base, delta) = store::load_pair(&paths).unwrap();
    base.chunks.push(base.chunks[0].clone());
    base.postings = build_postings(&base.chunks);
    store::write_snapshot(&paths.base, &base).unwrap();
    store::write_snapshot(&paths.delta, &delta).unwrap();
    assert!(store::verify(&fixture.root, &config)
        .errors
        .iter()
        .any(|error| error.contains("stable-ID collision")));
}

#[test]
fn event_schema_defaults_to_hash_only_query_storage() {
    let fixture = Fixture::new();
    populate(&fixture);
    let config = Config::default();
    store::full_build(&fixture.root, &config).unwrap();
    let session = telemetry::session_start(&fixture.root, &config, "task-1", "indexed").unwrap();
    let response = store::search(
        &fixture.root,
        &config,
        "private query words",
        &SearchOptions {
            limit: 5,
            ..Default::default()
        },
    )
    .unwrap();
    telemetry::record_search(
        &fixture.root,
        &config,
        telemetry::SearchEvent {
            query: "private query words",
            options: &SearchOptions {
                limit: 5,
                ..Default::default()
            },
            response: &response,
            output_bytes: 123,
            session: Some(&session),
            error: None,
        },
    )
    .unwrap();
    let events = fs::read_to_string(
        store::IndexPaths::new(&fixture.root, &config)
            .unwrap()
            .telemetry
            .join("events.jsonl"),
    )
    .unwrap();
    assert!(events
        .lines()
        .all(|line| line.contains(&format!("\"schema_version\":{SCHEMA_VERSION}"))));
    assert!(!events.contains("private query words"));
    assert!(events.contains("\"query_text\":null"));
    assert!(events.contains("\"output_bytes\":123"));
    assert!(events.contains("\"snippet_bytes\":0"));
}

#[test]
fn state_json_carries_stable_schema_and_parser_versions() {
    let fixture = Fixture::new();
    populate(&fixture);
    let config = Config::default();
    store::full_build(&fixture.root, &config).unwrap();
    let state = fs::read_to_string(
        store::IndexPaths::new(&fixture.root, &config)
            .unwrap()
            .state,
    )
    .unwrap();
    assert!(state.contains("\"schema_version\": 1"));
    assert!(state.contains("\"parser_version\": \"markdown-blocks-v1\""));
    assert!(state.contains("\"term_indexer_version\": \"identifier-definitions-v2\""));
}
