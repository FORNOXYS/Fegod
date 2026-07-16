mod api;
mod config;
mod state;
mod webhook;

pub use config::HttpConfig;
pub use state::AppState;

use axum::Router;
use utoipa::OpenApi;
use utoipa_redoc::{Redoc, Servable};

#[derive(OpenApi)]
#[openapi(info(
    title = "Fegod",
    version = "0.0.0", // overridden at runtime from CARGO_PKG_VERSION (see below)
    description = "Discord bot and webhook gateway for FORNOXYS.",
    contact(name = "FORNOXYS", url = "https://github.com/FORNOXYS/Fegod")
))]
struct ApiDoc;

/// Builds the router for everything this crate hosts (`/api/*`, `/api/docs`, `/webhook/*`).
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .merge(Redoc::with_url("/api/docs", api_doc()))
        .merge(api::routes())
        .merge(webhook::routes())
        .with_state(state)
}

/// Merged OpenAPI document for all routes this crate hosts.
pub fn api_doc() -> utoipa::openapi::OpenApi {
    let mut doc = ApiDoc::openapi();
    doc.info.version = env!("CARGO_PKG_VERSION").to_string();
    doc.merge(api::api_doc());
    doc.merge(webhook::api_doc());
    doc
}
