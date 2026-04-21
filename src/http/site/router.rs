use axum::Router;

use crate::http::site::{home, legal, logo};

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .merge(home::routes())
        .merge(logo::routes())
        .merge(legal::routes())
}
