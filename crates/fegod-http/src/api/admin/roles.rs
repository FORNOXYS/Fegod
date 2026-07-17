use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Extension, Json, Router};
use chrono::Utc;
use fegod_db::entities::{role, role_permission};
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, ModelTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::{OpenApi, ToSchema};

use super::util::{ensure_can_grant_permissions, ensure_perm};
use crate::auth::{AuthError, CurrentUser};
use crate::{audit, AppState};

#[derive(Serialize, ToSchema)]
pub(super) struct RoleDto {
    id: i64,
    name: String,
    description: Option<String>,
    permission_ids: Vec<i64>,
}

#[derive(Deserialize, ToSchema)]
pub(super) struct RoleCreate {
    name: String,
    description: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub(super) struct RolePatch {
    name: Option<String>,
    description: Option<Option<String>>,
}

#[derive(Deserialize, ToSchema)]
pub(super) struct SetPermissionsInput {
    permission_ids: Vec<i64>,
}

#[derive(OpenApi)]
#[openapi(
    paths(list, get_one, create, patch_role, delete_role, set_permissions),
    components(schemas(RoleDto, RoleCreate, RolePatch, SetPermissionsInput)),
    tags((name = "Admin: Roles", description = "Roles and their permission grants"))
)]
pub(super) struct ApiDoc;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", get(get_one).patch(patch_role).delete(delete_role))
        .route("/{id}/permissions", put(set_permissions))
}

#[utoipa::path(
    operation_id = "admin_roles_list",
    get,
    path = "/api/admin/roles",
    responses((status = 200, description = "List of roles", body = [RoleDto])),
    tag = "Admin: Roles"
)]
async fn list(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<Vec<RoleDto>>, AuthError> {
    ensure_perm(&state, &actor, "roles.read").await?;

    let roles = role::Entity::find().all(&state.db).await?;
    let perm_links = role_permission::Entity::find().all(&state.db).await?;
    let mut perm_map: HashMap<i64, Vec<i64>> = HashMap::new();
    for link in perm_links {
        perm_map
            .entry(link.role_id)
            .or_default()
            .push(link.permission_id);
    }

    let items = roles
        .into_iter()
        .map(|r| RoleDto {
            id: r.id,
            name: r.name,
            description: r.description,
            permission_ids: perm_map.remove(&r.id).unwrap_or_default(),
        })
        .collect();

    Ok(Json(items))
}

#[utoipa::path(
    operation_id = "admin_roles_get_one",
    get,
    path = "/api/admin/roles/{id}",
    params(("id" = i64, Path, description = "Role ID")),
    responses((status = 200, description = "Single role", body = RoleDto)),
    tag = "Admin: Roles"
)]
async fn get_one(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<RoleDto>, AuthError> {
    ensure_perm(&state, &actor, "roles.read").await?;
    let r = role::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("role not found".into()))?;
    let permission_ids: Vec<i64> = role_permission::Entity::find()
        .filter(role_permission::Column::RoleId.eq(id))
        .all(&state.db)
        .await?
        .into_iter()
        .map(|x| x.permission_id)
        .collect();
    Ok(Json(RoleDto {
        id: r.id,
        name: r.name,
        description: r.description,
        permission_ids,
    }))
}

#[utoipa::path(
    operation_id = "admin_roles_create",
    post,
    path = "/api/admin/roles",
    request_body = RoleCreate,
    responses((status = 200, description = "Role created", body = RoleDto)),
    tag = "Admin: Roles"
)]
async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Json(input): Json<RoleCreate>,
) -> Result<Json<RoleDto>, AuthError> {
    ensure_perm(&state, &actor, "roles.write").await?;
    if input.name.trim().is_empty() {
        return Err(AuthError::BadRequest("name is required".into()));
    }
    let now = Utc::now().fixed_offset();
    let m = role::ActiveModel {
        name: Set(input.name),
        description: Set(input.description),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    }
    .insert(&state.db)
    .await?;

    audit::record(
        &state.db,
        Some(actor.0.id),
        "role.create",
        "role",
        Some(m.id),
        Some(serde_json::json!({ "name": m.name })),
    )
    .await;

    Ok(Json(RoleDto {
        id: m.id,
        name: m.name,
        description: m.description,
        permission_ids: vec![],
    }))
}

#[utoipa::path(
    operation_id = "admin_roles_patch_role",
    patch,
    path = "/api/admin/roles/{id}",
    params(("id" = i64, Path, description = "Role ID")),
    request_body = RolePatch,
    responses((status = 200, description = "Updated role", body = RoleDto)),
    tag = "Admin: Roles"
)]
async fn patch_role(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(input): Json<RolePatch>,
) -> Result<Json<RoleDto>, AuthError> {
    ensure_perm(&state, &actor, "roles.write").await?;
    let target = role::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("role not found".into()))?;
    let snapshot = serde_json::json!({
        "name": input.name,
        "description": input.description,
    });
    let mut active: role::ActiveModel = target.into();
    if let Some(name) = input.name {
        active.name = Set(name);
    }
    if let Some(d) = input.description {
        active.description = Set(d);
    }
    active.updated_at = Set(Utc::now().fixed_offset());
    active.update(&state.db).await?;

    audit::record(
        &state.db,
        Some(actor.0.id),
        "role.update",
        "role",
        Some(id),
        Some(snapshot),
    )
    .await;

    get_one(State(state), Extension(actor), Path(id)).await
}

#[utoipa::path(
    operation_id = "admin_roles_delete_role",
    delete,
    path = "/api/admin/roles/{id}",
    params(("id" = i64, Path, description = "Role ID")),
    responses((status = 204, description = "Role deleted")),
    tag = "Admin: Roles"
)]
async fn delete_role(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AuthError> {
    ensure_perm(&state, &actor, "roles.write").await?;
    let target = role::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("role not found".into()))?;
    if target.name == "admin" {
        return Err(AuthError::BadRequest(
            "the admin role is system-managed and cannot be deleted".into(),
        ));
    }
    let role_name = target.name.clone();
    target.delete(&state.db).await?;

    audit::record(
        &state.db,
        Some(actor.0.id),
        "role.delete",
        "role",
        Some(id),
        Some(serde_json::json!({ "name": role_name })),
    )
    .await;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    operation_id = "admin_roles_set_permissions",
    put,
    path = "/api/admin/roles/{id}/permissions",
    params(("id" = i64, Path, description = "Role ID")),
    request_body = SetPermissionsInput,
    responses((status = 200, description = "Updated role", body = RoleDto)),
    tag = "Admin: Roles"
)]
async fn set_permissions(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(input): Json<SetPermissionsInput>,
) -> Result<Json<RoleDto>, AuthError> {
    ensure_perm(&state, &actor, "roles.write").await?;
    // A non-superuser cannot grant a role permissions they don't hold themselves.
    ensure_can_grant_permissions(&state, &actor, &input.permission_ids).await?;

    role::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("role not found".into()))?;

    role_permission::Entity::delete_many()
        .filter(role_permission::Column::RoleId.eq(id))
        .exec(&state.db)
        .await?;

    if !input.permission_ids.is_empty() {
        let now = Utc::now().fixed_offset();
        let rows: Vec<role_permission::ActiveModel> = input
            .permission_ids
            .iter()
            .map(|pid| role_permission::ActiveModel {
                role_id: Set(id),
                permission_id: Set(*pid),
                created_at: Set(now),
            })
            .collect();
        role_permission::Entity::insert_many(rows)
            .on_conflict(
                OnConflict::columns([
                    role_permission::Column::RoleId,
                    role_permission::Column::PermissionId,
                ])
                .do_nothing()
                .to_owned(),
            )
            .do_nothing()
            .exec(&state.db)
            .await?;
    }

    audit::record(
        &state.db,
        Some(actor.0.id),
        "role.set_permissions",
        "role",
        Some(id),
        Some(serde_json::json!({ "permission_ids": input.permission_ids })),
    )
    .await;

    get_one(State(state), Extension(actor), Path(id)).await
}
