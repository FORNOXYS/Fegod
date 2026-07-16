use axum::{extract::State, http::StatusCode, Json};
use chrono::Utc;

use super::dto::{Component, ComponentUpdate, Incident, WebhookPayload};
use fegod_discord::discord::{
    self, component_status_color, format_status, impact_color, status_emoji, Embed, EmbedField,
    EmbedFooter, WebhookMessage,
};

use crate::AppState;

const CLAUDE_AVATAR_URL: &str = "https://cdn.brandfetch.io/idmJWF3N6i/theme/dark/symbol.png";

#[utoipa::path(
    post,
    path = "/webhook/claude",
    request_body = WebhookPayload,
    responses(
        (status = 200, description = "Event received and forwarded to Discord"),
        (status = 500, description = "Failed to forward event to Discord"),
    ),
    tag = "Webhooks"
)]
pub(super) async fn handle_claude_status_webhook(
    State(state): State<AppState>,
    Json(payload): Json<WebhookPayload>,
) -> StatusCode {
    tracing::info!("Received status.claude.ai webhook");
    tracing::debug!(
        "Payload: incident={} component={}",
        payload.incident.is_some(),
        payload.component.is_some()
    );

    let now = Utc::now().to_rfc3339();

    let message = if let Some(incident) = &payload.incident {
        build_incident_message(incident, &now)
    } else if let Some(component) = &payload.component {
        let update = payload.component_update.as_ref();
        build_component_message(component, update, &now)
    } else {
        tracing::info!("Unknown webhook payload, skipping");
        return StatusCode::OK;
    };

    if let Err(e) =
        discord::send_webhook(&state.client, &state.claude_status_webhook_url, &message).await
    {
        tracing::error!("Failed to send Discord webhook: {}", e);
        return StatusCode::INTERNAL_SERVER_ERROR;
    }

    tracing::info!("Discord webhook sent successfully");
    StatusCode::OK
}

fn build_incident_message(incident: &Incident, now: &str) -> WebhookMessage {
    let color = impact_color(incident.impact.as_deref(), &incident.status);
    let status_label = format_status(&incident.status);
    let emoji = status_emoji(&incident.status);

    let mut fields = vec![EmbedField {
        name: "Status".to_string(),
        value: format!("{} {}", emoji, status_label),
        inline: true,
    }];

    if let Some(impact) = &incident.impact {
        fields.push(EmbedField {
            name: "Impact".to_string(),
            value: impact.replace('_', " ").to_string(),
            inline: true,
        });
    }

    if let Some(created_at) = &incident.created_at {
        fields.push(EmbedField {
            name: "Opened".to_string(),
            value: format!("<t:{}:R>", parse_unix(created_at)),
            inline: true,
        });
    }

    if let Some(resolved_at) = &incident.resolved_at {
        fields.push(EmbedField {
            name: "Resolved".to_string(),
            value: format!("<t:{}:R>", parse_unix(resolved_at)),
            inline: true,
        });
    }

    let description = incident
        .latest_update_body()
        .filter(|b| !b.is_empty())
        .or_else(|| incident.body.as_deref().filter(|b| !b.is_empty()))
        .unwrap_or("No details provided.")
        .to_string();

    let title = format!("{} Claude Status Incident: {}", emoji, incident.name);

    WebhookMessage {
        embeds: vec![Embed {
            title,
            description,
            color,
            url: incident.shortlink.clone(),
            fields,
            footer: default_footer(),
            timestamp: now.to_string(),
        }],
        username: "Claude Status".to_string(),
        avatar_url: CLAUDE_AVATAR_URL.to_string(),
    }
}

fn build_component_message(
    component: &Component,
    update: Option<&ComponentUpdate>,
    now: &str,
) -> WebhookMessage {
    let color = component_status_color(&component.status);
    let emoji = status_emoji(&component.status);
    let new_status = format_status(&component.status);

    let mut description = format!("**{}** is now **{}**.", component.name, new_status);

    if let Some(upd) = update {
        if let (Some(old), Some(new)) = (&upd.old_status, &upd.new_status) {
            description = format!(
                "**{}** changed from **{}** {} to **{}** {}.",
                component.name,
                format_status(old),
                status_emoji(old),
                format_status(new),
                status_emoji(new),
            );
        }
    }

    WebhookMessage {
        embeds: vec![Embed {
            title: format!("{} Claude Component Update", emoji),
            description,
            color,
            url: Some("https://status.claude.ai".to_string()),
            fields: vec![],
            footer: default_footer(),
            timestamp: now.to_string(),
        }],
        username: "Claude Status".to_string(),
        avatar_url: CLAUDE_AVATAR_URL.to_string(),
    }
}

fn default_footer() -> EmbedFooter {
    EmbedFooter {
        text: "status.claude.ai".to_string(),
        icon_url: CLAUDE_AVATAR_URL.to_string(),
    }
}

fn parse_unix(s: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.timestamp())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fegod_discord::discord::{
        COLOR_IDENTIFIED, COLOR_MAJOR_OUTAGE, COLOR_MONITORING, COLOR_RESOLVED,
    };

    const NOW: &str = "2026-07-09T12:00:00+00:00";

    fn incident(json: &str) -> Incident {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn parse_unix_valid_rfc3339() {
        // 2021-01-01T00:00:00Z == 1609459200
        assert_eq!(parse_unix("2021-01-01T00:00:00Z"), 1_609_459_200);
        // Offset is respected.
        assert_eq!(
            parse_unix("2021-01-01T00:00:00+00:00"),
            parse_unix("2021-01-01T01:00:00+01:00")
        );
    }

    #[test]
    fn parse_unix_invalid_returns_zero() {
        assert_eq!(parse_unix(""), 0);
        assert_eq!(parse_unix("not a date"), 0);
        assert_eq!(parse_unix("2021-01-01"), 0);
    }

    #[test]
    fn incident_color_prefers_status_over_impact() {
        // resolved wins even with a critical impact.
        let inc = incident(r#"{"id":"i","name":"n","status":"resolved","impact":"critical"}"#);
        assert_eq!(
            build_incident_message(&inc, NOW).embeds[0].color,
            COLOR_RESOLVED
        );

        // A known status maps to its own color, ignoring impact.
        let inc = incident(r#"{"id":"i","name":"n","status":"monitoring","impact":"critical"}"#);
        assert_eq!(
            build_incident_message(&inc, NOW).embeds[0].color,
            COLOR_MONITORING
        );
    }

    #[test]
    fn incident_color_falls_back_to_impact_for_unknown_status() {
        let inc = incident(r#"{"id":"i","name":"n","status":"weird","impact":"critical"}"#);
        assert_eq!(
            build_incident_message(&inc, NOW).embeds[0].color,
            COLOR_MAJOR_OUTAGE
        );
    }

    #[test]
    fn incident_description_prefers_latest_update_then_body() {
        // latest update body wins over the top-level body.
        let inc = incident(
            r#"{"id":"i","name":"n","status":"identified","body":"top body",
                "incident_updates":[{"id":"u","status":"identified","body":"update body"}]}"#,
        );
        let msg = build_incident_message(&inc, NOW);
        assert_eq!(msg.embeds[0].description, "update body");
        assert_eq!(msg.embeds[0].color, COLOR_IDENTIFIED);

        // Falls back to top-level body when there is no update.
        let inc = incident(r#"{"id":"i","name":"n","status":"identified","body":"top body"}"#);
        assert_eq!(
            build_incident_message(&inc, NOW).embeds[0].description,
            "top body"
        );

        // Falls back to placeholder when neither is present.
        let inc = incident(r#"{"id":"i","name":"n","status":"identified"}"#);
        assert_eq!(
            build_incident_message(&inc, NOW).embeds[0].description,
            "No details provided."
        );
    }

    #[test]
    fn incident_fields_include_opened_and_resolved_timestamps() {
        let inc = incident(
            r#"{"id":"i","name":"n","status":"resolved","impact":"minor",
                "created_at":"2021-01-01T00:00:00Z","resolved_at":"2021-01-01T01:00:00Z"}"#,
        );
        let msg = build_incident_message(&inc, NOW);
        let names: Vec<&str> = msg.embeds[0]
            .fields
            .iter()
            .map(|f| f.name.as_str())
            .collect();
        assert!(names.contains(&"Status"));
        assert!(names.contains(&"Impact"));
        assert!(names.contains(&"Opened"));
        assert!(names.contains(&"Resolved"));
    }

    #[test]
    fn component_message_renders_transition_when_update_present() {
        let component: Component =
            serde_json::from_str(r#"{"id":"c","name":"Console","status":"major_outage"}"#).unwrap();
        let update: ComponentUpdate =
            serde_json::from_str(r#"{"old_status":"operational","new_status":"major_outage"}"#)
                .unwrap();
        let msg = build_component_message(&component, Some(&update), NOW);
        let desc = &msg.embeds[0].description;
        assert!(desc.contains("Operational"));
        assert!(desc.contains("Major Outage"));
        assert!(desc.contains("changed from"));
    }

    #[test]
    fn component_message_without_update_shows_current_status() {
        let component: Component =
            serde_json::from_str(r#"{"id":"c","name":"Console","status":"operational"}"#).unwrap();
        let msg = build_component_message(&component, None, NOW);
        assert_eq!(
            msg.embeds[0].description,
            "**Console** is now **Operational**."
        );
    }
}
