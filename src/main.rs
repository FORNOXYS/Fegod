mod commands;
mod discord;
mod providers;

use axum::{routing::post, Router};
use poise::serenity_prelude as serenity;
use reqwest::Client;
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
pub struct AppState {
    pub client: Client,
    pub discord_webhook_url: String,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "fegod_discord_bot=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let discord_webhook_url =
        std::env::var("DISCORD_WEBHOOK_URL").expect("DISCORD_WEBHOOK_URL env var must be set");

    let bot_token =
        std::env::var("DISCORD_BOT_TOKEN").expect("DISCORD_BOT_TOKEN env var must be set");

    // Stored as u64 so it is Copy across the thread boundary.
    let allowed_channel_raw: Option<u64> = std::env::var("DISCORD_ALLOWED_CHANNEL_ID")
        .ok()
        .and_then(|s| s.parse().ok());

    if let Some(id) = allowed_channel_raw {
        info!("Slash commands restricted to channel {}", id);
    } else {
        info!("No channel restriction — slash commands allowed everywhere");
    }

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let http_client = Client::new();

    let state = AppState {
        client: http_client.clone(),
        discord_webhook_url: discord_webhook_url.clone(),
    };

    let app = Router::new()
        // Add new providers as additional routes here, e.g.:
        //   .route("/webhook/github", post(providers::github_handler::handle_webhook))
        .route(
            "/webhook/claude",
            post(providers::claude_handler::handle_webhook),
        )
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("HTTP server listening on http://{}", addr);

    let http_task = tokio::spawn(async move {
        let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
        axum::serve(listener, app).await.unwrap();
    });

    let bot_task = tokio::spawn(async move {
        let allowed_channel_id = allowed_channel_raw.map(serenity::ChannelId::new);
        if let Err(e) = commands::build_framework(
            http_client,
            discord_webhook_url,
            bot_token,
            allowed_channel_id,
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
