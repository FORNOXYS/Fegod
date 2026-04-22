use super::super::controls::get_loop_mode;
use super::super::helpers::{format_ms, lavalink_guard, player_guard, progress_bar, LoopMode};
use crate::bot::{check_channel, Context, Error};
use poise::serenity_prelude as serenity;

// ── Embed builder ──────────────────────────────────────────────────────────

#[allow(clippy::too_many_arguments)]
fn build_now_playing_embed(
    title: &str,
    author: &str,
    uri: Option<&str>,
    position_ms: u64,
    length_ms: u64,
    is_stream: bool,
    paused: bool,
    loop_mode: LoopMode,
    queue_len: usize,
    volume: u16,
) -> serenity::CreateEmbed {
    let status = if paused { "⏸ Paused" } else { "▶ Playing" };

    let duration_line = if is_stream {
        "🔴 Live stream".to_string()
    } else {
        format!(
            "`{}` {} `{}`",
            format_ms(position_ms),
            progress_bar(position_ms, length_ms),
            format_ms(length_ms)
        )
    };

    let mut embed = serenity::CreateEmbed::new()
        .title(format!("{status}  •  {title}"))
        .description(duration_line)
        .field("Artist", author, true)
        .field("Loop", loop_mode.label(), true)
        .field("Volume", format!("{}%", volume / 10), true)
        .field("Up next", format!("{queue_len} track(s) in queue"), false)
        .footer(serenity::CreateEmbedFooter::new(
            "Use /music pause · /music skip · /music stop · /music loop · /music shuffle",
        ))
        .color(if paused {
            serenity::Color::GOLD
        } else {
            serenity::Color::DARK_GREEN
        });

    if let Some(url) = uri {
        embed = embed.url(url);
    }
    embed
}

// ── Command: /music now ────────────────────────────────────────────────────

/// Show the current now-playing status.
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn now(ctx: Context<'_>) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music now command from user {} in guild {:?}",
        ctx.author().name,
        guild_id
    );

    let pd = player.get_player().await?;
    let Some(ref track) = pd.track else {
        ctx.send(
            poise::CreateReply::default()
                .content("Nothing is currently playing.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    };

    let info = &track.info;
    let loop_mode = get_loop_mode(&player);
    let queue_len = player.get_queue().get_queue().await?.len();

    let embed = build_now_playing_embed(
        &info.title,
        &info.author,
        info.uri.as_deref(),
        pd.state.position,
        info.length,
        info.is_stream,
        pd.paused,
        loop_mode,
        queue_len,
        pd.volume,
    );

    ctx.send(poise::CreateReply::default().embed(embed)).await?;

    Ok(())
}

// ── Command: /music volume ─────────────────────────────────────────────────

/// Set the playback volume (0–100).
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn volume(
    ctx: Context<'_>,
    #[description = "Volume level 0–100"]
    #[min = 0]
    #[max = 100]
    level: u8,
) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (_guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music volume command from user {} (level={})",
        ctx.author().name,
        level
    );

    // Lavalink accepts 0–1000 internally; we expose 0–100 and multiply.
    player.set_volume(u16::from(level) * 10).await?;

    let bar: String = (0..10u8)
        .map(|i| if i < level / 10 { '█' } else { '░' })
        .collect();

    ctx.say(format!("🔊 Volume set to **{level}%**  `{bar}`"))
        .await?;
    Ok(())
}

// ── Command: /music seek ───────────────────────────────────────────────────

/// Seek to a position in the current track (in seconds).
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn seek(
    ctx: Context<'_>,
    #[description = "Position to seek to (seconds)"]
    #[min = 0]
    seconds: u32,
) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music seek command from user {} in guild {:?} (seconds={})",
        ctx.author().name,
        guild_id,
        seconds
    );

    let pd = player.get_player().await?;
    let Some(ref track) = pd.track else {
        ctx.send(
            poise::CreateReply::default()
                .content("Nothing is currently playing.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    };

    if track.info.is_stream {
        ctx.send(
            poise::CreateReply::default()
                .content("Cannot seek in a live stream.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    let length_secs = track.info.length / 1000;
    if u64::from(seconds) > length_secs {
        ctx.send(
            poise::CreateReply::default()
                .content(format!(
                    "Seek position **{seconds}s** exceeds track length ({}).",
                    format_ms(track.info.length)
                ))
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    let position_ms = u64::from(seconds) * 1000;
    lava_client
        .update_player(
            guild_id,
            &lavalink_rs::model::http::UpdatePlayer {
                position: Some(position_ms),
                ..Default::default()
            },
            false,
        )
        .await?;

    ctx.say(format!("⏩ Seeked to **{}**.", format_ms(position_ms)))
        .await?;
    Ok(())
}
