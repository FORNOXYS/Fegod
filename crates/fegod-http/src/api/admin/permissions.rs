use axum::extract::State;
use axum::routing::get;
use axum::{Extension, Json, Router};
use fegod_db::entities::permission;
use sea_orm::EntityTrait;
use serde::Serialize;

use super::util::ensure_perm;
use crate::auth::{AuthError, CurrentUser};
use crate::AppState;

#[derive(Serialize)]
pub(super) struct PermissionDto {
    id: i64,
    codename: String,
    description: Option<String>,
}

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/", get(list))
}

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
