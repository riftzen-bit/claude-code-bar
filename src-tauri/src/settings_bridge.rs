//! Enables/disables the statusline bridge by patching `~/.claude/settings.json`
//! so Claude Code invokes this binary as its statusline command.

use crate::claude_paths::ClaudePaths;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

const STATUSLINE_ARG: &str = "statusline";

/// Absolute path of the currently running Bar executable.
pub fn current_exe() -> Result<String, String> {
    std::env::current_exe()
        .map_err(|e| format!("Cannot resolve executable path: {e}"))
        .map(|path| path.to_string_lossy().into_owned())
}

fn statusline_command(exe: &str) -> String {
    format!("\"{exe}\" {STATUSLINE_ARG}")
}

/// True when `settings.json` currently points its statusline at this binary.
pub fn is_enabled(paths: &ClaudePaths) -> bool {
    let Ok(exe) = current_exe() else {
        return false;
    };
    let Ok(content) = fs::read_to_string(paths.settings_file()) else {
        return false;
    };
    let Ok(root) = serde_json::from_str::<Value>(&content) else {
        return false;
    };
    root.get("statusLine")
        .and_then(|line| line.get("command"))
        .and_then(|command| command.as_str())
        .map(|command| command.contains(&exe) && command.contains(STATUSLINE_ARG))
        .unwrap_or(false)
}

fn read_settings(path: &Path) -> Result<Value, String> {
    match fs::read_to_string(path) {
        Ok(content) => serde_json::from_str(&content)
            .map_err(|e| format!("settings.json is not valid JSON: {e}")),
        Err(_) => Ok(json!({})),
    }
}

fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    let serialized =
        serde_json::to_string_pretty(value).map_err(|e| format!("Cannot serialize JSON: {e}"))?;
    fs::write(path, serialized).map_err(|e| format!("Cannot write {}: {e}", path.display()))
}

/// Point Claude Code's statusline at this binary, preserving rollback copies.
pub fn enable(paths: &ClaudePaths) -> Result<(), String> {
    let exe = current_exe()?;
    let settings_path = paths.settings_file();
    let mut root = read_settings(&settings_path)?;

    // One-time full-file safety backup.
    let backup = settings_path.with_extension("json.bak");
    if settings_path.exists() && !backup.exists() {
        fs::copy(&settings_path, &backup)
            .map_err(|e| format!("Cannot back up settings.json: {e}"))?;
    }

    // Save the previous statusLine value so disable() restores it exactly.
    // Skip this when Bar is already the statusline: a repeated enable() must
    // not overwrite the saved original with Bar's own command, which would
    // make the user's real statusline unrecoverable.
    let previous = root.get("statusLine").cloned().unwrap_or(Value::Null);
    let already_bridged = previous
        .get("command")
        .and_then(|command| command.as_str())
        .map(|command| command.contains(&exe) && command.contains(STATUSLINE_ARG))
        .unwrap_or(false);
    if !already_bridged {
        let backup_path = paths.bridge_backup();
        if let Some(parent) = backup_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        write_json(&backup_path, &previous)?;
    }

    root["statusLine"] = json!({
        "type": "command",
        "command": statusline_command(&exe),
        "refreshInterval": 60
    });
    write_json(&settings_path, &root)
}

/// Restore the statusline setting that existed before `enable` was called.
pub fn disable(paths: &ClaudePaths) -> Result<(), String> {
    let settings_path = paths.settings_file();
    if !settings_path.exists() {
        return Ok(());
    }
    let mut root = read_settings(&settings_path)?;

    let previous: Value = fs::read_to_string(paths.bridge_backup())
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or(Value::Null);

    if previous.is_null() {
        if let Some(object) = root.as_object_mut() {
            object.remove("statusLine");
        }
    } else {
        root["statusLine"] = previous;
    }
    write_json(&settings_path, &root)
}
