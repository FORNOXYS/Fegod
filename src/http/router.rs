use axum::Router;
use tower_http::services::ServeDir;
use utoipa::OpenApi;
use utoipa_redoc::{Redoc, Servable};

use crate::http::{api, site, webhook};
use crate::AppState;

#[derive(OpenApi)]
#[openapi(info(
    title = "Fegod Discord Bot",
    version = "0.0.0",
    description = "Discord bot and webhook gateway for FORNOXYS.",
    contact(
        name = "FORNOXYS",
        url = "https://github.com/FORNOXYS/Fegod-Discord-bot"
    ),
))]
struct ApiDoc;

pub fn build(state: AppState) -> Router {
    let mut api_doc = ApiDoc::openapi();
    api_doc.info.version = env!("CARGO_PKG_VERSION").to_string();
    api_doc.merge(api::router::api_doc());
    api_doc.merge(webhook::router::api_doc());

    Router::new()
        .merge(site::router::routes())
        .merge(Redoc::with_url("/api/redoc", api_doc))
        .merge(api::router::routes())
        .merge(webhook::router::routes())
        .fallback_service(ServeDir::new("frontend/out"))
        .with_state(state)
}
