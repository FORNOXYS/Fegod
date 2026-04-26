pub(crate) struct Config {
    pub(crate) claude_status_webhook_url: String,
    pub(crate) bot_token: String,
    pub(crate) port: u16,
    pub(crate) public_url: String,
    pub(crate) channel_id: Option<u64>,
    pub(crate) github_app_id: Option<String>,
    pub(crate) github_private_key: Option<String>,
    pub(crate) github_repo: Option<String>,
    /// Discord webhook URL for the GitHub status channel.
    pub(crate) github_webhook_url: Option<String>,
    /// Secret used to verify X-Hub-Signature-256 from GitHub.
    pub(crate) github_webhook_secret: Option<String>,
    /// Lavalink server address (with optional scheme prefix, e.g. `http://host:2333`).
    pub(crate) lavalink_host: Option<String>,
    /// Lavalink server password.
    pub(crate) lavalink_password: Option<String>,
    /// Anthropic API key for AI-generated issue titles in /report.
    pub(crate) anthropic_api_key: Option<String>,
}

impl Config {
    pub(crate) fn from_env() -> Self {
        let bot_token = require("DISCORD_BOT_TOKEN");
        let port = optional("PORT")
            .and_then(|v| v.parse().ok())
            .unwrap_or(8080);
        let public_url =
            optional("PUBLIC_URL").unwrap_or_else(|| format!("http://localhost:{port}"));
        let channel_id = optional("DISCORD_CHANNEL_ID").and_then(|v| v.parse().ok());
        let claude_status_webhook_url = require("DISCORD_CLAUDE_STATUS_WEBHOOK_URL");
        let github_app_id = optional("GITHUB_APP_ID");
        let github_private_key = optional("GITHUB_APP_PRIVATE_KEY");
        let github_repo = optional("GITHUB_REPO");
        let github_webhook_url = optional("DISCORD_GITHUB_WEBHOOK_URL");
        let github_webhook_secret = optional("GITHUB_WEBHOOK_SECRET");
        let lavalink_host = optional("LAVALINK_HOST");
        let lavalink_password = optional("LAVALINK_PASSWORD");
        let anthropic_api_key = optional("ANTHROPIC_API_KEY");

        Self {
            claude_status_webhook_url,
            bot_token,
            port,
            public_url,
            channel_id,
            github_app_id,
            github_private_key,
            github_repo,
            github_webhook_url,
            github_webhook_secret,
            lavalink_host,
            lavalink_password,
            anthropic_api_key,
        }
    }

    pub(crate) fn log_startup(&self) {
        tracing::info!("HTTP server port     : {}", self.port);
        tracing::info!("Public URL           : {}", self.public_url);

        match self.channel_id {
            Some(id) => tracing::info!("Bot channel          : {}", id),
            None => tracing::info!("Bot channel          : unrestricted"),
        }

        match (&self.github_app_id, &self.github_repo) {
            (Some(app_id), Some(repo)) => {
                tracing::info!("GitHub App           : app {} → {}", app_id, repo)
            }
            _ => tracing::info!("GitHub App           : disabled"),
        }

        match &self.github_webhook_url {
            Some(_) => tracing::info!(
                "GitHub status channel: configured (secret: {})",
                if self.github_webhook_secret.is_some() {
                    "yes"
                } else {
                    "no"
                }
            ),
            None => tracing::info!("GitHub status channel: disabled"),
        }

        match &self.lavalink_host {
            Some(host) => tracing::info!("Lavalink             : {}", host),
            None => tracing::info!("Lavalink             : disabled"),
        }

        match &self.anthropic_api_key {
            Some(_) => tracing::info!("Anthropic AI titles  : enabled"),
            None => tracing::info!("Anthropic AI titles  : disabled (ANTHROPIC_API_KEY not set)"),
        }
    }
}

fn require(key: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| panic!("{key} env var must be set"))
}

fn optional(key: &str) -> Option<String> {
    std::env::var(key).ok()
}
