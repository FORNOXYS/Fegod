mod bot;
mod config;
mod http;
mod util;

pub(crate) use util::anthropic;
pub(crate) use util::discord;
pub(crate) use util::github;

use lavalink_rs::prelude::LavalinkClient;
use poise::serenity_prelude as serenity;
use reqwest::Client;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) client: Client,
    pub(crate) claude_status_webhook_url: String,
    /// Discord webhook URL for the GitHub status channel.
    pub(crate) github_webhook_url: Option<String>,
    /// Secret for verifying X-Hub-Signature-256 from GitHub.
    pub(crate) github_webhook_secret: Option<String>,
    /// Tracks recently-seen X-GitHub-Delivery IDs to drop duplicate deliveries.
    pub(crate) seen_deliveries: Arc<Mutex<HashMap<String, Instant>>>,
    /// Lavalink client — set once after the bot connects; None until then.
    pub(crate) lavalink: Arc<OnceLock<LavalinkClient>>,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    init_tracing();

    let cfg = config::Config::from_env();
    cfg.log_startup();

    let http_client = Client::new();
    let lavalink_handle: Arc<OnceLock<LavalinkClient>> = Arc::new(OnceLock::new());
    let state = AppState {
        client: http_client.clone(),
        claude_status_webhook_url: cfg.claude_status_webhook_url.clone(),
        github_webhook_url: cfg.github_webhook_url,
        github_webhook_secret: cfg.github_webhook_secret,
        seen_deliveries: Arc::new(Mutex::new(HashMap::new())),
        lavalink: Arc::clone(&lavalink_handle),
    };

    let app = http::router::build(state).layer(TraceLayer::new_for_http());
    let addr = SocketAddr::from(([0, 0, 0, 0], cfg.port));

    tracing::info!("HTTP server listening on http://{}", addr);
    tracing::info!("ReDoc UI available at http://{}/api/redoc", addr);

    let http_task = tokio::spawn(async move {
        let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
        axum::serve(listener, app).await.unwrap();
    });

    let bot_task = tokio::spawn(async move {
        if let Err(e) = bot::build_framework(
            http_client,
            cfg.public_url,
            cfg.bot_token,
            cfg.channel_id.map(serenity::ChannelId::new),
            bot::GithubConfig {
                app_id: cfg.github_app_id,
                private_key: cfg.github_private_key,
                repo: cfg.github_repo,
            },
            bot::LavalinkConfig {
                host: cfg.lavalink_host,
                password: cfg.lavalink_password,
                handle: lavalink_handle,
            },
            cfg.anthropic_api_key,
        )
        .await
        {
            tracing::error!("Discord bot error: {}", e);
        }
    });

    tokio::select! {
        _ = http_task => tracing::error!("HTTP server exited unexpectedly"),
        _ = bot_task  => tracing::error!("Discord bot exited unexpectedly"),
    }
}

fn init_tracing() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "fegod_discord_bot=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer().with_ansi(false))
        .init();
}
