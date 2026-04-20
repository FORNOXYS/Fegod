use axum::Router;
use utoipa::OpenApi;
use utoipa_redoc::{Redoc, Servable};

use crate::http::{health, home, legal, logo};
use crate::providers;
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
    // Merge sub-docs: each module owns its own OpenApi fragment.
    // Adding a new provider = add its ApiDoc::openapi() here.
    let mut api_doc = ApiDoc::openapi();
    api_doc.info.version = env!("CARGO_PKG_VERSION").to_string();
    api_doc.merge(health::ApiDoc::openapi());
    api_doc.merge(providers::claude_handler::ApiDoc::openapi());
    api_doc.merge(providers::github_handler::ApiDoc::openapi());

    Router::new()
        .merge(home::routes())
        .merge(logo::routes())
        .merge(legal::routes())
        .merge(health::routes())
        .merge(Redoc::with_url("/redoc", api_doc))
        .merge(providers::claude_handler::routes())
        .merge(providers::github_handler::routes())
        .with_state(state)
}
