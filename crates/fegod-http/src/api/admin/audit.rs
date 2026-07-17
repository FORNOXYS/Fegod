use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Extension, Json, Router};
use fegod_db::entities::audit_log;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use utoipa::{IntoParams, OpenApi, ToSchema};

use super::util::ensure_perm;
use crate::auth::{AuthError, CurrentUser};
use crate::AppState;

#[derive(Serialize, ToSchema)]
pub(super) struct AuditEntry {
    id: i64,
    user_id: Option<i64>,
    action: String,
    target_type: String,
    target_id: Option<i64>,
    #[schema(value_type = Object)]
    metadata: Option<JsonValue>,
    created_at: chrono::DateTime<chrono::FixedOffset>,
}

impl From<audit_log::Model> for AuditEntry {
    fn from(m: audit_log::Model) -> Self {
        Self {
            id: m.id,
            user_id: m.user_id,
            action: m.action,
            target_type: m.target_type,
            target_id: m.target_id,
            metadata: m.metadata,
            created_at: m.created_at,
        }
    }
}

#[derive(Deserialize, IntoParams)]
pub(super) struct ListParams {
    /// Max rows to return (1..=500). Defaults to 100.
    limit: Option<u64>,
    /// Number of rows to skip (for paging). Defaults to 0.
    offset: Option<u64>,
    /// Filter to entries where target_type matches.
    target_type: Option<String>,
    /// Filter to entries where action matches.
    action: Option<String>,
    /// Filter to entries triggered by a specific user.
    user_id: Option<i64>,
}

#[derive(OpenApi)]
#[openapi(
    paths(list),
    components(schemas(AuditEntry)),
    tags((name = "Admin: Audit", description = "Append-only audit log of admin mutations"))
)]
pub(super) struct ApiDoc;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/", get(list))
}

#[utoipa::path(
    operation_id = "admin_audit_list",
    get,
    path = "/api/admin/audit",
    params(ListParams),
    responses((status = 200, description = "Audit entries, newest first", body = [AuditEntry])),
    tag = "Admin: Audit"
)]
async fn list(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Query(params): Query<ListParams>,
) -> Result<Json<Vec<AuditEntry>>, AuthError> {
    ensure_perm(&state, &actor, "audit.read").await?;

    let limit = params.limit.unwrap_or(100).clamp(1, 500);
    let offset = params.offset.unwrap_or(0);

    let mut q = audit_log::Entity::find()
        .order_by_desc(audit_log::Column::CreatedAt)
        .limit(limit)
        .offset(offset);
    if let Some(t) = params.target_type {
        q = q.filter(audit_log::Column::TargetType.eq(t));
    }
    if let Some(a) = params.action {
        q = q.filter(audit_log::Column::Action.eq(a));
    }
    if let Some(uid) = params.user_id {
        q = q.filter(audit_log::Column::UserId.eq(uid));
    }
    let rows = q.all(&state.db).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}
