use super::super::controls::get_loop_mode;
use super::super::helpers::{
    format_ms, lavalink_guard, player_guard, progress_bar, shuffle_vec, LoopMode, PlayerData,
};
use crate::bot::{check_channel, Context, Error};
use lavalink_rs::player_context::TrackInQueue;
use poise::serenity_prelude as serenity;

// ── Embed / button builders ────────────────────────────────────────────────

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

fn build_controls(paused: bool, loop_mode: LoopMode) -> serenity::CreateActionRow {
    let pause_resume = if paused {
        serenity::CreateButton::new("np_resume")
            .label("▶ Resume")
            .style(serenity::ButtonStyle::Success)
    } else {
        serenity::CreateButton::new("np_pause")
            .label("⏸ Pause")
            .style(serenity::ButtonStyle::Secondary)
    };

    let loop_style = match loop_mode {
        LoopMode::Off => serenity::ButtonStyle::Secondary,
        LoopMode::Track | LoopMode::Queue => serenity::ButtonStyle::Primary,
    };

    serenity::CreateActionRow::Buttons(vec![
        pause_resume,
        serenity::CreateButton::new("np_skip")
            .label("⏭ Skip")
            .style(serenity::ButtonStyle::Secondary),
        serenity::CreateButton::new("np_stop")
            .label("⏹ Stop")
            .style(serenity::ButtonStyle::Danger),
        serenity::CreateButton::new("np_loop")
            .label(loop_mode.label())
            .emoji(serenity::ReactionType::Unicode(
                loop_mode.emoji().to_string(),
            ))
            .style(loop_style),
        serenity::CreateButton::new("np_shuffle")
            .label("🔀 Shuffle")
            .style(serenity::ButtonStyle::Secondary),
    ])
}

fn build_disabled_controls() -> serenity::CreateActionRow {
    serenity::CreateActionRow::Buttons(vec![
        serenity::CreateButton::new("np_d1")
            .label("⏸ Pause")
            .style(serenity::ButtonStyle::Secondary)
            .disabled(true),
        serenity::CreateButton::new("np_d2")
            .label("⏭ Skip")
            .style(serenity::ButtonStyle::Secondary)
            .disabled(true),
        serenity::CreateButton::new("np_d3")
            .label("⏹ Stop")
            .style(serenity::ButtonStyle::Danger)
            .disabled(true),
        serenity::CreateButton::new("np_d4")
            .label("🔁 Loop")
            .style(serenity::ButtonStyle::Secondary)
            .disabled(true),
        serenity::CreateButton::new("np_d5")
            .label("🔀 Shuffle")
            .style(serenity::ButtonStyle::Secondary)
            .disabled(true),
    ])
}

// ── Command: /music now ────────────────────────────────────────────────────

/// Show the now-playing panel with interactive controls (active for 3 min).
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
    let row = build_controls(pd.paused, loop_mode);

    let reply = ctx
        .send(
            poise::CreateReply::default()
                .embed(embed)
                .components(vec![row]),
        )
        .await?;

    let msg = reply.message().await?;
    let msg_id = msg.id;
    let shard = ctx.serenity_context().shard.clone();
    let http = ctx.serenity_context().http.clone();

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(180);

    loop {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining.is_zero() {
            break;
        }

        let Some(interaction) = serenity::collector::ComponentInteractionCollector::new(&shard)
            .message_id(msg_id)
            .timeout(remaining)
            .await
        else {
            break;
        };

        let custom_id = interaction.data.custom_id.clone();
        tracing::debug!("now-playing panel button pressed: {:?}", custom_id);

        let current_pd = match player.get_player().await {
            Ok(p) => p,
            Err(_) => break,
        };

        match custom_id.as_str() {
            "np_pause" => {
                if current_pd.track.is_some() && !current_pd.paused {
                    let _ = player.set_pause(true).await;
                }
            }
            "np_resume" => {
                if current_pd.paused {
                    let _ = player.set_pause(false).await;
                }
            }
            "np_skip" => {
                let _ = player.skip();
            }
            "np_stop" => {
                let _ = lava_client.delete_player(guild_id).await;
                if let Some(manager) = songbird::get(ctx.serenity_context()).await {
                    if manager.get(guild_id).is_some() {
                        let _ = manager.remove(guild_id).await;
                    }
                }
                interaction
                    .create_response(
                        &http,
                        serenity::CreateInteractionResponse::UpdateMessage(
                            serenity::CreateInteractionResponseMessage::new()
                                .embed(
                                    serenity::CreateEmbed::new()
                                        .title("⏹ Stopped")
                                        .description("Playback ended and bot disconnected.")
                                        .color(serenity::Color::DARK_RED),
                                )
                                .components(vec![build_disabled_controls()]),
                        ),
                    )
                    .await?;
                break;
            }
            "np_loop" => {
                if let Ok(data) = player.data::<PlayerData>() {
                    let mut mode = data.loop_mode.lock().unwrap();
                    *mode = mode.cycle();
                }
            }
            "np_shuffle" => {
                let queue_ref = player.get_queue();
                if let Ok(deque) = queue_ref.get_queue().await {
                    let mut tracks: Vec<TrackInQueue> = deque.into_iter().collect();
                    if !tracks.is_empty() {
                        shuffle_vec(&mut tracks);
                        let _ = queue_ref.clear();
                        let _ = queue_ref.append(tracks.into());
                    }
                }
            }
            _ => {
                interaction
                    .create_response(&http, serenity::CreateInteractionResponse::Acknowledge)
                    .await?;
                continue;
            }
        }

        // Rebuild the panel from fresh state.
        let fresh_pd = match player.get_player().await {
            Ok(p) => p,
            Err(_) => break,
        };
        let fresh_loop = get_loop_mode(&player);
        let fresh_queue_len = player
            .get_queue()
            .get_queue()
            .await
            .map(|q| q.len())
            .unwrap_or(0);

        let new_embed = if let Some(ref t) = fresh_pd.track {
            build_now_playing_embed(
                &t.info.title,
                &t.info.author,
                t.info.uri.as_deref(),
                fresh_pd.state.position,
                t.info.length,
                t.info.is_stream,
                fresh_pd.paused,
                fresh_loop,
                fresh_queue_len,
                fresh_pd.volume,
            )
        } else {
            serenity::CreateEmbed::new()
                .title("Queue finished")
                .description("No more tracks. Use `/music play` to add more.")
                .color(serenity::Color::DARK_GREY)
        };

        let new_row = if fresh_pd.track.is_some() {
            build_controls(fresh_pd.paused, fresh_loop)
        } else {
            build_disabled_controls()
        };

        interaction
            .create_response(
                &http,
                serenity::CreateInteractionResponse::UpdateMessage(
                    serenity::CreateInteractionResponseMessage::new()
                        .embed(new_embed)
                        .components(vec![new_row]),
                ),
            )
            .await?;

        if fresh_pd.track.is_none() {
            break;
        }
    }

    // Disable buttons once the collector expires.
    let _ = reply
        .edit(
            ctx,
            poise::CreateReply::default().components(vec![build_disabled_controls()]),
        )
        .await;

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
