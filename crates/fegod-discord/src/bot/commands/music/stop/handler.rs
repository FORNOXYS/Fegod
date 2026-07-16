use super::super::helpers::{lavalink_guard, player_guard, PlayerData};
use crate::bot::{check_channel, Context, Error};

/// Stop playback and disconnect the bot from its voice channel.
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn stop(ctx: Context<'_>) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music stop command from user {} in guild {:?}",
        ctx.author().name,
        guild_id
    );

    if let Ok(data) = player.data::<PlayerData>() {
        data.cancel_idle_task();
    }

    let manager = songbird::get(ctx.serenity_context())
        .await
        .ok_or_else(|| anyhow::anyhow!("Songbird not initialized"))?;

    lava_client.delete_player(guild_id).await?;

    if manager.get(guild_id).is_some() {
        manager.remove(guild_id).await?;
    }

    ctx.say("Stopped playback and left the voice channel.")
        .await?;
    Ok(())
}
