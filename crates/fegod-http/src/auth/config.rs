use anyhow::{Context, Result};
use fegod_core::env;
use oauth2::basic::BasicClient;
use oauth2::{AuthUrl, ClientId, ClientSecret, RedirectUrl, TokenUrl};
use std::collections::HashSet;
use std::sync::Arc;
use url::Url;

/// Authentication and authorization config, loaded from env at startup.
#[derive(Debug, Clone)]
pub struct AuthConfig {
    /// Public base URL of this server (used to build OAuth redirect URIs).
    pub public_url: String,
    /// Whether session cookies are flagged Secure. Inferred from `public_url` scheme.
    pub secure_cookie: bool,
    /// Random key used to sign session cookies.
    pub session_secret: String,

    pub discord: Option<DiscordOauthConfig>,
    pub github: Option<GithubOauthConfig>,

    /// Discord user IDs that are auto-elevated to superuser on first login.
    pub bootstrap_discord_ids: HashSet<String>,
    /// Local usernames that are auto-elevated to superuser on first login.
    pub bootstrap_usernames: HashSet<String>,
    /// If non-empty, only Discord users in one of these guilds may sign in via Discord OAuth.
    pub allowed_discord_guild_ids: HashSet<String>,
    /// If non-empty, only Discord users with one of these IDs may sign in via Discord OAuth.
    pub allowed_discord_user_ids: HashSet<String>,
    /// If non-empty, the user must have one of these role IDs in `allowed_discord_guild_ids[0]`
    /// to sign in (requires `guilds.members.read` scope).
    pub allowed_discord_role_ids: HashSet<String>,
    /// Whether local username/password signup is enabled. Defaults to false; existing users
    /// can still log in regardless. Useful for the bootstrap admin to be the only seeded user.
    pub allow_local_signup: bool,
}

#[derive(Debug, Clone)]
pub struct DiscordOauthConfig {
    pub client_id: String,
    pub client_secret: String,
}

#[derive(Debug, Clone)]
pub struct GithubOauthConfig {
    pub client_id: String,
    pub client_secret: String,
}

impl AuthConfig {
    pub fn from_env(public_url: &str) -> Result<Self> {
        let secure_cookie = Url::parse(public_url)
            .map(|u| u.scheme() == "https")
            .unwrap_or(false);

        let session_secret = env::optional("SESSION_SECRET").unwrap_or_else(|| {
            tracing::warn!(
                "SESSION_SECRET not set — generating an ephemeral key. Sessions will be invalidated on restart."
            );
            random_hex(64)
        });

        let discord = match (
            env::optional("DISCORD_OAUTH_CLIENT_ID"),
            env::optional("DISCORD_OAUTH_CLIENT_SECRET"),
        ) {
            (Some(client_id), Some(client_secret)) => Some(DiscordOauthConfig {
                client_id,
                client_secret,
            }),
            _ => None,
        };

        let github = match (
            env::optional("GITHUB_OAUTH_CLIENT_ID"),
            env::optional("GITHUB_OAUTH_CLIENT_SECRET"),
        ) {
            (Some(client_id), Some(client_secret)) => Some(GithubOauthConfig {
                client_id,
                client_secret,
            }),
            _ => None,
        };

        Ok(Self {
            public_url: public_url.trim_end_matches('/').to_owned(),
            secure_cookie,
            session_secret,
            discord,
            github,
            bootstrap_discord_ids: csv_set("BOOTSTRAP_ADMIN_DISCORD_IDS"),
            bootstrap_usernames: csv_set("BOOTSTRAP_ADMIN_USERNAMES"),
            allowed_discord_guild_ids: csv_set("ALLOWED_DISCORD_GUILD_IDS"),
            allowed_discord_user_ids: csv_set("ALLOWED_DISCORD_USER_IDS"),
            allowed_discord_role_ids: csv_set("ALLOWED_DISCORD_ROLE_IDS"),
            allow_local_signup: env::optional("ALLOW_LOCAL_SIGNUP")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false),
        })
    }

    pub fn redirect_uri(&self, provider: &str) -> String {
        format!("{}/api/auth/callback/{provider}", self.public_url)
    }
}

pub type OauthClient = Option<Arc<BasicClient>>;

/// Build the configured OAuth clients (or `None` for any provider missing creds).
pub fn build_oauth_clients(cfg: &AuthConfig) -> Result<(OauthClient, OauthClient)> {
    let discord = match &cfg.discord {
        Some(d) => Some(Arc::new(
            BasicClient::new(
                ClientId::new(d.client_id.clone()),
                Some(ClientSecret::new(d.client_secret.clone())),
                AuthUrl::new("https://discord.com/api/oauth2/authorize".into())
                    .context("Discord auth URL")?,
                Some(
                    TokenUrl::new("https://discord.com/api/oauth2/token".into())
                        .context("Discord token URL")?,
                ),
            )
            .set_redirect_uri(
                RedirectUrl::new(cfg.redirect_uri("discord")).context("Discord redirect URI")?,
            ),
        )),
        None => None,
    };

    let github = match &cfg.github {
        Some(g) => Some(Arc::new(
            BasicClient::new(
                ClientId::new(g.client_id.clone()),
                Some(ClientSecret::new(g.client_secret.clone())),
                AuthUrl::new("https://github.com/login/oauth/authorize".into())
                    .context("GitHub auth URL")?,
                Some(
                    TokenUrl::new("https://github.com/login/oauth/access_token".into())
                        .context("GitHub token URL")?,
                ),
            )
            .set_redirect_uri(
                RedirectUrl::new(cfg.redirect_uri("github")).context("GitHub redirect URI")?,
            ),
        )),
        None => None,
    };

    Ok((discord, github))
}

fn csv_set(var: &str) -> HashSet<String> {
    env::optional(var)
        .map(|raw| {
            raw.split(',')
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn random_hex(len: usize) -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut state = nanos as u64 ^ 0x9E37_79B9_7F4A_7C15;
    let mut out = String::with_capacity(len);
    while out.len() < len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.push_str(&format!("{state:016x}"));
    }
    out.truncate(len);
    out
}
