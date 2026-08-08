use crate::util::{contained_path, hash_str, AppResult};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug)]
pub struct Config {
    pub storage: String,
    pub max_file_size: u64,
    pub respect_gitignore: bool,
    pub knowledge_include: Vec<String>,
    pub knowledge_exclude: Vec<String>,
    pub code_include: Vec<String>,
    pub code_exclude: Vec<String>,
    pub default_limit: usize,
    pub archive_by_default: bool,
    pub methodology_by_default: bool,
    pub telemetry_enabled: bool,
    pub store_query_text: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            storage: ".cairn/index".to_string(),
            max_file_size: 2 * 1024 * 1024,
            respect_gitignore: true,
            knowledge_include: vec![
                "ai-context/**/*.md".into(),
                "system/ai-context/**/*.md".into(),
            ],
            knowledge_exclude: Vec::new(),
            code_include: vec!["**".into()],
            code_exclude: vec![
                ".git/**".into(),
                ".cairn/index/**".into(),
                "**/vendor/**".into(),
                "**/node_modules/**".into(),
                "**/target/**".into(),
                "**/dist/**".into(),
                "**/build/**".into(),
                "**/.cache/**".into(),
            ],
            default_limit: 8,
            archive_by_default: false,
            methodology_by_default: false,
            telemetry_enabled: true,
            store_query_text: false,
        }
    }
}

impl Config {
    pub fn load(root: &Path) -> AppResult<Self> {
        let path = root.join(".cairn/index.toml");
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(&path)
            .map_err(|error| format!("read {}: {error}", path.display()))?;
        let mut config = Self::default();
        let mut section = String::new();
        let mut seen = BTreeSet::new();
        for line in logical_lines(&text)? {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].to_string();
                if ![
                    "index",
                    "sources",
                    "knowledge",
                    "code",
                    "search",
                    "telemetry",
                ]
                .contains(&section.as_str())
                {
                    return Err(format!("unknown configuration section: [{section}]").into());
                }
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(format!("invalid configuration line: {line}").into());
            };
            let key = key.trim();
            let value = value.trim();
            let qualified = format!("{section}.{key}");
            if !seen.insert(qualified.clone()) {
                return Err(format!("duplicate configuration key: {qualified}").into());
            }
            match (section.as_str(), key) {
                ("index", "storage") => config.storage = parse_string(value)?,
                ("index", "format_version") => {}
                ("sources", "respect_gitignore") => config.respect_gitignore = parse_bool(value)?,
                ("sources", "max_file_size") => {
                    config.max_file_size = parse_size(&parse_string(value)?)?
                }
                ("knowledge", "include") => config.knowledge_include = parse_array(value)?,
                ("knowledge", "exclude") => config.knowledge_exclude = parse_array(value)?,
                ("code", "include") => config.code_include = parse_array(value)?,
                ("code", "exclude") => config.code_exclude = parse_array(value)?,
                ("search", "default_limit") => {
                    config.default_limit = value
                        .parse()
                        .map_err(|_| "invalid search.default_limit".to_string())?;
                    if config.default_limit == 0 {
                        return Err("search.default_limit must be greater than zero".into());
                    }
                }
                ("search", "archive_by_default") => config.archive_by_default = parse_bool(value)?,
                ("search", "methodology_by_default") => {
                    config.methodology_by_default = parse_bool(value)?
                }
                ("telemetry", "enabled") => config.telemetry_enabled = parse_bool(value)?,
                ("telemetry", "store_query_text") => config.store_query_text = parse_bool(value)?,
                _ => return Err(format!("unknown configuration key: {qualified}").into()),
            }
        }
        Ok(config)
    }

    pub fn hash(&self) -> String {
        hash_str(&format!("{:?}", self))
    }

    pub fn storage_path(&self, root: &Path) -> AppResult<PathBuf> {
        contained_path(root, &self.storage).map_err(|_| {
            "index.storage must be a repository-relative path contained by the repository".into()
        })
    }

    pub fn template() -> String {
        r#"[index]
storage = ".cairn/index"

[sources]
respect_gitignore = true
max_file_size = "2MiB"

[knowledge]
include = ["ai-context/**/*.md"]
exclude = []

[code]
include = ["src/**", "tests/**"]
exclude = ["**/vendor/**", "**/node_modules/**", "**/target/**"]

[search]
default_limit = 8
archive_by_default = false
methodology_by_default = false

[telemetry]
enabled = true
store_query_text = false
"#
        .to_string()
    }
}

fn logical_lines(text: &str) -> AppResult<Vec<String>> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut array_depth = 0i32;
    for raw in text.lines() {
        let mut cleaned = String::new();
        let mut quote = None;
        let mut escaped = false;
        for character in raw.chars() {
            if escaped {
                cleaned.push(character);
                escaped = false;
                continue;
            }
            if quote == Some('"') && character == '\\' {
                cleaned.push(character);
                escaped = true;
                continue;
            }
            if let Some(active) = quote {
                cleaned.push(character);
                if character == active {
                    quote = None;
                }
                continue;
            }
            match character {
                '"' | '\'' => {
                    quote = Some(character);
                    cleaned.push(character);
                }
                '#' => break,
                '[' => {
                    array_depth += 1;
                    cleaned.push(character);
                }
                ']' => {
                    array_depth -= 1;
                    if array_depth < 0 {
                        return Err("configuration contains an unmatched closing bracket".into());
                    }
                    cleaned.push(character);
                }
                _ => cleaned.push(character),
            }
        }
        if quote.is_some() || escaped {
            return Err("configuration contains an unterminated string".into());
        }
        let cleaned = cleaned.trim();
        if !cleaned.is_empty() {
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(cleaned);
        }
        if array_depth == 0 && !current.is_empty() {
            lines.push(std::mem::take(&mut current));
        }
    }
    if array_depth != 0 {
        return Err("configuration contains an unterminated array".into());
    }
    Ok(lines)
}

fn parse_string(value: &str) -> AppResult<String> {
    let value = value.trim();
    if value.len() < 2 {
        return Err(format!("expected a quoted string, found: {value}").into());
    }
    if value.starts_with('\'') && value.ends_with('\'') {
        return Ok(value[1..value.len() - 1].to_string());
    }
    if !value.starts_with('"') || !value.ends_with('"') {
        return Err(format!("expected a quoted string, found: {value}").into());
    }
    let mut output = String::new();
    let mut escaped = false;
    for character in value[1..value.len() - 1].chars() {
        if escaped {
            output.push(match character {
                '"' => '"',
                '\\' => '\\',
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                _ => return Err(format!("unsupported string escape: \\{character}").into()),
            });
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else {
            output.push(character);
        }
    }
    if escaped {
        return Err("configuration string ends with an escape".into());
    }
    Ok(output)
}

fn parse_bool(value: &str) -> AppResult<bool> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("invalid boolean: {value}").into()),
    }
}

fn parse_array(value: &str) -> AppResult<Vec<String>> {
    let value = value.trim();
    if !value.starts_with('[') || !value.ends_with(']') {
        return Err(format!("expected an array of strings, found: {value}").into());
    }
    let body = &value[1..value.len() - 1];
    let mut values = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    let mut escaped = false;
    for character in body.chars() {
        if escaped {
            current.push(character);
            escaped = false;
            continue;
        }
        if quote == Some('"') && character == '\\' {
            current.push(character);
            escaped = true;
            continue;
        }
        if let Some(active) = quote {
            current.push(character);
            if character == active {
                quote = None;
            }
            continue;
        }
        match character {
            '"' | '\'' => {
                quote = Some(character);
                current.push(character);
            }
            ',' => {
                if !current.trim().is_empty() {
                    values.push(parse_string(current.trim())?);
                }
                current.clear();
            }
            _ => current.push(character),
        }
    }
    if quote.is_some() || escaped {
        return Err("configuration array contains an unterminated string".into());
    }
    if !current.trim().is_empty() {
        values.push(parse_string(current.trim())?);
    }
    Ok(values)
}

fn parse_size(value: &str) -> AppResult<u64> {
    let lower = value.to_ascii_lowercase();
    let (number, multiplier) = if let Some(number) = lower.strip_suffix("mib") {
        (number, 1024 * 1024)
    } else if let Some(number) = lower.strip_suffix("kib") {
        (number, 1024)
    } else if let Some(number) = lower.strip_suffix('b') {
        (number, 1)
    } else {
        (lower.as_str(), 1)
    };
    let number = number
        .trim()
        .parse::<u64>()
        .map_err(|_| format!("invalid size: {value}"))?;
    number
        .checked_mul(multiplier)
        .ok_or_else(|| format!("size is too large: {value}").into())
}

pub fn discover_root(explicit: Option<&str>) -> AppResult<PathBuf> {
    if let Some(root) = explicit {
        return Ok(fs::canonicalize(root).map_err(|error| format!("resolve root {root}: {error}"))?);
    }
    let current = std::env::current_dir().map_err(|error| format!("current directory: {error}"))?;
    if let Ok(output) = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(&current)
        .output()
    {
        if output.status.success() {
            let root = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Ok(fs::canonicalize(&root)
                .map_err(|error| format!("resolve git root {root}: {error}"))?);
        }
    }
    let mut cursor = current.as_path();
    loop {
        if cursor.join("ai-context").is_dir() || cursor.join(".cairn").is_dir() {
            return Ok(cursor.to_path_buf());
        }
        let Some(parent) = cursor.parent() else { break };
        cursor = parent;
    }
    Ok(current)
}

pub fn glob_match(pattern: &str, path: &str) -> bool {
    let pattern = pattern.trim_start_matches("./");
    if pattern == "**" || pattern == "*" {
        return true;
    }
    glob_bytes(pattern.as_bytes(), path.as_bytes())
}

fn glob_bytes(pattern: &[u8], value: &[u8]) -> bool {
    if pattern.is_empty() {
        return value.is_empty();
    }
    if pattern.starts_with(b"**/") {
        if glob_bytes(&pattern[3..], value) {
            return true;
        }
        for index in 0..value.len() {
            if value[index] == b'/' && glob_bytes(pattern, &value[index + 1..]) {
                return true;
            }
        }
        return false;
    }
    if pattern.starts_with(b"**") {
        return (0..=value.len()).any(|index| glob_bytes(&pattern[2..], &value[index..]));
    }
    if pattern[0] == b'*' {
        for index in 0..=value.len() {
            if index > 0 && value[index - 1] == b'/' {
                break;
            }
            if glob_bytes(&pattern[1..], &value[index..]) {
                return true;
            }
        }
        return false;
    }
    if pattern[0] == b'?' {
        return !value.is_empty() && value[0] != b'/' && glob_bytes(&pattern[1..], &value[1..]);
    }
    !value.is_empty() && pattern[0] == value[0] && glob_bytes(&pattern[1..], &value[1..])
}
