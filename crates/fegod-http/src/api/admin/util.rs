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

/// Guard against granting superuser status. `is_superuser` bypasses every
/// permission check, so only an existing superuser may set it — otherwise any
/// `users.write` holder could mint a superuser and permanently escalate.
pub(super) fn ensure_can_grant_superuser(
    actor: &CurrentUser,
    requested: Option<bool>,
) -> Result<(), AuthError> {
    if requested == Some(true) && !actor.0.is_superuser {
        return Err(AuthError::NotAllowed(
            "only a superuser can grant superuser status".into(),
        ));
    }
    Ok(())
}

/// Guard against privilege escalation via role assignment: a non-superuser may
/// only assign roles whose permissions are a subset of their own effective
/// permissions. Prevents a `users.write` holder from granting themselves (or
/// anyone) a more-privileged role than they hold. Superusers may assign anything.
pub(super) async fn ensure_can_grant_roles(
    state: &AppState,
    actor: &CurrentUser,
    role_ids: &[i64],
) -> Result<(), AuthError> {
    if actor.0.is_superuser || role_ids.is_empty() {
        return Ok(());
    }
    let actor_perms: std::collections::HashSet<String> =
        crate::auth::permission_codenames_for_user(&state.db, actor.0.id)
            .await
            .map_err(AuthError::Internal)?
            .into_iter()
            .collect();
    let target_perms = crate::auth::permission_codenames_for_roles(&state.db, role_ids)
        .await
        .map_err(AuthError::Internal)?;
    if let Some(missing) = target_perms.iter().find(|p| !actor_perms.contains(*p)) {
        return Err(AuthError::NotAllowed(format!(
            "you cannot grant a role carrying '{missing}', a permission you do not hold"
        )));
    }
    Ok(())
}

/// Guard against privilege escalation when setting a role's permissions: a
/// non-superuser may only assign permissions they themselves hold, so they can't
/// craft a role more powerful than their own access. Superusers may assign anything.
pub(super) async fn ensure_can_grant_permissions(
    state: &AppState,
    actor: &CurrentUser,
    permission_ids: &[i64],
) -> Result<(), AuthError> {
    if actor.0.is_superuser || permission_ids.is_empty() {
        return Ok(());
    }
    let actor_perms: std::collections::HashSet<String> =
        crate::auth::permission_codenames_for_user(&state.db, actor.0.id)
            .await
            .map_err(AuthError::Internal)?
            .into_iter()
            .collect();
    let target = crate::auth::permission_codenames_by_ids(&state.db, permission_ids)
        .await
        .map_err(AuthError::Internal)?;
    if let Some(missing) = target.iter().find(|p| !actor_perms.contains(*p)) {
        return Err(AuthError::NotAllowed(format!(
            "you cannot grant '{missing}', a permission you do not hold"
        )));
    }
    Ok(())
}
