use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn fixture() -> PathBuf {
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root =
        std::env::temp_dir().join(format!("cairn-index-cli-{}-{suffix}", std::process::id()));
    fs::create_dir_all(root.join("ai-context/general")).unwrap();
    fs::create_dir_all(root.join("ai-context/operational")).unwrap();
    fs::create_dir_all(root.join("ai-context/situational")).unwrap();
    fs::create_dir_all(root.join("ai-context/archive")).unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("tests")).unwrap();
    fs::write(root.join("ai-context/general/routing.md"), "---\ndescription: Amber routing\ntype: guide\nsource_of_truth: here\n---\n\n# Routing\n\nUse amber routing.\n").unwrap();
    fs::write(
        root.join("ai-context/operational/task-brief.md"),
        "# Task Brief\n\nImprove the amber router.\n",
    )
    .unwrap();
    fs::write(root.join("ai-context/situational/amber.md"), "---\ndescription: Amber router details\nload_when: editing the amber router\ntype: rule\nsource_of_truth: here\n---\n\n# Amber Details\n\nPreserve amber routing behavior.\n").unwrap();
    fs::write(
        root.join("ai-context/archive/old.md"),
        "# Old\n\nAmber was rejected in an old task.\n",
    )
    .unwrap();
    fs::write(root.join("src/lib.rs"), "pub fn amber_router() {}\n").unwrap();
    fs::write(
        root.join("tests/amber_test.rs"),
        "fn amber_router_is_stable() {}\n",
    )
    .unwrap();
    root
}

fn git_fixture() -> Option<PathBuf> {
    let root = fixture();
    let initialized = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&root)
        .status()
        .is_ok_and(|status| status.success());
    let added = initialized
        && Command::new("git")
            .args(["add", "."])
            .current_dir(&root)
            .status()
            .is_ok_and(|status| status.success());
    let committed = added
        && Command::new("git")
            .args([
                "-c",
                "user.name=Cairn Test",
                "-c",
                "user.email=cairn@example.invalid",
                "commit",
                "-qm",
                "fixture",
            ])
            .current_dir(&root)
            .status()
            .is_ok_and(|status| status.success());
    if committed {
        Some(root)
    } else {
        let _ = fs::remove_dir_all(root);
        None
    }
}

#[test]
fn agent_intents_build_refresh_and_return_bounded_file_routes() {
    let root = fixture();
    let task = run(&root, &["task-context"]);
    assert!(
        task.status.success(),
        "{}",
        String::from_utf8_lossy(&task.stderr)
    );
    let task_text = String::from_utf8(task.stdout).unwrap();
    assert!(task_text.starts_with("CAIRN-ROUTES 1 task-context routing-hints\n"));
    assert!(task_text.contains("state=fresh refresh=built"));
    assert!(task_text.contains("limit=8 locations=2"));
    assert!(task_text.contains("[situational]"));
    assert!(task_text.contains("ai-context/situational/amber.md\treasons="));
    assert!(task_text.contains("\tmatches="));
    assert!(task_text.contains("[code]"));
    assert!(task_text.contains("[tests]"));
    assert!(!task_text.contains("snippet="));

    let task_json = run(&root, &["task-context", "--json"]);
    assert!(
        task_json.status.success(),
        "{}",
        String::from_utf8_lossy(&task_json.stderr)
    );
    let task_json = String::from_utf8(task_json.stdout).unwrap();
    assert!(task_json.contains("\"command\":\"task-context\""));
    assert!(task_json.contains("\"authority\":\"routing_hints\""));
    assert!(task_json.contains("\"file_limit\":8"));
    assert!(json_usize(&task_json, "file_count") <= 8);
    assert!(task_text.len() < task_json.len());

    fs::write(
        root.join("src/lib.rs"),
        "pub fn amber_router_changed() {}\n",
    )
    .unwrap();
    let edit = run(
        &root,
        &[
            "before-edit",
            "src/lib.rs",
            "--max-files",
            "7",
            "--locations-per-file",
            "2",
        ],
    );
    assert!(
        edit.status.success(),
        "{}",
        String::from_utf8_lossy(&edit.stderr)
    );
    let edit_text = String::from_utf8(edit.stdout).unwrap();
    assert!(edit_text.starts_with("CAIRN-ROUTES 1 before-edit routing-hints\n"));
    assert!(edit_text.contains("state=fresh refresh=updated"));
    assert!(edit_text.contains("targets=src/lib.rs"));
    assert!(edit_text.contains("[code]"));
    assert!(edit_text.contains("target_path"));
    assert!(!edit_text.contains("snippet="));
    assert!(edit_text.contains("amber_router_changed"));

    let invalid = run(&root, &["before-edit", "../outside.rs", "--json"]);
    assert!(!invalid.status.success());
    assert!(String::from_utf8(invalid.stderr)
        .unwrap()
        .contains("contained repository-relative path"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn related_and_update_are_contained_tier_bounded_and_first_use_safe() {
    let root = fixture();
    let related = run(
        &root,
        &[
            "related",
            "--input",
            "ai-context/operational/task-brief.md",
            "--json",
        ],
    );
    assert!(
        related.status.success(),
        "{}",
        String::from_utf8_lossy(&related.stderr)
    );
    let related = String::from_utf8(related.stdout).unwrap();
    assert!(related.contains("\"refresh\":\"built\""));
    assert!(related.contains("\"candidate_tiers\":[\"general\",\"situational\"]"));
    assert!(!related.contains("\"tier\":\"operational\""));
    assert!(!related.contains("ai-context/archive/old.md"));

    let escaped = run(&root, &["related", "--input", "../outside.md"]);
    assert!(!escaped.status.success());
    assert!(String::from_utf8(escaped.stderr)
        .unwrap()
        .contains("contained repository-relative path"));

    fs::remove_dir_all(root.join(".cairn/index")).unwrap();
    let update = run(&root, &["update", "--json"]);
    assert!(update.status.success());
    assert!(String::from_utf8(update.stdout)
        .unwrap()
        .contains("\"refresh\":\"rebuilt\""));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn intent_refreshes_when_dirty_content_changes_without_a_git_status_transition() {
    let Some(root) = git_fixture() else { return };
    let task = run(&root, &["task-context"]);
    assert!(
        task.status.success(),
        "{}",
        String::from_utf8_lossy(&task.stderr)
    );

    fs::write(
        root.join("src/lib.rs"),
        "pub fn amber_router_changed() {}\n",
    )
    .unwrap();
    let changed = run(&root, &["before-edit", "src/lib.rs"]);
    assert!(
        changed.status.success(),
        "{}",
        String::from_utf8_lossy(&changed.stderr)
    );
    let changed = String::from_utf8(changed.stdout).unwrap();
    assert!(changed.contains("state=fresh refresh=updated"));
    assert!(changed.contains("amber_router_changed"));

    fs::write(
        root.join("src/lib.rs"),
        "pub fn amber_router_revised() {}\n",
    )
    .unwrap();
    let revised = run(&root, &["before-edit", "src/lib.rs"]);
    assert!(
        revised.status.success(),
        "{}",
        String::from_utf8_lossy(&revised.stderr)
    );
    let revised = String::from_utf8(revised.stdout).unwrap();
    assert!(revised.contains("state=fresh refresh=updated"));
    assert!(revised.contains("amber_router_revised"));
    fs::remove_dir_all(root).unwrap();
}

fn run(root: &PathBuf, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_cairn-index"))
        .arg("--root")
        .arg(root)
        .args(args)
        .output()
        .unwrap()
}

fn json_usize(text: &str, key: &str) -> usize {
    let marker = format!("\"{key}\":");
    let rest = &text[text.find(&marker).unwrap() + marker.len()..];
    rest.chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .unwrap()
}

#[test]
fn command_identity_and_error_text_are_stable() {
    let root = fixture();

    let version = run(&root, &["version"]);
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap(),
        "cairn-index 0.1.0\n"
    );
    assert!(version.stderr.is_empty());

    let unknown = run(&root, &["unknown-command"]);
    assert!(!unknown.status.success());
    assert!(unknown.stdout.is_empty());
    assert_eq!(
        String::from_utf8(unknown.stderr).unwrap(),
        "cairn-index: unknown command: unknown-command\n"
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn json_cli_build_search_get_update_and_archive_default() {
    let root = fixture();
    let build = run(&root, &["build", "--json"]);
    assert!(build.status.success());
    let build_json = String::from_utf8(build.stdout).unwrap();
    assert!(build_json.contains("\"schema_version\":1"));
    assert!(build_json.contains("\"command\":\"build\""));

    let search = run(
        &root,
        &["search", "amber_router", "--scope", "code", "--json"],
    );
    assert!(search.status.success());
    let search_json = String::from_utf8(search.stdout).unwrap();
    assert!(search_json.contains("\"path\":\"src/lib.rs\""));
    assert!(search_json.contains("\"returned_snippet_bytes\":0"));
    assert!(!search_json.contains("\"snippet\":"));
    let marker = "\"result_id\":\"";
    let start = search_json.find(marker).unwrap() + marker.len();
    let end = search_json[start..].find('"').unwrap() + start;
    let result_id = &search_json[start..end];

    let compact_search = run(&root, &["search", "amber_router", "--scope", "code"]);
    assert!(compact_search.status.success());
    let compact_search = String::from_utf8(compact_search.stdout).unwrap();
    assert!(compact_search.starts_with("CAIRN-SEARCH 1 state=fresh"));
    assert!(compact_search.contains("src/lib.rs:1-1\tcode"));
    assert!(compact_search.contains("\tmatches=1"));
    assert!(!compact_search.contains("snippet="));
    assert!(compact_search.len() < search_json.len());

    let get = run(&root, &["get", result_id, "--json"]);
    assert!(get.status.success());
    assert!(String::from_utf8(get.stdout)
        .unwrap()
        .contains("amber_router"));

    let snippets = run(
        &root,
        &[
            "search",
            "amber_router",
            "--scope",
            "code",
            "--snippets",
            "--json",
        ],
    );
    assert!(snippets.status.success());
    let snippets_json = String::from_utf8(snippets.stdout).unwrap();
    assert!(snippets_json.contains("\"snippet\":"));
    assert!(json_usize(&snippets_json, "returned_snippet_bytes") > 0);

    let metrics = run(&root, &["metrics", "report", "--json"]);
    assert!(metrics.status.success());
    let metrics_json = String::from_utf8(metrics.stdout).unwrap();
    assert!(json_usize(&metrics_json, "output_bytes") > 0);
    assert!(json_usize(&metrics_json, "snippet_bytes") > 0);

    let knowledge = run(
        &root,
        &["search", "amber", "--scope", "knowledge", "--json"],
    );
    assert!(knowledge.status.success());
    let knowledge_json = String::from_utf8(knowledge.stdout).unwrap();
    assert!(knowledge_json.contains("ai-context/general/routing.md"));
    assert!(!knowledge_json.contains("ai-context/archive/old.md"));

    fs::write(
        root.join("src/lib.rs"),
        "pub fn amber_router_changed() {}\n",
    )
    .unwrap();
    let update = run(&root, &["update", "--paths", "src/lib.rs", "--json"]);
    assert!(update.status.success());
    assert!(String::from_utf8(update.stdout)
        .unwrap()
        .contains("\"changed\":1"));

    let verify = run(&root, &["verify", "--json"]);
    assert!(verify.status.success());
    assert!(String::from_utf8(verify.stdout)
        .unwrap()
        .contains("\"ok\":true"));
    fs::remove_dir_all(root).unwrap();
}
