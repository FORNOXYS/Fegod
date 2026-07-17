use crate::bot::{check_channel, Context, Error};

/// Get a direct link to the music web UI pre-filled with this server's ID.
#[poise::command(slash_command, guild_only, check = "check_channel")]
pub async fn web(ctx: Context<'_>) -> Result<(), Error> {
    // Safe: the command is `guild_only`, so poise guarantees a guild context.
    let guild_id = ctx
        .guild_id()
        .expect("guild_only command guarantees a guild context");
    tracing::debug!(
        "Received /music web command from user {} in guild {:?}",
        ctx.author().name,
        guild_id
    );

    let base = ctx.data().public_url.trim_end_matches('/');
    let url = format!("{base}/music?guild={guild_id}");

    ctx.send(
        poise::CreateReply::default()
            .content(format!("🎵 **Music Web UI:** {url}"))
            .ephemeral(true),
    )
    .await?;
    Ok(())
}
