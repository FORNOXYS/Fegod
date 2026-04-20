pub struct Config {
    pub discord_webhook_url: String,
    pub bot_token: String,
    pub port: u16,
    pub public_url: String,
    pub command_channel_id: Option<u64>,
    pub feature_request_channel_id: Option<u64>,
}

impl Config {
    pub fn from_env() -> Self {
        let discord_webhook_url = require("DISCORD_WEBHOOK_URL");
        let bot_token = require("DISCORD_BOT_TOKEN");
        let port = optional("PORT")
            .and_then(|v| v.parse().ok())
            .unwrap_or(8080);
        let public_url =
            optional("PUBLIC_URL").unwrap_or_else(|| format!("http://localhost:{port}"));
        let command_channel_id =
            optional("DISCORD_COMMAND_CHANNEL_ID").and_then(|v| v.parse().ok());
        let feature_request_channel_id =
            optional("DISCORD_FEATURE_REQUEST_CHANNEL_ID").and_then(|v| v.parse().ok());

        Self {
            discord_webhook_url,
            bot_token,
            port,
            public_url,
            command_channel_id,
            feature_request_channel_id,
        }
    }

    pub fn log_startup(&self) {
        tracing::info!("HTTP server port     : {}", self.port);
        tracing::info!("Public URL           : {}", self.public_url);

        match self.command_channel_id {
            Some(id) => tracing::info!("Command channel      : {}", id),
            None => tracing::info!("Command channel      : unrestricted"),
        }

        match self.feature_request_channel_id {
            Some(id) => tracing::info!("Feature request channel: {}", id),
            None => tracing::info!("Feature request channel: not configured"),
        }
    }
}

fn require(key: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| panic!("{key} env var must be set"))
}

fn optional(key: &str) -> Option<String> {
    std::env::var(key).ok()
}
