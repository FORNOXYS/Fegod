mod bot;
mod discord;
mod http;
mod providers;

use axum::{
    routing::{get, post},
    Router,
};
use poise::serenity_prelude as serenity;
use reqwest::Client;
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_redoc::{Redoc, Servable};

#[derive(Clone)]
pub struct AppState {
    pub client: Client,
    pub discord_webhook_url: String,
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Fegod Discord Bot",
        version = "0.1.0",
        description = "Discord bot and webhook gateway for FORNOXYS.",
        contact(name = "FORNOXYS", url = "https://github.com/FORNOXYS/Fegod-Discord-bot"),
    ),
    paths(
        http::health::health,
        providers::claude_handler::claude_status_webhook,
    ),
    components(schemas(
        http::health::HealthResponse,
        providers::claude::WebhookPayload,
        providers::claude::Meta,
        providers::claude::Page,
        providers::claude::Incident,
        providers::claude::IncidentUpdate,
        providers::claude::Component,
        providers::claude::ComponentUpdate,
    )),
    tags(
        (name = "System",   description = "Server health"),
        (name = "Webhooks", description = "Incoming status-provider webhooks"),
    )
)]
struct ApiDoc;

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

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let public_url =
        std::env::var("PUBLIC_URL").unwrap_or_else(|_| format!("http://localhost:{port}"));

    let allowed_channel_raw: Option<u64> = std::env::var("DISCORD_COMMAND_CHANNEL_ID")
        .ok()
        .and_then(|s| s.parse().ok());

    let feature_request_channel_raw: Option<u64> =
        std::env::var("DISCORD_FEATURE_REQUEST_CHANNEL_ID")
            .ok()
            .and_then(|s| s.parse().ok());

    if let Some(id) = allowed_channel_raw {
        info!("Slash commands restricted to channel {}", id);
    } else {
        info!("No channel restriction — slash commands allowed everywhere");
    }

    let http_client = Client::new();

    let state = AppState {
        client: http_client.clone(),
        discord_webhook_url: discord_webhook_url.clone(),
    };

    let app = Router::new()
        .route("/", get(http::home::home))
        .route("/favicon.ico", get(http::logo::favicon))
        .route("/assets/logo.png", get(http::logo::logo_hv))
        .route("/assets/logo-icon.png", get(http::logo::logo_icon))
        .merge(Redoc::with_url("/redoc", ApiDoc::openapi()))
        // Add new providers as additional routes here, e.g.:
        //   .route("/webhook/github", post(providers::github_handler::handle_webhook))
        .route(
            "/webhook/claude",
            post(providers::claude_handler::claude_status_webhook),
        )
        .route("/health", get(http::health::health))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("HTTP server listening on http://{}", addr);
    info!("ReDoc UI available at http://{}/redoc", addr);

    let http_task = tokio::spawn(async move {
        let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
        axum::serve(listener, app).await.unwrap();
    });

    let bot_task = tokio::spawn(async move {
        let allowed_channel_id = allowed_channel_raw.map(serenity::ChannelId::new);
        if let Err(e) = bot::build_framework(
            http_client,
            discord_webhook_url,
            public_url,
            bot_token,
            allowed_channel_id,
            feature_request_channel_raw.map(serenity::ChannelId::new),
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
