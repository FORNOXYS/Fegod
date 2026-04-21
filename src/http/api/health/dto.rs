use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct HealthResponse {
    /// Always "ok" when the server is running.
    pub status: &'static str,
    pub version: &'static str,
    /// RFC 3339 timestamp of when this response was generated.
    pub timestamp: String,
}
