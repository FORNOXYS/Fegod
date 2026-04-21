use chrono::Utc;

use crate::bot::{check_channel, Context, Error};
use crate::discord::{
    send_webhook, Embed, EmbedField, EmbedFooter, WebhookMessage, COLOR_RESOLVED,
};

/// Send a test Claude resolved incident embed to the configured webhook channel.
#[poise::command(slash_command, check = "check_channel")]
pub async fn test_resolved(ctx: Context<'_>) -> Result<(), Error> {
    tracing::debug!(
        "Received /test-resolved command from user {}",
        ctx.author().name
    );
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
    match send_webhook(&data.http_client, &data.claude_status_webhook_url, &message).await {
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
