use axum::{routing::get, Router};

use super::handler;

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new().route("/", get(handler::music))
}
