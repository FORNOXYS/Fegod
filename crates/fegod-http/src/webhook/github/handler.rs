use axum::{body::Bytes, extract::State, http::HeaderMap, http::StatusCode};
use chrono::Utc;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::time::{Duration, Instant};

use super::dto::{
    CreatePayload, DeletePayload, ForkPayload, IssuePayload, PrPayload, PullRequestReviewPayload,
    PushPayload, ReleasePayload, WatchPayload,
};
use fegod_discord::discord::{Embed, EmbedField, EmbedFooter, WebhookMessage};

use crate::AppState;

const DELIVERY_TTL: Duration = Duration::from_secs(60);
const GITHUB_AVATAR_URL: &str =
    "https://github.githubassets.com/images/modules/logos_page/GitHub-Mark.png";

#[utoipa::path(
    post,
    path = "/webhook/github",
    params(
        ("x-github-event" = String, Header, description = "GitHub event type (`issues`, `pull_request`, `push`, `release`, `watch`, `fork`, `create`, `delete`, `pull_request_review`, `ping`)"),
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
pub(super) async fn handle_github_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    tracing::debug!("POST /webhook/github ({} bytes)", body.len());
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
        "push" => match serde_json::from_slice::<PushPayload>(&body) {
            Ok(p) => build_push_message(&p, &now),
            Err(e) => {
                tracing::error!("Failed to parse push payload: {}", e);
                return StatusCode::BAD_REQUEST;
            }
        },
        "release" => match serde_json::from_slice::<ReleasePayload>(&body) {
            Ok(p) => build_release_message(&p, &now),
            Err(e) => {
                tracing::error!("Failed to parse release payload: {}", e);
                return StatusCode::BAD_REQUEST;
            }
        },
        "watch" => match serde_json::from_slice::<WatchPayload>(&body) {
            Ok(p) => build_watch_message(&p, &now),
            Err(e) => {
                tracing::error!("Failed to parse watch payload: {}", e);
                return StatusCode::BAD_REQUEST;
            }
        },
        "fork" => match serde_json::from_slice::<ForkPayload>(&body) {
            Ok(p) => build_fork_message(&p, &now),
            Err(e) => {
                tracing::error!("Failed to parse fork payload: {}", e);
                return StatusCode::BAD_REQUEST;
            }
        },
        "create" => match serde_json::from_slice::<CreatePayload>(&body) {
            Ok(p) => build_create_message(&p, &now),
            Err(e) => {
                tracing::error!("Failed to parse create payload: {}", e);
                return StatusCode::BAD_REQUEST;
            }
        },
        "delete" => match serde_json::from_slice::<DeletePayload>(&body) {
            Ok(p) => build_delete_message(&p, &now),
            Err(e) => {
                tracing::error!("Failed to parse delete payload: {}", e);
                return StatusCode::BAD_REQUEST;
            }
        },
        "pull_request_review" => match serde_json::from_slice::<PullRequestReviewPayload>(&body) {
            Ok(p) => build_pr_review_message(&p, &now),
            Err(e) => {
                tracing::error!("Failed to parse pull_request_review payload: {}", e);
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

    tracing::info!("Forwarding GitHub {} event to Discord webhook", event_type);
    tracing::debug!("Embed count: {}", message.embeds.len());

    if let Err(e) = fegod_discord::discord::send_webhook(&state.client, webhook_url, &message).await
    {
        tracing::error!("Failed to send GitHub status Discord notification: {}", e);
        return StatusCode::INTERNAL_SERVER_ERROR;
    }

    tracing::info!("GitHub {} notification sent to Discord", event_type);
    StatusCode::OK
}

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
        avatar_url: GITHUB_AVATAR_URL.to_string(),
    })
}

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
        avatar_url: GITHUB_AVATAR_URL.to_string(),
    })
}

fn build_push_message(payload: &PushPayload, now: &str) -> Option<WebhookMessage> {
    // Branch deletions arrive as push events with after == all zeros; skip them.
    if payload.after.chars().all(|c| c == '0') {
        return None;
    }
    // Skip tag pushes — covered by create/release events.
    if payload.ref_name.starts_with("refs/tags/") {
        return None;
    }
    let commit_count = payload.commits.len();
    if commit_count == 0 {
        return None;
    }

    let branch = payload
        .ref_name
        .strip_prefix("refs/heads/")
        .unwrap_or(&payload.ref_name);

    let preview_lines = payload
        .commits
        .iter()
        .take(3)
        .map(|c| {
            let short_id = &c.id[..c.id.len().min(7)];
            let first_line = c.message.lines().next().unwrap_or(&c.message);
            format!("[`{}`]({}) {}", short_id, c.url, truncate(first_line, 60))
        })
        .collect::<Vec<_>>()
        .join("\n");

    let description = if commit_count > 3 {
        format!("{}\n_…and {} more_", preview_lines, commit_count - 3)
    } else {
        preview_lines
    };

    Some(WebhookMessage {
        embeds: vec![Embed {
            title: format!(
                "📦 {} pushed {} commit{} to `{}`",
                payload.pusher.name,
                commit_count,
                if commit_count == 1 { "" } else { "s" },
                branch
            ),
            description,
            color: 0x0075DB_u32,
            url: Some(payload.compare.clone()),
            fields: vec![
                EmbedField {
                    name: "Repository".to_string(),
                    value: format!(
                        "[{}]({})",
                        payload.repository.full_name, payload.repository.html_url
                    ),
                    inline: true,
                },
                EmbedField {
                    name: "Branch".to_string(),
                    value: format!("`{}`", branch),
                    inline: true,
                },
                EmbedField {
                    name: "Commits".to_string(),
                    value: commit_count.to_string(),
                    inline: true,
                },
            ],
            footer: github_footer(),
            timestamp: now.to_string(),
        }],
        username: "GitHub".to_string(),
        avatar_url: GITHUB_AVATAR_URL.to_string(),
    })
}

fn build_release_message(payload: &ReleasePayload, now: &str) -> Option<WebhookMessage> {
    let release = &payload.release;
    let repo = &payload.repository;

    let (emoji, label, color) = match payload.action.as_str() {
        "created" if release.draft => ("📋", "Release draft created", 0x6E7681_u32),
        "created" if release.prerelease => ("🧪", "Pre-release created", 0xF39C12_u32),
        "created" => ("🚀", "Release created", 0x2ECC71_u32),
        "prereleased" => ("🧪", "Pre-release published", 0xF39C12_u32),
        "published" if release.prerelease => ("🧪", "Pre-release published", 0xF39C12_u32),
        "published" => ("🚀", "Release published", 0x2ECC71_u32),
        "deleted" => ("🗑️", "Release deleted", 0xE74C3C_u32),
        _ => return None,
    };

    let description = truncate(
        release.body.as_deref().unwrap_or("_No release notes._"),
        300,
    );

    let display_name = release.name.as_deref().unwrap_or(&release.tag_name);

    Some(WebhookMessage {
        embeds: vec![Embed {
            title: format!("{} {} — {}", emoji, label, display_name),
            description,
            color,
            url: Some(release.html_url.clone()),
            fields: vec![
                EmbedField {
                    name: "Repository".to_string(),
                    value: format!("[{}]({})", repo.full_name, repo.html_url),
                    inline: true,
                },
                EmbedField {
                    name: "Tag".to_string(),
                    value: format!("`{}`", release.tag_name),
                    inline: true,
                },
                EmbedField {
                    name: "Author".to_string(),
                    value: format!("[{}]({})", release.author.login, release.author.html_url),
                    inline: true,
                },
            ],
            footer: github_footer(),
            timestamp: now.to_string(),
        }],
        username: "GitHub".to_string(),
        avatar_url: GITHUB_AVATAR_URL.to_string(),
    })
}

fn build_watch_message(payload: &WatchPayload, now: &str) -> Option<WebhookMessage> {
    if payload.action != "started" {
        return None;
    }
    let repo = &payload.repository;
    let sender = &payload.sender;

    Some(WebhookMessage {
        embeds: vec![Embed {
            title: format!("⭐ {} starred {}", sender.login, repo.full_name),
            description: String::new(),
            color: 0xF1C40F_u32,
            url: Some(repo.html_url.clone()),
            fields: vec![
                EmbedField {
                    name: "Repository".to_string(),
                    value: format!("[{}]({})", repo.full_name, repo.html_url),
                    inline: true,
                },
                EmbedField {
                    name: "User".to_string(),
                    value: format!("[{}]({})", sender.login, sender.html_url),
                    inline: true,
                },
            ],
            footer: github_footer(),
            timestamp: now.to_string(),
        }],
        username: "GitHub".to_string(),
        avatar_url: GITHUB_AVATAR_URL.to_string(),
    })
}

fn build_fork_message(payload: &ForkPayload, now: &str) -> Option<WebhookMessage> {
    let repo = &payload.repository;
    let sender = &payload.sender;
    let forkee = &payload.forkee;

    Some(WebhookMessage {
        embeds: vec![Embed {
            title: format!("🍴 {} forked {}", sender.login, repo.full_name),
            description: String::new(),
            color: 0x9B59B6_u32,
            url: Some(forkee.html_url.clone()),
            fields: vec![
                EmbedField {
                    name: "Original".to_string(),
                    value: format!("[{}]({})", repo.full_name, repo.html_url),
                    inline: true,
                },
                EmbedField {
                    name: "Fork".to_string(),
                    value: format!("[{}]({})", forkee.full_name, forkee.html_url),
                    inline: true,
                },
                EmbedField {
                    name: "User".to_string(),
                    value: format!("[{}]({})", sender.login, sender.html_url),
                    inline: true,
                },
            ],
            footer: github_footer(),
            timestamp: now.to_string(),
        }],
        username: "GitHub".to_string(),
        avatar_url: GITHUB_AVATAR_URL.to_string(),
    })
}

fn build_create_message(payload: &CreatePayload, now: &str) -> Option<WebhookMessage> {
    let (emoji, label) = match payload.ref_type.as_str() {
        "branch" => ("🌿", "Branch created"),
        "tag" => ("🏷️", "Tag created"),
        _ => return None,
    };

    Some(WebhookMessage {
        embeds: vec![Embed {
            title: format!("{} {} — `{}`", emoji, label, payload.ref_name),
            description: String::new(),
            color: 0x2ECC71_u32,
            url: None,
            fields: vec![
                EmbedField {
                    name: "Repository".to_string(),
                    value: format!(
                        "[{}]({})",
                        payload.repository.full_name, payload.repository.html_url
                    ),
                    inline: true,
                },
                EmbedField {
                    name: "Created by".to_string(),
                    value: format!("[{}]({})", payload.sender.login, payload.sender.html_url),
                    inline: true,
                },
            ],
            footer: github_footer(),
            timestamp: now.to_string(),
        }],
        username: "GitHub".to_string(),
        avatar_url: GITHUB_AVATAR_URL.to_string(),
    })
}

fn build_delete_message(payload: &DeletePayload, now: &str) -> Option<WebhookMessage> {
    let (emoji, label) = match payload.ref_type.as_str() {
        "branch" => ("🗑️", "Branch deleted"),
        "tag" => ("🗑️", "Tag deleted"),
        _ => return None,
    };

    Some(WebhookMessage {
        embeds: vec![Embed {
            title: format!("{} {} — `{}`", emoji, label, payload.ref_name),
            description: String::new(),
            color: 0xE74C3C_u32,
            url: None,
            fields: vec![
                EmbedField {
                    name: "Repository".to_string(),
                    value: format!(
                        "[{}]({})",
                        payload.repository.full_name, payload.repository.html_url
                    ),
                    inline: true,
                },
                EmbedField {
                    name: "Deleted by".to_string(),
                    value: format!("[{}]({})", payload.sender.login, payload.sender.html_url),
                    inline: true,
                },
            ],
            footer: github_footer(),
            timestamp: now.to_string(),
        }],
        username: "GitHub".to_string(),
        avatar_url: GITHUB_AVATAR_URL.to_string(),
    })
}

fn build_pr_review_message(
    payload: &PullRequestReviewPayload,
    now: &str,
) -> Option<WebhookMessage> {
    if payload.action != "submitted" {
        return None;
    }
    let review = &payload.review;
    let pr = &payload.pull_request;
    let repo = &payload.repository;

    let (emoji, label, color) = match review.state.as_str() {
        "approved" => ("✅", "PR approved", 0x2ECC71_u32),
        "changes_requested" => ("❌", "Changes requested", 0xE74C3C_u32),
        "commented" => ("💬", "PR reviewed", 0x6E7681_u32),
        _ => return None,
    };

    let description = review
        .body
        .as_deref()
        .map(|b| truncate(b, 200))
        .unwrap_or_default();

    Some(WebhookMessage {
        embeds: vec![Embed {
            title: format!("{} {} — #{}: {}", emoji, label, pr.number, pr.title),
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
                    name: "Reviewer".to_string(),
                    value: format!("[{}]({})", review.user.login, review.user.html_url),
                    inline: true,
                },
                EmbedField {
                    name: "View Review".to_string(),
                    value: format!("[Open review]({})", review.html_url),
                    inline: true,
                },
            ],
            footer: github_footer(),
            timestamp: now.to_string(),
        }],
        username: "GitHub".to_string(),
        avatar_url: GITHUB_AVATAR_URL.to_string(),
    })
}

fn github_footer() -> EmbedFooter {
    EmbedFooter {
        text: "github.com".to_string(),
        icon_url: GITHUB_AVATAR_URL.to_string(),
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
