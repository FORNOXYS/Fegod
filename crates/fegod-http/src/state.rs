use lavalink_rs::prelude::LavalinkClient;
use parking_lot::Mutex;
use reqwest::Client;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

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
}
