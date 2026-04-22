use crate::bot::{Context, Error};

/// Show all available commands and how to use them.
#[poise::command(slash_command)]
pub async fn help(ctx: Context<'_>) -> Result<(), Error> {
    tracing::debug!("Received /help command from user {}", ctx.author().name);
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
                        "🎵 **Music** — `/music <subcommand>`",
                        "\
`play <query>` · Play a song (name or YouTube URL)\n\
`stop` · Stop playback and disconnect\n\
`pause` / `resume` · Pause or resume the current track\n\
`skip [n]` · Skip 1 or *n* tracks\n\
`loop` · Cycle loop mode: Off → Track → Queue → Off\n\
`shuffle` · Shuffle the queue\n\
`now` · Interactive now-playing panel with controls *(3 min)*\n\
`volume <0-100>` · Set playback volume\n\
`seek <seconds>` · Seek to a position in the current track\n\
`queue` · Paginated queue viewer with ◀ ▶ navigation\n\
`queue-remove <pos>` · Remove a track by position (1-based)\n\
`queue-clear` · Clear the entire queue\n\
`queue-move <from> <to>` · Move a track to a different position",
                        false,
                    )
                    .field("/version", "Show the current bot version.", false)
                    .field("/help", "Show this command reference.", false),
            )
            .ephemeral(true),
    )
    .await?;
    Ok(())
}
