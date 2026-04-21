use chrono::Utc;

use crate::bot::{check_channel, Context, Error};
use crate::discord::{
    send_webhook, Embed, EmbedField, EmbedFooter, WebhookMessage, COLOR_INVESTIGATING,
};

/// Send a test Claude status incident embed to the configured webhook channel.
#[poise::command(slash_command, check = "check_channel")]
pub async fn test_status(ctx: Context<'_>) -> Result<(), Error> {
    tracing::debug!(
        "Received /test-status command from user {}",
        ctx.author().name
    );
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
            timestamp: now,
        }],
        username: "Claude Status".to_string(),
        avatar_url: "https://cdn.brandfetch.io/idmJWF3N6i/theme/dark/symbol.png".to_string(),
    };

    let data = ctx.data();
    match send_webhook(&data.http_client, &data.claude_status_webhook_url, &message).await {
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
