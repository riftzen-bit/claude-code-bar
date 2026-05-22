//! Direct read of Claude's undocumented `/api/oauth/usage` endpoint — the same
//! data Claude Code's `/usage` command shows. Authenticates with a token the
//! user saved via `claude setup-token`, or Claude Code's own session token.

use crate::claude_paths::ClaudePaths;
use crate::model::{UsageReport, UsageWindow};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::fs;
use std::time::Duration;

const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";
const TIMEOUT_SECS: u64 = 10;

#[derive(Deserialize)]
struct Credentials {
    #[serde(rename = "claudeAiOauth")]
    claude_ai_oauth: Option<OauthBlock>,
}

#[derive(Deserialize)]
struct OauthBlock {
    #[serde(rename = "accessToken")]
    access_token: String,
}

/// One window object in the API response. Any window may be `null`, and a
/// non-null window may omit either field.
#[derive(Deserialize)]
struct ApiWindow {
    utilization: Option<f64>,
    resets_at: Option<String>,
}

#[derive(Deserialize)]
struct ApiUsage {
    five_hour: Option<ApiWindow>,
    seven_day: Option<ApiWindow>,
    seven_day_opus: Option<ApiWindow>,
    seven_day_sonnet: Option<ApiWindow>,
}

/// The bearer token to authenticate `/usage` with: a token the user saved via
/// `claude setup-token` if present, otherwise Claude Code's own session token.
fn resolve_token(paths: &ClaudePaths) -> Result<String, String> {
    if let Some(token) = crate::auth::stored_token(paths) {
        return Ok(token);
    }
    let path = paths.credentials_file();
    let content = fs::read_to_string(&path).map_err(|_| {
        "No Claude credentials found. Sign in with Claude Code, or paste a \
         token from `claude setup-token` in Settings."
            .to_string()
    })?;
    let creds: Credentials = serde_json::from_str(&content)
        .map_err(|e| format!("Cannot parse Claude credentials: {e}"))?;
    creds
        .claude_ai_oauth
        .map(|block| block.access_token)
        .ok_or_else(|| "Claude credentials have no OAuth token.".to_string())
}

/// True when Claude Code's session credentials yield a usable token, so the
/// user is already signed in and no manual token entry is required.
pub fn credentials_available(paths: &ClaudePaths) -> bool {
    fs::read_to_string(paths.credentials_file())
        .ok()
        .and_then(|raw| serde_json::from_str::<Credentials>(&raw).ok())
        .and_then(|creds| creds.claude_ai_oauth)
        .is_some()
}

/// `GET /usage` with the given bearer token; returns the raw JSON body.
fn request_usage(token: &str) -> Result<String, String> {
    let response = ureq::get(USAGE_URL)
        .timeout(Duration::from_secs(TIMEOUT_SECS))
        .set("Authorization", &format!("Bearer {token}"))
        .set("Content-Type", "application/json")
        .call();

    match response {
        Ok(resp) => resp
            .into_string()
            .map_err(|e| format!("Cannot read usage response: {e}")),
        Err(ureq::Error::Status(401, _)) => {
            Err("Token rejected (401) — it may be expired or invalid.".to_string())
        }
        Err(ureq::Error::Status(code, _)) => Err(format!("Usage API returned HTTP {code}.")),
        Err(ureq::Error::Transport(transport)) => {
            Err(format!("Cannot reach the usage API: {transport}"))
        }
    }
}

/// Confirm a token is accepted by the `/usage` endpoint before storing it.
pub fn validate_token(token: &str) -> Result<(), String> {
    request_usage(token).map(|_| ())
}

/// Fetch the live `/usage` quota windows from Anthropic.
pub fn fetch_usage(paths: &ClaudePaths) -> Result<UsageReport, String> {
    let token = resolve_token(paths)?;
    let body = request_usage(&token)?;
    let usage: ApiUsage =
        serde_json::from_str(&body).map_err(|e| format!("Unexpected usage response: {e}"))?;

    Ok(UsageReport {
        windows: collect_windows(&usage),
        fetched_at: Utc::now().timestamp(),
    })
}

/// Turn the API's named (and nullable) windows into an ordered list for the UI,
/// dropping windows the account does not currently have.
fn collect_windows(usage: &ApiUsage) -> Vec<UsageWindow> {
    [
        ("Session · 5 hours", &usage.five_hour),
        ("Weekly · all models", &usage.seven_day),
        ("Weekly · Opus", &usage.seven_day_opus),
        ("Weekly · Sonnet", &usage.seven_day_sonnet),
    ]
    .into_iter()
    .filter_map(|(label, window)| window.as_ref().and_then(|w| to_window(label, w)))
    .collect()
}

fn to_window(label: &str, window: &ApiWindow) -> Option<UsageWindow> {
    let utilization = window.utilization?;
    Some(UsageWindow {
        label: label.to_string(),
        utilization,
        resets_at: window
            .resets_at
            .as_deref()
            .and_then(|raw| DateTime::parse_from_rfc3339(raw).ok())
            .map(|parsed| parsed.timestamp()),
    })
}
