use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;

use super::dto::HealthResponse;
use crate::AppState;

/// Feature-flag key that, when enabled, makes this endpoint return 503 with
/// `status: "maintenance"`. Useful for taking the service out of rotation
/// without redeploying — flip the flag at `/admin/flags`.
pub const MAINTENANCE_FLAG: &str = "system.maintenance_mode";

#[utoipa::path(
    get,
    path = "/api/health",
    responses(
        (status = 200, description = "Server is healthy", body = HealthResponse),
        (status = 503, description = "Maintenance mode is on", body = HealthResponse),
    ),
    tag = "System"
)]
pub(super) async fn health(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    let now = Utc::now().to_rfc3339();
    if state.runtime_config.flag_enabled(MAINTENANCE_FLAG) {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(HealthResponse {
                status: "maintenance",
                version: env!("CARGO_PKG_VERSION"),
                timestamp: now,
            }),
        );
    }
    (
        StatusCode::OK,
        Json(HealthResponse {
            status: "ok",
            version: env!("CARGO_PKG_VERSION"),
            timestamp: now,
        }),
    )
}
