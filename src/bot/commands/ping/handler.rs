use crate::bot::{check_channel, Context, Error};

/// Check that the bot is online and responding.
#[poise::command(slash_command, check = "check_channel")]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    tracing::debug!("Received ping command from user {}", ctx.author().name);
    ctx.say("Pong! Bot is online.").await?;
    Ok(())
}
