mod controls;
pub(crate) mod helpers;
mod play;
mod player_info;
mod queue;
mod stop;
mod web;

pub use helpers::PlayerData;

use crate::bot::{check_channel, Error};

/// 🎵 Music player — play, queue, and control audio in voice channels.
#[poise::command(
    slash_command,
    guild_only,
    check = "check_channel",
    subcommands(
        "play::play",
        "stop::stop",
        "controls::pause",
        "controls::resume",
        "controls::skip",
        "controls::music_loop",
        "controls::shuffle",
        "player_info::now",
        "player_info::volume",
        "player_info::seek",
        "queue::queue",
        "queue::queue_remove",
        "queue::queue_clear",
        "queue::queue_move",
        "web::web",
    )
)]
pub async fn music(_ctx: crate::bot::Context<'_>) -> Result<(), Error> {
    Ok(())
}
