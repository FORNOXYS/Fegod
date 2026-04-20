use crate::bot::{check_feature_channel, Context, Error};

/// Report a bug — forwarded to the configured feature-request channel and filed as a GitHub issue.
#[poise::command(slash_command, check = "check_feature_channel")]
pub async fn bug_report(
    ctx: Context<'_>,
    #[description = "Describe the bug you encountered"] description: String,
    #[description = "Steps to reproduce (optional)"] steps: Option<String>,
) -> Result<(), Error> {
    let Some(channel_id) = ctx.data().feature_request_channel_id else {
        ctx.send(
            poise::CreateReply::default()
                .content("❌ Bug reports are not configured on this bot.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    };

    let author = ctx.author();
    let steps_text = steps.as_deref().unwrap_or("_Not provided_");

    let discord_msg = format!(
        "**Bug Report** from <@{}> (`{}`):\n\n**Description:**\n{}\n\n**Steps to reproduce:**\n{}",
        author.id, author.name, description, steps_text
    );

    channel_id.say(ctx.serenity_context(), &discord_msg).await?;

    let github_url = create_github_issue(ctx, &description, steps.as_deref(), &author.name).await?;

    let confirmation = match github_url {
        Some(url) => format!(
            "✅ Your bug report has been submitted! GitHub issue: {}",
            url
        ),
        None => "✅ Your bug report has been submitted!".to_string(),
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
    description: &str,
    steps: Option<&str>,
    author_name: &str,
) -> Result<Option<String>, Error> {
    let data = ctx.data();
    let (Some(token), Some(repo)) = (&data.github_token, &data.github_repo) else {
        return Ok(None);
    };

    let body = match steps {
        Some(s) => format!(
            "**Reported by:** {}\n\n**Description:**\n{}\n\n**Steps to reproduce:**\n{}",
            author_name, description, s
        ),
        None => format!(
            "**Reported by:** {}\n\n**Description:**\n{}",
            author_name, description
        ),
    };

    let resp = data
        .http_client
        .post(format!("https://api.github.com/repos/{}/issues", repo))
        .header("Authorization", format!("token {}", token))
        .header("Accept", "application/vnd.github.v3+json")
        .header("User-Agent", "fegod-discord-bot")
        .json(&serde_json::json!({
            "title": format!("Bug: {}", description.chars().take(80).collect::<String>()),
            "body": body,
            "labels": ["bug"],
        }))
        .send()
        .await?;

    let json: serde_json::Value = resp.json().await?;
    Ok(json["html_url"].as_str().map(str::to_string))
}
