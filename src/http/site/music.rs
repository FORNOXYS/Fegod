use axum::{response::Html, routing::get, Router};

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new().route(
        "/",
        get(async || Html(include_str!("../../assets/music.html"))),
    )
}
