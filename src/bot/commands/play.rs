use crate::bot::{check_channel, Context, Error};
use lavalink_rs::prelude::*;
use poise::serenity_prelude as serenity;
use std::ops::Deref;

/// Joins the author's voice channel and creates a Lavalink player for this guild.
/// Returns Ok(true) if successfully joined, Ok(false) if user feedback was already sent.
async fn join_voice(ctx: &Context<'_>, guild_id: serenity::GuildId) -> Result<bool, Error> {
    let lava_client = ctx
        .data()
        .lavalink
        .as_ref()
        .ok_or("Lavalink not configured")?;

    if lava_client.get_player_context(guild_id).is_some() {
        return Ok(true);
    }

    let channel_id = {
        let guild = ctx.guild().ok_or("Not in a guild")?.deref().clone();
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
        .ok_or("Songbird not initialized")?;

    match manager.join_gateway(guild_id, channel_id).await {
        Ok((connection_info, _)) => {
            lava_client
                .create_player_context_with_data::<()>(
                    guild_id,
                    connection_info,
                    std::sync::Arc::new(()),
                )
                .await?;
            Ok(true)
        }
        Err(e) => Err(format!("Failed to join voice channel: {e}").into()),
    }
}

/// Play a song in your current voice channel (song name or YouTube URL).
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn play(
    ctx: Context<'_>,
    #[description = "Song name or YouTube URL"] query: String,
) -> Result<(), Error> {
    let Some(lava_client) = ctx.data().lavalink.as_ref() else {
        ctx.send(
            poise::CreateReply::default()
                .content("Music is not configured on this bot.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    };

    let guild_id = ctx.guild_id().unwrap();

    // Check voice state before deferring so we can respond ephemerally.
    let in_channel = {
        let guild = ctx.guild().ok_or("Not in a guild")?.deref().clone();
        guild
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
        format!("ytsearch:{}", query)
    };

    let loaded = lava_client.load_tracks(guild_id, &search_query).await?;

    let tracks: Vec<TrackInQueue> = match loaded.data {
        Some(TrackLoadData::Track(t)) => vec![t.into()],
        Some(TrackLoadData::Search(results)) => {
            let first = results.into_iter().next().ok_or("No results found")?;
            vec![first.into()]
        }
        Some(TrackLoadData::Playlist(pl)) => {
            let count = pl.tracks.len();
            let name = pl.info.name.clone();
            let tracks: Vec<TrackInQueue> = pl.tracks.into_iter().map(Into::into).collect();

            let queue = player.get_queue();
            queue.append(tracks.into())?;

            if let Ok(player_data) = player.get_player().await {
                if player_data.track.is_none() {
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

/// Stop playback and disconnect the bot from its voice channel.
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn stop(ctx: Context<'_>) -> Result<(), Error> {
    let Some(lava_client) = ctx.data().lavalink.as_ref() else {
        ctx.send(
            poise::CreateReply::default()
                .content("Music is not configured on this bot.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    };

    let guild_id = ctx.guild_id().unwrap();

    if lava_client.get_player_context(guild_id).is_none() {
        ctx.send(
            poise::CreateReply::default()
                .content("I'm not in a voice channel.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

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
