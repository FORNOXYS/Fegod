use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Extension, Json, Router};
use chrono::Utc;
use fegod_db::entities::{user, user_role};
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, ModelTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::util::ensure_perm;
use crate::auth::{
    create_local_user, find_user_by_username, hash_password, promote_to_superuser, AuthError,
    CurrentUser,
};
use crate::{audit, AppState};

#[derive(Serialize)]
pub(super) struct UserListItem {
    id: i64,
    username: Option<String>,
    email: Option<String>,
    display_name: Option<String>,
    avatar_url: Option<String>,
    is_active: bool,
    is_superuser: bool,
    role_ids: Vec<i64>,
}

#[derive(Deserialize)]
pub(super) struct UserPatch {
    display_name: Option<Option<String>>,
    email: Option<Option<String>>,
    is_active: Option<bool>,
    is_superuser: Option<bool>,
}

#[derive(Deserialize)]
pub(super) struct SetRolesInput {
    role_ids: Vec<i64>,
}

#[derive(Deserialize)]
pub(super) struct CreateUserInput {
    username: String,
    password: String,
    display_name: Option<String>,
    email: Option<String>,
    is_active: Option<bool>,
    is_superuser: Option<bool>,
    role_ids: Option<Vec<i64>>,
}

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/:id", get(get_one).patch(patch_user).delete(delete_user))
        .route("/:id/roles", put(set_roles))
}

async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Json(input): Json<CreateUserInput>,
) -> Result<Json<UserListItem>, AuthError> {
    ensure_perm(&state, &actor, "users.write").await?;

    if input.username.trim().is_empty() {
        return Err(AuthError::BadRequest("username is required".into()));
    }
    if input.password.len() < 8 {
        return Err(AuthError::BadRequest(
            "password must be at least 8 characters".into(),
        ));
    }

    if find_user_by_username(&state.db, &input.username)
        .await
        .map_err(AuthError::Internal)?
        .is_some()
    {
        return Err(AuthError::BadRequest("username already taken".into()));
    }

    let hash = hash_password(&input.password).map_err(AuthError::Internal)?;
    let new_user = create_local_user(&state.db, &input.username, &hash)
        .await
        .map_err(AuthError::Internal)?;
    let new_id = new_user.id;

    // Apply optional fields via PATCH-style update.
    let mut active: user::ActiveModel = new_user.into();
    if let Some(d) = input.display_name {
        active.display_name = Set(Some(d));
    }
    if let Some(e) = input.email {
        active.email = Set(Some(e));
    }
    if let Some(v) = input.is_active {
        active.is_active = Set(v);
    }
    active.updated_at = Set(Utc::now().fixed_offset());
    active.update(&state.db).await?;

    if input.is_superuser.unwrap_or(false) {
        promote_to_superuser(&state.db, new_id)
            .await
            .map_err(AuthError::Internal)?;
    }

    if let Some(role_ids) = input.role_ids {
        if !role_ids.is_empty() {
            let now = Utc::now().fixed_offset();
            let rows: Vec<user_role::ActiveModel> = role_ids
                .iter()
                .map(|rid| user_role::ActiveModel {
                    user_id: Set(new_id),
                    role_id: Set(*rid),
                    created_at: Set(now),
                })
                .collect();
            user_role::Entity::insert_many(rows)
                .on_conflict(
                    OnConflict::columns([user_role::Column::UserId, user_role::Column::RoleId])
                        .do_nothing()
                        .to_owned(),
                )
                .do_nothing()
                .exec(&state.db)
                .await?;
        }
    }

    audit::record(
        &state.db,
        Some(actor.0.id),
        "user.create",
        "user",
        Some(new_id),
        Some(serde_json::json!({ "username": input.username })),
    )
    .await;

    get_one(State(state), Extension(actor), Path(new_id)).await
}

async fn list(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
) -> Result<Json<Vec<UserListItem>>, AuthError> {
    ensure_perm(&state, &user, "users.read").await?;

    let users = user::Entity::find().all(&state.db).await?;
    let role_links = user_role::Entity::find().all(&state.db).await?;

    let mut role_map: HashMap<i64, Vec<i64>> = HashMap::new();
    for link in role_links {
        role_map.entry(link.user_id).or_default().push(link.role_id);
    }

    let items = users
        .into_iter()
        .map(|u| UserListItem {
            id: u.id,
            username: u.username,
            email: u.email,
            display_name: u.display_name,
            avatar_url: u.avatar_url,
            is_active: u.is_active,
            is_superuser: u.is_superuser,
            role_ids: role_map.remove(&u.id).unwrap_or_default(),
        })
        .collect();

    Ok(Json(items))
}

async fn get_one(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<UserListItem>, AuthError> {
    ensure_perm(&state, &user, "users.read").await?;
    let target = user::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("user not found".into()))?;
    let role_ids: Vec<i64> = user_role::Entity::find()
        .filter(user_role::Column::UserId.eq(id))
        .all(&state.db)
        .await?
        .into_iter()
        .map(|r| r.role_id)
        .collect();
    Ok(Json(UserListItem {
        id: target.id,
        username: target.username,
        email: target.email,
        display_name: target.display_name,
        avatar_url: target.avatar_url,
        is_active: target.is_active,
        is_superuser: target.is_superuser,
        role_ids,
    }))
}

async fn patch_user(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(input): Json<UserPatch>,
) -> Result<Json<UserListItem>, AuthError> {
    ensure_perm(&state, &actor, "users.write").await?;

    if id == actor.0.id && input.is_superuser == Some(false) {
        return Err(AuthError::BadRequest(
            "you cannot demote yourself from superuser".into(),
        ));
    }

    let target = user::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("user not found".into()))?;

    let snapshot = serde_json::json!({
        "display_name": input.display_name,
        "email": input.email,
        "is_active": input.is_active,
        "is_superuser": input.is_superuser,
    });

    let mut active: user::ActiveModel = target.into();
    if let Some(d) = input.display_name {
        active.display_name = Set(d);
    }
    if let Some(e) = input.email {
        active.email = Set(e);
    }
    if let Some(v) = input.is_active {
        active.is_active = Set(v);
    }
    if let Some(v) = input.is_superuser {
        active.is_superuser = Set(v);
    }
    active.updated_at = Set(Utc::now().fixed_offset());
    active.update(&state.db).await?;

    audit::record(
        &state.db,
        Some(actor.0.id),
        "user.update",
        "user",
        Some(id),
        Some(snapshot),
    )
    .await;

    get_one(State(state), Extension(actor), Path(id)).await
}

async fn delete_user(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AuthError> {
    ensure_perm(&state, &actor, "users.write").await?;
    if id == actor.0.id {
        return Err(AuthError::BadRequest(
            "you cannot delete your own account".into(),
        ));
    }
    let target = user::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("user not found".into()))?;
    let target_username = target.username.clone();
    target.delete(&state.db).await?;

    audit::record(
        &state.db,
        Some(actor.0.id),
        "user.delete",
        "user",
        Some(id),
        Some(serde_json::json!({ "username": target_username })),
    )
    .await;

    Ok(StatusCode::NO_CONTENT)
}

async fn set_roles(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(input): Json<SetRolesInput>,
) -> Result<Json<UserListItem>, AuthError> {
    ensure_perm(&state, &actor, "users.write").await?;

    user::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AuthError::BadRequest("user not found".into()))?;

    user_role::Entity::delete_many()
        .filter(user_role::Column::UserId.eq(id))
        .exec(&state.db)
        .await?;

    if !input.role_ids.is_empty() {
        let now = Utc::now().fixed_offset();
        let rows: Vec<user_role::ActiveModel> = input
            .role_ids
            .iter()
            .map(|role_id| user_role::ActiveModel {
                user_id: Set(id),
                role_id: Set(*role_id),
                created_at: Set(now),
            })
            .collect();
        user_role::Entity::insert_many(rows)
            .on_conflict(
                OnConflict::columns([user_role::Column::UserId, user_role::Column::RoleId])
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
        "user.set_roles",
        "user",
        Some(id),
        Some(serde_json::json!({ "role_ids": input.role_ids })),
    )
    .await;

    get_one(State(state), Extension(actor), Path(id)).await
}
