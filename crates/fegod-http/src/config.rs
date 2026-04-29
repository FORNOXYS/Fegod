use fegod_core::env;

pub struct HttpConfig {
    pub claude_status_webhook_url: String,
    pub github_webhook_url: Option<String>,
    pub github_webhook_secret: Option<String>,
}

impl HttpConfig {
    pub fn from_env() -> Self {
        Self {
            claude_status_webhook_url: env::require("DISCORD_CLAUDE_STATUS_WEBHOOK_URL"),
            github_webhook_url: env::optional("DISCORD_GITHUB_WEBHOOK_URL"),
            github_webhook_secret: env::optional("GITHUB_WEBHOOK_SECRET"),
        }
    }
}
