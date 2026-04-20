use crate::bot::{check_feature_channel, Context, Error};

/// Submit a feature request — forwarded to the feature-request channel and filed as a GitHub issue.
#[poise::command(slash_command, check = "check_feature_channel")]
pub async fn feature_request(
    ctx: Context<'_>,
    #[description = "Describe the feature you'd like"] request: String,
) -> Result<(), Error> {
    let Some(channel_id) = ctx.data().feature_request_channel_id else {
        ctx.send(
            poise::CreateReply::default()
                .content("❌ Feature requests are not configured on this bot.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    };

    let author = ctx.author();
    let discord_msg = format!(
        "**Feature Request** from <@{}> (`{}`):\n\n{}",
        author.id, author.name, request
    );

    channel_id.say(ctx.serenity_context(), &discord_msg).await?;

    let github_url = create_github_issue(ctx, &request, &author.name).await?;

    let confirmation = match github_url {
        Some(url) => format!(
            "✅ Your feature request has been submitted! GitHub issue: {}",
            url
        ),
        None => "✅ Your feature request has been submitted!".to_string(),
    };

    ctx.send(
        poise::CreateReply::default()
            .content(confirmation)
            .ephemeral(true),
    )
    .await?;

    Ok(())
}

async fn create_github_issue(
    ctx: Context<'_>,
    request: &str,
    author_name: &str,
) -> Result<Option<String>, Error> {
    let data = ctx.data();
    let (Some(token), Some(repo)) = (&data.github_token, &data.github_repo) else {
        return Ok(None);
    };

    let body = format!(
        "**Requested by:** {}\n\n**Description:**\n{}",
        author_name, request
    );

    let resp = data
        .http_client
        .post(format!("https://api.github.com/repos/{}/issues", repo))
        .header("Authorization", format!("token {}", token))
        .header("Accept", "application/vnd.github.v3+json")
        .header("User-Agent", "fegod-discord-bot")
        .json(&serde_json::json!({
            "title": format!("Feature: {}", request.chars().take(80).collect::<String>()),
            "body": body,
            "labels": ["enhancement"],
        }))
        .send()
        .await?;

    let json: serde_json::Value = resp.json().await?;
    Ok(json["html_url"].as_str().map(str::to_string))
}
