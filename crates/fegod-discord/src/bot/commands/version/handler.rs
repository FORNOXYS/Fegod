use crate::bot::{check_channel, Context, Error};

/// Show the current bot version.
#[poise::command(slash_command, check = "check_channel")]
pub async fn version(ctx: Context<'_>) -> Result<(), Error> {
    tracing::debug!("Received /version command from user {}", ctx.author().name);
    ctx.send(
        poise::CreateReply::default()
            .embed(
                poise::serenity_prelude::CreateEmbed::new()
                    .title("Fegod Bot — Version")
                    .description(format!("**v{}**", env!("CARGO_PKG_VERSION")))
                    .color(0x58a6ff_u32),
            )
            .ephemeral(true),
    )
    .await?;
    Ok(())
}
