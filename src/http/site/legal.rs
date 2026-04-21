use axum::{response::Html, routing::get, Router};

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route(
            "/tos",
            get(async || Html(include_str!("../../assets/tos.html"))),
        )
        .route(
            "/privacy",
            get(async || Html(include_str!("../../assets/privacy.html"))),
        )
}
