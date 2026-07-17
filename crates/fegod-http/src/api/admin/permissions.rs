use axum::extract::State;
use axum::routing::get;
use axum::{Extension, Json, Router};
use fegod_db::entities::permission;
use sea_orm::EntityTrait;
use serde::Serialize;
use utoipa::{OpenApi, ToSchema};

use super::util::ensure_perm;
use crate::auth::{AuthError, CurrentUser};
use crate::AppState;

#[derive(Serialize, ToSchema)]
pub(super) struct PermissionDto {
    id: i64,
    codename: String,
    description: Option<String>,
}

#[derive(OpenApi)]
#[openapi(
    paths(list),
    components(schemas(PermissionDto)),
    tags((name = "Admin: Permissions", description = "System-defined permission codenames"))
)]
pub(super) struct ApiDoc;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/", get(list))
}

#[utoipa::path(
    operation_id = "admin_permissions_list",
    get,
    path = "/api/admin/permissions",
    responses((status = 200, description = "List of permissions", body = [PermissionDto])),
    tag = "Admin: Permissions"
)]
async fn list(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<Vec<PermissionDto>>, AuthError> {
    ensure_perm(&state, &actor, "roles.read").await?;
    let perms = permission::Entity::find().all(&state.db).await?;
    Ok(Json(
        perms
            .into_iter()
            .map(|p| PermissionDto {
                id: p.id,
                codename: p.codename,
                description: p.description,
            })
            .collect(),
    ))
}
