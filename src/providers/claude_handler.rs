use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use chrono::Utc;
use tracing::{error, info};
use utoipa::OpenApi;

use crate::providers::claude::{
    Component, ComponentUpdate, Incident, IncidentUpdate, Meta, Page, WebhookPayload,
};
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/webhook/claude", post(claude_status_webhook))
    // Add new Claude routes here if needed
}

#[derive(OpenApi)]
#[openapi(
    paths(claude_status_webhook),
    components(schemas(
        WebhookPayload, Meta, Page,
        Incident, IncidentUpdate,
        Component, ComponentUpdate,
    )),
    tags((name = "Webhooks", description = "Incoming status-provider webhooks")),
)]
pub struct ApiDoc;

use crate::discord::{
    self, component_status_color, format_status, impact_color, status_emoji, Embed, EmbedField,
    EmbedFooter, WebhookMessage,
};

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
pub async fn claude_status_webhook(
    State(state): State<AppState>,
    Json(payload): Json<WebhookPayload>,
) -> StatusCode {
    info!("Received status.claude.ai webhook");

    let now = Utc::now().to_rfc3339();

    let message = if let Some(incident) = &payload.incident {
        build_incident_message(incident, &now)
    } else if let Some(component) = &payload.component {
        let update = payload.component_update.as_ref();
        build_component_message(component, update, &now)
    } else {
        info!("Unknown webhook payload, skipping");
        return StatusCode::OK;
    };

    if let Err(e) =
        discord::send_webhook(&state.client, &state.claude_status_webhook_url, &message).await
    {
        error!("Failed to send Discord webhook: {}", e);
        return StatusCode::INTERNAL_SERVER_ERROR;
    }

    info!("Discord webhook sent successfully");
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
        avatar_url: "https://cdn.brandfetch.io/idmJWF3N6i/theme/dark/symbol.png".to_string(),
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
        avatar_url: "https://cdn.brandfetch.io/idmJWF3N6i/theme/dark/symbol.png".to_string(),
    }
}

fn default_footer() -> EmbedFooter {
    EmbedFooter {
        text: "status.claude.ai".to_string(),
        icon_url: "https://cdn.brandfetch.io/idmJWF3N6i/theme/dark/symbol.png".to_string(),
    }
}

fn parse_unix(s: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.timestamp())
        .unwrap_or(0)
}
