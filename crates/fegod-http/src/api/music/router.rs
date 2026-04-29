use axum::{
    routing::{get, post},
    Router,
};
use utoipa::OpenApi;

use super::dto::{ActionResponse, ErrorResponse, LoopModeDto, NowPlayingResponse, TrackInfo};
use super::handler;
use crate::AppState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handler::now_playing,
        handler::toggle_pause,
        handler::skip,
        handler::stop,
        handler::cycle_loop,
    ),
    components(schemas(NowPlayingResponse, TrackInfo, LoopModeDto, ActionResponse, ErrorResponse)),
    tags((name = "Music", description = "Music player control")),
)]
pub struct ApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/{guild_id}/now-playing", get(handler::now_playing))
        .route("/{guild_id}/pause", post(handler::toggle_pause))
        .route("/{guild_id}/skip", post(handler::skip))
        .route("/{guild_id}/stop", post(handler::stop))
        .route("/{guild_id}/loop", post(handler::cycle_loop))
}
