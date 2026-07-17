mod api;
pub mod audit;
pub mod auth;
mod config;
pub mod runtime_config;
mod state;
mod webhook;

pub use config::HttpConfig;
pub use runtime_config::RuntimeConfig;
pub use state::AppState;

use axum::{middleware, Router};
use tower_sessions::{cookie::SameSite, Expiry, SessionManagerLayer};
use tower_sessions_sqlx_store::PostgresStore;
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

/// Build the router with all routes mounted and the auth middleware applied to
/// the protected sub-tree (`/api/docs` + `/api/admin`).
/// `/api/health`, `/api/music/*`, `/auth/*`, and `/webhook/*` stay public.
/// The session layer must be applied separately on the outside (see [`build_session_layer`]).
pub fn build_router(state: AppState) -> Router {
    let protected = Router::new()
        .merge(Redoc::with_url("/api/docs", api_doc()))
        .merge(api::protected_routes())
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_auth,
        ));

    Router::new()
        .merge(protected)
        .merge(api::public_routes())
        .merge(auth::routes())
        .merge(webhook::routes())
        .with_state(state)
}

/// Initialise a Postgres-backed session store and return a `SessionManagerLayer` ready to apply.
/// Also runs the session-table migration on first call.
pub async fn build_session_layer(
    state: &AppState,
) -> anyhow::Result<SessionManagerLayer<PostgresStore>> {
    let pool = state.db.get_postgres_connection_pool().clone();
    let store = PostgresStore::new(pool);
    store.migrate().await?;

    let layer = SessionManagerLayer::new(store)
        .with_name("session")
        .with_secure(state.auth.secure_cookie)
        .with_same_site(SameSite::Lax)
        .with_expiry(Expiry::OnInactivity(time::Duration::days(7)));
    Ok(layer)
}

/// Merged OpenAPI document for all routes this crate hosts.
pub fn api_doc() -> utoipa::openapi::OpenApi {
    let mut doc = ApiDoc::openapi();
    doc.info.version = env!("CARGO_PKG_VERSION").to_string();
    doc.merge(api::api_doc());
    doc.merge(webhook::api_doc());
    doc.merge(auth::api_doc());
    doc
}
