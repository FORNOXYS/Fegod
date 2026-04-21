use serde::Serialize;
use utoipa::ToSchema;

use crate::bot::commands::music::helpers::LoopMode;

#[derive(Serialize, ToSchema)]
pub struct TrackInfo {
    pub title: String,
    pub author: String,
    pub uri: Option<String>,
    /// Current playback position in milliseconds.
    pub position_ms: u64,
    /// Total track length in milliseconds (0 for live streams).
    pub length_ms: u64,
    /// Human-readable position string (e.g. "01:23").
    pub position_fmt: String,
    /// Human-readable length string.
    pub length_fmt: String,
    pub is_stream: bool,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum LoopModeDto {
    Off,
    Track,
    Queue,
}

impl From<LoopMode> for LoopModeDto {
    fn from(m: LoopMode) -> Self {
        match m {
            LoopMode::Off => Self::Off,
            LoopMode::Track => Self::Track,
            LoopMode::Queue => Self::Queue,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct NowPlayingResponse {
    /// Whether a track is currently loaded.
    pub playing: bool,
    pub track: Option<TrackInfo>,
    pub paused: bool,
    pub loop_mode: LoopModeDto,
}

#[derive(Serialize, ToSchema)]
pub struct ActionResponse {
    pub ok: bool,
}

#[derive(Serialize, ToSchema)]
pub struct ErrorResponse {
    pub error: String,
}
