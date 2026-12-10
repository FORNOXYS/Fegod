//! Discord and GitHub OAuth: build auth URLs, exchange codes, fetch profiles, allowlist enforcement.

use anyhow::{anyhow, Result};
use chrono::{Duration, Utc};
use oauth2::basic::BasicClient;
use oauth2::reqwest::async_http_client;
use oauth2::{AuthorizationCode, CsrfToken, Scope, TokenResponse};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

use super::config::AuthConfig;
use super::error::AuthError;
use super::service::OauthProfile;

pub const PROVIDER_DISCORD: &str = "discord";
pub const PROVIDER_GITHUB: &str = "github";

pub struct AuthRedirect {
    pub url: String,
    pub csrf_token: String,
}

pub fn discord_authorize(client: &BasicClient) -> AuthRedirect {
    let (url, csrf) = client
        .authorize_url(CsrfToken::new_random)
        .add_scope(Scope::new("identify".into()))
        .add_scope(Scope::new("email".into()))
        .add_scope(Scope::new("guilds".into()))
        .add_scope(Scope::new("guilds.members.read".into()))
        .url();
    AuthRedirect {
        url: url.to_string(),
        csrf_token: csrf.secret().clone(),
    }
}

pub fn github_authorize(client: &BasicClient) -> AuthRedirect {
    let (url, csrf) = client
        .authorize_url(CsrfToken::new_random)
        .add_scope(Scope::new("read:user".into()))
        .add_scope(Scope::new("user:email".into()))
        .url();
    AuthRedirect {
        url: url.to_string(),
        csrf_token: csrf.secret().clone(),
    }
}

pub struct ExchangedToken {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<chrono::DateTime<Utc>>,
}

pub async fn exchange_code(client: &BasicClient, code: &str) -> Result<ExchangedToken> {
    let token = client
        .exchange_code(AuthorizationCode::new(code.to_owned()))
        .request_async(async_http_client)
        .await
        .map_err(|e| anyhow!("oauth code exchange failed: {e}"))?;

    let expires_at = token
        .expires_in()
        .and_then(|d| Duration::from_std(d).ok())
        .map(|d| Utc::now() + d);

    Ok(ExchangedToken {
        access_token: token.access_token().secret().clone(),
        refresh_token: token.refresh_token().map(|r| r.secret().clone()),
        expires_at,
    })
}

#[derive(Debug, Deserialize, Serialize)]
struct DiscordUser {
    id: String,
    username: String,
    global_name: Option<String>,
    avatar: Option<String>,
    email: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiscordGuild {
    id: String,
}

#[derive(Debug, Deserialize)]
struct DiscordGuildMember {
    roles: Vec<String>,
}

pub async fn fetch_discord_profile(
    http: &Client,
    cfg: &AuthConfig,
    token: &ExchangedToken,
) -> Result<OauthProfile, AuthError> {
    let me: DiscordUser = http
        .get("https://discord.com/api/users/@me")
        .bearer_auth(&token.access_token)
        .send()
        .await
        .map_err(|e| AuthError::OauthFlow(format!("discord /users/@me request failed: {e}")))?
        .error_for_status()
        .map_err(|e| AuthError::OauthFlow(format!("discord /users/@me returned error: {e}")))?
        .json()
        .await
        .map_err(|e| AuthError::OauthFlow(format!("discord /users/@me decode failed: {e}")))?;

    enforce_discord_allowlist(http, cfg, &me, &token.access_token).await?;

    let avatar_url = me
        .avatar
        .as_ref()
        .map(|hash| format!("https://cdn.discordapp.com/avatars/{}/{hash}.png", me.id));

    let raw = serde_json::to_value(&me).ok();

    Ok(OauthProfile {
        provider: PROVIDER_DISCORD.into(),
        provider_user_id: me.id.clone(),
        username: Some(me.username.clone()),
        email: me.email.clone(),
        display_name: me.global_name.clone().or_else(|| Some(me.username.clone())),
        avatar_url,
        access_token: Some(token.access_token.clone()),
        refresh_token: token.refresh_token.clone(),
        expires_at: token.expires_at,
        raw_profile: raw,
    })
}

async fn enforce_discord_allowlist(
    http: &Client,
    cfg: &AuthConfig,
    me: &DiscordUser,
    access_token: &str,
) -> Result<(), AuthError> {
    if !cfg.allowed_discord_user_ids.is_empty() && !cfg.allowed_discord_user_ids.contains(&me.id) {
        return Err(AuthError::NotAllowed(
            "your Discord account is not on the allowlist".into(),
        ));
    }

    if !cfg.allowed_discord_guild_ids.is_empty() {
        let guilds: Vec<DiscordGuild> = http
            .get("https://discord.com/api/users/@me/guilds")
            .bearer_auth(access_token)
            .send()
            .await
            .map_err(|e| AuthError::OauthFlow(format!("discord /users/@me/guilds failed: {e}")))?
            .error_for_status()
            .map_err(|e| AuthError::OauthFlow(format!("discord /users/@me/guilds error: {e}")))?
            .json()
            .await
            .map_err(|e| AuthError::OauthFlow(format!("discord /guilds decode failed: {e}")))?;

        let user_guild_ids: std::collections::HashSet<_> =
            guilds.iter().map(|g| g.id.clone()).collect();
        let overlap: Vec<&String> = cfg
            .allowed_discord_guild_ids
            .intersection(&user_guild_ids)
            .collect();
        if overlap.is_empty() {
            return Err(AuthError::NotAllowed(
                "you must be a member of an authorized Discord server to sign in".into(),
            ));
        }

        if !cfg.allowed_discord_role_ids.is_empty() {
            let guild_id = overlap[0];
            let member: DiscordGuildMember = http
                .get(format!(
                    "https://discord.com/api/users/@me/guilds/{guild_id}/member"
                ))
                .bearer_auth(access_token)
                .send()
                .await
                .map_err(|e| {
                    AuthError::OauthFlow(format!("discord guild member fetch failed: {e}"))
                })?
                .error_for_status()
                .map_err(|e| AuthError::OauthFlow(format!("discord guild member error: {e}")))?
                .json()
                .await
                .map_err(|e| {
                    AuthError::OauthFlow(format!("discord guild member decode failed: {e}"))
                })?;

            let user_roles: std::collections::HashSet<_> = member.roles.into_iter().collect();
            if cfg
                .allowed_discord_role_ids
                .intersection(&user_roles)
                .next()
                .is_none()
            {
                return Err(AuthError::NotAllowed(
                    "you do not have an authorized role in the Discord server".into(),
                ));
            }
        }
    }

    Ok(())
}

#[derive(Debug, Deserialize, Serialize)]
struct GithubUser {
    id: u64,
    login: String,
    name: Option<String>,
    avatar_url: Option<String>,
    email: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GithubEmail {
    email: String,
    primary: bool,
    verified: bool,
}

pub async fn fetch_github_profile(
    http: &Client,
    token: &ExchangedToken,
) -> Result<OauthProfile, AuthError> {
    let me: GithubUser = http
        .get("https://api.github.com/user")
        .bearer_auth(&token.access_token)
        .header("User-Agent", "fegod")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| AuthError::OauthFlow(format!("github /user request failed: {e}")))?
        .error_for_status()
        .map_err(|e| AuthError::OauthFlow(format!("github /user returned error: {e}")))?
        .json()
        .await
        .map_err(|e| AuthError::OauthFlow(format!("github /user decode failed: {e}")))?;

    let email = if me.email.is_some() {
        me.email.clone()
    } else {
        let emails: Vec<GithubEmail> = http
            .get("https://api.github.com/user/emails")
            .bearer_auth(&token.access_token)
            .header("User-Agent", "fegod")
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(|e| AuthError::OauthFlow(format!("github /user/emails failed: {e}")))?
            .json()
            .await
            .unwrap_or_default();
        emails
            .into_iter()
            .find(|e| e.primary && e.verified)
            .map(|e| e.email)
    };

    let raw = serde_json::to_value(&me).ok().map(|mut v| {
        if let JsonValue::Object(ref mut map) = v {
            if let Some(e) = email.clone() {
                map.insert("resolved_email".into(), JsonValue::String(e));
            }
        }
        v
    });

    Ok(OauthProfile {
        provider: PROVIDER_GITHUB.into(),
        provider_user_id: me.id.to_string(),
        username: Some(me.login.clone()),
        email,
        display_name: me.name.clone().or_else(|| Some(me.login.clone())),
        avatar_url: me.avatar_url.clone(),
        access_token: Some(token.access_token.clone()),
        refresh_token: token.refresh_token.clone(),
        expires_at: token.expires_at,
        raw_profile: raw,
    })
}
