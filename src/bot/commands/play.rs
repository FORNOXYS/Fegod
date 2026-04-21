use crate::bot::{check_command_channel, Context, Error};
use songbird::input::{Compose, YoutubeDl};

// songbird 0.4 depends on reqwest 0.11; the project uses 0.12 — incompatible Client types.
use reqwest_v11::Client as SongbirdClient;

/// Play a song in your current voice channel (song name or YouTube URL).
#[poise::command(slash_command, guild_only, check = "check_command_channel")]
pub async fn play(
    ctx: Context<'_>,
    #[description = "Song name or YouTube URL"] query: String,
) -> Result<(), Error> {
    let guild_id = ctx.guild_id().unwrap();

    let channel_id = {
        let guild = ctx.guild().ok_or("Not in a guild")?;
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
        return Ok(());
    };

    ctx.defer().await?;

    let manager = songbird::get(ctx.serenity_context())
        .await
        .ok_or("Songbird not initialized — contact an admin")?;

    let handler_lock = manager.join(guild_id, channel_id).await?;

    // Treat bare text as a YouTube search; pass URLs through directly.
    let search_query = if query.starts_with("http://") || query.starts_with("https://") {
        query.clone()
    } else {
        format!("ytsearch1:{}", query)
    };

    let mut src = YoutubeDl::new(SongbirdClient::new(), search_query);

    // Fetch title before handing ownership to the handler.
    let title = src
        .aux_metadata()
        .await
        .ok()
        .and_then(|m| m.title)
        .unwrap_or_else(|| query.clone());

    {
        let mut handler = handler_lock.lock().await;
        handler.play_input(src.into());
    }

    ctx.say(format!("Now playing in <#{}>: **{}**", channel_id, title))
        .await?;

    Ok(())
}

/// Stop playback and disconnect the bot from its voice channel.
#[poise::command(slash_command, guild_only, check = "check_command_channel")]
pub async fn stop(ctx: Context<'_>) -> Result<(), Error> {
    let guild_id = ctx.guild_id().unwrap();

    let manager = songbird::get(ctx.serenity_context())
        .await
        .ok_or("Songbird not initialized")?;

    if manager.get(guild_id).is_none() {
        ctx.send(
            poise::CreateReply::default()
                .content("I'm not in a voice channel.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    manager.remove(guild_id).await?;
    ctx.say("Stopped playback and left the voice channel.")
        .await?;
    Ok(())
}
