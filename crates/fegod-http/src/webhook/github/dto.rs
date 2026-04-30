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
