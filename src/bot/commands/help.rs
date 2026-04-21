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
                        "/report bug",
                        "Report a bug via a modal form — filed as a GitHub issue.",
                        false,
                    )
                    .field(
                        "/report feature",
                        "Submit a feature request via a modal form — filed as a GitHub issue.",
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
                    .field(
                        "/play `<query>`",
                        "Play a song in your voice channel (song name or YouTube URL).",
                        false,
                    )
                    .field(
                        "/stop",
                        "Stop playback and disconnect the bot from the voice channel.",
                        false,
                    )
                    .field("/help", "Show this command reference.", false),
            )
            .ephemeral(true),
    )
    .await?;
    Ok(())
}
