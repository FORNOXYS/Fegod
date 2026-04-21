use axum::Router;
use utoipa::OpenApi;

use crate::http::api::health;

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new().merge(health::routes())
}

pub fn api_doc() -> utoipa::openapi::OpenApi {
    health::ApiDoc::openapi()
}
