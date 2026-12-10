use tower_sessions::Session;

use super::error::AuthError;

pub const SESSION_USER_KEY: &str = "user_id";
pub const SESSION_OAUTH_STATE_KEY: &str = "oauth_state";
pub const SESSION_OAUTH_PROVIDER_KEY: &str = "oauth_provider";

pub async fn current_user_id(session: &Session) -> Result<Option<i64>, AuthError> {
    session
        .get::<i64>(SESSION_USER_KEY)
        .await
        .map_err(|e| AuthError::Internal(anyhow::anyhow!("session get failed: {e}")))
}

pub async fn set_user_id(session: &Session, user_id: i64) -> Result<(), AuthError> {
    session
        .insert(SESSION_USER_KEY, user_id)
        .await
        .map_err(|e| AuthError::Internal(anyhow::anyhow!("session insert failed: {e}")))?;
    Ok(())
}

pub async fn store_oauth_state(
    session: &Session,
    csrf: &str,
    provider: &str,
) -> Result<(), AuthError> {
    session
        .insert(SESSION_OAUTH_STATE_KEY, csrf)
        .await
        .map_err(|e| AuthError::Internal(anyhow::anyhow!("session insert failed: {e}")))?;
    session
        .insert(SESSION_OAUTH_PROVIDER_KEY, provider)
        .await
        .map_err(|e| AuthError::Internal(anyhow::anyhow!("session insert failed: {e}")))?;
    Ok(())
}

pub async fn take_oauth_state(session: &Session) -> Result<Option<(String, String)>, AuthError> {
    let csrf: Option<String> = session
        .remove(SESSION_OAUTH_STATE_KEY)
        .await
        .map_err(|e| AuthError::Internal(anyhow::anyhow!("session remove failed: {e}")))?;
    let provider: Option<String> = session
        .remove(SESSION_OAUTH_PROVIDER_KEY)
        .await
        .map_err(|e| AuthError::Internal(anyhow::anyhow!("session remove failed: {e}")))?;
    Ok(csrf.zip(provider))
}
