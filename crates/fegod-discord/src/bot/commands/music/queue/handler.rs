use super::super::helpers::{format_ms, lavalink_guard, player_guard};
use crate::bot::{check_channel, Context, Error};
use lavalink_rs::player_context::TrackInQueue;
use poise::serenity_prelude as serenity;

const PAGE_SIZE: usize = 10;

fn build_queue_embed(
    tracks: &[TrackInQueue],
    page: usize,
    total_pages: usize,
    now_playing: Option<&str>,
) -> serenity::CreateEmbed {
    let start = page * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(tracks.len());

    let mut description = String::new();

    if let Some(title) = now_playing {
        description.push_str(&format!("**Now Playing:** {title}\n\n"));
    }

    if tracks[start..end].is_empty() {
        description.push_str("*The queue is empty.*");
    } else {
        for (i, t) in tracks[start..end].iter().enumerate() {
            let pos = start + i + 1;
            let info = &t.track.info;
            let dur = format_ms(info.length);
            description.push_str(&format!("**{pos}.** {} — `{dur}`\n", info.title));
        }
    }

    serenity::CreateEmbed::new()
        .title(format!("📋 Queue  (page {}/{})", page + 1, total_pages))
        .description(description)
        .footer(serenity::CreateEmbedFooter::new(format!(
            "{} track(s) queued",
            tracks.len()
        )))
        .color(serenity::Color::BLUE)
}

fn build_page_buttons(page: usize, total_pages: usize) -> serenity::CreateActionRow {
    let prev = serenity::CreateButton::new("queue_prev")
        .label("◀ Prev")
        .style(serenity::ButtonStyle::Secondary)
        .disabled(page == 0);
    let next = serenity::CreateButton::new("queue_next")
        .label("Next ▶")
        .style(serenity::ButtonStyle::Secondary)
        .disabled(page + 1 >= total_pages);
    serenity::CreateActionRow::Buttons(vec![prev, next])
}

/// Show the current queue with page navigation buttons.
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn queue(ctx: Context<'_>) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (_guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music queue command from user {}",
        ctx.author().name
    );

    let tracks: Vec<TrackInQueue> = player.get_queue().get_queue().await?.into_iter().collect();
    let now_playing = player
        .get_player()
        .await
        .ok()
        .and_then(|p| p.track)
        .map(|t| t.info.title.clone());

    let total_pages = (tracks.len().saturating_sub(1) / PAGE_SIZE + 1).max(1);
    let mut page: usize = 0;

    let embed = build_queue_embed(&tracks, page, total_pages, now_playing.as_deref());
    let row = build_page_buttons(page, total_pages);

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

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);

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

        tracing::debug!(
            "queue panel button pressed: {:?} (page {})",
            interaction.data.custom_id,
            page
        );
        match interaction.data.custom_id.as_str() {
            "queue_prev" => {
                page = page.saturating_sub(1);
            }
            "queue_next" => {
                if page + 1 < total_pages {
                    page += 1;
                }
            }
            _ => continue,
        }

        let fresh: Vec<TrackInQueue> = player.get_queue().get_queue().await?.into_iter().collect();
        let fresh_now = player
            .get_player()
            .await
            .ok()
            .and_then(|p| p.track)
            .map(|t| t.info.title.clone());
        let fresh_pages = (fresh.len().saturating_sub(1) / PAGE_SIZE + 1).max(1);
        page = page.min(fresh_pages.saturating_sub(1));

        let new_embed = build_queue_embed(&fresh, page, fresh_pages, fresh_now.as_deref());
        let new_row = build_page_buttons(page, fresh_pages);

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
    }

    // Disable navigation once the collector expires.
    let disabled_row = serenity::CreateActionRow::Buttons(vec![
        serenity::CreateButton::new("queue_prev")
            .label("◀ Prev")
            .style(serenity::ButtonStyle::Secondary)
            .disabled(true),
        serenity::CreateButton::new("queue_next")
            .label("Next ▶")
            .style(serenity::ButtonStyle::Secondary)
            .disabled(true),
    ]);
    let _ = reply
        .edit(
            ctx,
            poise::CreateReply::default().components(vec![disabled_row]),
        )
        .await;

    Ok(())
}

/// Remove a track from the queue by its position (1-based).
#[poise::command(
    slash_command,
    guild_only,
    check = "check_channel",
    rename = "queue-remove"
)]
pub async fn queue_remove(
    ctx: Context<'_>,
    #[description = "Position in the queue to remove (1-based)"]
    #[min = 1]
    position: u32,
) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (_guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music queue-remove command from user {} (position={})",
        ctx.author().name,
        position
    );

    let queue_ref = player.get_queue();
    let mut tracks: Vec<TrackInQueue> = queue_ref.get_queue().await?.into_iter().collect();
    let idx = (position as usize).saturating_sub(1);

    if idx >= tracks.len() {
        ctx.send(
            poise::CreateReply::default()
                .content(format!(
                    "Position **{position}** is out of range (queue has {} track(s)).",
                    tracks.len()
                ))
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    let removed = tracks.remove(idx);
    let _ = queue_ref.clear();
    queue_ref.append(tracks.into())?;

    ctx.say(format!(
        "🗑️ Removed **{}** from position **{position}**.",
        removed.track.info.title
    ))
    .await?;
    Ok(())
}

/// Clear all tracks from the queue (does not stop the current track).
#[poise::command(
    slash_command,
    guild_only,
    check = "check_channel",
    rename = "queue-clear"
)]
pub async fn queue_clear(ctx: Context<'_>) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (_guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music queue-clear command from user {}",
        ctx.author().name
    );

    let queue_ref = player.get_queue();
    let count = queue_ref.get_queue().await?.len();

    if count == 0 {
        ctx.send(
            poise::CreateReply::default()
                .content("The queue is already empty.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    let _ = queue_ref.clear();
    ctx.say(format!("🗑️ Cleared **{count}** track(s) from the queue."))
        .await?;
    Ok(())
}

/// Move a track from one queue position to another (1-based).
#[poise::command(
    slash_command,
    guild_only,
    check = "check_channel",
    rename = "queue-move"
)]
pub async fn queue_move(
    ctx: Context<'_>,
    #[description = "Current position of the track (1-based)"]
    #[min = 1]
    from: u32,
    #[description = "Target position to move it to (1-based)"]
    #[min = 1]
    to: u32,
) -> Result<(), Error> {
    let lava_client = lavalink_guard!(ctx);
    let (_guild_id, player) = player_guard!(ctx, lava_client);
    tracing::debug!(
        "Received /music queue-move command from user {} (from={} to={})",
        ctx.author().name,
        from,
        to
    );

    let queue_ref = player.get_queue();
    let mut tracks: Vec<TrackInQueue> = queue_ref.get_queue().await?.into_iter().collect();
    let len = tracks.len();

    let from_idx = (from as usize).saturating_sub(1);
    let to_idx = (to as usize).saturating_sub(1);

    if from_idx >= len {
        ctx.send(
            poise::CreateReply::default()
                .content(format!(
                    "Position **{from}** is out of range (queue has {len} track(s))."
                ))
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }
    if to_idx >= len {
        ctx.send(
            poise::CreateReply::default()
                .content(format!(
                    "Position **{to}** is out of range (queue has {len} track(s))."
                ))
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }
    if from_idx == to_idx {
        ctx.send(
            poise::CreateReply::default()
                .content("Source and destination are the same position.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    let track = tracks.remove(from_idx);
    let title = track.track.info.title.clone();
    tracks.insert(to_idx, track);

    let _ = queue_ref.clear();
    queue_ref.append(tracks.into())?;

    ctx.say(format!(
        "↕️ Moved **{title}** from position **{from}** to **{to}**."
    ))
    .await?;
    Ok(())
}
