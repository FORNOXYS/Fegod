use crate::bot::{Context, Error};
use poise::serenity_prelude as serenity;
use std::ops::Deref;
use std::sync::{Arc, Mutex};
use tokio::task::JoinHandle;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum LoopMode {
    #[default]
    Off,
    Track,
    Queue,
}

impl LoopMode {
    pub fn cycle(self) -> Self {
        match self {
            LoopMode::Off => LoopMode::Track,
            LoopMode::Track => LoopMode::Queue,
            LoopMode::Queue => LoopMode::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LoopMode::Off => "Loop: Off",
            LoopMode::Track => "Loop: Track",
            LoopMode::Queue => "Loop: Queue",
        }
    }

    pub fn emoji(self) -> &'static str {
        match self {
            LoopMode::Off | LoopMode::Queue => "🔁",
            LoopMode::Track => "🔂",
        }
    }
}

pub struct PlayerData {
    pub loop_mode: Mutex<LoopMode>,
    pub guild_id: serenity::GuildId,
    pub songbird: Arc<songbird::Songbird>,
    pub idle_task: Mutex<Option<JoinHandle<()>>>,
}

impl PlayerData {
    pub fn new(guild_id: serenity::GuildId, songbird: Arc<songbird::Songbird>) -> Self {
        Self {
            loop_mode: Mutex::new(LoopMode::Off),
            guild_id,
            songbird,
            idle_task: Mutex::new(None),
        }
    }

    pub fn cancel_idle_task(&self) {
        if let Some(handle) = self.idle_task.lock().unwrap().take() {
            handle.abort();
        }
    }
}

pub fn format_ms(ms: u64) -> String {
    let total_secs = ms / 1000;
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    if mins >= 60 {
        let hours = mins / 60;
        let mins_rem = mins % 60;
        format!("{hours:02}:{mins_rem:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

pub fn progress_bar(position_ms: u64, length_ms: u64) -> String {
    if length_ms == 0 {
        return "──────────────────────".to_string();
    }
    let filled = ((position_ms as f64 / length_ms as f64) * 20.0) as usize;
    let filled = filled.min(20);
    (0..20usize)
        .map(|i| if i < filled { '▓' } else { '░' })
        .collect()
}

/// Joins the author's voice channel and creates a Lavalink player with `PlayerData`.
/// Returns `Ok(true)` if already joined or successfully joined, `Ok(false)` if user feedback
/// was sent (user not in a channel).
pub async fn join_voice(ctx: &Context<'_>, guild_id: serenity::GuildId) -> Result<bool, Error> {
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
                .create_player_context_with_data::<PlayerData>(
                    guild_id,
                    connection_info,
                    Arc::new(PlayerData::new(guild_id, Arc::clone(&manager))),
                )
                .await?;
            Ok(true)
        }
        Err(e) => Err(format!("Failed to join voice channel: {e}").into()),
    }
}

/// Returns early with an ephemeral error if Lavalink is not configured.
macro_rules! lavalink_guard {
    ($ctx:expr) => {{
        let Some(client) = $ctx.data().lavalink.as_ref() else {
            $ctx.send(
                poise::CreateReply::default()
                    .content("Music is not configured on this bot.")
                    .ephemeral(true),
            )
            .await?;
            return Ok(());
        };
        client
    }};
}

/// Returns early with an ephemeral error if there is no active player for this guild.
/// Expands to `(guild_id, player_context)`.
macro_rules! player_guard {
    ($ctx:expr, $lava:expr) => {{
        let gid = $ctx.guild_id().unwrap();
        let Some(player) = $lava.get_player_context(gid) else {
            $ctx.send(
                poise::CreateReply::default()
                    .content("I'm not playing anything right now.")
                    .ephemeral(true),
            )
            .await?;
            return Ok(());
        };
        (gid, player)
    }};
}

pub(crate) use lavalink_guard;
pub(crate) use player_guard;

/// LCG-based Fisher-Yates in-place shuffle — no external crate needed.
pub fn shuffle_vec<T>(v: &mut [T]) {
    use std::time::{SystemTime, UNIX_EPOCH};
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64)
        .unwrap_or(12_345);

    for i in (1..v.len()).rev() {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let j = (seed >> 33) as usize % (i + 1);
        v.swap(i, j);
    }
}
