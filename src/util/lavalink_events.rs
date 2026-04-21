use lavalink_rs::{model::events, prelude::*};

#[lavalink_rs::hook]
pub async fn ready_event(client: LavalinkClient, session_id: String, _event: &events::Ready) {
    if let Err(e) = client.delete_all_player_contexts().await {
        tracing::warn!("Failed to clean up Lavalink player contexts: {}", e);
    }
    tracing::info!("Lavalink session ready: {}", session_id);
}

#[lavalink_rs::hook]
pub async fn track_start(_client: LavalinkClient, _session_id: String, event: &events::TrackStart) {
    tracing::debug!(
        "Track started in guild {}: {} - {}",
        event.guild_id,
        event.track.info.author,
        event.track.info.title,
    );
}

#[lavalink_rs::hook]
pub async fn track_end(_client: LavalinkClient, _session_id: String, event: &events::TrackEnd) {
    tracing::debug!(
        "Track ended in guild {} (reason: {:?}): {} - {}",
        event.guild_id,
        event.reason,
        event.track.info.author,
        event.track.info.title,
    );
}
