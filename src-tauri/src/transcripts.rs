//! Reader for `~/.claude/projects/**/*.jsonl` session transcripts.
//!
//! Extracts per-message token usage with an mtime-keyed cache, so the large
//! body of transcripts is only re-parsed when a file actually changes.

use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use walkdir::WalkDir;

/// A single assistant message's token usage at a point in time.
#[derive(Debug, Clone)]
pub struct UsageEvent {
    /// `message.id` — used to deduplicate the multiple transcript lines Claude
    /// Code writes for a single multi-block assistant message.
    pub id: Option<String>,
    pub at: DateTime<Utc>,
    pub input: u64,
    pub output: u64,
    pub cache_creation: u64,
    pub cache_read: u64,
}

#[derive(Deserialize)]
struct RawLine {
    #[serde(rename = "type")]
    kind: Option<String>,
    timestamp: Option<String>,
    message: Option<RawMessage>,
}

#[derive(Deserialize)]
struct RawMessage {
    id: Option<String>,
    usage: Option<RawUsage>,
}

#[derive(Deserialize)]
struct RawUsage {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    #[serde(default)]
    cache_creation_input_tokens: u64,
    #[serde(default)]
    cache_read_input_tokens: u64,
}

/// Parse a single JSONL line into a usage event (assistant messages only).
pub fn parse_line(line: &str) -> Option<UsageEvent> {
    if line.trim().is_empty() {
        return None;
    }
    let raw: RawLine = serde_json::from_str(line).ok()?;
    if raw.kind.as_deref() != Some("assistant") {
        return None;
    }
    let message = raw.message?;
    let usage = message.usage?;
    let timestamp = raw.timestamp?;
    let at = DateTime::parse_from_rfc3339(&timestamp).ok()?;
    Some(UsageEvent {
        id: message.id,
        at: at.with_timezone(&Utc),
        input: usage.input_tokens,
        output: usage.output_tokens,
        cache_creation: usage.cache_creation_input_tokens,
        cache_read: usage.cache_read_input_tokens,
    })
}

/// Drop events whose `message.id` was already seen. Claude Code writes one
/// transcript line per content block, each repeating the message's full
/// `usage`, so without this a multi-block message is counted several times.
fn dedup_by_id(events: Vec<UsageEvent>) -> Vec<UsageEvent> {
    let mut seen: HashSet<String> = HashSet::new();
    events
        .into_iter()
        .filter(|event| match &event.id {
            Some(id) => seen.insert(id.clone()),
            None => true,
        })
        .collect()
}

fn parse_file(path: &Path) -> Vec<UsageEvent> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    dedup_by_id(content.lines().filter_map(parse_line).collect())
}

/// Caches parsed usage events per transcript file, keyed by last-modified time.
#[derive(Default)]
pub struct TranscriptCache {
    files: HashMap<PathBuf, (SystemTime, Vec<UsageEvent>)>,
}

impl TranscriptCache {
    /// Re-scan the projects directory, returning every usage event.
    /// Files whose mtime is unchanged are served from cache.
    pub fn collect(&mut self, projects_dir: &Path) -> Vec<UsageEvent> {
        let mut all = Vec::new();
        let mut seen: HashSet<PathBuf> = HashSet::new();

        for entry in WalkDir::new(projects_dir)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("jsonl") {
                continue;
            }
            let mtime = entry
                .metadata()
                .ok()
                .and_then(|meta| meta.modified().ok())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            let key = path.to_path_buf();
            seen.insert(key.clone());

            let events = match self.files.get(&key) {
                Some((cached_mtime, events)) if *cached_mtime == mtime => events.clone(),
                _ => {
                    let parsed = parse_file(path);
                    self.files.insert(key.clone(), (mtime, parsed.clone()));
                    parsed
                }
            };
            all.extend(events);
        }

        self.files.retain(|key, _| seen.contains(key));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_assistant_usage() {
        let line = r#"{"type":"assistant","timestamp":"2026-05-21T22:39:58.896Z","message":{"usage":{"input_tokens":10,"output_tokens":20,"cache_creation_input_tokens":3,"cache_read_input_tokens":4}}}"#;
        let event = parse_line(line).expect("assistant line should parse");
        assert_eq!(event.input, 10);
        assert_eq!(event.output, 20);
        assert_eq!(event.cache_creation, 3);
        assert_eq!(event.cache_read, 4);
    }

    #[test]
    fn dedup_keeps_one_event_per_message_id() {
        let make = |id: Option<&str>| UsageEvent {
            id: id.map(String::from),
            at: Utc::now(),
            input: 10,
            output: 0,
            cache_creation: 0,
            cache_read: 0,
        };
        // Two lines of msg_a, one of msg_b, one with no id.
        let deduped = dedup_by_id(vec![
            make(Some("msg_a")),
            make(Some("msg_a")),
            make(Some("msg_b")),
            make(None),
        ]);
        assert_eq!(deduped.len(), 3);
    }

    #[test]
    fn ignores_non_assistant_and_garbage_lines() {
        assert!(parse_line(r#"{"type":"user","timestamp":"2026-05-21T22:39:58.896Z"}"#).is_none());
        assert!(parse_line("").is_none());
        assert!(parse_line("not json").is_none());
    }
}
