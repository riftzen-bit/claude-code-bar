//! Tauri command handlers exposed to the React frontend.

use crate::claude_paths::ClaudePaths;
use crate::model::{Dashboard, UsageReport};
use crate::transcripts::TranscriptCache;
use crate::{auth, costs, live, plan, settings_bridge, usage_api, windows};
use chrono::Utc;
use serde::Serialize;
use std::sync::Mutex;

/// Shared application state: the transcript parse cache.
#[derive(Default)]
pub struct AppState {
    transcripts: Mutex<TranscriptCache>,
}

#[derive(Debug, Serialize)]
pub struct BridgeStatus {
    pub enabled: bool,
    pub exe: String,
}

#[derive(Debug, Serialize)]
pub struct AuthStatus {
    pub configured: bool,
}

/// Build the full dashboard payload from on-disk Claude Code data.
#[tauri::command]
pub fn get_dashboard(state: tauri::State<'_, AppState>) -> Result<Dashboard, String> {
    let paths = ClaudePaths::discover()?;
    let now = Utc::now();

    let events = {
        let mut cache = state
            .transcripts
            .lock()
            .map_err(|_| "Transcript cache lock poisoned".to_string())?;
        cache.collect(&paths.projects_dir())
    };

    let cost_entries = costs::read_costs(&paths.costs_file());

    Ok(Dashboard {
        live: live::build(&paths, &events, now),
        plan: plan::detect(&paths),
        token_series: windows::series(&events, now),
        projects: costs::project_stats(&cost_entries),
        cost: costs::cost_summary(&cost_entries, now),
        generated_at: now.timestamp(),
    })
}

#[tauri::command]
pub fn get_bridge_status() -> Result<BridgeStatus, String> {
    let paths = ClaudePaths::discover()?;
    Ok(BridgeStatus {
        enabled: settings_bridge::is_enabled(&paths),
        exe: settings_bridge::current_exe().unwrap_or_default(),
    })
}

/// Fetch the live `/usage` quota snapshot directly from Anthropic's API.
#[tauri::command]
pub fn get_usage() -> Result<UsageReport, String> {
    let paths = ClaudePaths::discover()?;
    usage_api::fetch_usage(&paths)
}

/// Whether Bar can read usage yet — true if the user is already signed into
/// Claude Code (its credentials are what the `/usage` endpoint accepts) or has
/// manually connected a token.
#[tauri::command]
pub fn get_auth_status() -> Result<AuthStatus, String> {
    let paths = ClaudePaths::discover()?;
    let configured = auth::is_configured(&paths) || usage_api::credentials_available(&paths);
    Ok(AuthStatus { configured })
}

/// Validate a `claude setup-token` token against the live API, then store it.
#[tauri::command]
pub fn save_auth_token(token: String) -> Result<(), String> {
    let token = token.trim().to_string();
    if token.is_empty() {
        return Err("Paste the token from `claude setup-token`.".to_string());
    }
    usage_api::validate_token(&token)?;
    let paths = ClaudePaths::discover()?;
    auth::save_token(&paths, &token)
}

#[tauri::command]
pub fn enable_bridge() -> Result<(), String> {
    let paths = ClaudePaths::discover()?;
    settings_bridge::enable(&paths)
}

#[tauri::command]
pub fn disable_bridge() -> Result<(), String> {
    let paths = ClaudePaths::discover()?;
    settings_bridge::disable(&paths)
}
