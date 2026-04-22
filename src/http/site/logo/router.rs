use axum::{routing::get, Router};

use super::handler;

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    let assets = Router::new()
        .route("/logo.png", get(handler::logo_hv))
        .route("/logo-icon.png", get(handler::logo_icon));

    Router::new()
        .route("/favicon.ico", get(handler::favicon))
        .nest("/assets", assets)
}
