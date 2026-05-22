//! Filesystem locations Bar reads from and writes to inside `~/.claude`.

use std::path::PathBuf;

pub struct ClaudePaths {
    root: PathBuf,
}

impl ClaudePaths {
    /// Locate `~/.claude`. Errors clearly when Claude Code is not installed.
    pub fn discover() -> Result<Self, String> {
        let home = dirs::home_dir().ok_or("Cannot determine home directory")?;
        let root = home.join(".claude");
        if !root.is_dir() {
            return Err(format!(
                "Claude Code data directory not found at {}. Install and run Claude Code first.",
                root.display()
            ));
        }
        Ok(Self { root })
    }

    /// Aggregated per-session cost log.
    pub fn costs_file(&self) -> PathBuf {
        self.root.join("metrics").join("costs.jsonl")
    }

    /// Directory of per-session JSONL transcripts.
    pub fn projects_dir(&self) -> PathBuf {
        self.root.join("projects")
    }

    pub fn settings_file(&self) -> PathBuf {
        self.root.join("settings.json")
    }

    /// OAuth credentials Claude Code stores for `api.anthropic.com`.
    pub fn credentials_file(&self) -> PathBuf {
        self.root.join(".credentials.json")
    }

    /// `~/.claude.json` — sibling of the `.claude` directory.
    pub fn claude_json(&self) -> PathBuf {
        match self.root.parent() {
            Some(parent) => parent.join(".claude.json"),
            None => self.root.join(".claude.json"),
        }
    }

    /// App-owned cache the statusline bridge writes captured rate limits into.
    pub fn ratelimit_cache(&self) -> PathBuf {
        self.root.join("usage-tracker").join("latest.json")
    }

    /// App-owned store for the OAuth token supplied via `claude setup-token`.
    pub fn auth_file(&self) -> PathBuf {
        self.root.join("usage-tracker").join("auth.json")
    }

    /// App-owned backup of the previous `statusLine` setting, for rollback.
    pub fn bridge_backup(&self) -> PathBuf {
        self.root.join("usage-tracker").join("prev-statusline.json")
    }
}
