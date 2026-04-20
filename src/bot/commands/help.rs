use crate::bot::{Context, Error};

/// Show all available commands and how to use them.
#[poise::command(slash_command)]
pub async fn help(ctx: Context<'_>) -> Result<(), Error> {
    ctx.send(
        poise::CreateReply::default()
            .embed(
                poise::serenity_prelude::CreateEmbed::new()
                    .title("Fegod Bot — Command Reference")
                    .color(0x58a6ff_u32)
                    .field("/ping", "Check the bot is online and responding.", false)
                    .field(
                        "/api-docs",
                        "Show the API documentation URL for the webhook server.",
                        false,
                    )
                    .field(
                        "/feature-request `<text>`",
                        "Submit a feature request (use in the feature-request channel).",
                        false,
                    )
                    .field(
                        "/bug-report `<description>` `[steps]`",
                        "Report a bug (use in the feature-request channel).",
                        false,
                    )
                    .field(
                        "/test-status",
                        "Send a test **investigating** incident embed to the webhook channel.",
                        false,
                    )
                    .field(
                        "/test-resolved",
                        "Send a test **resolved** incident embed to the webhook channel.",
                        false,
                    )
                    .field("/help", "Show this command reference.", false),
            )
            .ephemeral(true),
    )
    .await?;
    Ok(())
}
