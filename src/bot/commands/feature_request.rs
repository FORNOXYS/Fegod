use crate::bot::{check_channel, Context, Error};

/// Submit a feature request — forwarded to the configured feature-request channel.
#[poise::command(slash_command, check = "check_channel")]
pub async fn feature_request(
    ctx: Context<'_>,
    #[description = "Describe the feature you'd like"] request: String,
) -> Result<(), Error> {
    let Some(channel_id) = ctx.data().feature_request_channel_id else {
        ctx.send(
            poise::CreateReply::default()
                .content("❌ Feature requests are not configured on this bot.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    };

    let author = ctx.author();
    let msg = format!(
        "**Feature Request** from <@{}> (`{}`):\n\n{}",
        author.id, author.name, request
    );

    channel_id.say(ctx.serenity_context(), msg).await?;

    ctx.send(
        poise::CreateReply::default()
            .content("✅ Your feature request has been submitted!")
            .ephemeral(true),
    )
    .await?;

    Ok(())
}
