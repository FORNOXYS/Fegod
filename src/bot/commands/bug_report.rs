use crate::bot::{check_issue_channel, Data, Error};
use poise::Modal;

type ApplicationContext<'a> = poise::ApplicationContext<'a, Data, Error>;

#[derive(Debug, Modal)]
#[name = "Bug Report"]
struct BugReportModal {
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

/// Report a bug — filed as a GitHub issue.
#[poise::command(slash_command, check = "check_issue_channel")]
pub async fn bug_report(ctx: ApplicationContext<'_>) -> Result<(), Error> {
    let Some(modal_data) = poise::execute_modal(ctx, None::<BugReportModal>, None).await? else {
        return Ok(());
    };

    let author_name = ctx.author().name.clone();
    let github_url = open_github_issue(
        ctx.data(),
        &modal_data.description,
        modal_data.steps.as_deref(),
        &author_name,
    )
    .await?;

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
    data: &Data,
    description: &str,
    steps: Option<&str>,
    author_name: &str,
) -> Result<Option<String>, Error> {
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
