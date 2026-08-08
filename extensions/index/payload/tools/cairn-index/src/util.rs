use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppError(String);

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for AppError {}

impl From<String> for AppError {
    fn from(message: String) -> Self {
        Self(message)
    }
}

impl From<&str> for AppError {
    fn from(message: &str) -> Self {
        Self(message.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;

pub fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

pub fn hash_bytes(bytes: &[u8]) -> String {
    let mut a = 0xcbf29ce484222325u64;
    let mut b = 0x84222325cbf29ce4u64;
    for &byte in bytes {
        a ^= byte as u64;
        a = a.wrapping_mul(0x100000001b3);
        b ^= (byte as u64).wrapping_add(a.rotate_left(17));
        b = b.wrapping_mul(0x100000001b3).rotate_left(5);
    }
    format!("{a:016x}{b:016x}")
}

pub fn hash_str(value: &str) -> String {
    hash_bytes(value.as_bytes())
}

pub fn checksum64(bytes: &[u8]) -> u64 {
    let mut value = 0xcbf29ce484222325u64;
    for &byte in bytes {
        value ^= byte as u64;
        value = value.wrapping_mul(0x100000001b3);
    }
    value
}

pub fn json_escape(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 8);
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character.is_control() => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output
}

pub fn valid_relative_path(value: &str) -> bool {
    let path = Path::new(value);
    !path.is_absolute()
        && !value.is_empty()
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

pub fn contained_path(root: &Path, relative: &str) -> AppResult<PathBuf> {
    if !valid_relative_path(relative) {
        return Err(format!("path is not a contained repository-relative path: {relative}").into());
    }
    let joined = root.join(relative);
    let canonical_root =
        fs::canonicalize(root).map_err(|error| format!("resolve repository root: {error}"))?;
    let mut existing = joined.as_path();
    while !existing.exists() {
        existing = existing
            .parent()
            .ok_or_else(|| format!("path has no existing repository ancestor: {relative}"))?;
    }
    let canonical = fs::canonicalize(existing)
        .map_err(|error| format!("resolve {}: {error}", existing.display()))?;
    if !canonical.starts_with(&canonical_root) {
        return Err(format!("path resolves outside repository: {relative}").into());
    }
    Ok(joined)
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> AppResult<()> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("no parent for {}", path.display()))?;
    fs::create_dir_all(parent).map_err(|error| format!("create {}: {error}", parent.display()))?;
    let temporary = parent.join(format!(
        ".{}.{}.tmp",
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("index"),
        std::process::id()
    ));
    {
        let mut file = File::create(&temporary)
            .map_err(|error| format!("create {}: {error}", temporary.display()))?;
        file.write_all(bytes)
            .map_err(|error| format!("write {}: {error}", temporary.display()))?;
        file.sync_all()
            .map_err(|error| format!("sync {}: {error}", temporary.display()))?;
    }
    Ok(fs::rename(&temporary, path)
        .map_err(|error| format!("publish {}: {error}", path.display()))?)
}

pub fn read_bytes(path: &Path) -> AppResult<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|error| format!("open {}: {error}", path.display()))?
        .read_to_end(&mut bytes)
        .map_err(|error| format!("read {}: {error}", path.display()))?;
    Ok(bytes)
}

pub struct WriteLock {
    path: PathBuf,
}

impl WriteLock {
    pub fn acquire(path: PathBuf) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("create {}: {error}", parent.display()))?;
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|error| format!("writer lock {} is unavailable: {error}", path.display()))?;
        writeln!(file, "pid={} started_ms={}", std::process::id(), now_ms())
            .map_err(|error| format!("write lock {}: {error}", path.display()))?;
        Ok(Self { path })
    }
}

impl Drop for WriteLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

pub fn put_varint(mut value: u64, output: &mut Vec<u8>) {
    while value >= 0x80 {
        output.push((value as u8) | 0x80);
        value >>= 7;
    }
    output.push(value as u8);
}

pub fn get_varint(input: &[u8], cursor: &mut usize) -> AppResult<u64> {
    let mut value = 0u64;
    let mut shift = 0u32;
    loop {
        let byte = *input
            .get(*cursor)
            .ok_or_else(|| "truncated varint".to_string())?;
        *cursor += 1;
        value |= ((byte & 0x7f) as u64) << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
        shift += 7;
        if shift >= 64 {
            return Err("varint overflow".into());
        }
    }
}

pub fn put_string(value: &str, output: &mut Vec<u8>) {
    put_varint(value.len() as u64, output);
    output.extend_from_slice(value.as_bytes());
}

pub fn get_string(input: &[u8], cursor: &mut usize) -> AppResult<String> {
    let length = get_varint(input, cursor)? as usize;
    let end = cursor
        .checked_add(length)
        .ok_or_else(|| "string length overflow".to_string())?;
    let bytes = input
        .get(*cursor..end)
        .ok_or_else(|| "truncated string".to_string())?;
    *cursor = end;
    Ok(String::from_utf8(bytes.to_vec())
        .map_err(|error| format!("invalid UTF-8 in index: {error}"))?)
}

pub fn percentile(values: &mut [f64], fraction: f64) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    let index = ((values.len() - 1) as f64 * fraction).ceil() as usize;
    values.get(index).copied()
}

pub fn peak_rss_kib() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    status.lines().find_map(|line| {
        let rest = line.strip_prefix("VmHWM:")?;
        rest.split_whitespace().next()?.parse().ok()
    })
}
