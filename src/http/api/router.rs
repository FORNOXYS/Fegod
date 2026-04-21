use axum::Router;
use utoipa::OpenApi;

use crate::http::api::{health, music};
use crate::AppState;

pub fn routes() -> Router<AppState> {
    let handlers = Router::new()
        .nest("/health", health::routes())
        .nest("/music", music::routes());

    Router::new().nest("/api", handlers)
}

pub fn api_doc() -> utoipa::openapi::OpenApi {
    let mut doc = health::ApiDoc::openapi();
    doc.merge(music::ApiDoc::openapi());
    doc
}
