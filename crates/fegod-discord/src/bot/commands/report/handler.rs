use super::dto::{BugModal, FeatureModal};
use crate::bot::{check_channel, Data, Error};
use crate::util::anthropic;

type ApplicationContext<'a> = poise::ApplicationContext<'a, Data, Error>;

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
    let title = ai_title(ctx.data(), "bug report", &modal_data.description, "Bug").await;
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
    let title = ai_title(
        ctx.data(),
        "feature request",
        &modal_data.request,
        "Feature",
    )
    .await;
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

/// Generate a title using Claude when an API key is configured; falls back to truncation.
async fn ai_title(data: &Data, kind: &str, description: &str, prefix: &str) -> String {
    if let Some(api_key) = &data.anthropic_api_key {
        match anthropic::generate_title(
            &data.http_client,
            api_key,
            &data.anthropic_model,
            kind,
            description,
        )
        .await
        {
            Ok(title) => return format!("{prefix}: {title}"),
            Err(e) => tracing::warn!("AI title generation failed, falling back: {}", e),
        }
    }
    format!(
        "{prefix}: {}",
        crate::util::truncate_chars(description, crate::util::TITLE_MAX_CHARS)
    )
}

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

    let url = crate::util::github::create_issue(
        &data.http_client,
        app_id,
        private_key,
        repo,
        crate::util::github::NewIssue {
            title,
            body,
            labels,
            assignee: data.github_issue_assignee.as_deref(),
        },
    )
    .await
    .map_err(|e| {
        tracing::error!("GitHub issue creation failed: {}", e);
        e
    })?;

    Ok(Some(url))
}
