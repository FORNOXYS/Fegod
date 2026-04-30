use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Extension, Json, Router};
use chrono::Utc;
use fegod_db::entities::setting;
use sea_orm::{ActiveModelTrait, EntityTrait, ModelTrait, Set};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

use super::util::ensure_perm;
use crate::auth::{AuthError, CurrentUser};
use crate::{audit, AppState};

#[derive(Serialize)]
pub(super) struct SettingDto {
    id: i64,
    key: String,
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

#[derive(Deserialize)]
pub(super) struct SettingCreate {
    key: String,
    value: JsonValue,
    description: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct SettingPatch {
    value: Option<JsonValue>,
    description: Option<Option<String>>,
}

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/", get(list).post(create)).route(
        "/:id",
        get(get_one).patch(patch_setting).delete(delete_setting),
    )
}

async fn list(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<Vec<SettingDto>>, AuthError> {
    ensure_perm(&state, &actor, "settings.read").await?;
    let rows = setting::Entity::find().all(&state.db).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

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
