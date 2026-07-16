use fegod_core::env;

/// Default Anthropic model for AI-generated `/report` titles. Overridable via
/// `ANTHROPIC_MODEL` so the feature keeps working when a model is deprecated.
pub const DEFAULT_ANTHROPIC_MODEL: &str = "claude-haiku-4-5-20251001";

pub struct BotConfig {
    pub bot_token: String,
    pub public_url: String,
    pub channel_id: Option<u64>,
    pub github_app_id: Option<String>,
    pub github_private_key: Option<String>,
    pub github_repo: Option<String>,
    /// GitHub username assigned to issues opened by `/report`. Unset ⇒ no assignee.
    pub github_issue_assignee: Option<String>,
    pub lavalink_host: Option<String>,
    pub lavalink_password: Option<String>,
    pub anthropic_api_key: Option<String>,
    /// Anthropic model for AI-generated `/report` titles.
    pub anthropic_model: String,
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
            github_issue_assignee: env::optional("GITHUB_ISSUE_ASSIGNEE"),
            lavalink_host: env::optional("LAVALINK_HOST"),
            lavalink_password: env::optional("LAVALINK_PASSWORD"),
            anthropic_api_key: env::optional("ANTHROPIC_API_KEY"),
            anthropic_model: env::optional("ANTHROPIC_MODEL")
                .unwrap_or_else(|| DEFAULT_ANTHROPIC_MODEL.to_string()),
        }
    }
}
