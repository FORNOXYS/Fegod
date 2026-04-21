use axum::response::Html;
use axum::{routing::get, Router};

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/tos", get(tos))
        .route("/privacy", get(privacy))
}

pub async fn tos() -> Html<&'static str> {
    Html(include_str!("../../assets/tos.html"))
}

pub async fn privacy() -> Html<&'static str> {
    Html(include_str!("../../assets/privacy.html"))
}
