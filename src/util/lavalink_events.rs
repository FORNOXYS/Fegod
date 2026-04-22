use crate::bot::commands::music::helpers::LoopMode;
use crate::bot::commands::music::PlayerData;
use lavalink_rs::{model::events, prelude::*};
use std::sync::Arc;

const IDLE_DISCONNECT_SECS: u64 = 300;

#[lavalink_rs::hook]
pub async fn ready_event(client: LavalinkClient, session_id: String, _event: &events::Ready) {
    if let Err(e) = client.delete_all_player_contexts().await {
        tracing::warn!("Failed to clean up Lavalink player contexts: {}", e);
    }
    tracing::info!("Lavalink session ready: {}", session_id);
}

#[lavalink_rs::hook]
pub async fn track_start(client: LavalinkClient, _session_id: String, event: &events::TrackStart) {
    tracing::debug!(
        "Track started in guild {}: {} - {}",
        event.guild_id,
        event.track.info.author,
        event.track.info.title,
    );

    if let Some(player) = client.get_player_context(event.guild_id) {
        if let Ok(data) = player.data::<PlayerData>() {
            data.cancel_idle_task();
        }
    }
}

#[lavalink_rs::hook]
pub async fn track_end(client: LavalinkClient, _session_id: String, event: &events::TrackEnd) {
    tracing::debug!(
        "Track ended in guild {} (reason: {:?}): {} - {}",
        event.guild_id,
        event.reason,
        event.track.info.author,
        event.track.info.title,
    );

    // Only re-queue for loop when the track finished naturally.
    if event.reason != events::TrackEndReason::Finished {
        return;
    }

    let Some(player) = client.get_player_context(event.guild_id) else {
        return;
    };

    let loop_mode = player
        .data::<PlayerData>()
        .ok()
        .map(|d| *d.loop_mode.lock().unwrap())
        .unwrap_or(LoopMode::Off);

    match loop_mode {
        LoopMode::Off => {
            let is_empty = player
                .get_queue()
                .get_queue()
                .await
                .map(|q| q.is_empty())
                .unwrap_or(true);

            if is_empty {
                if let Ok(data) = player.data::<PlayerData>() {
                    let guild_id = data.guild_id;
                    let songbird = Arc::clone(&data.songbird);
                    let lava = client.clone();

                    let handle = tokio::spawn(async move {
                        tokio::time::sleep(tokio::time::Duration::from_secs(IDLE_DISCONNECT_SECS))
                            .await;
                        tracing::info!(
                            "Auto-disconnecting from guild {} after {}s of inactivity",
                            guild_id,
                            IDLE_DISCONNECT_SECS
                        );
                        if let Err(e) = lava.delete_player(guild_id).await {
                            tracing::warn!(
                                "Auto-disconnect: failed to delete player in guild {}: {}",
                                guild_id,
                                e
                            );
                        }
                        if let Err(e) = songbird.remove(guild_id).await {
                            tracing::warn!(
                                "Auto-disconnect: failed to leave voice channel in guild {}: {}",
                                guild_id,
                                e
                            );
                        }
                    });

                    let mut idle_task = data.idle_task.lock().unwrap();
                    if let Some(old) = idle_task.take() {
                        old.abort();
                    }
                    *idle_task = Some(handle);
                }
            }
        }
        LoopMode::Track => {
            // Re-insert the ended track at the front so it replays.
            let track: TrackInQueue = event.track.clone().into();
            if let Err(e) = player.get_queue().push_to_front(track) {
                tracing::warn!("Loop (track): failed to re-queue track: {e}");
            }
        }
        LoopMode::Queue => {
            // Move the ended track to the back so the whole playlist cycles.
            let track: TrackInQueue = event.track.clone().into();
            if let Err(e) = player.get_queue().append(vec![track].into()) {
                tracing::warn!("Loop (queue): failed to re-queue track: {e}");
            }
        }
    }
}
