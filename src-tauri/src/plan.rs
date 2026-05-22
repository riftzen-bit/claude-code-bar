//! Detects the user's Claude subscription plan from the OAuth credentials
//! Claude Code already stores on disk — no token entry required.

use crate::claude_paths::ClaudePaths;
use crate::model::Plan;
use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
struct Credentials {
    #[serde(rename = "claudeAiOauth")]
    oauth: Option<Oauth>,
}

#[derive(Deserialize)]
struct Oauth {
    #[serde(rename = "subscriptionType")]
    subscription_type: Option<String>,
    #[serde(rename = "rateLimitTier")]
    rate_limit_tier: Option<String>,
}

/// Read the credentials file and classify the subscription plan.
pub fn detect(paths: &ClaudePaths) -> Plan {
    let oauth = fs::read_to_string(paths.credentials_file())
        .ok()
        .and_then(|raw| serde_json::from_str::<Credentials>(&raw).ok())
        .and_then(|creds| creds.oauth);

    match oauth {
        Some(oauth) => classify(
            oauth.rate_limit_tier.as_deref().unwrap_or(""),
            oauth.subscription_type.as_deref().unwrap_or(""),
        ),
        None => undetected(),
    }
}

fn undetected() -> Plan {
    Plan {
        label: "Unknown".to_string(),
        monthly_usd: None,
        detected: false,
    }
}

/// Map a `rateLimitTier` / `subscriptionType` pair to a named, priced plan.
/// Prices are the published flat monthly USD rates.
fn classify(tier: &str, subscription: &str) -> Plan {
    let tier = tier.to_ascii_lowercase();
    let subscription = subscription.to_ascii_lowercase();

    let (label, monthly_usd) = if tier.contains("max_20x") {
        ("Max 20x", Some(200.0))
    } else if tier.contains("max_5x") {
        ("Max 5x", Some(100.0))
    } else if subscription == "pro" || tier.contains("pro") {
        ("Pro", Some(20.0))
    } else if subscription == "max" {
        ("Max", None)
    } else if !subscription.is_empty() {
        // Team / enterprise / anything else: name it, never invent a price.
        return Plan {
            label: subscription,
            monthly_usd: None,
            detected: true,
        };
    } else {
        return undetected();
    };

    Plan {
        label: label.to_string(),
        monthly_usd,
        detected: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_max_20x() {
        let plan = classify("default_claude_max_20x", "max");
        assert_eq!(plan.label, "Max 20x");
        assert_eq!(plan.monthly_usd, Some(200.0));
        assert!(plan.detected);
    }

    #[test]
    fn classifies_max_5x_and_pro() {
        assert_eq!(
            classify("default_claude_max_5x", "max").monthly_usd,
            Some(100.0)
        );
        assert_eq!(classify("", "pro").monthly_usd, Some(20.0));
    }

    #[test]
    fn unknown_input_has_no_invented_price() {
        let plan = classify("", "");
        assert_eq!(plan.monthly_usd, None);
        assert!(!plan.detected);
    }
}
