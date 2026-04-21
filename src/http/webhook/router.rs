use axum::Router;
use utoipa::OpenApi;

use crate::http::webhook::{claude_handler, github_handler};
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(claude_handler::routes())
        .merge(github_handler::routes())
}

pub fn api_doc() -> utoipa::openapi::OpenApi {
    let mut doc = claude_handler::ApiDoc::openapi();
    doc.merge(github_handler::ApiDoc::openapi());
    doc
}
