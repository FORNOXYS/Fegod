mod bot;
mod config;
pub mod discord;
mod util;

pub use bot::commands::music::helpers::{format_ms, get_loop_mode, LoopMode, PlayerData};
pub use config::BotConfig;

use lavalink_rs::prelude::LavalinkClient;
use std::sync::{Arc, OnceLock};

/// Creates a fresh handle that the bot will populate with the `LavalinkClient`
/// once it connects. Hand the same `Arc` to both `start` and the HTTP layer's
/// state so `/api/music/*` can read the live client.
pub fn new_lavalink_handle() -> Arc<OnceLock<LavalinkClient>> {
    Arc::new(OnceLock::new())
}

/// Runs the Discord bot until it exits or errors.
pub async fn start(
    http_client: reqwest::Client,
    cfg: BotConfig,
    lavalink_handle: Arc<OnceLock<LavalinkClient>>,
) -> anyhow::Result<()> {
    use poise::serenity_prelude as serenity;
    bot::build_framework(
        http_client,
        cfg.public_url,
        cfg.bot_token,
        cfg.channel_id.map(serenity::ChannelId::new),
        bot::GithubConfig {
            app_id: cfg.github_app_id,
            private_key: cfg.github_private_key,
            repo: cfg.github_repo,
            issue_assignee: cfg.github_issue_assignee,
        },
        bot::LavalinkConfig {
            host: cfg.lavalink_host,
            password: cfg.lavalink_password,
            handle: lavalink_handle,
        },
        bot::AnthropicConfig {
            api_key: cfg.anthropic_api_key,
            model: cfg.anthropic_model,
        },
    )
    .await
}
