//! Reader for `~/.claude/metrics/costs.jsonl` — one aggregated record per session.

use crate::model::{CostDay, CostSummary, ProjectStat, SessionStat};
use chrono::{DateTime, Duration, Local, Utc};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CostEntry {
    #[serde(default)]
    pub timestamp: String,
    #[serde(default)]
    pub session_id: String,
    #[serde(default)]
    pub transcript_path: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_write_tokens: u64,
    #[serde(default)]
    pub cache_read_tokens: u64,
    #[serde(default)]
    pub estimated_cost_usd: f64,
}

impl CostEntry {
    fn total_tokens(&self) -> u64 {
        self.input_tokens + self.output_tokens + self.cache_write_tokens + self.cache_read_tokens
    }
}

/// Parse `costs.jsonl`, skipping malformed lines. A missing file yields empty.
pub fn read_costs(path: &Path) -> Vec<CostEntry> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| serde_json::from_str::<CostEntry>(line).ok())
        .collect()
}

/// Decode a Claude Code project directory name into `(display_name, path)`.
///
/// Claude Code encodes the project's working directory by replacing `/` with
/// `-`, so `-home-u-projects-bar` decodes to `/home/u/projects/bar`.
fn decode_project(transcript_path: &str) -> (String, String) {
    let encoded = Path::new(transcript_path)
        .parent()
        .and_then(|dir| dir.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("unknown");
    let decoded = encoded.replace('-', "/");
    let name = decoded
        .rsplit('/')
        .find(|segment| !segment.is_empty())
        .unwrap_or(encoded)
        .to_string();
    let path = if decoded.trim_matches('/').is_empty() {
        encoded.to_string()
    } else {
        decoded
    };
    (name, path)
}

/// Group cost entries by project, newest sessions first, costliest project first.
pub fn project_stats(entries: &[CostEntry]) -> Vec<ProjectStat> {
    let mut by_project: HashMap<String, ProjectStat> = HashMap::new();
    for entry in entries {
        let (name, path) = decode_project(&entry.transcript_path);
        let stat = by_project
            .entry(path.clone())
            .or_insert_with(|| ProjectStat {
                name,
                path: path.clone(),
                sessions: Vec::new(),
                total_tokens: 0,
                total_cost_usd: 0.0,
            });
        stat.total_tokens += entry.total_tokens();
        stat.total_cost_usd += entry.estimated_cost_usd;
        stat.sessions.push(SessionStat {
            session_id: entry.session_id.clone(),
            timestamp: entry.timestamp.clone(),
            model: entry.model.clone(),
            input_tokens: entry.input_tokens,
            output_tokens: entry.output_tokens,
            cache_write_tokens: entry.cache_write_tokens,
            cache_read_tokens: entry.cache_read_tokens,
            cost_usd: entry.estimated_cost_usd,
        });
    }

    let mut stats: Vec<ProjectStat> = by_project.into_values().collect();
    for stat in &mut stats {
        stat.sessions.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    }
    stats.sort_by(|a, b| {
        b.total_cost_usd
            .partial_cmp(&a.total_cost_usd)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    stats
}

/// Today / last-7-days / all-time cost, plus a per-day series for the last week.
pub fn cost_summary(entries: &[CostEntry], now: DateTime<Utc>) -> CostSummary {
    let mut by_day: HashMap<String, f64> = HashMap::new();
    let mut total = 0.0;
    let mut input_tokens = 0u64;
    let mut output_tokens = 0u64;
    let mut cache_write_tokens = 0u64;
    let mut cache_read_tokens = 0u64;
    for entry in entries {
        total += entry.estimated_cost_usd;
        input_tokens += entry.input_tokens;
        output_tokens += entry.output_tokens;
        cache_write_tokens += entry.cache_write_tokens;
        cache_read_tokens += entry.cache_read_tokens;
        if let Ok(parsed) = DateTime::parse_from_rfc3339(&entry.timestamp) {
            let day = parsed.with_timezone(&Local).format("%Y-%m-%d").to_string();
            *by_day.entry(day).or_insert(0.0) += entry.estimated_cost_usd;
        }
    }

    let local_now = now.with_timezone(&Local);
    let mut days = Vec::new();
    let mut week_usd = 0.0;
    for offset in (0..7).rev() {
        let day = (local_now - Duration::days(offset))
            .format("%Y-%m-%d")
            .to_string();
        let cost = by_day.get(&day).copied().unwrap_or(0.0);
        week_usd += cost;
        days.push(CostDay {
            date: day,
            cost_usd: cost,
        });
    }

    let today = local_now.format("%Y-%m-%d").to_string();
    CostSummary {
        today_usd: by_day.get(&today).copied().unwrap_or(0.0),
        week_usd,
        total_usd: total,
        by_day: days,
        input_tokens,
        output_tokens,
        cache_write_tokens,
        cache_read_tokens,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_sums_tokens() {
        let line = r#"{"timestamp":"2026-05-21T22:36:16.575Z","session_id":"s1","transcript_path":"/home/u/.claude/projects/-home-u-projects-bar/s1.jsonl","model":"claude-opus-4-7","input_tokens":100,"output_tokens":50,"cache_write_tokens":10,"cache_read_tokens":5,"estimated_cost_usd":1.5}"#;
        let entry: CostEntry = serde_json::from_str(line).unwrap();
        assert_eq!(entry.total_tokens(), 165);
    }

    #[test]
    fn decodes_project_name() {
        let (name, path) = decode_project("/home/u/.claude/projects/-home-u-projects-bar/s1.jsonl");
        assert_eq!(name, "bar");
        assert_eq!(path, "/home/u/projects/bar");
    }

    #[test]
    fn summary_totals_ignore_unparseable_dates() {
        let entries = vec![CostEntry {
            timestamp: "not-a-date".into(),
            estimated_cost_usd: 2.0,
            ..Default::default()
        }];
        let summary = cost_summary(&entries, Utc::now());
        assert_eq!(summary.total_usd, 2.0);
        assert_eq!(summary.by_day.len(), 7);
    }
}
