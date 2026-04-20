use crate::bot::{check_command_channel, Context, Error};

/// Check that the bot is online and responding.
#[poise::command(slash_command, check = "check_command_channel")]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("Pong! Bot is online.").await?;
    Ok(())
}
