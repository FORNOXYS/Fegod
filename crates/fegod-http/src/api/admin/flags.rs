use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Extension, Json, Router};
use chrono::Utc;
use fegod_db::entities::feature_flag;
use sea_orm::{ActiveModelTrait, EntityTrait, ModelTrait, Set};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use utoipa::{OpenApi, ToSchema};

use super::util::ensure_perm;
use crate::auth::{AuthError, CurrentUser};
use crate::{audit, AppState};

#[derive(Serialize, ToSchema)]
pub(super) struct FlagDto {
    id: i64,
    key: String,
    enabled: bool,
    description: Option<String>,
    #[schema(value_type = Object)]
    payload: Option<JsonValue>,
    updated_by_user_id: Option<i64>,
    updated_at: chrono::DateTime<chrono::FixedOffset>,
}

impl From<feature_flag::Model> for FlagDto {
    fn from(m: feature_flag::Model) -> Self {
        Self {
            id: m.id,
            key: m.key,
            enabled: m.enabled,
            description: m.description,
            payload: m.payload,
            updated_by_user_id: m.updated_by_user_id,
            updated_at: m.updated_at,
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub(super) struct FlagCreate {
    key: String,
    enabled: Option<bool>,
    description: Option<String>,
    #[schema(value_type = Object)]
    payload: Option<JsonValue>,
}

#[derive(Deserialize, ToSchema)]
pub(super) struct FlagPatch {
    enabled: Option<bool>,
    description: Option<Option<String>>,
    #[schema(value_type = Object)]
    payload: Option<Option<JsonValue>>,
}

#[derive(OpenApi)]
#[openapi(
    paths(list, get_one, create, patch_flag, delete_flag),
    components(schemas(FlagDto, FlagCreate, FlagPatch)),
    tags((name = "Admin: Flags", description = "Feature flag administration"))
)]
pub(super) struct ApiDoc;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", get(get_one).patch(patch_flag).delete(delete_flag))
}

#[utoipa::path(
    operation_id = "admin_flags_list",
    get,
    path = "/api/admin/flags",
    responses((status = 200, description = "List of feature flags", body = [FlagDto])),
    tag = "Admin: Flags"
)]
async fn list(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<Vec<FlagDto>>, AuthError> {
    ensure_perm(&state, &actor, "flags.read").await?;
    let rows = feature_flag::Entity::find().all(&state.db).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    operation_id = "admin_flags_get_one",
    get,
    path = "/api/admin/flags/{id}",
    params(("id" = i64, Path, description = "Flag ID")),
    responses((status = 200, description = "Single flag", body = FlagDto)),
    tag = "Admin: Flags"
)]
async fn get_one(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<FlagDto>, AuthError> {
    ensure_perm(&state, &actor, "flags.read").await?;
    let m = feature_flag::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("flag not found".into()))?;
    Ok(Json(m.into()))
}

#[utoipa::path(
    operation_id = "admin_flags_create",
    post,
    path = "/api/admin/flags",
    request_body = FlagCreate,
    responses((status = 200, description = "Flag created", body = FlagDto)),
    tag = "Admin: Flags"
)]
async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Json(input): Json<FlagCreate>,
) -> Result<Json<FlagDto>, AuthError> {
    ensure_perm(&state, &actor, "flags.write").await?;
    if input.key.trim().is_empty() {
        return Err(AuthError::BadRequest("key is required".into()));
    }
    let now = Utc::now().fixed_offset();
    let m = feature_flag::ActiveModel {
        key: Set(input.key),
        enabled: Set(input.enabled.unwrap_or(false)),
        description: Set(input.description),
        payload: Set(input.payload),
        updated_by_user_id: Set(Some(actor.0.id)),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    }
    .insert(&state.db)
    .await?;
    state
        .runtime_config
        .refresh_flag(&state.db, &m.key)
        .await
        .map_err(AuthError::Internal)?;
    audit::record(
        &state.db,
        Some(actor.0.id),
        "flag.create",
        "flag",
        Some(m.id),
        Some(serde_json::json!({ "key": m.key, "enabled": m.enabled })),
    )
    .await;
    Ok(Json(m.into()))
}

#[utoipa::path(
    operation_id = "admin_flags_patch_flag",
    patch,
    path = "/api/admin/flags/{id}",
    params(("id" = i64, Path, description = "Flag ID")),
    request_body = FlagPatch,
    responses((status = 200, description = "Updated flag", body = FlagDto)),
    tag = "Admin: Flags"
)]
async fn patch_flag(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(input): Json<FlagPatch>,
) -> Result<Json<FlagDto>, AuthError> {
    ensure_perm(&state, &actor, "flags.write").await?;
    let target = feature_flag::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("flag not found".into()))?;
    let snapshot = serde_json::json!({
        "enabled": input.enabled,
        "description": input.description,
        "payload": input.payload,
    });
    let mut active: feature_flag::ActiveModel = target.into();
    if let Some(v) = input.enabled {
        active.enabled = Set(v);
    }
    if let Some(d) = input.description {
        active.description = Set(d);
    }
    if let Some(p) = input.payload {
        active.payload = Set(p);
    }
    active.updated_by_user_id = Set(Some(actor.0.id));
    active.updated_at = Set(Utc::now().fixed_offset());
    let m = active.update(&state.db).await?;
    state
        .runtime_config
        .refresh_flag(&state.db, &m.key)
        .await
        .map_err(AuthError::Internal)?;
    let mut snapshot = snapshot;
    snapshot["key"] = serde_json::Value::String(m.key.clone());
    audit::record(
        &state.db,
        Some(actor.0.id),
        "flag.update",
        "flag",
        Some(m.id),
        Some(snapshot),
    )
    .await;
    Ok(Json(m.into()))
}

#[utoipa::path(
    operation_id = "admin_flags_delete_flag",
    delete,
    path = "/api/admin/flags/{id}",
    params(("id" = i64, Path, description = "Flag ID")),
    responses((status = 204, description = "Flag deleted")),
    tag = "Admin: Flags"
)]
async fn delete_flag(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AuthError> {
    ensure_perm(&state, &actor, "flags.write").await?;
    let target = feature_flag::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("flag not found".into()))?;
    let key = target.key.clone();
    target.delete(&state.db).await?;
    state
        .runtime_config
        .refresh_flag(&state.db, &key)
        .await
        .map_err(AuthError::Internal)?;
    audit::record(
        &state.db,
        Some(actor.0.id),
        "flag.delete",
        "flag",
        Some(id),
        Some(serde_json::json!({ "key": key })),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
