use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use poise::serenity_prelude as serenity;

use crate::bot::commands::music::helpers::{format_ms, LoopMode, PlayerData};
use crate::AppState;

use super::dto::{ActionResponse, ErrorResponse, LoopModeDto, NowPlayingResponse, TrackInfo};

type ApiResult<T> = Result<Json<T>, (StatusCode, Json<ErrorResponse>)>;

fn err(status: StatusCode, msg: impl Into<String>) -> (StatusCode, Json<ErrorResponse>) {
    (status, Json(ErrorResponse { error: msg.into() }))
}

fn get_loop_mode(player: &lavalink_rs::player_context::PlayerContext) -> LoopMode {
    player
        .data::<PlayerData>()
        .ok()
        .map(|d| *d.loop_mode.lock().unwrap())
        .unwrap_or(LoopMode::Off)
}

/// Get the current now-playing state for a guild.
#[utoipa::path(
    get,
    path = "/api/music/{guild_id}/now-playing",
    params(("guild_id" = u64, Path, description = "Discord guild (server) ID")),
    responses(
        (status = 200, body = NowPlayingResponse),
        (status = 503, body = ErrorResponse, description = "Music service not ready"),
    ),
    tag = "Music"
)]
pub(super) async fn now_playing(
    State(state): State<AppState>,
    Path(guild_id): Path<u64>,
) -> ApiResult<NowPlayingResponse> {
    tracing::debug!("GET /api/music/{}/now-playing", guild_id);
    let lava = state
        .lavalink
        .get()
        .ok_or_else(|| err(StatusCode::SERVICE_UNAVAILABLE, "Music service not ready"))?;

    let gid = serenity::GuildId::new(guild_id);
    let Some(player) = lava.get_player_context(gid) else {
        return Ok(Json(NowPlayingResponse {
            playing: false,
            track: None,
            paused: false,
            loop_mode: LoopModeDto::Off,
        }));
    };

    let pd = player
        .get_player()
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let loop_mode = get_loop_mode(&player);

    let track = pd.track.map(|t| TrackInfo {
        title: t.info.title.clone(),
        author: t.info.author.clone(),
        uri: t.info.uri.clone(),
        position_ms: pd.state.position,
        length_ms: t.info.length,
        position_fmt: format_ms(pd.state.position),
        length_fmt: format_ms(t.info.length),
        is_stream: t.info.is_stream,
    });

    Ok(Json(NowPlayingResponse {
        playing: track.is_some(),
        paused: pd.paused,
        loop_mode: loop_mode.into(),
        track,
    }))
}

/// Toggle pause/resume for the current track.
#[utoipa::path(
    post,
    path = "/api/music/{guild_id}/pause",
    params(("guild_id" = u64, Path, description = "Discord guild (server) ID")),
    responses(
        (status = 200, body = ActionResponse),
        (status = 404, body = ErrorResponse, description = "No active player"),
        (status = 503, body = ErrorResponse, description = "Music service not ready"),
    ),
    tag = "Music"
)]
pub(super) async fn toggle_pause(
    State(state): State<AppState>,
    Path(guild_id): Path<u64>,
) -> ApiResult<ActionResponse> {
    tracing::debug!("POST /api/music/{}/pause", guild_id);
    let lava = state
        .lavalink
        .get()
        .ok_or_else(|| err(StatusCode::SERVICE_UNAVAILABLE, "Music service not ready"))?;

    let gid = serenity::GuildId::new(guild_id);
    let player = lava
        .get_player_context(gid)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "No active player for this guild"))?;

    let pd = player
        .get_player()
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    player
        .set_pause(!pd.paused)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(ActionResponse { ok: true }))
}

/// Skip the current track.
#[utoipa::path(
    post,
    path = "/api/music/{guild_id}/skip",
    params(("guild_id" = u64, Path, description = "Discord guild (server) ID")),
    responses(
        (status = 200, body = ActionResponse),
        (status = 404, body = ErrorResponse, description = "No active player"),
        (status = 503, body = ErrorResponse, description = "Music service not ready"),
    ),
    tag = "Music"
)]
pub(super) async fn skip(
    State(state): State<AppState>,
    Path(guild_id): Path<u64>,
) -> ApiResult<ActionResponse> {
    tracing::debug!("POST /api/music/{}/skip", guild_id);
    let lava = state
        .lavalink
        .get()
        .ok_or_else(|| err(StatusCode::SERVICE_UNAVAILABLE, "Music service not ready"))?;

    let gid = serenity::GuildId::new(guild_id);
    let player = lava
        .get_player_context(gid)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "No active player for this guild"))?;

    player
        .skip()
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(ActionResponse { ok: true }))
}

/// Stop playback and destroy the player (bot stays in voice channel).
#[utoipa::path(
    post,
    path = "/api/music/{guild_id}/stop",
    params(("guild_id" = u64, Path, description = "Discord guild (server) ID")),
    responses(
        (status = 200, body = ActionResponse),
        (status = 404, body = ErrorResponse, description = "No active player"),
        (status = 503, body = ErrorResponse, description = "Music service not ready"),
    ),
    tag = "Music"
)]
pub(super) async fn stop(
    State(state): State<AppState>,
    Path(guild_id): Path<u64>,
) -> ApiResult<ActionResponse> {
    tracing::debug!("POST /api/music/{}/stop", guild_id);
    let lava = state
        .lavalink
        .get()
        .ok_or_else(|| err(StatusCode::SERVICE_UNAVAILABLE, "Music service not ready"))?;

    let gid = serenity::GuildId::new(guild_id);
    lava.get_player_context(gid)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "No active player for this guild"))?;

    lava.delete_player(gid)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(ActionResponse { ok: true }))
}

/// Cycle loop mode: Off → Track → Queue → Off.
#[utoipa::path(
    post,
    path = "/api/music/{guild_id}/loop",
    params(("guild_id" = u64, Path, description = "Discord guild (server) ID")),
    responses(
        (status = 200, body = ActionResponse),
        (status = 404, body = ErrorResponse, description = "No active player"),
        (status = 503, body = ErrorResponse, description = "Music service not ready"),
    ),
    tag = "Music"
)]
pub(super) async fn cycle_loop(
    State(state): State<AppState>,
    Path(guild_id): Path<u64>,
) -> ApiResult<ActionResponse> {
    tracing::debug!("POST /api/music/{}/loop", guild_id);
    let lava = state
        .lavalink
        .get()
        .ok_or_else(|| err(StatusCode::SERVICE_UNAVAILABLE, "Music service not ready"))?;

    let gid = serenity::GuildId::new(guild_id);
    let player = lava
        .get_player_context(gid)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "No active player for this guild"))?;

    let data = player
        .data::<PlayerData>()
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut mode = data.loop_mode.lock().unwrap();
    *mode = mode.cycle();

    Ok(Json(ActionResponse { ok: true }))
}
