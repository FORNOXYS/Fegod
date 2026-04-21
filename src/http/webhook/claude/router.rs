use axum::{routing::post, Router};
use utoipa::OpenApi;

use super::dto::{Component, ComponentUpdate, Incident, IncidentUpdate, Meta, Page, WebhookPayload};
use crate::AppState;
use super::handler;

#[derive(OpenApi)]
#[openapi(
    paths(handler::handle_claude_status_webhook),
    components(schemas(
        WebhookPayload, Meta, Page,
        Incident, IncidentUpdate,
        Component, ComponentUpdate,
    )),
    tags((name = "Webhooks", description = "Incoming status-provider webhooks")),
)]
pub struct ApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new().route("/claude", post(handler::handle_claude_status_webhook))
}
