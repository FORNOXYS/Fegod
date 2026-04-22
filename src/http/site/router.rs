use axum::Router;

use crate::http::site::{home, legal, logo, music};

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        // Home page
        .merge(home::routes())
        // Static assets
        .merge(logo::routes())
        .merge(legal::routes())
        // Music control page
        .nest("/music", music::routes())
}
