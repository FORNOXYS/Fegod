use fegod_core::env;

pub struct BotConfig {
    pub bot_token: String,
    pub public_url: String,
    pub channel_id: Option<u64>,
    pub github_app_id: Option<String>,
    pub github_private_key: Option<String>,
    pub github_repo: Option<String>,
    pub lavalink_host: Option<String>,
    pub lavalink_password: Option<String>,
    pub anthropic_api_key: Option<String>,
}

impl BotConfig {
    pub fn from_env(default_public_url: &str) -> Self {
        Self {
            bot_token: env::require("DISCORD_BOT_TOKEN"),
            public_url: env::optional("PUBLIC_URL")
                .unwrap_or_else(|| default_public_url.to_string()),
            channel_id: env::optional("DISCORD_CHANNEL_ID").and_then(|v| v.parse().ok()),
            github_app_id: env::optional("GITHUB_APP_ID"),
            github_private_key: env::optional("GITHUB_APP_PRIVATE_KEY"),
            github_repo: env::optional("GITHUB_REPO"),
            lavalink_host: env::optional("LAVALINK_HOST"),
            lavalink_password: env::optional("LAVALINK_PASSWORD"),
            anthropic_api_key: env::optional("ANTHROPIC_API_KEY"),
        }
    }
}
