use serde::Deserialize;

#[derive(Deserialize)]
struct MessagesResponse {
    content: Vec<ContentBlock>,
}

#[derive(Deserialize)]
struct ContentBlock {
    text: String,
}

/// Generate a concise GitHub issue title from a user-provided description using Claude.
pub async fn generate_title(
    client: &reqwest::Client,
    api_key: &str,
    model: &str,
    kind: &str,
    description: &str,
) -> anyhow::Result<String> {
    let prompt = format!(
        "Generate a concise GitHub issue title (under {max} characters, no quotes) for the \
         following {kind}. The title should clearly summarize the issue without a prefix like \
         \"Bug:\" or \"Feature:\". Return only the title text.\n\n{description}",
        max = super::TITLE_MAX_CHARS,
    );

    let body = serde_json::json!({
        "model": model,
        "max_tokens": 100,
        "messages": [{"role": "user", "content": prompt}]
    });

    let resp = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await?;

    let status = resp.status();
    if !status.is_success() {
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!("Anthropic API returned {status}: {text}");
    }

    let parsed: MessagesResponse = resp.json().await?;
    let title = parsed
        .content
        .into_iter()
        .next()
        .map(|b| b.text.trim().to_string())
        .filter(|t| !t.is_empty())
        .ok_or_else(|| anyhow::anyhow!("Anthropic returned empty response"))?;

    // Truncate as a safety net, matching the length the prompt asked for.
    Ok(super::truncate_chars(&title, super::TITLE_MAX_CHARS))
}
