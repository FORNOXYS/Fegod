use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Json;
use fegod_db::entities::user;
use serde::{Deserialize, Serialize};
use tower_sessions::Session;

use super::error::{redirect_login_with_error, AuthError};
use super::oauth::{
    discord_authorize, exchange_code, fetch_discord_profile, fetch_github_profile,
    github_authorize, PROVIDER_DISCORD, PROVIDER_GITHUB,
};
use super::password::{hash_password, verify_password};
use super::service;
use super::session::{
    current_user_id, set_user_id, store_oauth_state, take_oauth_state, SESSION_USER_KEY,
};
use crate::AppState;

#[derive(Deserialize)]
pub(super) struct CallbackParams {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

pub(super) async fn start_oauth(
    State(state): State<AppState>,
    session: Session,
    Path(provider): Path<String>,
) -> Result<Redirect, AuthError> {
    let (url, csrf) = match provider.as_str() {
        PROVIDER_DISCORD => {
            let client = state
                .discord_oauth
                .as_ref()
                .ok_or(AuthError::ProviderNotConfigured("discord"))?;
            let r = discord_authorize(client);
            (r.url, r.csrf_token)
        }
        PROVIDER_GITHUB => {
            let client = state
                .github_oauth
                .as_ref()
                .ok_or(AuthError::ProviderNotConfigured("github"))?;
            let r = github_authorize(client);
            (r.url, r.csrf_token)
        }
        _ => return Err(AuthError::BadRequest("unknown provider".into())),
    };

    store_oauth_state(&session, &csrf, &provider).await?;
    Ok(Redirect::to(&url))
}

pub(super) async fn oauth_callback(
    State(state): State<AppState>,
    session: Session,
    Path(provider): Path<String>,
    Query(params): Query<CallbackParams>,
) -> Response {
    if let Some(err) = params.error {
        tracing::info!(provider = %provider, error = %err, "oauth provider returned error");
        return redirect_login_with_error("provider_error");
    }

    let (Some(code), Some(state_param)) = (params.code, params.state) else {
        return redirect_login_with_error("missing_params");
    };

    let stored = match take_oauth_state(&session).await {
        Ok(s) => s,
        Err(e) => return e.into_response(),
    };
    let Some((stored_csrf, stored_provider)) = stored else {
        return redirect_login_with_error("state_missing");
    };
    if stored_csrf != state_param || stored_provider != provider {
        return redirect_login_with_error("state_mismatch");
    }

    match complete_oauth(&state, &session, &provider, &code).await {
        Ok(_) => Redirect::to("/admin").into_response(),
        Err(AuthError::NotAllowed(_)) => redirect_login_with_error("not_allowed"),
        Err(e) => {
            tracing::warn!(provider = %provider, error = %e, "oauth callback failed");
            redirect_login_with_error("oauth_failed")
        }
    }
}

async fn complete_oauth(
    state: &AppState,
    session: &Session,
    provider: &str,
    code: &str,
) -> Result<user::Model, AuthError> {
    let client = match provider {
        PROVIDER_DISCORD => state
            .discord_oauth
            .as_ref()
            .ok_or(AuthError::ProviderNotConfigured("discord"))?,
        PROVIDER_GITHUB => state
            .github_oauth
            .as_ref()
            .ok_or(AuthError::ProviderNotConfigured("github"))?,
        _ => return Err(AuthError::BadRequest("unknown provider".into())),
    };

    let token = exchange_code(client, code)
        .await
        .map_err(|e| AuthError::OauthFlow(e.to_string()))?;

    let profile = match provider {
        PROVIDER_DISCORD => fetch_discord_profile(&state.client, &state.auth, &token).await?,
        PROVIDER_GITHUB => fetch_github_profile(&state.client, &token).await?,
        _ => unreachable!(),
    };

    let user = service::find_or_create_user_from_oauth(&state.db, &profile).await?;
    if !user.is_active {
        return Err(AuthError::NotAllowed("account is disabled".into()));
    }

    if provider == PROVIDER_DISCORD
        && state
            .auth
            .bootstrap_discord_ids
            .contains(&profile.provider_user_id)
    {
        service::promote_to_superuser(&state.db, user.id).await?;
    }

    set_user_id(session, user.id).await?;
    Ok(user)
}

#[derive(Deserialize)]
pub(super) struct LoginInput {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub(super) struct UserResponse {
    pub id: i64,
    pub username: Option<String>,
    pub email: Option<String>,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub is_superuser: bool,
}

impl From<user::Model> for UserResponse {
    fn from(m: user::Model) -> Self {
        Self {
            id: m.id,
            username: m.username,
            email: m.email,
            display_name: m.display_name,
            avatar_url: m.avatar_url,
            is_superuser: m.is_superuser,
        }
    }
}

pub(super) async fn local_login(
    State(state): State<AppState>,
    session: Session,
    Json(input): Json<LoginInput>,
) -> Result<Json<UserResponse>, AuthError> {
    let user = service::find_user_by_username(&state.db, &input.username)
        .await
        .map_err(AuthError::Internal)?;
    let Some(user) = user else {
        return Err(AuthError::Unauthenticated);
    };
    if !user.is_active {
        return Err(AuthError::NotAllowed("account is disabled".into()));
    }
    let Some(hash) = &user.password_hash else {
        return Err(AuthError::Unauthenticated);
    };
    let ok = verify_password(&input.password, hash).map_err(AuthError::Internal)?;
    if !ok {
        return Err(AuthError::Unauthenticated);
    }
    set_user_id(&session, user.id).await?;
    Ok(Json(user.into()))
}

#[derive(Deserialize)]
pub(super) struct RegisterInput {
    pub username: String,
    pub password: String,
}

pub(super) async fn local_register(
    State(state): State<AppState>,
    session: Session,
    Json(input): Json<RegisterInput>,
) -> Result<Json<UserResponse>, AuthError> {
    if input.username.trim().is_empty() || input.password.len() < 8 {
        return Err(AuthError::BadRequest(
            "username required and password must be at least 8 characters".into(),
        ));
    }

    let is_bootstrap = state.auth.bootstrap_usernames.contains(&input.username);
    if !state.auth.allow_local_signup && !is_bootstrap {
        return Err(AuthError::PermissionDenied);
    }

    if service::find_user_by_username(&state.db, &input.username)
        .await
        .map_err(AuthError::Internal)?
        .is_some()
    {
        return Err(AuthError::BadRequest("username already taken".into()));
    }

    let hash = hash_password(&input.password).map_err(AuthError::Internal)?;
    let user = service::create_local_user(&state.db, &input.username, &hash)
        .await
        .map_err(AuthError::Internal)?;

    if is_bootstrap {
        service::promote_to_superuser(&state.db, user.id)
            .await
            .map_err(AuthError::Internal)?;
    }

    set_user_id(&session, user.id).await?;
    Ok(Json(user.into()))
}

pub(super) async fn logout(session: Session) -> Result<Json<serde_json::Value>, AuthError> {
    let _: Option<i64> = session
        .remove(SESSION_USER_KEY)
        .await
        .map_err(|e| AuthError::Internal(anyhow::anyhow!("session remove: {e}")))?;
    session
        .flush()
        .await
        .map_err(|e| AuthError::Internal(anyhow::anyhow!("session flush: {e}")))?;
    Ok(Json(serde_json::json!({"ok": true})))
}

pub(super) async fn me(
    State(state): State<AppState>,
    session: Session,
) -> Result<Json<UserResponse>, AuthError> {
    let user_id = current_user_id(&session)
        .await?
        .ok_or(AuthError::Unauthenticated)?;
    let user = service::find_user_by_id(&state.db, user_id)
        .await
        .map_err(AuthError::Internal)?
        .ok_or(AuthError::Unauthenticated)?;
    Ok(Json(user.into()))
}
