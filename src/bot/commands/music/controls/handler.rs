use super::super::helpers::{lavalink_guard, player_guard, shuffle_vec, LoopMode, PlayerData};
use crate::bot::{check_channel, Context, Error};
use lavalink_rs::player_context::PlayerContext;

/// Pause the currently playing track.
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn pause(ctx: Context<'_>) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (_guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music pause command from user {}",
        ctx.author().name
    );

    let current = player.get_player().await?;
    if current.track.is_none() {
        ctx.send(
            poise::CreateReply::default()
                .content("Nothing is currently playing.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }
    if current.paused {
        ctx.send(
            poise::CreateReply::default()
                .content("Already paused. Use `/music resume` to continue.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    player.set_pause(true).await?;
    ctx.say("⏸ Paused.").await?;
    Ok(())
}

/// Resume the paused track.
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn resume(ctx: Context<'_>) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (_guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music resume command from user {}",
        ctx.author().name
    );

    let current = player.get_player().await?;
    if !current.paused {
        ctx.send(
            poise::CreateReply::default()
                .content("Not paused. Use `/music pause` to pause.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    player.set_pause(false).await?;
    ctx.say("▶ Resumed.").await?;
    Ok(())
}

/// Skip the current track (optionally skip multiple).
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn skip(
    ctx: Context<'_>,
    #[description = "Number of tracks to skip (default: 1)"]
    #[min = 1]
    #[max = 50]
    amount: Option<u32>,
) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (_guild_id, player) = player_guard!(ctx, lava_client);

    let amount = amount.unwrap_or(1) as usize;
    tracing::debug!(
        "Received /music skip command from user {} (amount={})",
        ctx.author().name,
        amount
    );

    if amount > 1 {
        // Remove (amount - 1) tracks from the front of the queue so skip() lands on
        // the correct track after the current one is dropped.
        let queue_ref = player.get_queue();
        let mut tracks: Vec<_> = queue_ref.get_queue().await?.into_iter().collect();
        let to_drain = (amount - 1).min(tracks.len());
        tracks.drain(0..to_drain);
        let _ = queue_ref.clear();
        queue_ref.append(tracks.into())?;
    }

    player.skip()?;

    if amount == 1 {
        ctx.say("⏭ Skipped.").await?;
    } else {
        ctx.say(format!("⏭ Skipped **{amount}** tracks.")).await?;
    }
    Ok(())
}

/// Set or cycle the loop mode. Pass a mode to set it directly, or omit to cycle.
#[poise::command(slash_command, guild_only, check = "check_channel", rename = "loop")]
pub async fn music_loop(
    ctx: Context<'_>,
    #[description = "Loop mode: off, track, or queue (omit to cycle)"] mode: Option<String>,
) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (_guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music loop command from user {} (mode={:?})",
        ctx.author().name,
        mode
    );

    let Ok(data) = player.data::<PlayerData>() else {
        ctx.say("Could not access player data.").await?;
        return Ok(());
    };

    // Validate and resolve the desired mode before acquiring the lock so we
    // don't hold the guard across the `.await` in the error branch.
    let mode_lower = mode.as_deref().map(|s| s.to_lowercase());
    let desired: Option<LoopMode> = match mode_lower.as_deref() {
        Some("off") => Some(LoopMode::Off),
        Some("track") => Some(LoopMode::Track),
        Some("queue") => Some(LoopMode::Queue),
        None => None,
        Some(other) => {
            ctx.send(
                poise::CreateReply::default()
                    .content(format!(
                        "Unknown loop mode **{other}**. Valid options: `off`, `track`, `queue`."
                    ))
                    .ephemeral(true),
            )
            .await?;
            return Ok(());
        }
    };

    let new_mode = {
        let mut current = data.loop_mode.lock().unwrap();
        let next = desired.unwrap_or_else(|| current.cycle());
        *current = next;
        next
    };

    ctx.say(format!(
        "{} Loop mode set to **{}**.",
        new_mode.emoji(),
        new_mode.label().trim_start_matches("Loop: ")
    ))
    .await?;
    Ok(())
}

/// Shuffle the upcoming tracks in the queue.
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn shuffle(ctx: Context<'_>) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (_guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music shuffle command from user {}",
        ctx.author().name
    );

    let queue_ref = player.get_queue();
    let mut tracks: Vec<_> = queue_ref.get_queue().await?.into_iter().collect();

    if tracks.is_empty() {
        ctx.send(
            poise::CreateReply::default()
                .content("The queue is empty.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    let count = tracks.len();
    shuffle_vec(&mut tracks);
    let _ = queue_ref.clear();
    queue_ref.append(tracks.into())?;

    ctx.say(format!("🔀 Queue shuffled ({count} tracks)."))
        .await?;
    Ok(())
}

/// Returns the current loop mode for a player (or Off if unavailable).
pub fn get_loop_mode(player: &PlayerContext) -> LoopMode {
    player
        .data::<PlayerData>()
        .ok()
        .map(|d| *d.loop_mode.lock().unwrap())
        .unwrap_or(LoopMode::Off)
}
