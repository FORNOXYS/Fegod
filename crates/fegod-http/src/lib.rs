mod api;
mod config;
mod state;
mod webhook;

pub use config::HttpConfig;
pub use state::AppState;

use axum::Router;

/// Builds the router for everything this crate hosts (`/api/*` + `/webhook/*`).
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .merge(api::routes())
        .merge(webhook::routes())
        .with_state(state)
}

/// Merged OpenAPI fragment for the routes this crate hosts.
pub fn api_doc() -> utoipa::openapi::OpenApi {
    let mut doc = api::api_doc();
    doc.merge(webhook::api_doc());
    doc
}
