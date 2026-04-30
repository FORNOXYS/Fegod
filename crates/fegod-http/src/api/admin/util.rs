use crate::auth::{AuthError, CurrentUser};
use crate::AppState;

/// Returns Ok(()) if `user` has `codename` (or is a superuser), else `PermissionDenied`.
pub(super) async fn ensure_perm(
    state: &AppState,
    user: &CurrentUser,
    codename: &str,
) -> Result<(), AuthError> {
    if user.0.is_superuser {
        return Ok(());
    }
    let allowed = crate::auth::has_permission(&state.db, user.0.id, codename)
        .await
        .map_err(AuthError::Internal)?;
    if !allowed {
        return Err(AuthError::PermissionDenied);
    }
    Ok(())
}
