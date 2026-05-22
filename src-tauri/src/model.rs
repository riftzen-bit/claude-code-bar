//! Serializable data shapes shared between the Rust backend and the React UI.

use serde::{Deserialize, Serialize};

// ---- statusline bridge cache ----

/// One rate-limit window as reported by the Claude Code harness.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RlWindow {
    pub used_percentage: Option<f64>,
    pub resets_at: Option<i64>,
}

/// The `rate_limits` object: the 5-hour and 7-day windows.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RlBlock {
    #[serde(default)]
    pub five_hour: RlWindow,
    #[serde(default)]
    pub seven_day: RlWindow,
}

/// Persisted cache the statusline bridge writes for the GUI to read.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RateLimitCache {
    pub captured_at: i64,
    #[serde(default)]
    pub rate_limits: RlBlock,
}

// ---- dashboard payload ----

/// A usage window shown in the UI: real quota % when bridged, plus token totals.
#[derive(Debug, Clone, Default, Serialize)]
pub struct WindowInfo {
    pub used_percentage: Option<f64>,
    pub resets_at: Option<i64>,
    pub tokens: u64,
    pub events: u64,
}

/// Live-status card payload.
#[derive(Debug, Clone, Serialize)]
pub struct LiveStatus {
    /// `"live"` when bridge data is fresh, `"estimate"` otherwise.
    pub source: String,
    pub captured_at: Option<i64>,
    pub plan_tier: Option<String>,
    pub five_hour: WindowInfo,
    pub seven_day: WindowInfo,
}

/// One time bucket in the token-usage chart.
#[derive(Debug, Clone, Serialize)]
pub struct TokenBucket {
    pub label: String,
    pub start: i64,
    pub input: u64,
    pub output: u64,
    pub cache_creation: u64,
    pub cache_read: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TokenSeries {
    pub hourly: Vec<TokenBucket>,
    pub daily: Vec<TokenBucket>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionStat {
    pub session_id: String,
    pub timestamp: String,
    pub model: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_write_tokens: u64,
    pub cache_read_tokens: u64,
    pub cost_usd: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectStat {
    pub name: String,
    pub path: String,
    pub sessions: Vec<SessionStat>,
    pub total_tokens: u64,
    pub total_cost_usd: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CostDay {
    pub date: String,
    pub cost_usd: f64,
}

/// Pay-as-you-go API-equivalent cost, plus all-time token totals by type.
#[derive(Debug, Clone, Serialize)]
pub struct CostSummary {
    pub today_usd: f64,
    pub week_usd: f64,
    pub total_usd: f64,
    pub by_day: Vec<CostDay>,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_write_tokens: u64,
    pub cache_read_tokens: u64,
}

// ---- claude /usage API ----

/// One quota window from Claude's `/api/oauth/usage` endpoint.
#[derive(Debug, Clone, Serialize)]
pub struct UsageWindow {
    pub label: String,
    /// Percent of the window's quota consumed (0-100).
    pub utilization: f64,
    /// Unix epoch seconds when the window resets, if known.
    pub resets_at: Option<i64>,
}

/// Live `/usage` snapshot returned by the `get_usage` command.
#[derive(Debug, Clone, Serialize)]
pub struct UsageReport {
    pub windows: Vec<UsageWindow>,
    pub fetched_at: i64,
}

/// The user's Claude subscription plan, detected from local credentials.
#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    /// Human-readable plan name, e.g. `"Max 20x"`.
    pub label: String,
    /// Flat monthly subscription price in USD, when the plan is recognised.
    pub monthly_usd: Option<f64>,
    /// False when no credentials were found to detect a plan from.
    pub detected: bool,
}

/// Everything the dashboard needs, returned by a single `get_dashboard` call.
#[derive(Debug, Clone, Serialize)]
pub struct Dashboard {
    pub live: LiveStatus,
    pub plan: Plan,
    pub token_series: TokenSeries,
    pub projects: Vec<ProjectStat>,
    pub cost: CostSummary,
    pub generated_at: i64,
}
