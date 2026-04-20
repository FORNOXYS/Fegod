pub mod commands;

use poise::serenity_prelude as serenity;

pub struct Data {
    pub http_client: reqwest::Client,
    pub discord_webhook_url: String,
    pub public_url: String,
    /// If set, commands are only accepted from this channel.
    pub command_channel_id: Option<serenity::ChannelId>,
    /// If set, /feature-request and /bug-report are restricted to this channel.
    pub feature_request_channel_id: Option<serenity::ChannelId>,
    /// GitHub App ID (numeric ID or client ID string like Iv1.xxx).
    pub github_app_id: Option<String>,
    /// GitHub App private key PEM content.
    pub github_private_key: Option<String>,
    /// GitHub repo in "owner/repo" format.
    pub github_repo: Option<String>,
}

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;

/// Rejects the command if not in the configured command channel.
pub(crate) async fn check_command_channel(ctx: Context<'_>) -> Result<bool, Error> {
    let Some(allowed) = ctx.data().command_channel_id else {
        return Ok(true);
    };

    if ctx.channel_id() == allowed {
        return Ok(true);
    }

    ctx.send(
        poise::CreateReply::default()
            .content(format!("Commands can only be used in <#{}>.", allowed))
            .ephemeral(true),
    )
    .await?;

    Ok(false)
}

/// Rejects the command if not in the configured issue channel.
pub(crate) async fn check_issue_channel(ctx: Context<'_>) -> Result<bool, Error> {
    let Some(allowed) = ctx.data().feature_request_channel_id else {
        return Ok(true);
    };

    if ctx.channel_id() == allowed {
        return Ok(true);
    }

    ctx.send(
        poise::CreateReply::default()
            .content(format!("This command can only be used in <#{}>.", allowed))
            .ephemeral(true),
    )
    .await?;

    Ok(false)
}

pub fn on_error(error: poise::FrameworkError<'_, Data, Error>) -> poise::BoxFuture<'_, ()> {
    Box::pin(async move {
        if let Err(e) = poise::builtins::on_error(error).await {
            tracing::error!("Error handler failed: {}", e);
        }
    })
}

#[allow(clippy::too_many_arguments)]
pub async fn build_framework(
    http_client: reqwest::Client,
    discord_webhook_url: String,
    public_url: String,
    bot_token: String,
    command_channel_id: Option<serenity::ChannelId>,
    feature_request_channel_id: Option<serenity::ChannelId>,
    github_app_id: Option<String>,
    github_private_key: Option<String>,
    github_repo: Option<String>,
) -> anyhow::Result<()> {
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: commands::all(),
            on_error: |err| on_error(err),
            ..Default::default()
        })
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                tracing::info!("Slash commands registered globally");
                Ok(Data {
                    http_client,
                    discord_webhook_url,
                    public_url,
                    command_channel_id,
                    feature_request_channel_id,
                    github_app_id,
                    github_private_key,
                    github_repo,
                })
            })
        })
        .build();

    let mut client =
        serenity::ClientBuilder::new(bot_token, serenity::GatewayIntents::non_privileged())
            .framework(framework)
            .await?;

    client.start().await?;
    Ok(())
}
