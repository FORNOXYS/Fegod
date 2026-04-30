mod admin;
mod health;
mod music;

use crate::AppState;
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new().nest(
        "/api",
        Router::new()
            .nest("/health", health::routes())
            .nest("/music", music::routes())
            .nest("/admin", admin::routes()),
    )
}

pub fn api_doc() -> utoipa::openapi::OpenApi {
    use utoipa::OpenApi;
    let mut doc = health::ApiDoc::openapi();
    doc.merge(music::ApiDoc::openapi());
    doc
}
