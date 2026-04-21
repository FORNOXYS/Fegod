use crate::bot::{check_channel, Data, Error};
use poise::Modal;

type ApplicationContext<'a> = poise::ApplicationContext<'a, Data, Error>;

#[derive(Debug, Modal)]
#[name = "Bug Report"]
struct BugModal {
    #[name = "Description"]
    #[placeholder = "Describe the bug you encountered..."]
    #[paragraph]
    #[min_length = 10]
    description: String,

    #[name = "Steps to Reproduce (optional)"]
    #[placeholder = "1. Go to...\n2. Click on...\n3. See error"]
    #[paragraph]
    steps: Option<String>,
}

#[derive(Debug, Modal)]
#[name = "Feature Request"]
struct FeatureModal {
    #[name = "Feature Description"]
    #[placeholder = "Describe the feature you'd like..."]
    #[paragraph]
    #[min_length = 10]
    request: String,
}

/// Submit a bug report or feature request — filed as a GitHub issue.
#[poise::command(slash_command, subcommands("bug", "feature"), check = "check_channel")]
pub async fn report(_ctx: ApplicationContext<'_>) -> Result<(), Error> {
    Ok(())
}

/// Report a bug.
#[poise::command(slash_command, check = "check_channel")]
async fn bug(ctx: ApplicationContext<'_>) -> Result<(), Error> {
    tracing::debug!(
        "Received /report bug command from user {}",
        ctx.author().name
    );
    let Some(modal_data) = poise::execute_modal(ctx, None::<BugModal>, None).await? else {
        return Ok(());
    };

    let author_name = ctx.author().name.clone();
    let title = format!(
        "Bug: {}",
        modal_data.description.chars().take(80).collect::<String>()
    );
    let body = match modal_data.steps.as_deref() {
        Some(s) => format!(
            "**Reported by:** {}\n\n**Description:**\n{}\n\n**Steps to reproduce:**\n{}",
            author_name, modal_data.description, s
        ),
        None => format!(
            "**Reported by:** {}\n\n**Description:**\n{}",
            author_name, modal_data.description
        ),
    };

    let github_url = create_github_issue(ctx.data(), &title, &body, &["bug"]).await?;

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

/// Submit a feature request.
#[poise::command(slash_command, check = "check_channel")]
async fn feature(ctx: ApplicationContext<'_>) -> Result<(), Error> {
    tracing::debug!(
        "Received /report feature command from user {}",
        ctx.author().name
    );
    let Some(modal_data) = poise::execute_modal(ctx, None::<FeatureModal>, None).await? else {
        return Ok(());
    };

    let author_name = ctx.author().name.clone();
    let title = format!(
        "Feature: {}",
        modal_data.request.chars().take(80).collect::<String>()
    );
    let body = format!(
        "**Requested by:** {}\n\n**Description:**\n{}",
        author_name, modal_data.request
    );

    let github_url = create_github_issue(ctx.data(), &title, &body, &["enhancement"]).await?;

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

/// Creates a GitHub issue via the configured GitHub App, returning the issue URL.
/// Returns `None` if GitHub App credentials are not configured.
async fn create_github_issue(
    data: &Data,
    title: &str,
    body: &str,
    labels: &[&str],
) -> Result<Option<String>, Error> {
    let (Some(app_id), Some(private_key), Some(repo)) = (
        &data.github_app_id,
        &data.github_private_key,
        &data.github_repo,
    ) else {
        return Ok(None);
    };

    let url = crate::github::create_issue(
        &data.http_client,
        app_id,
        private_key,
        repo,
        title,
        body,
        labels,
    )
    .await
    .map_err(|e| {
        tracing::error!("GitHub issue creation failed: {}", e);
        e
    })?;

    Ok(Some(url))
}
