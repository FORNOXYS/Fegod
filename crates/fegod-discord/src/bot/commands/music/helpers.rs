use crate::bot::{Context, Error};
use lavalink_rs::player_context::{PlayerContext, TrackInQueue};
use poise::serenity_prelude as serenity;
use std::ops::Deref;
use std::sync::Arc;

/// Player state (`PlayerData`, `LoopMode`) and the `get_loop_mode` / `format_ms`
/// helpers now live in the dependency-light `fegod-player` leaf crate. Re-export
/// them here so the bot's music commands keep importing from `helpers::`
/// unchanged, and so `fegod-http` no longer has to reach through this crate.
pub use fegod_player::{format_ms, get_loop_mode, LoopMode, PlayerData};

/// Snapshot the pending queue (everything after the current track) as a `Vec`.
pub async fn queue_tracks(player: &PlayerContext) -> Result<Vec<TrackInQueue>, Error> {
    Ok(player.get_queue().get_queue().await?.into_iter().collect())
}

/// Replace the pending queue with `tracks` (clear + append). The single home
/// for the clear-then-append write-back — it logs a failed `clear()` instead
/// of silently swallowing the error like the five call sites used to.
pub fn replace_queue(player: &PlayerContext, tracks: Vec<TrackInQueue>) -> Result<(), Error> {
    let queue_ref = player.get_queue();
    if let Err(e) = queue_ref.clear() {
        tracing::warn!("Failed to clear queue before re-append: {e}");
    }
    queue_ref.append(tracks.into())?;
    Ok(())
}

/// Read the pending queue into a `Vec`, apply `f`, then write it back. Shared
/// home for the get→collect→mutate→clear→append dance.
pub async fn mutate_queue<F>(player: &PlayerContext, f: F) -> Result<(), Error>
where
    F: FnOnce(&mut Vec<TrackInQueue>),
{
    let mut tracks = queue_tracks(player).await?;
    f(&mut tracks);
    replace_queue(player, tracks)
}

/// Await the next component interaction on `msg_id`, or `None` once `deadline`
/// passes. Encapsulates the deadline/remaining/timeout dance shared by the
/// `/music now` and `/music queue` interactive panels.
pub async fn next_interaction(
    shard: &serenity::ShardMessenger,
    msg_id: serenity::MessageId,
    deadline: std::time::Instant,
) -> Option<serenity::ComponentInteraction> {
    let remaining = deadline.saturating_duration_since(std::time::Instant::now());
    if remaining.is_zero() {
        return None;
    }
    serenity::collector::ComponentInteractionCollector::new(shard)
        .message_id(msg_id)
        .timeout(remaining)
        .await
}

pub fn progress_bar(position_ms: u64, length_ms: u64) -> String {
    if length_ms == 0 {
        return "──────────────────────".to_string();
    }
    let filled = ((position_ms as f64 / length_ms as f64) * 20.0) as usize;
    let filled = filled.min(20);
    (0..20usize)
        .map(|i| if i < filled { '▓' } else { '░' })
        .collect()
}

/// Joins the author's voice channel and creates a Lavalink player with `PlayerData`.
/// Returns `Ok(true)` if already joined or successfully joined, `Ok(false)` if user feedback
/// was sent (user not in a channel).
pub async fn join_voice(ctx: &Context<'_>, guild_id: serenity::GuildId) -> Result<bool, Error> {
    let lava_client = ctx
        .data()
        .lavalink
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("Lavalink not configured"))?;

    if lava_client.get_player_context(guild_id).is_some() {
        return Ok(true);
    }

    let channel_id = {
        let guild = ctx
            .guild()
            .ok_or_else(|| anyhow::anyhow!("Not in a guild"))?
            .deref()
            .clone();
        guild
            .voice_states
            .get(&ctx.author().id)
            .and_then(|vs| vs.channel_id)
    };

    let Some(channel_id) = channel_id else {
        ctx.send(
            poise::CreateReply::default()
                .content("You must be in a voice channel first.")
                .ephemeral(true),
        )
        .await?;
        return Ok(false);
    };

    let manager = songbird::get(ctx.serenity_context())
        .await
        .ok_or_else(|| anyhow::anyhow!("Songbird not initialized"))?;

    match manager.join_gateway(guild_id, channel_id).await {
        Ok((connection_info, _)) => {
            lava_client
                .create_player_context_with_data::<PlayerData>(
                    guild_id,
                    connection_info,
                    Arc::new(PlayerData::new(guild_id, Arc::clone(&manager))),
                )
                .await?;
            Ok(true)
        }
        Err(e) => Err(anyhow::anyhow!("Failed to join voice channel: {e}")),
    }
}

/// Returns early with an ephemeral error if Lavalink is not configured.
macro_rules! lavalink_guard {
    ($ctx:expr) => {{
        let Some(client) = $ctx.data().lavalink.as_ref() else {
            $ctx.send(
                poise::CreateReply::default()
                    .content("Music is not configured on this bot.")
                    .ephemeral(true),
            )
            .await?;
            return Ok(());
        };
        client
    }};
}

/// Returns early with an ephemeral error if there is no active player for this guild.
/// Expands to `(guild_id, player_context)`.
///
/// Every command using this macro is `guild_only`, so `guild_id()` is always
/// `Some` — poise rejects the invocation outside a guild before the body runs.
macro_rules! player_guard {
    ($ctx:expr, $lava:expr) => {{
        let gid = $ctx
            .guild_id()
            .expect("guild_only command guarantees a guild context");
        let Some(player) = $lava.get_player_context(gid) else {
            $ctx.send(
                poise::CreateReply::default()
                    .content("I'm not playing anything right now.")
                    .ephemeral(true),
            )
            .await?;
            return Ok(());
        };
        (gid, player)
    }};
}

pub(crate) use lavalink_guard;
pub(crate) use player_guard;

/// LCG-based Fisher-Yates in-place shuffle — no external crate needed.
pub fn shuffle_vec<T>(v: &mut [T]) {
    use std::time::{SystemTime, UNIX_EPOCH};
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64)
        .unwrap_or(12_345);

    for i in (1..v.len()).rev() {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let j = (seed >> 33) as usize % (i + 1);
        v.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_bar_zero_length_is_empty_track() {
        let bar = progress_bar(0, 0);
        assert_eq!(bar.chars().count(), 22);
        assert!(bar.chars().all(|c| c == '─'));
    }

    #[test]
    fn progress_bar_scales_fill_to_position() {
        // Start: no filled cells.
        assert_eq!(progress_bar(0, 100), "░".repeat(20));
        // Halfway: 10 filled cells.
        assert_eq!(
            progress_bar(50, 100),
            format!("{}{}", "▓".repeat(10), "░".repeat(10))
        );
        // Full: all 20 filled.
        assert_eq!(progress_bar(100, 100), "▓".repeat(20));
    }

    #[test]
    fn progress_bar_clamps_when_position_exceeds_length() {
        // Overshooting position must not exceed 20 filled cells.
        assert_eq!(progress_bar(500, 100), "▓".repeat(20));
    }

    #[test]
    fn shuffle_vec_preserves_all_elements() {
        let mut v: Vec<u32> = (0..50).collect();
        shuffle_vec(&mut v);
        let mut sorted = v.clone();
        sorted.sort();
        assert_eq!(sorted, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn shuffle_vec_handles_empty_and_single() {
        let mut empty: Vec<u32> = vec![];
        shuffle_vec(&mut empty);
        assert!(empty.is_empty());

        let mut single = vec![42];
        shuffle_vec(&mut single);
        assert_eq!(single, vec![42]);
    }
}
