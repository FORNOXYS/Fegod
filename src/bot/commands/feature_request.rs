use crate::bot::{check_issue_channel, Context, Error};

/// Submit a feature request — forwarded to the feature-request channel and filed as a GitHub issue.
#[poise::command(slash_command, check = "check_issue_channel")]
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

    let github_url = open_github_issue(ctx, &request, &author.name).await?;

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

async fn open_github_issue(
    ctx: Context<'_>,
    request: &str,
    author_name: &str,
) -> Result<Option<String>, Error> {
    let data = ctx.data();
    let (Some(app_id), Some(private_key), Some(repo)) = (
        &data.github_app_id,
        &data.github_private_key,
        &data.github_repo,
    ) else {
        return Ok(None);
    };

    let title = format!("Feature: {}", request.chars().take(80).collect::<String>());
    let body = format!(
        "**Requested by:** {}\n\n**Description:**\n{}",
        author_name, request
    );

    let url = crate::github::create_issue(
        &data.http_client,
        app_id,
        private_key,
        repo,
        &title,
        &body,
        &["enhancement"],
    )
    .await
    .map_err(|e| {
        tracing::error!("GitHub issue creation failed: {}", e);
        e
    })?;

    Ok(Some(url))
}
