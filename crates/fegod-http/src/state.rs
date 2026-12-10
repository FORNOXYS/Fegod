use fegod_db::DatabaseConnection;
use lavalink_rs::prelude::LavalinkClient;
use oauth2::basic::BasicClient;
use parking_lot::Mutex;
use reqwest::Client;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use crate::auth::AuthConfig;
use crate::runtime_config::RuntimeConfig;

#[derive(Clone)]
pub struct AppState {
    pub client: Client,
    /// Discord webhook URL that Claude status events are forwarded to.
    pub claude_status_webhook_url: String,
    /// Discord webhook URL for the GitHub status channel.
    pub github_webhook_url: Option<String>,
    /// Secret for verifying X-Hub-Signature-256 from GitHub.
    pub github_webhook_secret: Option<String>,
    /// Tracks recently-seen X-GitHub-Delivery IDs to drop duplicate deliveries.
    pub seen_deliveries: Arc<Mutex<HashMap<String, Instant>>>,
    /// Lavalink handle — populated by the bot once it connects. `/api/music/*`
    /// returns 503 until then.
    pub lavalink: Arc<OnceLock<LavalinkClient>>,
    /// Database connection (Postgres via SeaORM).
    pub db: DatabaseConnection,
    /// OAuth and authorization config (allowed Discord IDs, bootstrap admin, etc).
    pub auth: Arc<AuthConfig>,
    /// Discord OAuth client, present if `DISCORD_OAUTH_CLIENT_ID` and secret are set.
    pub discord_oauth: Option<Arc<BasicClient>>,
    /// GitHub OAuth client, present if `GITHUB_OAUTH_CLIENT_ID` and secret are set.
    pub github_oauth: Option<Arc<BasicClient>>,
    /// Cached feature flags and key/value settings, refreshed when admin endpoints mutate them.
    /// Use `state.runtime_config.flag_enabled("...")` / `setting("...")` to read on hot paths.
    pub runtime_config: Arc<RuntimeConfig>,
}
