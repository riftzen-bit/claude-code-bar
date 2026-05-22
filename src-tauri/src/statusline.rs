//! Statusline mode: when Claude Code invokes `bar statusline`, read the harness
//! JSON from stdin, persist the real rate-limit data for the GUI, and print the
//! 3-row status line (ported from the original `statusline.js`).

use crate::claude_paths::ClaudePaths;
use crate::model::{RateLimitCache, RlBlock, RlWindow};
use chrono::Utc;
use serde_json::Value;
use std::fs;
use std::io::Read;

const RESET: &str = "\x1b[0m";

fn color(code: &str, text: &str) -> String {
    format!("\x1b[{code}m{text}{RESET}")
}

fn fmt_duration(seconds: i64) -> String {
    if seconds <= 0 {
        return "soon".to_string();
    }
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3600;
    let minutes = (seconds % 3600) / 60;
    if days > 0 {
        format!("{days}d{hours}h")
    } else if hours > 0 {
        format!("{hours}h{minutes}m")
    } else {
        format!("{minutes}m")
    }
}

fn reset_in(resets_at: Option<i64>) -> String {
    match resets_at {
        Some(at) => fmt_duration(at - Utc::now().timestamp()),
        None => "?".to_string(),
    }
}

fn fmt_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        let value = n as f64 / 1_000_000.0;
        if n % 1_000_000 == 0 {
            format!("{}M", value as u64)
        } else {
            format!("{value:.1}M")
        }
    } else if n >= 1000 {
        format!("{}k", (n as f64 / 1000.0).round() as u64)
    } else {
        n.to_string()
    }
}

/// Entry point for `bar statusline`.
pub fn run() {
    let mut input = String::new();
    let _ = std::io::stdin().read_to_string(&mut input);
    let data: Value = serde_json::from_str(input.trim()).unwrap_or(Value::Null);

    let rate_limits: RlBlock = data
        .get("rate_limits")
        .cloned()
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default();

    persist(&rate_limits);
    print!("{}", render(&data, &rate_limits));
}

/// Write captured rate limits to the GUI-readable cache file.
fn persist(rate_limits: &RlBlock) {
    if rate_limits.five_hour.used_percentage.is_none()
        && rate_limits.seven_day.used_percentage.is_none()
    {
        return;
    }
    let Ok(paths) = ClaudePaths::discover() else {
        return;
    };
    let cache = RateLimitCache {
        captured_at: Utc::now().timestamp(),
        rate_limits: rate_limits.clone(),
    };
    let path = paths.ratelimit_cache();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&cache) {
        let _ = fs::write(&path, json);
    }
}

fn render(data: &Value, rate_limits: &RlBlock) -> String {
    let model = data["model"]["display_name"]
        .as_str()
        .or_else(|| data["model"]["id"].as_str())
        .unwrap_or("unknown");

    let context = &data["context_window"];
    let context_size = context["context_window_size"].as_u64().unwrap_or(0);
    let context_str = if context_size > 0 {
        let used = context["total_input_tokens"].as_u64().unwrap_or(0);
        let pct = context["used_percentage"]
            .as_f64()
            .unwrap_or_else(|| (used as f64 / context_size as f64) * 100.0);
        format!(
            "{}/{} ({}%)",
            fmt_tokens(used),
            fmt_tokens(context_size),
            pct.round() as i64
        )
    } else {
        "ctx --".to_string()
    };

    let cwd = data["workspace"]["current_dir"]
        .as_str()
        .or_else(|| data["cwd"].as_str())
        .unwrap_or("");
    let folder = std::path::Path::new(cwd)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");

    let mut row1 = vec![color("1;36", model), color("33", &context_str)];
    if !folder.is_empty() {
        row1.push(color("32", folder));
    }
    if let Some(cost) = data["cost"]["total_cost_usd"].as_f64() {
        row1.push(color("2", &format!("${cost:.2}")));
    }

    let lines = vec![
        row1.join("  "),
        usage_row("5h usage", "1;33", &rate_limits.five_hour),
        usage_row("7d usage", "1;35", &rate_limits.seven_day),
    ];
    format!("{}\n", lines.join("\n"))
}

fn usage_row(label: &str, label_color: &str, window: &RlWindow) -> String {
    match window.used_percentage {
        Some(pct) => format!(
            "{} {}  reset in {}",
            color(label_color, &format!("{label}:")),
            color("1", &format!("{}/100%", pct.round() as i64)),
            color("36", &reset_in(window.resets_at)),
        ),
        None => format!(
            "{} {}",
            color(label_color, &format!("{label}:")),
            color("2", "--/100%"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fmt_duration_breakpoints() {
        assert_eq!(fmt_duration(-5), "soon");
        assert_eq!(fmt_duration(45 * 60), "45m");
        assert_eq!(fmt_duration(2 * 3600 + 30 * 60), "2h30m");
        assert_eq!(fmt_duration(86_400 + 3 * 3600), "1d3h");
    }

    #[test]
    fn fmt_tokens_scales() {
        assert_eq!(fmt_tokens(42), "42");
        assert_eq!(fmt_tokens(1500), "2k");
        assert_eq!(fmt_tokens(2_000_000), "2M");
    }

    #[test]
    fn render_always_emits_three_rows() {
        let output = render(&Value::Null, &RlBlock::default());
        assert_eq!(output.trim().lines().count(), 3);
    }
}
