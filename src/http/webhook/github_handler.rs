use axum::{body::Bytes, extract::State, http::HeaderMap, http::StatusCode, routing::post, Router};
use chrono::Utc;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::time::{Duration, Instant};
use utoipa::OpenApi;

use crate::discord::{Embed, EmbedField, EmbedFooter, WebhookMessage};
use crate::types::github::{IssuePayload, PrPayload};
use crate::AppState;

const DELIVERY_TTL: Duration = Duration::from_secs(60);

pub fn routes() -> Router<AppState> {
    Router::new().route("/webhook/github", post(handle_github_webhook))
}

#[derive(OpenApi)]
#[openapi(
    paths(handle_github_webhook),
    tags((name = "Webhooks", description = "Incoming status-provider webhooks")),
)]
pub struct ApiDoc;

#[utoipa::path(
    post,
    path = "/webhook/github",
    params(
        ("x-github-event" = String, Header, description = "GitHub event type (`issues`, `pull_request`, `ping`)"),
        ("x-hub-signature-256" = Option<String>, Header, description = "HMAC-SHA256 hex digest of the payload prefixed with `sha256=`"),
    ),
    responses(
        (status = 200, description = "Event received and processed"),
        (status = 400, description = "Missing or invalid `x-github-event` header or payload"),
        (status = 401, description = "Signature verification failed"),
        (status = 500, description = "Failed to forward event to Discord"),
    ),
    tag = "Webhooks"
)]
pub async fn handle_github_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    // Deduplicate by X-GitHub-Delivery ID (guards against double-registered webhooks).
    if let Some(delivery_id) = headers
        .get("x-github-delivery")
        .and_then(|v| v.to_str().ok())
    {
        let mut seen = state.seen_deliveries.lock().unwrap();
        let now = Instant::now();
        // Evict expired entries lazily.
        seen.retain(|_, ts| now.duration_since(*ts) < DELIVERY_TTL);
        if seen.contains_key(delivery_id) {
            tracing::warn!("Duplicate GitHub delivery {} — dropping", delivery_id);
            return StatusCode::OK;
        }
        seen.insert(delivery_id.to_string(), now);
    }

    if let Some(secret) = &state.github_webhook_secret {
        let sig = headers
            .get("x-hub-signature-256")
            .and_then(|v| v.to_str().ok());
        if !verify_signature(&body, secret, sig) {
            tracing::warn!("GitHub webhook signature verification failed");
            return StatusCode::UNAUTHORIZED;
        }
    }

    let Some(webhook_url) = &state.github_webhook_url else {
        return StatusCode::OK;
    };

    let event_type = match headers.get("x-github-event").and_then(|v| v.to_str().ok()) {
        Some(t) => t,
        None => return StatusCode::BAD_REQUEST,
    };

    let now = Utc::now().to_rfc3339();

    let message = match event_type {
        "ping" => {
            tracing::info!("GitHub webhook ping received");
            return StatusCode::OK;
        }
        "pull_request" => match serde_json::from_slice::<PrPayload>(&body) {
            Ok(p) => build_pr_message(&p, &now),
            Err(e) => {
                tracing::error!("Failed to parse pull_request payload: {}", e);
                return StatusCode::BAD_REQUEST;
            }
        },
        "issues" => match serde_json::from_slice::<IssuePayload>(&body) {
            Ok(p) => build_issue_message(&p, &now),
            Err(e) => {
                tracing::error!("Failed to parse issues payload: {}", e);
                return StatusCode::BAD_REQUEST;
            }
        },
        other => {
            tracing::debug!("Ignoring GitHub event type: {}", other);
            return StatusCode::OK;
        }
    };

    let Some(message) = message else {
        return StatusCode::OK;
    };

    tracing::info!("Received GitHub {} event", event_type);
    tracing::info!("Len of Embed Messages: {}", message.embeds.len());
    tracing::info!("Forwarding GitHub {} event to Discord webhook", event_type);

    if let Err(e) = crate::discord::send_webhook(&state.client, webhook_url, &message).await {
        tracing::error!("Failed to send GitHub status Discord notification: {}", e);
        return StatusCode::INTERNAL_SERVER_ERROR;
    }

    tracing::info!("GitHub {} notification sent to Discord", event_type);
    StatusCode::OK
}

// ── Pull request embeds ───────────────────────────────────────────────────────

fn build_pr_message(payload: &PrPayload, now: &str) -> Option<WebhookMessage> {
    let pr = &payload.pull_request;
    let repo = &payload.repository;

    let (emoji, label, color) = match payload.action.as_str() {
        "opened" if pr.draft => ("📝", "Draft PR opened", 0x6E7681_u32),
        "opened" => ("🔀", "PR opened", 0x0075DB_u32),
        "ready_for_review" => ("🔀", "PR ready for review", 0x0075DB_u32),
        "reopened" => ("🔄", "PR reopened", 0x58A6FF_u32),
        "closed" if pr.merged.unwrap_or(false) => ("✅", "PR merged", 0x6F42C1_u32),
        "closed" => ("❌", "PR closed", 0x6E7681_u32),
        _ => return None,
    };

    let description = truncate(
        pr.body.as_deref().unwrap_or("_No description provided._"),
        300,
    );

    Some(WebhookMessage {
        embeds: vec![Embed {
            title: format!("{} {} #{}: {}", emoji, label, pr.number, pr.title),
            description,
            color,
            url: Some(pr.html_url.clone()),
            fields: vec![
                EmbedField {
                    name: "Repository".to_string(),
                    value: format!("[{}]({})", repo.full_name, repo.html_url),
                    inline: true,
                },
                EmbedField {
                    name: "Author".to_string(),
                    value: format!("[{}]({})", pr.user.login, pr.user.html_url),
                    inline: true,
                },
                EmbedField {
                    name: "Branch".to_string(),
                    value: format!("`{}` → `{}`", pr.head.ref_name, pr.base.ref_name),
                    inline: true,
                },
            ],
            footer: github_footer(),
            timestamp: now.to_string(),
        }],
        username: "GitHub".to_string(),
        avatar_url: "https://github.githubassets.com/images/modules/logos_page/GitHub-Mark.png"
            .to_string(),
    })
}

// ── Issue embeds ──────────────────────────────────────────────────────────────

fn build_issue_message(payload: &IssuePayload, now: &str) -> Option<WebhookMessage> {
    let issue = &payload.issue;
    let repo = &payload.repository;

    // PRs fire both `pull_request` and `issues` events; skip the duplicate.
    if issue.is_pull_request() {
        return None;
    }

    let (emoji, label, color) = match payload.action.as_str() {
        "opened" => ("🐛", "Issue opened", 0xE6A817_u32),
        "reopened" => ("🔄", "Issue reopened", 0xF39C12_u32),
        "closed" => ("✅", "Issue closed", 0x2ECC71_u32),
        _ => return None,
    };

    let description = truncate(
        issue
            .body
            .as_deref()
            .unwrap_or("_No description provided._"),
        300,
    );

    let labels_text = if issue.labels.is_empty() {
        "_None_".to_string()
    } else {
        issue
            .labels
            .iter()
            .map(|l| format!("`{}`", l.name))
            .collect::<Vec<_>>()
            .join(" ")
    };

    Some(WebhookMessage {
        embeds: vec![Embed {
            title: format!("{} {} #{}: {}", emoji, label, issue.number, issue.title),
            description,
            color,
            url: Some(issue.html_url.clone()),
            fields: vec![
                EmbedField {
                    name: "Repository".to_string(),
                    value: format!("[{}]({})", repo.full_name, repo.html_url),
                    inline: true,
                },
                EmbedField {
                    name: "Author".to_string(),
                    value: format!("[{}]({})", issue.user.login, issue.user.html_url),
                    inline: true,
                },
                EmbedField {
                    name: "Labels".to_string(),
                    value: labels_text,
                    inline: true,
                },
            ],
            footer: github_footer(),
            timestamp: now.to_string(),
        }],
        username: "GitHub".to_string(),
        avatar_url: "https://github.githubassets.com/images/modules/logos_page/GitHub-Mark.png"
            .to_string(),
    })
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn github_footer() -> EmbedFooter {
    EmbedFooter {
        text: "github.com".to_string(),
        icon_url: "https://github.githubassets.com/images/modules/logos_page/GitHub-Mark.png"
            .to_string(),
    }
}

fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max_chars).collect::<String>())
    }
}

fn verify_signature(body: &[u8], secret: &str, header: Option<&str>) -> bool {
    let Some(hex_sig) = header.and_then(|h| h.strip_prefix("sha256=")) else {
        return false;
    };
    let Ok(sig_bytes) = decode_hex(hex_sig) else {
        return false;
    };
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key size");
    mac.update(body);
    mac.verify_slice(&sig_bytes).is_ok()
}

fn decode_hex(s: &str) -> Result<Vec<u8>, ()> {
    if s.len() % 2 != 0 {
        return Err(());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| ()))
        .collect()
}
