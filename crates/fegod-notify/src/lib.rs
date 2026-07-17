//! Outbound Discord-webhook notification types and helpers.
//!
//! This is a dependency-light leaf crate (reqwest + serde + anyhow only): the
//! `WebhookMessage`/`Embed` payload shapes, status-page color/label/emoji
//! mappings, and `send_webhook`. Adapter crates that need to post a Discord
//! webhook (currently `fegod-http`) depend on this instead of pulling in the
//! whole `fegod-discord` bot stack.

use reqwest::Client;
use serde::Serialize;

#[derive(Serialize)]
pub struct WebhookMessage {
    pub embeds: Vec<Embed>,
    pub username: String,
    pub avatar_url: String,
}

#[derive(Serialize)]
pub struct Embed {
    pub title: String,
    pub description: String,
    pub color: u32,
    pub url: Option<String>,
    pub fields: Vec<EmbedField>,
    pub footer: EmbedFooter,
    pub timestamp: String,
}

#[derive(Serialize)]
pub struct EmbedField {
    pub name: String,
    pub value: String,
    pub inline: bool,
}

#[derive(Serialize)]
pub struct EmbedFooter {
    pub text: String,
    pub icon_url: String,
}

/// Green — component is fully operational.
pub const COLOR_OPERATIONAL: u32 = 0x2ECC71;
/// Amber — component has degraded performance.
pub const COLOR_DEGRADED: u32 = 0xF39C12;
/// Orange — component has a partial outage.
pub const COLOR_PARTIAL_OUTAGE: u32 = 0xE67E22;
/// Red — component has a major outage.
pub const COLOR_MAJOR_OUTAGE: u32 = 0xE74C3C;
/// Green — incident resolved; intentionally the same hue as `COLOR_OPERATIONAL`.
pub const COLOR_RESOLVED: u32 = 0x2ECC71;
/// Blue — incident is being investigated.
pub const COLOR_INVESTIGATING: u32 = 0x3498DB;
/// Amber — incident root cause has been identified.
pub const COLOR_IDENTIFIED: u32 = 0xF39C12;
/// Purple — a fix is deployed and being monitored.
pub const COLOR_MONITORING: u32 = 0x9B59B6;

pub fn impact_color(impact: Option<&str>, status: &str) -> u32 {
    if status == "resolved" {
        return COLOR_RESOLVED;
    }
    match status {
        "investigating" => COLOR_INVESTIGATING,
        "identified" => COLOR_IDENTIFIED,
        "monitoring" => COLOR_MONITORING,
        _ => match impact {
            Some("critical") | Some("major") => COLOR_MAJOR_OUTAGE,
            Some("minor") => COLOR_PARTIAL_OUTAGE,
            Some("maintenance") => COLOR_DEGRADED,
            _ => COLOR_INVESTIGATING,
        },
    }
}

pub fn component_status_color(status: &str) -> u32 {
    match status {
        "operational" => COLOR_OPERATIONAL,
        "degraded_performance" => COLOR_DEGRADED,
        "partial_outage" => COLOR_PARTIAL_OUTAGE,
        "major_outage" => COLOR_MAJOR_OUTAGE,
        _ => 0x95A5A6,
    }
}

pub fn format_status(status: &str) -> &str {
    match status {
        "operational" => "Operational",
        "degraded_performance" => "Degraded Performance",
        "partial_outage" => "Partial Outage",
        "major_outage" => "Major Outage",
        "investigating" => "Investigating",
        "identified" => "Identified",
        "monitoring" => "Monitoring",
        "resolved" => "Resolved",
        "under_maintenance" => "Under Maintenance",
        other => other,
    }
}

pub fn status_emoji(status: &str) -> &str {
    match status {
        "operational" | "resolved" => "✅",
        "degraded_performance" | "identified" => "⚠️",
        "partial_outage" | "monitoring" => "🟠",
        "major_outage" => "🔴",
        "investigating" => "🔵",
        "under_maintenance" => "🔧",
        _ => "❓",
    }
}

pub async fn send_webhook(
    client: &Client,
    url: &str,
    message: &WebhookMessage,
) -> anyhow::Result<()> {
    let resp = client.post(url).json(message).send().await?;
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("Discord webhook returned {}: {}", status, body);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impact_color_resolved_wins_over_impact() {
        // A resolved incident is always green, regardless of impact.
        assert_eq!(impact_color(Some("critical"), "resolved"), COLOR_RESOLVED);
        assert_eq!(impact_color(None, "resolved"), COLOR_RESOLVED);
    }

    #[test]
    fn impact_color_status_takes_priority_over_impact() {
        // Known statuses map to their own color and ignore the impact field.
        assert_eq!(
            impact_color(Some("critical"), "investigating"),
            COLOR_INVESTIGATING
        );
        assert_eq!(
            impact_color(Some("critical"), "identified"),
            COLOR_IDENTIFIED
        );
        assert_eq!(
            impact_color(Some("critical"), "monitoring"),
            COLOR_MONITORING
        );
    }

    #[test]
    fn impact_color_falls_back_to_impact_for_unknown_status() {
        assert_eq!(
            impact_color(Some("critical"), "unknown"),
            COLOR_MAJOR_OUTAGE
        );
        assert_eq!(impact_color(Some("major"), "unknown"), COLOR_MAJOR_OUTAGE);
        assert_eq!(impact_color(Some("minor"), "unknown"), COLOR_PARTIAL_OUTAGE);
        assert_eq!(impact_color(Some("maintenance"), "unknown"), COLOR_DEGRADED);
    }

    #[test]
    fn impact_color_defaults_to_investigating_when_nothing_matches() {
        assert_eq!(impact_color(None, "unknown"), COLOR_INVESTIGATING);
        assert_eq!(impact_color(Some("weird"), "unknown"), COLOR_INVESTIGATING);
    }

    #[test]
    fn component_status_color_maps_known_statuses() {
        assert_eq!(component_status_color("operational"), COLOR_OPERATIONAL);
        assert_eq!(
            component_status_color("degraded_performance"),
            COLOR_DEGRADED
        );
        assert_eq!(
            component_status_color("partial_outage"),
            COLOR_PARTIAL_OUTAGE
        );
        assert_eq!(component_status_color("major_outage"), COLOR_MAJOR_OUTAGE);
    }

    #[test]
    fn component_status_color_unknown_is_neutral_gray() {
        assert_eq!(component_status_color("under_maintenance"), 0x95A5A6);
        assert_eq!(component_status_color(""), 0x95A5A6);
    }

    #[test]
    fn format_status_humanizes_known_and_passes_through_unknown() {
        assert_eq!(format_status("operational"), "Operational");
        assert_eq!(
            format_status("degraded_performance"),
            "Degraded Performance"
        );
        assert_eq!(format_status("under_maintenance"), "Under Maintenance");
        assert_eq!(format_status("resolved"), "Resolved");
        // Unknown statuses pass through verbatim.
        assert_eq!(format_status("something_else"), "something_else");
    }

    #[test]
    fn status_emoji_maps_statuses() {
        assert_eq!(status_emoji("operational"), "✅");
        assert_eq!(status_emoji("resolved"), "✅");
        assert_eq!(status_emoji("degraded_performance"), "⚠️");
        assert_eq!(status_emoji("identified"), "⚠️");
        assert_eq!(status_emoji("partial_outage"), "🟠");
        assert_eq!(status_emoji("monitoring"), "🟠");
        assert_eq!(status_emoji("major_outage"), "🔴");
        assert_eq!(status_emoji("investigating"), "🔵");
        assert_eq!(status_emoji("under_maintenance"), "🔧");
        assert_eq!(status_emoji("mystery"), "❓");
    }
}
