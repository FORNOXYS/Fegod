use crate::bot::{check_issue_channel, Context, Error};

/// Report a bug — filed as a GitHub issue.
#[poise::command(slash_command, check = "check_issue_channel")]
pub async fn bug_report(
    ctx: Context<'_>,
    #[description = "Describe the bug you encountered"] description: String,
    #[description = "Steps to reproduce (optional)"] steps: Option<String>,
) -> Result<(), Error> {
    let author = ctx.author();

    let github_url = open_github_issue(ctx, &description, steps.as_deref(), &author.name).await?;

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

async fn open_github_issue(
    ctx: Context<'_>,
    description: &str,
    steps: Option<&str>,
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

    let title = format!("Bug: {}", description.chars().take(80).collect::<String>());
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

    let url = crate::github::create_issue(
        &data.http_client,
        app_id,
        private_key,
        repo,
        &title,
        &body,
        &["bug"],
    )
    .await
    .map_err(|e| {
        tracing::error!("GitHub issue creation failed: {}", e);
        e
    })?;

    Ok(Some(url))
}
