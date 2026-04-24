use axum::{routing::get, Router};

use crate::http::site::{handler, logo};
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::home))
        .route("/music", get(handler::music))
        .route("/tos", get(handler::tos))
        .route("/privacy", get(handler::privacy))
        .merge(logo::routes())
}
