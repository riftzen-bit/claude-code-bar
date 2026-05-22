//! Stores the OAuth token the user supplies via `claude setup-token`.
//!
//! That token is long-lived, so reading `/usage` through it does not break
//! when Claude Code's short-lived session token expires.

use crate::claude_paths::ClaudePaths;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize)]
struct AuthFile {
    token: String,
}

/// The token the user saved, if a non-empty one is on disk.
pub fn stored_token(paths: &ClaudePaths) -> Option<String> {
    let content = fs::read_to_string(paths.auth_file()).ok()?;
    let parsed: AuthFile = serde_json::from_str(&content).ok()?;
    let token = parsed.token.trim().to_string();
    (!token.is_empty()).then_some(token)
}

/// True once the user has connected an account.
pub fn is_configured(paths: &ClaudePaths) -> bool {
    stored_token(paths).is_some()
}

/// Persist the token with owner-only file permissions.
pub fn save_token(paths: &ClaudePaths, token: &str) -> Result<(), String> {
    let path = paths.auth_file();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Cannot create config dir: {e}"))?;
    }
    let body = serde_json::to_string_pretty(&AuthFile {
        token: token.to_string(),
    })
    .map_err(|e| e.to_string())?;
    fs::write(&path, body).map_err(|e| format!("Cannot save token: {e}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}
