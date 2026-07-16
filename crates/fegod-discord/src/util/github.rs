use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct JwtClaims {
    iat: i64,
    exp: i64,
    iss: String,
}

#[derive(Deserialize)]
struct InstallationResponse {
    id: u64,
}

#[derive(Deserialize)]
struct AccessTokenResponse {
    token: String,
}

/// The fields of a GitHub issue to open via [`create_issue`].
pub struct NewIssue<'a> {
    pub title: &'a str,
    pub body: &'a str,
    pub labels: &'a [&'a str],
    /// Username to assign, or `None` for no assignee.
    pub assignee: Option<&'a str>,
}

/// Create a GitHub issue using GitHub App authentication.
/// Returns the HTML URL of the created issue.
pub async fn create_issue(
    client: &reqwest::Client,
    app_id: &str,
    private_key_pem: &str,
    repo: &str,
    issue: NewIssue<'_>,
) -> anyhow::Result<String> {
    let token = get_installation_token(client, app_id, private_key_pem, repo).await?;

    // Only send `assignees` when one is configured — GitHub rejects usernames
    // it can't assign, so an empty list is the safe default.
    let assignees: Vec<&str> = issue.assignee.into_iter().collect();

    let resp = client
        .post(format!("https://api.github.com/repos/{}/issues", repo))
        .header("Authorization", format!("Bearer {}", token))
        .header("Accept", "application/vnd.github.v3+json")
        .header("User-Agent", "fegod")
        .json(&serde_json::json!({
            "title": issue.title,
            "body": issue.body,
            "labels": issue.labels,
            "assignees": assignees,
        }))
        .send()
        .await?;

    let json: serde_json::Value = resp.json().await?;
    json["html_url"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| anyhow::anyhow!("GitHub API error: {:?}", json))
}

async fn get_installation_token(
    client: &reqwest::Client,
    app_id: &str,
    private_key_pem: &str,
    repo: &str,
) -> anyhow::Result<String> {
    let jwt = generate_jwt(app_id, private_key_pem)?;

    let resp = client
        .get(format!(
            "https://api.github.com/repos/{}/installation",
            repo
        ))
        .header("Authorization", format!("Bearer {}", jwt))
        .header("Accept", "application/vnd.github.v3+json")
        .header("User-Agent", "fegod")
        .send()
        .await?;

    let installation: InstallationResponse = resp.json().await.map_err(|e| {
        anyhow::anyhow!(
            "Failed to get installation (is the app installed on this repo?): {}",
            e
        )
    })?;

    let resp = client
        .post(format!(
            "https://api.github.com/app/installations/{}/access_tokens",
            installation.id
        ))
        .header("Authorization", format!("Bearer {}", jwt))
        .header("Accept", "application/vnd.github.v3+json")
        .header("User-Agent", "fegod")
        .send()
        .await?;

    let token_resp: AccessTokenResponse = resp
        .json()
        .await
        .map_err(|e| anyhow::anyhow!("Failed to get installation access token: {}", e))?;

    Ok(token_resp.token)
}

fn generate_jwt(app_id: &str, private_key_pem: &str) -> anyhow::Result<String> {
    use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
    use std::time::{SystemTime, UNIX_EPOCH};

    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;

    let claims = JwtClaims {
        iat: now - 60,  // 60s back to absorb clock skew
        exp: now + 600, // 10 min — GitHub maximum
        iss: app_id.to_string(),
    };

    // Support literal \n sequences stored in env vars
    let pem = private_key_pem.replace("\\n", "\n");
    let key = EncodingKey::from_rsa_pem(pem.as_bytes())?;
    Ok(encode(&Header::new(Algorithm::RS256), &claims, &key)?)
}
