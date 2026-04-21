use super::helpers::{lavalink_guard, player_guard};
use crate::bot::{check_channel, Context, Error};

/// Stop playback and disconnect the bot from its voice channel.
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn stop(ctx: Context<'_>) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (guild_id, _player) = player_guard!(ctx, lava_client);

    let manager = songbird::get(ctx.serenity_context())
        .await
        .ok_or("Songbird not initialized")?;

    lava_client.delete_player(guild_id).await?;

    if manager.get(guild_id).is_some() {
        manager.remove(guild_id).await?;
    }

    ctx.say("Stopped playback and left the voice channel.")
        .await?;
    Ok(())
}
