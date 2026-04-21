use axum::{routing::get, Router};
use utoipa::OpenApi;

use super::dto::HealthResponse;
use super::handler;
use crate::AppState;

#[derive(OpenApi)]
#[openapi(
    paths(handler::health),
    components(schemas(HealthResponse)),
    tags((name = "System", description = "Server health")),
)]
pub struct ApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new().route("/", get(handler::health))
}
