use axum::Router;
use utoipa::OpenApi;

use super::{claude, github};
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().nest(
        "/webhook",
        Router::new()
            .merge(claude::routes())
            .merge(github::routes()),
    )
}

pub fn api_doc() -> utoipa::openapi::OpenApi {
    let mut doc = claude::ApiDoc::openapi();
    doc.merge(github::ApiDoc::openapi());
    doc
}
