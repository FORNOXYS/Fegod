use axum::routing::{get, post};
use axum::Router;
use utoipa::OpenApi;

use super::handler;
use crate::AppState;

#[derive(OpenApi)]
#[openapi(
    tags((name = "Auth", description = "Authentication and OAuth flows")),
)]
pub struct ApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new().nest(
        "/api/auth",
        Router::new()
            .route("/login/{provider}", get(handler::start_oauth))
            .route("/callback/{provider}", get(handler::oauth_callback))
            .route("/login", post(handler::local_login))
            .route("/register", post(handler::local_register))
            .route("/logout", post(handler::logout))
            .route("/me", get(handler::me)),
    )
}

pub fn api_doc() -> utoipa::openapi::OpenApi {
    ApiDoc::openapi()
}
