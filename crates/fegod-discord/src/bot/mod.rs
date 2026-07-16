pub mod commands;

use crate::util::lavalink_events;
use lavalink_rs::{model::events, prelude::*};
use poise::serenity_prelude as serenity;
use songbird::SerenityInit;
use std::sync::{Arc, OnceLock};

pub struct GithubConfig {
    pub app_id: Option<String>,
    pub private_key: Option<String>,
    pub repo: Option<String>,
    /// GitHub username assigned to `/report` issues, or `None` for no assignee.
    pub issue_assignee: Option<String>,
}

pub struct AnthropicConfig {
    pub api_key: Option<String>,
    pub model: String,
}

pub struct LavalinkConfig {
    pub host: Option<String>,
    pub password: Option<String>,
    /// Shared handle populated once the client connects, used by the HTTP layer.
    pub handle: Arc<OnceLock<LavalinkClient>>,
}

pub struct Data {
    pub(crate) http_client: reqwest::Client,
    pub(crate) public_url: String,
    /// If set, all commands are restricted to this channel.
    pub(crate) channel_id: Option<serenity::ChannelId>,
    /// GitHub App ID (numeric ID or client ID string like Iv1.xxx).
    pub(crate) github_app_id: Option<String>,
    /// GitHub App private key PEM content.
    pub(crate) github_private_key: Option<String>,
    /// GitHub repo in "owner/repo" format.
    pub(crate) github_repo: Option<String>,
    /// GitHub username assigned to `/report` issues, or `None` for no assignee.
    pub(crate) github_issue_assignee: Option<String>,
    /// Lavalink client, present when LAVALINK_HOST and LAVALINK_PASSWORD are set.
    pub(crate) lavalink: Option<LavalinkClient>,
    /// Anthropic API key for AI-generated issue titles in /report.
    pub(crate) anthropic_api_key: Option<String>,
    /// Anthropic model used for AI-generated issue titles in /report.
    pub(crate) anthropic_model: String,
}

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;

/// Rejects the command if not in the configured channel.
pub(crate) async fn check_channel(ctx: Context<'_>) -> Result<bool, Error> {
    let Some(allowed) = ctx.data().channel_id else {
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

fn on_error(error: poise::FrameworkError<'_, Data, Error>) -> poise::BoxFuture<'_, ()> {
    Box::pin(async move {
        if let Err(e) = poise::builtins::on_error(error).await {
            tracing::error!("Error handler failed: {}", e);
        }
    })
}

pub async fn build_framework(
    http_client: reqwest::Client,
    public_url: String,
    bot_token: String,
    channel_id: Option<serenity::ChannelId>,
    github: GithubConfig,
    lavalink: LavalinkConfig,
    anthropic: AnthropicConfig,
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

                let lavalink = match (lavalink.host, lavalink.password) {
                    (Some(host), Some(password)) => {
                        let lavalink_events = events::Events {
                            ready: Some(lavalink_events::ready_event),
                            track_start: Some(lavalink_events::track_start),
                            track_end: Some(lavalink_events::track_end),
                            ..Default::default()
                        };

                        // Detect SSL from scheme prefix: https:// or wss://
                        let (is_ssl, hostname) = if let Some(h) = host
                            .strip_prefix("https://")
                            .or_else(|| host.strip_prefix("wss://"))
                        {
                            (true, h.to_string())
                        } else {
                            let h = host
                                .strip_prefix("http://")
                                .or_else(|| host.strip_prefix("ws://"))
                                .unwrap_or(&host);
                            (false, h.to_string())
                        };

                        let node = NodeBuilder {
                            hostname,
                            is_ssl,
                            events: events::Events::default(),
                            password,
                            user_id: ctx.cache.current_user().id.into(),
                            session_id: None,
                        };

                        let client = LavalinkClient::new(
                            lavalink_events,
                            vec![node],
                            NodeDistributionStrategy::round_robin(),
                        )
                        .await;

                        lavalink.handle.set(client.clone()).ok();
                        Some(client)
                    }
                    _ => None,
                };

                Ok(Data {
                    http_client,
                    public_url,
                    channel_id,
                    github_app_id: github.app_id,
                    github_private_key: github.private_key,
                    github_repo: github.repo,
                    github_issue_assignee: github.issue_assignee,
                    lavalink,
                    anthropic_api_key: anthropic.api_key,
                    anthropic_model: anthropic.model,
                })
            })
        })
        .build();

    let intents =
        serenity::GatewayIntents::non_privileged() | serenity::GatewayIntents::GUILD_VOICE_STATES;

    let mut client = serenity::ClientBuilder::new(bot_token, intents)
        .framework(framework)
        .register_songbird()
        .await?;

    client.start().await?;
    Ok(())
}
