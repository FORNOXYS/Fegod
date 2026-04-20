use chrono::Utc;
use poise::serenity_prelude as serenity;

use crate::discord::{
    send_webhook, Embed, EmbedField, EmbedFooter, WebhookMessage, COLOR_INVESTIGATING,
    COLOR_RESOLVED,
};

pub struct Data {
    pub http_client: reqwest::Client,
    pub discord_webhook_url: String,
    /// If set, commands are only accepted from this channel.
    pub allowed_channel_id: Option<serenity::ChannelId>,
}

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;

/// Rejects the command with an ephemeral message if the channel is not allowed.
async fn check_channel(ctx: Context<'_>) -> Result<bool, Error> {
    let Some(allowed) = ctx.data().allowed_channel_id else {
        return Ok(true); // no restriction configured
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

/// Check that the bot is online and responding.
#[poise::command(slash_command, check = "check_channel")]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("Pong! Bot is online and watching status.claude.ai.")
        .await?;
    Ok(())
}

/// Send a test Claude status incident embed to the configured webhook channel.
#[poise::command(slash_command, check = "check_channel")]
pub async fn test_status(ctx: Context<'_>) -> Result<(), Error> {
    let now = Utc::now().to_rfc3339();

    let message = WebhookMessage {
        embeds: vec![Embed {
            title: "🔵 Claude Status Incident: API Elevated Error Rates [TEST]".to_string(),
            description: "We are investigating elevated error rates affecting a subset of users. \
                          This is a test message triggered via `/test-status`."
                .to_string(),
            color: COLOR_INVESTIGATING,
            url: Some("https://status.claude.ai".to_string()),
            fields: vec![
                EmbedField {
                    name: "Status".to_string(),
                    value: "🔵 Investigating".to_string(),
                    inline: true,
                },
                EmbedField {
                    name: "Impact".to_string(),
                    value: "minor".to_string(),
                    inline: true,
                },
            ],
            footer: EmbedFooter {
                text: "status.claude.ai".to_string(),
                icon_url: "https://cdn.brandfetch.io/idmJWF3N6i/theme/dark/symbol.png".to_string(),
            },
            timestamp: now.clone(),
        }],
        username: "Claude Status".to_string(),
        avatar_url: "https://cdn.brandfetch.io/idmJWF3N6i/theme/dark/symbol.png".to_string(),
    };

    let data = ctx.data();
    match send_webhook(&data.http_client, &data.discord_webhook_url, &message).await {
        Ok(_) => {
            ctx.say("✅ Test status embed sent to the webhook channel!")
                .await?;
        }
        Err(e) => {
            ctx.say(format!("❌ Failed to send test embed: {}", e))
                .await?;
        }
    }

    Ok(())
}

/// Send a test Claude resolved incident embed to the configured webhook channel.
#[poise::command(slash_command, check = "check_channel")]
pub async fn test_resolved(ctx: Context<'_>) -> Result<(), Error> {
    let now = Utc::now().to_rfc3339();

    let message = WebhookMessage {
        embeds: vec![Embed {
            title: "✅ Claude Status Incident: API Elevated Error Rates [TEST]".to_string(),
            description: "This incident has been resolved. All systems are operational. \
                          This is a test message triggered via `/test-resolved`."
                .to_string(),
            color: COLOR_RESOLVED,
            url: Some("https://status.claude.ai".to_string()),
            fields: vec![EmbedField {
                name: "Status".to_string(),
                value: "✅ Resolved".to_string(),
                inline: true,
            }],
            footer: EmbedFooter {
                text: "status.claude.ai".to_string(),
                icon_url: "https://cdn.brandfetch.io/idmJWF3N6i/theme/dark/symbol.png".to_string(),
            },
            timestamp: now,
        }],
        username: "Claude Status".to_string(),
        avatar_url: "https://cdn.brandfetch.io/idmJWF3N6i/theme/dark/symbol.png".to_string(),
    };

    let data = ctx.data();
    match send_webhook(&data.http_client, &data.discord_webhook_url, &message).await {
        Ok(_) => {
            ctx.say("✅ Test resolved embed sent to the webhook channel!")
                .await?;
        }
        Err(e) => {
            ctx.say(format!("❌ Failed to send test embed: {}", e))
                .await?;
        }
    }

    Ok(())
}

pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![ping(), test_status(), test_resolved()]
}

pub fn on_error(error: poise::FrameworkError<'_, Data, Error>) -> poise::BoxFuture<'_, ()> {
    Box::pin(async move {
        if let Err(e) = poise::builtins::on_error(error).await {
            tracing::error!("Error handler failed: {}", e);
        }
    })
}

pub async fn build_framework(
    http_client: reqwest::Client,
    discord_webhook_url: String,
    bot_token: String,
    allowed_channel_id: Option<serenity::ChannelId>,
) -> anyhow::Result<()> {
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: all(),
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
                    allowed_channel_id,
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
