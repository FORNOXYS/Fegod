use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Extension, Json, Router};
use chrono::Utc;
use fegod_db::entities::setting;
use sea_orm::{ActiveModelTrait, EntityTrait, ModelTrait, Set};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use utoipa::{OpenApi, ToSchema};

use super::util::ensure_perm;
use crate::auth::{AuthError, CurrentUser};
use crate::{audit, AppState};

#[derive(Serialize, ToSchema)]
pub(super) struct SettingDto {
    id: i64,
    key: String,
    #[schema(value_type = Object)]
    value: JsonValue,
    description: Option<String>,
    updated_by_user_id: Option<i64>,
    updated_at: chrono::DateTime<chrono::FixedOffset>,
}

impl From<setting::Model> for SettingDto {
    fn from(m: setting::Model) -> Self {
        Self {
            id: m.id,
            key: m.key,
            value: m.value,
            description: m.description,
            updated_by_user_id: m.updated_by_user_id,
            updated_at: m.updated_at,
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub(super) struct SettingCreate {
    key: String,
    #[schema(value_type = Object)]
    value: JsonValue,
    description: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub(super) struct SettingPatch {
    #[schema(value_type = Object)]
    value: Option<JsonValue>,
    description: Option<Option<String>>,
}

#[derive(OpenApi)]
#[openapi(
    paths(list, get_one, create, patch_setting, delete_setting),
    components(schemas(SettingDto, SettingCreate, SettingPatch)),
    tags((name = "Admin: Settings", description = "Key/value system settings"))
)]
pub(super) struct ApiDoc;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/", get(list).post(create)).route(
        "/{id}",
        get(get_one).patch(patch_setting).delete(delete_setting),
    )
}

#[utoipa::path(
    operation_id = "admin_settings_list",
    get,
    path = "/api/admin/settings",
    responses((status = 200, description = "List of settings", body = [SettingDto])),
    tag = "Admin: Settings"
)]
async fn list(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<Vec<SettingDto>>, AuthError> {
    ensure_perm(&state, &actor, "settings.read").await?;
    let rows = setting::Entity::find().all(&state.db).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    operation_id = "admin_settings_get_one",
    get,
    path = "/api/admin/settings/{id}",
    params(("id" = i64, Path, description = "Setting ID")),
    responses((status = 200, description = "Single setting", body = SettingDto)),
    tag = "Admin: Settings"
)]
async fn get_one(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<SettingDto>, AuthError> {
    ensure_perm(&state, &actor, "settings.read").await?;
    let m = setting::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("setting not found".into()))?;
    Ok(Json(m.into()))
}

#[utoipa::path(
    operation_id = "admin_settings_create",
    post,
    path = "/api/admin/settings",
    request_body = SettingCreate,
    responses((status = 200, description = "Setting created", body = SettingDto)),
    tag = "Admin: Settings"
)]
async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Json(input): Json<SettingCreate>,
) -> Result<Json<SettingDto>, AuthError> {
    ensure_perm(&state, &actor, "settings.write").await?;
    if input.key.trim().is_empty() {
        return Err(AuthError::BadRequest("key is required".into()));
    }
    let now = Utc::now().fixed_offset();
    let m = setting::ActiveModel {
        key: Set(input.key),
        value: Set(input.value),
        description: Set(input.description),
        updated_by_user_id: Set(Some(actor.0.id)),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    }
    .insert(&state.db)
    .await?;
    state
        .runtime_config
        .refresh_setting(&state.db, &m.key)
        .await
        .map_err(AuthError::Internal)?;
    audit::record(
        &state.db,
        Some(actor.0.id),
        "setting.create",
        "setting",
        Some(m.id),
        Some(serde_json::json!({ "key": m.key })),
    )
    .await;
    Ok(Json(m.into()))
}

#[utoipa::path(
    operation_id = "admin_settings_patch_setting",
    patch,
    path = "/api/admin/settings/{id}",
    params(("id" = i64, Path, description = "Setting ID")),
    request_body = SettingPatch,
    responses((status = 200, description = "Updated setting", body = SettingDto)),
    tag = "Admin: Settings"
)]
async fn patch_setting(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(input): Json<SettingPatch>,
) -> Result<Json<SettingDto>, AuthError> {
    ensure_perm(&state, &actor, "settings.write").await?;
    let target = setting::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("setting not found".into()))?;
    let snapshot = serde_json::json!({
        "value": input.value,
        "description": input.description,
    });
    let mut active: setting::ActiveModel = target.into();
    if let Some(v) = input.value {
        active.value = Set(v);
    }
    if let Some(d) = input.description {
        active.description = Set(d);
    }
    active.updated_by_user_id = Set(Some(actor.0.id));
    active.updated_at = Set(Utc::now().fixed_offset());
    let m = active.update(&state.db).await?;
    state
        .runtime_config
        .refresh_setting(&state.db, &m.key)
        .await
        .map_err(AuthError::Internal)?;
    let mut snapshot = snapshot;
    snapshot["key"] = serde_json::Value::String(m.key.clone());
    audit::record(
        &state.db,
        Some(actor.0.id),
        "setting.update",
        "setting",
        Some(m.id),
        Some(snapshot),
    )
    .await;
    Ok(Json(m.into()))
}

#[utoipa::path(
    operation_id = "admin_settings_delete_setting",
    delete,
    path = "/api/admin/settings/{id}",
    params(("id" = i64, Path, description = "Setting ID")),
    responses((status = 204, description = "Setting deleted")),
    tag = "Admin: Settings"
)]
async fn delete_setting(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AuthError> {
    ensure_perm(&state, &actor, "settings.write").await?;
    let target = setting::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("setting not found".into()))?;
    let key = target.key.clone();
    target.delete(&state.db).await?;
    state
        .runtime_config
        .refresh_setting(&state.db, &key)
        .await
        .map_err(AuthError::Internal)?;
    audit::record(
        &state.db,
        Some(actor.0.id),
        "setting.delete",
        "setting",
        Some(id),
        Some(serde_json::json!({ "key": key })),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
