use axum::{body::Bytes, extract::State, http::HeaderMap, http::StatusCode};
use chrono::Utc;
use std::time::{Duration, Instant};

use super::dto::{
    CreatePayload, DeletePayload, ForkPayload, GitHubRepository, IssuePayload, PrPayload,
    PullRequestReviewPayload, PushPayload, ReleasePayload, WatchPayload,
};
use super::signature::verify_signature;
use fegod_discord::discord::{Embed, EmbedField, EmbedFooter, WebhookMessage};

use crate::AppState;

const DELIVERY_TTL: Duration = Duration::from_secs(60);
const GITHUB_AVATAR_URL: &str =
    "https://github.githubassets.com/images/modules/logos_page/GitHub-Mark.png";

#[utoipa::path(
    post,
    path = "/webhook/github",
    request_body(content = String, description = "Raw GitHub webhook payload (JSON)"),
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
    {
        let mut seen = state.seen_deliveries.lock().unwrap();
        let now = Instant::now();
        // Evict expired entries lazily — always, so eviction never depends on
        // whether this particular request carried the delivery header.
        seen.retain(|_, ts| now.duration_since(*ts) < DELIVERY_TTL);
        if let Some(delivery_id) = headers
            .get("x-github-delivery")
            .and_then(|v| v.to_str().ok())
        {
            if seen.contains_key(delivery_id) {
                tracing::warn!("Duplicate GitHub delivery {} — dropping", delivery_id);
                return StatusCode::OK;
            }
            seen.insert(delivery_id.to_string(), now);
        }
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

    // Parse the body into the event's payload type and hand it to its builder,
    // short-circuiting with 400 on a malformed payload. Each arm differs only in
    // payload type and builder, so a local macro keeps the dispatch one line each.
    macro_rules! build {
        ($ty:ty, $builder:path) => {
            match serde_json::from_slice::<$ty>(&body) {
                Ok(p) => $builder(&p, &now),
                Err(e) => {
                    tracing::error!("Failed to parse {} payload: {}", event_type, e);
                    return StatusCode::BAD_REQUEST;
                }
            }
        };
    }

    let message = match event_type {
        "ping" => {
            tracing::info!("GitHub webhook ping received");
            return StatusCode::OK;
        }
        "pull_request" => build!(PrPayload, build_pr_message),
        "issues" => build!(IssuePayload, build_issue_message),
        "push" => build!(PushPayload, build_push_message),
        "release" => build!(ReleasePayload, build_release_message),
        "watch" => build!(WatchPayload, build_watch_message),
        "fork" => build!(ForkPayload, build_fork_message),
        "create" => build!(CreatePayload, build_create_message),
        "delete" => build!(DeletePayload, build_delete_message),
        "pull_request_review" => build!(PullRequestReviewPayload, build_pr_review_message),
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

// ── Embed construction helpers ──────────────────────────────────────────────

/// Wrap a single embed in the standard GitHub `WebhookMessage` envelope
/// (username, avatar, footer, timestamp) so builders only supply what differs.
fn github_message(
    title: String,
    description: String,
    color: u32,
    url: Option<String>,
    fields: Vec<EmbedField>,
    now: &str,
) -> WebhookMessage {
    WebhookMessage {
        embeds: vec![Embed {
            title,
            description,
            color,
            url,
            fields,
            footer: github_footer(),
            timestamp: now.to_string(),
        }],
        username: "GitHub".to_string(),
        avatar_url: GITHUB_AVATAR_URL.to_string(),
    }
}

/// An inline `[text](url)` markdown-link field.
fn link_field(name: &str, text: &str, url: &str) -> EmbedField {
    EmbedField {
        name: name.to_string(),
        value: format!("[{}]({})", text, url),
        inline: true,
    }
}

/// An inline plain-value field.
fn text_field(name: &str, value: String) -> EmbedField {
    EmbedField {
        name: name.to_string(),
        value,
        inline: true,
    }
}

/// The `Repository` link field shared by most events.
fn repo_field(repo: &GitHubRepository) -> EmbedField {
    link_field("Repository", &repo.full_name, &repo.html_url)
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

    Some(github_message(
        format!("{} {} #{}: {}", emoji, label, pr.number, pr.title),
        description,
        color,
        Some(pr.html_url.clone()),
        vec![
            repo_field(repo),
            link_field("Author", &pr.user.login, &pr.user.html_url),
            text_field(
                "Branch",
                format!("`{}` → `{}`", pr.head.ref_name, pr.base.ref_name),
            ),
        ],
        now,
    ))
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

    Some(github_message(
        format!("{} {} #{}: {}", emoji, label, issue.number, issue.title),
        description,
        color,
        Some(issue.html_url.clone()),
        vec![
            repo_field(repo),
            link_field("Author", &issue.user.login, &issue.user.html_url),
            text_field("Labels", labels_text),
        ],
        now,
    ))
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

    Some(github_message(
        format!(
            "📦 {} pushed {} commit{} to `{}`",
            payload.pusher.name,
            commit_count,
            if commit_count == 1 { "" } else { "s" },
            branch
        ),
        description,
        0x0075DB_u32,
        Some(payload.compare.clone()),
        vec![
            repo_field(&payload.repository),
            text_field("Branch", format!("`{}`", branch)),
            text_field("Commits", commit_count.to_string()),
        ],
        now,
    ))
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

    Some(github_message(
        format!("{} {} — {}", emoji, label, display_name),
        description,
        color,
        Some(release.html_url.clone()),
        vec![
            repo_field(repo),
            text_field("Tag", format!("`{}`", release.tag_name)),
            link_field("Author", &release.author.login, &release.author.html_url),
        ],
        now,
    ))
}

fn build_watch_message(payload: &WatchPayload, now: &str) -> Option<WebhookMessage> {
    if payload.action != "started" {
        return None;
    }
    let repo = &payload.repository;
    let sender = &payload.sender;

    Some(github_message(
        format!("⭐ {} starred {}", sender.login, repo.full_name),
        String::new(),
        0xF1C40F_u32,
        Some(repo.html_url.clone()),
        vec![
            repo_field(repo),
            link_field("User", &sender.login, &sender.html_url),
        ],
        now,
    ))
}

fn build_fork_message(payload: &ForkPayload, now: &str) -> Option<WebhookMessage> {
    let repo = &payload.repository;
    let sender = &payload.sender;
    let forkee = &payload.forkee;

    Some(github_message(
        format!("🍴 {} forked {}", sender.login, repo.full_name),
        String::new(),
        0x9B59B6_u32,
        Some(forkee.html_url.clone()),
        vec![
            link_field("Original", &repo.full_name, &repo.html_url),
            link_field("Fork", &forkee.full_name, &forkee.html_url),
            link_field("User", &sender.login, &sender.html_url),
        ],
        now,
    ))
}

fn build_create_message(payload: &CreatePayload, now: &str) -> Option<WebhookMessage> {
    let (emoji, label) = match payload.ref_type.as_str() {
        "branch" => ("🌿", "Branch created"),
        "tag" => ("🏷️", "Tag created"),
        _ => return None,
    };

    Some(github_message(
        format!("{} {} — `{}`", emoji, label, payload.ref_name),
        String::new(),
        0x2ECC71_u32,
        None,
        vec![
            repo_field(&payload.repository),
            link_field(
                "Created by",
                &payload.sender.login,
                &payload.sender.html_url,
            ),
        ],
        now,
    ))
}

fn build_delete_message(payload: &DeletePayload, now: &str) -> Option<WebhookMessage> {
    let (emoji, label) = match payload.ref_type.as_str() {
        "branch" => ("🗑️", "Branch deleted"),
        "tag" => ("🗑️", "Tag deleted"),
        _ => return None,
    };

    Some(github_message(
        format!("{} {} — `{}`", emoji, label, payload.ref_name),
        String::new(),
        0xE74C3C_u32,
        None,
        vec![
            repo_field(&payload.repository),
            link_field(
                "Deleted by",
                &payload.sender.login,
                &payload.sender.html_url,
            ),
        ],
        now,
    ))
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

    Some(github_message(
        format!("{} {} — #{}: {}", emoji, label, pr.number, pr.title),
        description,
        color,
        Some(pr.html_url.clone()),
        vec![
            repo_field(repo),
            link_field("Reviewer", &review.user.login, &review.user.html_url),
            text_field("View Review", format!("[Open review]({})", review.html_url)),
        ],
        now,
    ))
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // ── truncate ────────────────────────────────────────────────────────────

    #[test]
    fn truncate_shorter_than_max_is_unchanged() {
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("hello", 5), "hello");
    }

    #[test]
    fn truncate_appends_ellipsis_when_over() {
        assert_eq!(truncate("hello", 3), "hel…");
    }

    #[test]
    fn truncate_counts_chars_not_bytes() {
        // Multi-byte characters: 5 chars, under the limit → unchanged.
        let s = "héllo"; // é is 2 bytes but 1 char
        assert_eq!(truncate(s, 5), s);
        // Truncation happens on char boundaries, not byte offsets.
        assert_eq!(truncate("héllo", 2), "hé…");
        // Emoji (4-byte) boundary safety.
        assert_eq!(truncate("😀😀😀", 2), "😀😀…");
    }

    // ── message builders ────────────────────────────────────────────────────

    fn repo() -> serde_json::Value {
        json!({"full_name": "o/r", "html_url": "https://github.com/o/r"})
    }
    fn user() -> serde_json::Value {
        json!({"login": "alice", "html_url": "https://github.com/alice"})
    }

    fn pr_payload(action: &str, extra: serde_json::Value) -> PrPayload {
        let mut pr = json!({
            "number": 5, "title": "Title", "html_url": "https://github.com/o/r/pull/5",
            "user": user(), "body": "b", "draft": false,
            "base": {"ref": "main"}, "head": {"ref": "feat/x"}
        });
        pr.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        serde_json::from_value(json!({"action": action, "pull_request": pr, "repository": repo()}))
            .unwrap()
    }

    #[test]
    fn build_pr_message_color_and_label_by_action() {
        // opened + draft → gray draft.
        let msg = build_pr_message(&pr_payload("opened", json!({"draft": true})), "now").unwrap();
        assert_eq!(msg.embeds[0].color, 0x6E7681);
        assert!(msg.embeds[0].title.contains("Draft PR opened"));

        // opened (non-draft) → blue.
        let msg = build_pr_message(&pr_payload("opened", json!({})), "now").unwrap();
        assert_eq!(msg.embeds[0].color, 0x0075DB);
        assert!(msg.embeds[0].title.contains("PR opened"));

        // closed + merged → purple.
        let msg = build_pr_message(&pr_payload("closed", json!({"merged": true})), "now").unwrap();
        assert_eq!(msg.embeds[0].color, 0x6F42C1);
        assert!(msg.embeds[0].title.contains("PR merged"));

        // closed (not merged) → gray.
        let msg = build_pr_message(&pr_payload("closed", json!({"merged": false})), "now").unwrap();
        assert_eq!(msg.embeds[0].color, 0x6E7681);
        assert!(msg.embeds[0].title.contains("PR closed"));
    }

    #[test]
    fn build_pr_message_returns_none_for_unhandled_action() {
        assert!(build_pr_message(&pr_payload("synchronize", json!({})), "now").is_none());
    }

    #[test]
    fn build_pr_message_uses_placeholder_body() {
        let msg = build_pr_message(&pr_payload("opened", json!({"body": null})), "now").unwrap();
        assert_eq!(msg.embeds[0].description, "_No description provided._");
    }

    #[test]
    fn build_issue_message_skips_pull_requests() {
        let payload: IssuePayload = serde_json::from_value(json!({
            "action": "opened",
            "issue": {
                "number": 1, "title": "t", "html_url": "https://github.com/o/r/pull/1",
                "user": user(), "labels": [], "pull_request": {"url": "x"}
            },
            "repository": repo()
        }))
        .unwrap();
        assert!(build_issue_message(&payload, "now").is_none());
    }

    #[test]
    fn build_issue_message_colors_and_labels() {
        let make = |action: &str| -> IssuePayload {
            serde_json::from_value(json!({
                "action": action,
                "issue": {
                    "number": 1, "title": "t", "html_url": "https://github.com/o/r/issues/1",
                    "user": user(), "labels": [{"name": "bug"}, {"name": "p1"}]
                },
                "repository": repo()
            }))
            .unwrap()
        };
        assert_eq!(
            build_issue_message(&make("opened"), "now").unwrap().embeds[0].color,
            0xE6A817
        );
        assert_eq!(
            build_issue_message(&make("reopened"), "now")
                .unwrap()
                .embeds[0]
                .color,
            0xF39C12
        );
        assert_eq!(
            build_issue_message(&make("closed"), "now").unwrap().embeds[0].color,
            0x2ECC71
        );
        assert!(build_issue_message(&make("labeled"), "now").is_none());

        // Labels are rendered as backticked names.
        let msg = build_issue_message(&make("opened"), "now").unwrap();
        let labels = &msg.embeds[0]
            .fields
            .iter()
            .find(|f| f.name == "Labels")
            .unwrap()
            .value;
        assert_eq!(labels, "`bug` `p1`");
    }

    #[test]
    fn build_issue_message_empty_labels_shows_none() {
        let payload: IssuePayload = serde_json::from_value(json!({
            "action": "opened",
            "issue": {
                "number": 1, "title": "t", "html_url": "https://github.com/o/r/issues/1",
                "user": user(), "labels": []
            },
            "repository": repo()
        }))
        .unwrap();
        let msg = build_issue_message(&payload, "now").unwrap();
        let labels = &msg.embeds[0]
            .fields
            .iter()
            .find(|f| f.name == "Labels")
            .unwrap()
            .value;
        assert_eq!(labels, "_None_");
    }

    #[test]
    fn build_push_message_skips_deletions_tags_and_empty() {
        let base = |after: &str, ref_name: &str, commits: serde_json::Value| -> PushPayload {
            serde_json::from_value(json!({
                "ref": ref_name, "after": after, "compare": "https://c",
                "pusher": {"name": "bob"}, "commits": commits, "repository": repo()
            }))
            .unwrap()
        };
        // Branch deletion (all-zero after).
        assert!(build_push_message(
            &base(
                "0000000000000000000000000000000000000000",
                "refs/heads/main",
                json!([{"id":"a","message":"m","url":"u"}])
            ),
            "now"
        )
        .is_none());
        // Tag push.
        assert!(build_push_message(
            &base(
                "abc",
                "refs/tags/v1",
                json!([{"id":"a","message":"m","url":"u"}])
            ),
            "now"
        )
        .is_none());
        // No commits.
        assert!(build_push_message(&base("abc", "refs/heads/main", json!([])), "now").is_none());
    }

    #[test]
    fn build_push_message_pluralizes_and_previews() {
        let payload: PushPayload = serde_json::from_value(json!({
            "ref": "refs/heads/main", "after": "abc", "compare": "https://c",
            "pusher": {"name": "bob"},
            "commits": [
                {"id": "aaaaaaa1", "message": "first\nbody", "url": "u1"},
                {"id": "bbbbbbb2", "message": "second", "url": "u2"},
                {"id": "ccccccc3", "message": "third", "url": "u3"},
                {"id": "ddddddd4", "message": "fourth", "url": "u4"}
            ],
            "repository": repo()
        }))
        .unwrap();
        let msg = build_push_message(&payload, "now").unwrap();
        // 4 commits → plural "commits" and branch name stripped of refs/heads/.
        assert!(msg.embeds[0].title.contains("pushed 4 commits to `main`"));
        // Only first 3 previewed, with an "…and 1 more" note.
        assert!(msg.embeds[0].description.contains("…and 1 more"));
        // Only the first line of a multi-line message is shown.
        assert!(msg.embeds[0].description.contains("first"));
        assert!(!msg.embeds[0].description.contains("body"));
    }

    #[test]
    fn build_push_message_singular_commit() {
        let payload: PushPayload = serde_json::from_value(json!({
            "ref": "refs/heads/dev", "after": "abc", "compare": "https://c",
            "pusher": {"name": "bob"},
            "commits": [{"id": "aaaaaaa1", "message": "only", "url": "u1"}],
            "repository": repo()
        }))
        .unwrap();
        let msg = build_push_message(&payload, "now").unwrap();
        assert!(msg.embeds[0].title.contains("pushed 1 commit to `dev`"));
    }

    #[test]
    fn build_release_message_colors_by_action_and_flags() {
        let make = |action: &str, draft: bool, prerelease: bool| -> ReleasePayload {
            serde_json::from_value(json!({
                "action": action,
                "release": {
                    "tag_name": "v1.0.0", "name": null, "html_url": "h", "body": null,
                    "draft": draft, "prerelease": prerelease, "author": user()
                },
                "repository": repo()
            }))
            .unwrap()
        };
        assert_eq!(
            build_release_message(&make("created", true, false), "now")
                .unwrap()
                .embeds[0]
                .color,
            0x6E7681
        );
        assert_eq!(
            build_release_message(&make("created", false, true), "now")
                .unwrap()
                .embeds[0]
                .color,
            0xF39C12
        );
        assert_eq!(
            build_release_message(&make("created", false, false), "now")
                .unwrap()
                .embeds[0]
                .color,
            0x2ECC71
        );
        assert_eq!(
            build_release_message(&make("published", false, false), "now")
                .unwrap()
                .embeds[0]
                .color,
            0x2ECC71
        );
        assert_eq!(
            build_release_message(&make("deleted", false, false), "now")
                .unwrap()
                .embeds[0]
                .color,
            0xE74C3C
        );
        assert!(build_release_message(&make("edited", false, false), "now").is_none());
        // Title falls back to tag_name when name is null.
        assert!(build_release_message(&make("created", false, false), "now")
            .unwrap()
            .embeds[0]
            .title
            .contains("v1.0.0"));
    }

    #[test]
    fn build_watch_message_only_on_started() {
        let make = |action: &str| -> WatchPayload {
            serde_json::from_value(
                json!({"action": action, "sender": user(), "repository": repo()}),
            )
            .unwrap()
        };
        assert!(build_watch_message(&make("started"), "now").is_some());
        assert!(build_watch_message(&make("deleted"), "now").is_none());
    }

    #[test]
    fn build_fork_message_renders() {
        let payload: ForkPayload = serde_json::from_value(json!({
            "forkee": {"full_name": "alice/r", "html_url": "https://github.com/alice/r"},
            "sender": user(),
            "repository": repo()
        }))
        .unwrap();
        let msg = build_fork_message(&payload, "now").unwrap();
        assert_eq!(msg.embeds[0].color, 0x9B59B6);
        assert!(msg.embeds[0].title.contains("forked"));
    }

    #[test]
    fn build_create_and_delete_messages_by_ref_type() {
        let create = |ref_type: &str| -> CreatePayload {
            serde_json::from_value(json!({
                "ref": "x", "ref_type": ref_type, "repository": repo(), "sender": user()
            }))
            .unwrap()
        };
        assert_eq!(
            build_create_message(&create("branch"), "now")
                .unwrap()
                .embeds[0]
                .color,
            0x2ECC71
        );
        assert!(build_create_message(&create("tag"), "now").is_some());
        assert!(build_create_message(&create("repository"), "now").is_none());

        let delete = |ref_type: &str| -> DeletePayload {
            serde_json::from_value(json!({
                "ref": "x", "ref_type": ref_type, "repository": repo(), "sender": user()
            }))
            .unwrap()
        };
        assert_eq!(
            build_delete_message(&delete("branch"), "now")
                .unwrap()
                .embeds[0]
                .color,
            0xE74C3C
        );
        assert!(build_delete_message(&delete("tag"), "now").is_some());
        assert!(build_delete_message(&delete("repository"), "now").is_none());
    }

    #[test]
    fn build_pr_review_message_by_state() {
        let make = |action: &str, state: &str| -> PullRequestReviewPayload {
            serde_json::from_value(json!({
                "action": action,
                "review": {"user": user(), "body": "lgtm", "state": state, "html_url": "https://review"},
                "pull_request": {"number": 5, "title": "t", "html_url": "https://github.com/o/r/pull/5"},
                "repository": repo()
            }))
            .unwrap()
        };
        assert_eq!(
            build_pr_review_message(&make("submitted", "approved"), "now")
                .unwrap()
                .embeds[0]
                .color,
            0x2ECC71
        );
        assert_eq!(
            build_pr_review_message(&make("submitted", "changes_requested"), "now")
                .unwrap()
                .embeds[0]
                .color,
            0xE74C3C
        );
        assert_eq!(
            build_pr_review_message(&make("submitted", "commented"), "now")
                .unwrap()
                .embeds[0]
                .color,
            0x6E7681
        );
        // Non-submitted actions and unknown states are dropped.
        assert!(build_pr_review_message(&make("edited", "approved"), "now").is_none());
        assert!(build_pr_review_message(&make("submitted", "dismissed"), "now").is_none());
        // The embed links to the PR, not the review.
        let msg = build_pr_review_message(&make("submitted", "approved"), "now").unwrap();
        assert_eq!(
            msg.embeds[0].url.as_deref(),
            Some("https://github.com/o/r/pull/5")
        );
    }
}
