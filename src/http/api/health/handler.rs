use axum::Json;
use chrono::Utc;

use super::dto::HealthResponse;

#[utoipa::path(
    get,
    path = "/api/health",
    responses(
        (status = 200, description = "Server is healthy", body = HealthResponse)
    ),
    tag = "System"
)]
pub(super) async fn health() -> Json<HealthResponse> {
    tracing::debug!("GET /api/health");
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
        timestamp: Utc::now().to_rfc3339(),
    })
}
