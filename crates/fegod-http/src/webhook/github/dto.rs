use serde::Deserialize;

#[derive(Deserialize)]
pub struct GitHubUser {
    pub login: String,
    pub html_url: String,
}

#[derive(Deserialize)]
pub struct GitHubRepository {
    pub full_name: String,
    pub html_url: String,
}

#[derive(Deserialize)]
pub struct Branch {
    #[serde(rename = "ref")]
    pub ref_name: String,
}

// ── Pull request ──────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct PullRequest {
    pub number: u64,
    pub title: String,
    pub html_url: String,
    pub user: GitHubUser,
    pub body: Option<String>,
    pub merged: Option<bool>,
    pub draft: bool,
    pub base: Branch,
    pub head: Branch,
}

#[derive(Deserialize)]
pub struct PrPayload {
    pub action: String,
    pub pull_request: PullRequest,
    pub repository: GitHubRepository,
}

// ── Issues ────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct IssueLabel {
    pub name: String,
}

#[derive(Deserialize)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub html_url: String,
    pub user: GitHubUser,
    pub body: Option<String>,
    pub labels: Vec<IssueLabel>,
    /// Present when the "issue" is actually a pull request.
    pub pull_request: Option<serde_json::Value>,
}

impl Issue {
    /// Returns true if this issue is actually a pull request.
    ///
    /// GitHub fires `issues` events for PRs, and usually includes a `pull_request`
    /// field. As a fallback, we also check the `html_url` — PR URLs always contain
    /// `/pull/{number}` while issue URLs use `/issues/{number}`.
    pub fn is_pull_request(&self) -> bool {
        if self.pull_request.is_some() {
            return true;
        }
        self.html_url
            .split_once("/pull/")
            .and_then(|(_, rest)| rest.chars().next())
            .map(|c| c.is_ascii_digit())
            .unwrap_or(false)
    }
}

#[derive(Deserialize)]
pub struct IssuePayload {
    pub action: String,
    pub issue: Issue,
    pub repository: GitHubRepository,
}

// ── Push ──────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Pusher {
    pub name: String,
}

#[derive(Deserialize)]
pub struct PushCommit {
    pub id: String,
    pub message: String,
    pub url: String,
}

#[derive(Deserialize)]
pub struct PushPayload {
    #[serde(rename = "ref")]
    pub ref_name: String,
    pub after: String,
    pub compare: String,
    pub pusher: Pusher,
    pub commits: Vec<PushCommit>,
    pub repository: GitHubRepository,
}

// ── Release ───────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub name: Option<String>,
    pub html_url: String,
    pub body: Option<String>,
    pub draft: bool,
    pub prerelease: bool,
    pub author: GitHubUser,
}

#[derive(Deserialize)]
pub struct ReleasePayload {
    pub action: String,
    pub release: Release,
    pub repository: GitHubRepository,
}

// ── Watch (star) ──────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct WatchPayload {
    pub action: String,
    pub sender: GitHubUser,
    pub repository: GitHubRepository,
}

// ── Fork ──────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Forkee {
    pub full_name: String,
    pub html_url: String,
}

#[derive(Deserialize)]
pub struct ForkPayload {
    pub forkee: Forkee,
    pub sender: GitHubUser,
    pub repository: GitHubRepository,
}

// ── Create ────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct CreatePayload {
    #[serde(rename = "ref")]
    pub ref_name: String,
    pub ref_type: String,
    pub repository: GitHubRepository,
    pub sender: GitHubUser,
}

// ── Delete ────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct DeletePayload {
    #[serde(rename = "ref")]
    pub ref_name: String,
    pub ref_type: String,
    pub repository: GitHubRepository,
    pub sender: GitHubUser,
}

// ── Pull request review ───────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct PullRequestReview {
    pub user: GitHubUser,
    pub body: Option<String>,
    pub state: String,
    pub html_url: String,
}

#[derive(Deserialize)]
pub struct ReviewedPullRequest {
    pub number: u64,
    pub title: String,
    pub html_url: String,
}

#[derive(Deserialize)]
pub struct PullRequestReviewPayload {
    pub action: String,
    pub review: PullRequestReview,
    pub pull_request: ReviewedPullRequest,
    pub repository: GitHubRepository,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issue(json: &str) -> Issue {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn is_pull_request_true_when_pull_request_field_present() {
        let i = issue(
            r#"{"number":1,"title":"t","html_url":"https://github.com/o/r/issues/1",
                "user":{"login":"u","html_url":"h"},"labels":[],"pull_request":{"url":"x"}}"#,
        );
        assert!(i.is_pull_request());
    }

    #[test]
    fn is_pull_request_true_via_url_fallback() {
        // No pull_request field, but the URL says /pull/.
        let i = issue(
            r#"{"number":7,"title":"t","html_url":"https://github.com/o/r/pull/7",
                "user":{"login":"u","html_url":"h"},"labels":[]}"#,
        );
        assert!(i.is_pull_request());
    }

    #[test]
    fn is_pull_request_false_for_real_issue() {
        let i = issue(
            r#"{"number":7,"title":"t","html_url":"https://github.com/o/r/issues/7",
                "user":{"login":"u","html_url":"h"},"labels":[]}"#,
        );
        assert!(!i.is_pull_request());
    }

    #[test]
    fn is_pull_request_false_when_pull_segment_not_followed_by_digit() {
        // A repo literally named "pull" shouldn't trip the fallback.
        let i = issue(
            r#"{"number":7,"title":"t","html_url":"https://github.com/o/r/issues/pull/abc",
                "user":{"login":"u","html_url":"h"},"labels":[]}"#,
        );
        assert!(!i.is_pull_request());
    }

    #[test]
    fn parses_pull_request_payload_with_all_fields() {
        let p: PrPayload = serde_json::from_str(
            r#"{
                "action":"opened",
                "pull_request":{
                    "number":42,"title":"Add feature","html_url":"https://github.com/o/r/pull/42",
                    "user":{"login":"alice","html_url":"https://github.com/alice"},
                    "body":"Description","merged":false,"draft":true,
                    "base":{"ref":"main"},"head":{"ref":"feat/x"}
                },
                "repository":{"full_name":"o/r","html_url":"https://github.com/o/r"}
            }"#,
        )
        .unwrap();
        assert_eq!(p.action, "opened");
        assert_eq!(p.pull_request.number, 42);
        assert!(p.pull_request.draft);
        assert_eq!(p.pull_request.merged, Some(false));
        assert_eq!(p.pull_request.base.ref_name, "main");
        assert_eq!(p.pull_request.head.ref_name, "feat/x");
        assert_eq!(p.repository.full_name, "o/r");
    }

    #[test]
    fn parses_pull_request_with_optional_fields_absent() {
        // body and merged are optional; draft is required.
        let p: PrPayload = serde_json::from_str(
            r#"{
                "action":"reopened",
                "pull_request":{
                    "number":1,"title":"t","html_url":"h",
                    "user":{"login":"u","html_url":"h"},
                    "draft":false,"base":{"ref":"main"},"head":{"ref":"x"}
                },
                "repository":{"full_name":"o/r","html_url":"h"}
            }"#,
        )
        .unwrap();
        assert_eq!(p.pull_request.body, None);
        assert_eq!(p.pull_request.merged, None);
    }

    #[test]
    fn parses_push_payload() {
        let p: PushPayload = serde_json::from_str(
            r#"{
                "ref":"refs/heads/main","after":"abc123","compare":"https://github.com/o/r/compare/x",
                "pusher":{"name":"bob"},
                "commits":[{"id":"abcdef1234567","message":"fix: thing\n\nbody","url":"https://c/1"}],
                "repository":{"full_name":"o/r","html_url":"h"}
            }"#,
        )
        .unwrap();
        assert_eq!(p.ref_name, "refs/heads/main");
        assert_eq!(p.after, "abc123");
        assert_eq!(p.pusher.name, "bob");
        assert_eq!(p.commits.len(), 1);
        assert_eq!(p.commits[0].id, "abcdef1234567");
    }

    #[test]
    fn parses_release_payload() {
        let p: ReleasePayload = serde_json::from_str(
            r#"{
                "action":"published",
                "release":{
                    "tag_name":"v1.0.0","name":"First","html_url":"h","body":"notes",
                    "draft":false,"prerelease":false,
                    "author":{"login":"u","html_url":"h"}
                },
                "repository":{"full_name":"o/r","html_url":"h"}
            }"#,
        )
        .unwrap();
        assert_eq!(p.release.tag_name, "v1.0.0");
        assert_eq!(p.release.name.as_deref(), Some("First"));
        assert!(!p.release.prerelease);
    }

    #[test]
    fn parses_create_and_delete_payloads() {
        let c: CreatePayload = serde_json::from_str(
            r#"{"ref":"feat/x","ref_type":"branch",
                "repository":{"full_name":"o/r","html_url":"h"},
                "sender":{"login":"u","html_url":"h"}}"#,
        )
        .unwrap();
        assert_eq!(c.ref_name, "feat/x");
        assert_eq!(c.ref_type, "branch");

        let d: DeletePayload = serde_json::from_str(
            r#"{"ref":"v1.0.0","ref_type":"tag",
                "repository":{"full_name":"o/r","html_url":"h"},
                "sender":{"login":"u","html_url":"h"}}"#,
        )
        .unwrap();
        assert_eq!(d.ref_type, "tag");
    }
}
