mod admin;
mod health;
mod music;

use crate::AppState;
use axum::Router;

/// Routes that do **not** sit behind `auth::require_auth`. Currently just
/// `/api/health`, so liveness checks (load balancers, uptime monitors) can hit
/// the server without credentials.
pub fn public_routes() -> Router<AppState> {
    Router::new().nest("/api", Router::new().nest("/health", health::routes()))
}

/// Routes that require an authenticated session with `admin.access`.
pub fn protected_routes() -> Router<AppState> {
    Router::new().nest(
        "/api",
        Router::new()
            .nest("/music", music::routes())
            .nest("/admin", admin::routes()),
    )
}

pub fn api_doc() -> utoipa::openapi::OpenApi {
    use utoipa::OpenApi;
    let mut doc = health::ApiDoc::openapi();
    doc.merge(music::ApiDoc::openapi());
    doc.merge(admin::api_doc());
    doc
}
