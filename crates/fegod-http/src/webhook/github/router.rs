use axum::{routing::post, Router};
use utoipa::OpenApi;

use super::handler;
use crate::AppState;

#[derive(OpenApi)]
#[openapi(
    paths(handler::handle_github_webhook),
    tags((name = "Webhooks", description = "Incoming status-provider webhooks")),
)]
pub struct ApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new().route("/github", post(handler::handle_github_webhook))
}
