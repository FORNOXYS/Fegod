//! Shared music-player state.
//!
//! Dependency-light leaf crate holding the per-guild player state (`PlayerData`,
//! `LoopMode`) plus the `get_loop_mode` reader and the `format_ms` duration
//! formatter. Both the Discord bot (`fegod-discord`) and the HTTP music API
//! (`fegod-http`) depend on this instead of on each other — the two adapter
//! crates read the same canonical player types without a cross-adapter edge.

use lavalink_rs::player_context::PlayerContext;
use parking_lot::Mutex;
use serenity::model::id::GuildId;
use std::sync::Arc;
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
    pub guild_id: GuildId,
    pub songbird: Arc<songbird::Songbird>,
    pub idle_task: Mutex<Option<JoinHandle<()>>>,
}

impl PlayerData {
    pub fn new(guild_id: GuildId, songbird: Arc<songbird::Songbird>) -> Self {
        Self {
            loop_mode: Mutex::new(LoopMode::Off),
            guild_id,
            songbird,
            idle_task: Mutex::new(None),
        }
    }

    pub fn cancel_idle_task(&self) {
        if let Some(handle) = self.idle_task.lock().take() {
            handle.abort();
        }
    }
}

/// The current loop mode for a player, or `Off` if the player data is
/// unavailable. Canonical home for what used to be copied in the controls
/// handler, the HTTP music handler, and the Lavalink `track_end` hook.
pub fn get_loop_mode(player: &PlayerContext) -> LoopMode {
    player
        .data::<PlayerData>()
        .ok()
        .map(|d| *d.loop_mode.lock())
        .unwrap_or(LoopMode::Off)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_ms_under_an_hour_is_mm_ss() {
        assert_eq!(format_ms(0), "00:00");
        assert_eq!(format_ms(999), "00:00"); // sub-second truncates down
        assert_eq!(format_ms(1_000), "00:01");
        assert_eq!(format_ms(61_000), "01:01");
        assert_eq!(format_ms(59 * 60 * 1000 + 59_000), "59:59");
    }

    #[test]
    fn format_ms_hour_or_more_is_hh_mm_ss() {
        assert_eq!(format_ms(60 * 60 * 1000), "01:00:00");
        assert_eq!(format_ms(60 * 60 * 1000 + 61_000), "01:01:01");
        // 100 hours still renders (zero-padded to two digits minimum).
        assert_eq!(format_ms(100 * 60 * 60 * 1000), "100:00:00");
    }

    #[test]
    fn loop_mode_cycles_off_track_queue_off() {
        assert_eq!(LoopMode::Off.cycle(), LoopMode::Track);
        assert_eq!(LoopMode::Track.cycle(), LoopMode::Queue);
        assert_eq!(LoopMode::Queue.cycle(), LoopMode::Off);
    }

    #[test]
    fn loop_mode_default_is_off() {
        assert_eq!(LoopMode::default(), LoopMode::Off);
    }
}
