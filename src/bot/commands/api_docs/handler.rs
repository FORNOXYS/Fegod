use crate::bot::{check_channel, Context, Error};

/// Show the API documentation URL.
#[poise::command(slash_command, check = "check_channel")]
pub async fn api_docs(ctx: Context<'_>) -> Result<(), Error> {
    tracing::debug!("Received /api-docs command from user {}", ctx.author().name);
    let base = ctx.data().public_url.trim_end_matches('/');
    ctx.send(
        poise::CreateReply::default()
            .content(format!("**API Documentation:** `{base}/api/redoc`"))
            .ephemeral(true),
    )
    .await?;
    Ok(())
}
