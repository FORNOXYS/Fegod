use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;
use fegod_db::entities::user;
use std::sync::Arc;
use tower_sessions::Session;

use super::error::AuthError;
use super::service;
use super::session::current_user_id;
use crate::AppState;

/// Loaded into request extensions by [`require_auth`]; route handlers can extract it via
/// `Extension<CurrentUser>`.
#[derive(Clone, Debug)]
pub struct CurrentUser(pub Arc<user::Model>);

/// Middleware: requires a valid session whose user has the `admin.access` permission.
/// Returns 401 if no session, 403 if the user lacks permission.
pub async fn require_auth(
    State(state): State<AppState>,
    session: Session,
    mut request: Request,
    next: Next,
) -> Result<Response, AuthError> {
    let user_id = current_user_id(&session)
        .await?
        .ok_or(AuthError::Unauthenticated)?;
    let user = service::find_user_by_id(&state.db, user_id)
        .await
        .map_err(AuthError::Internal)?
        .ok_or(AuthError::Unauthenticated)?;
    if !user.is_active {
        return Err(AuthError::PermissionDenied);
    }
    let allowed = service::has_permission(&state.db, user_id, "admin.access")
        .await
        .map_err(AuthError::Internal)?;
    if !allowed {
        return Err(AuthError::PermissionDenied);
    }
    request.extensions_mut().insert(CurrentUser(Arc::new(user)));
    Ok(next.run(request).await)
}
