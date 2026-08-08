use crate::model::{Chunk, FileState, Kind, Metadata, Posting, Snapshot, Tier, FORMAT_VERSION};
use crate::util::{
    atomic_write, checksum64, get_string, get_varint, put_string, put_varint, read_bytes, AppResult,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const MAGIC: &[u8; 8] = b"CAIRNIDX";
const HEADER_BYTES: usize = 8 + 4 + 8 + 8;

pub fn write_snapshot(path: &Path, snapshot: &Snapshot) -> AppResult<u64> {
    let payload = encode_snapshot(snapshot);
    let mut bytes = Vec::with_capacity(HEADER_BYTES + payload.len());
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    bytes.extend_from_slice(&checksum64(&payload).to_le_bytes());
    bytes.extend_from_slice(&payload);
    atomic_write(path, &bytes)?;
    Ok(bytes.len() as u64)
}

pub fn read_snapshot(path: &Path) -> AppResult<Snapshot> {
    let bytes = read_bytes(path)?;
    if bytes.len() < HEADER_BYTES || bytes.get(0..8) != Some(MAGIC) {
        return Err(format!("{} has invalid index magic", path.display()).into());
    }
    let invalid_header = || format!("{} has invalid index magic", path.display());
    let version = u32::from_le_bytes(read_array(&bytes, 8).ok_or_else(&invalid_header)?);
    if version != FORMAT_VERSION {
        return Err(format!(
            "{} uses format {version}; expected {FORMAT_VERSION}",
            path.display()
        )
        .into());
    }
    let length = u64::from_le_bytes(read_array(&bytes, 12).ok_or_else(&invalid_header)?) as usize;
    let checksum = u64::from_le_bytes(read_array(&bytes, 20).ok_or_else(&invalid_header)?);
    if length != bytes.len() - HEADER_BYTES {
        return Err(format!("{} has an invalid section length", path.display()).into());
    }
    let payload = &bytes[HEADER_BYTES..];
    if checksum64(payload) != checksum {
        return Err(format!("{} checksum mismatch", path.display()).into());
    }
    decode_snapshot(payload)
}

fn read_array<const LENGTH: usize>(bytes: &[u8], start: usize) -> Option<[u8; LENGTH]> {
    bytes
        .get(start..start.checked_add(LENGTH)?)?
        .try_into()
        .ok()
}

fn encode_snapshot(snapshot: &Snapshot) -> Vec<u8> {
    let mut output = Vec::new();
    put_varint(snapshot.generation, &mut output);
    put_varint(snapshot.chunks.len() as u64, &mut output);
    for chunk in &snapshot.chunks {
        put_string(&chunk.id, &mut output);
        put_string(&chunk.logical_key, &mut output);
        put_string(&chunk.content_hash, &mut output);
        put_string(&chunk.path, &mut output);
        put_string(&chunk.heading, &mut output);
        put_string(&chunk.symbol, &mut output);
        put_varint(chunk.start_line as u64, &mut output);
        put_varint(chunk.end_line as u64, &mut output);
        output.push(tier_code(chunk.tier));
        output.push(kind_code(chunk.kind));
        output.push(chunk.provisional as u8);
        put_string(&chunk.metadata.title, &mut output);
        put_string(&chunk.metadata.description, &mut output);
        put_string(&chunk.metadata.load_when, &mut output);
        put_varint(chunk.metadata.tags.len() as u64, &mut output);
        for tag in &chunk.metadata.tags {
            put_string(tag, &mut output);
        }
        put_string(&chunk.metadata.doc_type, &mut output);
        put_string(&chunk.metadata.source_of_truth, &mut output);
        for length in chunk.field_lengths {
            put_varint(length as u64, &mut output);
        }
    }
    put_varint(snapshot.files.len() as u64, &mut output);
    for file in snapshot.files.values() {
        put_string(&file.path, &mut output);
        put_string(&file.content_hash, &mut output);
        put_varint(file.size, &mut output);
        put_varint(file.modified_hint, &mut output);
        put_varint(file.chunk_ids.len() as u64, &mut output);
        for id in &file.chunk_ids {
            put_string(id, &mut output);
        }
    }
    put_varint(snapshot.tombstones.len() as u64, &mut output);
    for id in &snapshot.tombstones {
        put_string(id, &mut output);
    }
    put_varint(snapshot.deleted_files.len() as u64, &mut output);
    for path in &snapshot.deleted_files {
        put_string(path, &mut output);
    }
    put_varint(snapshot.postings.len() as u64, &mut output);
    for (term, postings) in &snapshot.postings {
        put_string(term, &mut output);
        put_varint(postings.len() as u64, &mut output);
        let mut previous = 0u32;
        for (index, posting) in postings.iter().enumerate() {
            let delta = if index == 0 {
                posting.doc
            } else {
                posting.doc - previous
            };
            put_varint(delta as u64, &mut output);
            previous = posting.doc;
            let mask = posting
                .field_tfs
                .iter()
                .enumerate()
                .fold(
                    0u16,
                    |mask, (field, tf)| if *tf > 0 { mask | (1 << field) } else { mask },
                );
            put_varint(mask as u64, &mut output);
            for (field, tf) in posting.field_tfs.iter().enumerate() {
                if mask & (1 << field) != 0 {
                    put_varint(*tf as u64, &mut output);
                }
            }
        }
    }
    output
}

fn decode_snapshot(input: &[u8]) -> AppResult<Snapshot> {
    let mut cursor = 0usize;
    let generation = get_varint(input, &mut cursor)?;
    let chunk_count = bounded_count(get_varint(input, &mut cursor)?, "chunks")?;
    let mut chunks = Vec::with_capacity(chunk_count);
    for _ in 0..chunk_count {
        let id = get_string(input, &mut cursor)?;
        let logical_key = get_string(input, &mut cursor)?;
        let content_hash = get_string(input, &mut cursor)?;
        let path = get_string(input, &mut cursor)?;
        let heading = get_string(input, &mut cursor)?;
        let symbol = get_string(input, &mut cursor)?;
        let start_line = get_varint(input, &mut cursor)? as u32;
        let end_line = get_varint(input, &mut cursor)? as u32;
        let tier = decode_tier(
            *input
                .get(cursor)
                .ok_or_else(|| "truncated tier".to_string())?,
        )?;
        cursor += 1;
        let kind = decode_kind(
            *input
                .get(cursor)
                .ok_or_else(|| "truncated kind".to_string())?,
        )?;
        cursor += 1;
        let provisional = *input
            .get(cursor)
            .ok_or_else(|| "truncated provisional marker".to_string())?
            != 0;
        cursor += 1;
        let title = get_string(input, &mut cursor)?;
        let description = get_string(input, &mut cursor)?;
        let load_when = get_string(input, &mut cursor)?;
        let tag_count = bounded_count(get_varint(input, &mut cursor)?, "tags")?;
        let mut tags = Vec::with_capacity(tag_count);
        for _ in 0..tag_count {
            tags.push(get_string(input, &mut cursor)?);
        }
        let doc_type = get_string(input, &mut cursor)?;
        let source_of_truth = get_string(input, &mut cursor)?;
        let mut field_lengths = [0u32; 10];
        for length in &mut field_lengths {
            *length = get_varint(input, &mut cursor)? as u32;
        }
        chunks.push(Chunk {
            id,
            logical_key,
            content_hash,
            path,
            heading,
            symbol,
            start_line,
            end_line,
            tier,
            kind,
            provisional,
            metadata: Metadata {
                title,
                description,
                load_when,
                tags,
                doc_type,
                source_of_truth,
            },
            text: String::new(),
            field_lengths,
        });
    }
    let file_count = bounded_count(get_varint(input, &mut cursor)?, "files")?;
    let mut files = BTreeMap::new();
    for _ in 0..file_count {
        let path = get_string(input, &mut cursor)?;
        let content_hash = get_string(input, &mut cursor)?;
        let size = get_varint(input, &mut cursor)?;
        let modified_hint = get_varint(input, &mut cursor)?;
        let id_count = bounded_count(get_varint(input, &mut cursor)?, "chunk ids")?;
        let mut chunk_ids = Vec::with_capacity(id_count);
        for _ in 0..id_count {
            chunk_ids.push(get_string(input, &mut cursor)?);
        }
        let state = FileState {
            path: path.clone(),
            content_hash,
            size,
            modified_hint,
            chunk_ids,
        };
        if files.insert(path, state).is_some() {
            return Err("duplicate file state in index".into());
        }
    }
    let tombstone_count = bounded_count(get_varint(input, &mut cursor)?, "tombstones")?;
    let mut tombstones = BTreeSet::new();
    for _ in 0..tombstone_count {
        tombstones.insert(get_string(input, &mut cursor)?);
    }
    let deleted_count = bounded_count(get_varint(input, &mut cursor)?, "deleted files")?;
    let mut deleted_files = BTreeSet::new();
    for _ in 0..deleted_count {
        deleted_files.insert(get_string(input, &mut cursor)?);
    }
    let term_count = bounded_count(get_varint(input, &mut cursor)?, "terms")?;
    let mut postings = BTreeMap::new();
    for _ in 0..term_count {
        let term = get_string(input, &mut cursor)?;
        let posting_count = bounded_count(get_varint(input, &mut cursor)?, "postings")?;
        let mut list = Vec::with_capacity(posting_count);
        let mut previous = 0u32;
        for index in 0..posting_count {
            let delta = get_varint(input, &mut cursor)? as u32;
            let doc = if index == 0 {
                delta
            } else {
                previous
                    .checked_add(delta)
                    .ok_or_else(|| "posting doc overflow".to_string())?
            };
            if doc as usize >= chunks.len() {
                return Err("posting references an unknown chunk".into());
            }
            previous = doc;
            let mask = get_varint(input, &mut cursor)? as u16;
            if mask >> 10 != 0 {
                return Err("posting field mask is invalid".into());
            }
            let mut field_tfs = [0u16; 10];
            for (field, tf) in field_tfs.iter_mut().enumerate() {
                if mask & (1 << field) != 0 {
                    *tf = get_varint(input, &mut cursor)? as u16;
                }
            }
            list.push(Posting { doc, field_tfs });
        }
        if postings.insert(term, list).is_some() {
            return Err("duplicate term dictionary entry".into());
        }
    }
    if cursor != input.len() {
        return Err("index payload has trailing bytes".into());
    }
    Ok(Snapshot {
        generation,
        chunks,
        postings,
        files,
        tombstones,
        deleted_files,
    })
}

fn bounded_count(value: u64, label: &str) -> AppResult<usize> {
    if value > 10_000_000 {
        Err(format!("unreasonable {label} count").into())
    } else {
        Ok(value as usize)
    }
}

fn tier_code(tier: Tier) -> u8 {
    match tier {
        Tier::Operational => 0,
        Tier::General => 1,
        Tier::Situational => 2,
        Tier::Archive => 3,
        Tier::Methodology => 4,
        Tier::Project => 5,
    }
}
fn kind_code(kind: Kind) -> u8 {
    match kind {
        Kind::Knowledge => 0,
        Kind::Markdown => 1,
        Kind::Code => 2,
    }
}
fn decode_tier(code: u8) -> AppResult<Tier> {
    match code {
        0 => Ok(Tier::Operational),
        1 => Ok(Tier::General),
        2 => Ok(Tier::Situational),
        3 => Ok(Tier::Archive),
        4 => Ok(Tier::Methodology),
        5 => Ok(Tier::Project),
        _ => Err(format!("unknown tier code {code}").into()),
    }
}
fn decode_kind(code: u8) -> AppResult<Kind> {
    match code {
        0 => Ok(Kind::Knowledge),
        1 => Ok(Kind::Markdown),
        2 => Ok(Kind::Code),
        _ => Err(format!("unknown kind code {code}").into()),
    }
}
