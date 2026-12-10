mod admin;
mod health;
mod music;

use crate::AppState;
use axum::Router;

/// Routes that do **not** sit behind `auth::require_auth`:
/// - `/api/health` — liveness checks (load balancers, uptime monitors).
/// - `/api/music/*` — the public `/music` web controller (surfaced via the
///   `/music web` slash command) polls and drives playback anonymously with only
///   a guild ID, exactly as on `main`. Keep it unauthenticated.
pub fn public_routes() -> Router<AppState> {
    Router::new().nest(
        "/api",
        Router::new()
            .nest("/health", health::routes())
            .nest("/music", music::routes()),
    )
}

/// Routes that require an authenticated session with `admin.access`.
pub fn protected_routes() -> Router<AppState> {
    Router::new().nest("/api", Router::new().nest("/admin", admin::routes()))
}

pub fn api_doc() -> utoipa::openapi::OpenApi {
    use utoipa::OpenApi;
    let mut doc = health::ApiDoc::openapi();
    doc.merge(music::ApiDoc::openapi());
    doc.merge(admin::api_doc());
    doc
}
