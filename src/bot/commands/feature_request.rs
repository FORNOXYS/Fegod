use crate::bot::{check_issue_channel, Data, Error};
use poise::Modal;

type ApplicationContext<'a> = poise::ApplicationContext<'a, Data, Error>;

#[derive(Debug, Modal)]
#[name = "Feature Request"]
struct FeatureRequestModal {
    #[name = "Feature Description"]
    #[placeholder = "Describe the feature you'd like..."]
    #[paragraph]
    #[min_length = 10]
    request: String,
}

/// Submit a feature request — filed as a GitHub issue.
#[poise::command(slash_command, check = "check_issue_channel")]
pub async fn feature_request(ctx: ApplicationContext<'_>) -> Result<(), Error> {
    let Some(modal_data) = poise::execute_modal(ctx, None::<FeatureRequestModal>, None).await?
    else {
        return Ok(());
    };

    let author_name = ctx.author().name.clone();
    let github_url = open_github_issue(ctx.data(), &modal_data.request, &author_name).await?;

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
    data: &Data,
    request: &str,
    author_name: &str,
) -> Result<Option<String>, Error> {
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
