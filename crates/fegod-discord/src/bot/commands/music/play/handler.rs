use super::super::helpers::{join_voice, lavalink_guard};
use crate::bot::{check_channel, Context, Error};
use lavalink_rs::prelude::*;

/// Play a song in your current voice channel (song name or YouTube URL).
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn play(
    ctx: Context<'_>,
    #[description = "Song name or YouTube URL"] query: String,
) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    // Safe: the command is `guild_only`, so poise guarantees a guild context.
    let guild_id = ctx
        .guild_id()
        .expect("guild_only command guarantees a guild context");
    tracing::debug!(
        "Received /music play command from user {} in guild {:?} with query {:?}",
        ctx.author().name,
        guild_id,
        query
    );

    let in_channel = {
        use std::ops::Deref;
        ctx.guild()
            .ok_or_else(|| anyhow::anyhow!("Not in a guild"))?
            .deref()
            .clone()
            .voice_states
            .get(&ctx.author().id)
            .and_then(|vs| vs.channel_id)
            .is_some()
    };
    let already_joined = lava_client.get_player_context(guild_id).is_some();

    if !in_channel && !already_joined {
        ctx.send(
            poise::CreateReply::default()
                .content("You must be in a voice channel first.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    ctx.defer().await?;

    if !join_voice(&ctx, guild_id).await? {
        return Ok(());
    }

    let Some(player) = lava_client.get_player_context(guild_id) else {
        ctx.say("Failed to create music player.").await?;
        return Ok(());
    };

    let search_query = if query.starts_with("http://") || query.starts_with("https://") {
        query.clone()
    } else {
        format!("ytsearch:{query}")
    };

    let loaded = lava_client.load_tracks(guild_id, &search_query).await?;

    let tracks: Vec<TrackInQueue> = match loaded.data {
        Some(TrackLoadData::Track(t)) => vec![t.into()],
        Some(TrackLoadData::Search(results)) => {
            let first = results
                .into_iter()
                .next()
                .ok_or_else(|| anyhow::anyhow!("No results found"))?;
            vec![first.into()]
        }
        Some(TrackLoadData::Playlist(pl)) => {
            let count = pl.tracks.len();
            let name = pl.info.name.clone();
            let tracks: Vec<TrackInQueue> = pl.tracks.into_iter().map(Into::into).collect();
            let queue = player.get_queue();
            queue.append(tracks.into())?;
            if let Ok(pd) = player.get_player().await {
                if pd.track.is_none() {
                    player.skip()?;
                }
            }
            ctx.say(format!(
                "Added **{count}** tracks from playlist **{name}** to the queue."
            ))
            .await?;
            return Ok(());
        }
        _ => {
            ctx.say("No results found for that query.").await?;
            return Ok(());
        }
    };

    let title = tracks[0].track.info.title.clone();
    let currently_playing = player
        .get_player()
        .await
        .ok()
        .map(|p| p.track.is_some())
        .unwrap_or(false);

    let queue = player.get_queue();
    queue.append(tracks.into())?;

    if !currently_playing {
        player.skip()?;
        ctx.say(format!("Now playing: **{title}**")).await?;
    } else {
        ctx.say(format!("Added to queue: **{title}**")).await?;
    }

    Ok(())
}
