use axum::response::Html;
use axum::{routing::get, Router};

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new().route("/", get(home))
}

pub async fn home() -> Html<&'static str> {
    Html(include_str!("../../assets/home.html"))
}
