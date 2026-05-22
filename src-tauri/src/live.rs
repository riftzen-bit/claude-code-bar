//! Assembles the `LiveStatus` payload: real quota data from the statusline
//! bridge cache when fresh, otherwise rolling-window token estimates.

use crate::claude_paths::ClaudePaths;
use crate::model::{LiveStatus, RateLimitCache};
use crate::transcripts::UsageEvent;
use crate::windows;
use chrono::{DateTime, Utc};
use std::fs;

/// Bridge data older than this is treated as an estimate, not live.
const FRESHNESS_SECS: i64 = 900;

const SEVEN_DAYS_IN_HOURS: i64 = 24 * 7;

pub fn build(paths: &ClaudePaths, events: &[UsageEvent], now: DateTime<Utc>) -> LiveStatus {
    let mut five_hour = windows::rolling(events, now, 5);
    let mut seven_day = windows::rolling(events, now, SEVEN_DAYS_IN_HOURS);
    let mut source = "estimate".to_string();
    let mut captured_at = None;

    if let Some(cache) = read_cache(paths) {
        captured_at = Some(cache.captured_at);
        if now.timestamp() - cache.captured_at <= FRESHNESS_SECS {
            source = "live".to_string();
        }
        five_hour.used_percentage = cache.rate_limits.five_hour.used_percentage;
        five_hour.resets_at = cache.rate_limits.five_hour.resets_at;
        seven_day.used_percentage = cache.rate_limits.seven_day.used_percentage;
        seven_day.resets_at = cache.rate_limits.seven_day.resets_at;
    }

    LiveStatus {
        source,
        captured_at,
        plan_tier: read_plan_tier(paths),
        five_hour,
        seven_day,
    }
}

fn read_cache(paths: &ClaudePaths) -> Option<RateLimitCache> {
    let content = fs::read_to_string(paths.ratelimit_cache()).ok()?;
    serde_json::from_str(&content).ok()
}

fn read_plan_tier(paths: &ClaudePaths) -> Option<String> {
    let content = fs::read_to_string(paths.claude_json()).ok()?;
    let root: serde_json::Value = serde_json::from_str(&content).ok()?;
    root.get("oauthAccount")?
        .get("organizationRateLimitTier")?
        .as_str()
        .map(|tier| tier.to_string())
}
