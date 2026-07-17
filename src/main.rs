use axum::http::{header, HeaderValue, Method};
use fegod_core::{env, logging};
use fegod_discord::BotConfig;
use fegod_http::auth::{build_oauth_clients, AuthConfig};
use fegod_http::{AppState as HttpState, HttpConfig};
use parking_lot::Mutex;
use reqwest::Client;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() {
    env::load_dotenv();
    logging::init(
        "fegod=info,fegod_discord=info,fegod_http=info,fegod_db=info,fegod_migration=info,fegod_core=info,fegod_notify=info,fegod_player=info,tower_http=info",
    );

    let port: u16 = env::optional("PORT")
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);
    let public_url_default = format!("http://localhost:{port}");

    let http_cfg = HttpConfig::from_env();
    let bot_cfg = BotConfig::from_env(&public_url_default);

    let database_url = env::require("DATABASE_URL");
    let auth_cfg = AuthConfig::from_env(&bot_cfg.public_url).expect("invalid AuthConfig");

    log_startup(&http_cfg, &bot_cfg, &auth_cfg, port);

    let db = fegod_db::connect(&database_url)
        .await
        .expect("failed to connect to database");
    fegod_migration::run_migrations(&db)
        .await
        .expect("failed to run migrations");

    let runtime_config = fegod_http::RuntimeConfig::load(&db)
        .await
        .expect("failed to load runtime config");

    let (discord_oauth, github_oauth) =
        build_oauth_clients(&auth_cfg).expect("failed to build OAuth clients");

    let http_client = Client::new();
    let lavalink_handle = fegod_discord::new_lavalink_handle();

    let http_state = HttpState {
        client: http_client.clone(),
        claude_status_webhook_url: http_cfg.claude_status_webhook_url,
        github_webhook_url: http_cfg.github_webhook_url,
        github_webhook_secret: http_cfg.github_webhook_secret,
        seen_deliveries: Arc::new(Mutex::new(HashMap::new())),
        lavalink: Arc::clone(&lavalink_handle),
        db,
        auth: Arc::new(auth_cfg),
        discord_oauth,
        github_oauth,
        runtime_config,
    };

    let session_layer = fegod_http::build_session_layer(&http_state)
        .await
        .expect("failed to init session store");

    let cors = build_cors_layer();

    let app = fegod_http::build_router(http_state)
        .layer(session_layer)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("HTTP server listening on http://{}", addr);
    tracing::info!(
        "ReDoc UI available at http://{}/api/docs (auth required)",
        addr
    );

    // Bind up front so a failure (usually the port already being in use) prints
    // a readable message instead of a panic backtrace from inside the task.
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(e) => {
            tracing::error!(
                "Failed to bind HTTP server to {addr}: {e} (is port {port} already in use?)"
            );
            return;
        }
    };

    let http_task = tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, app).await {
            tracing::error!("HTTP server error: {e}");
        }
    });

    let bot_task = tokio::spawn(async move {
        if let Err(e) = fegod_discord::start(http_client, bot_cfg, lavalink_handle).await {
            tracing::error!("Discord bot error: {}", e);
        }
    });

    tokio::select! {
        _ = http_task => tracing::error!("HTTP server exited unexpectedly"),
        _ = bot_task  => tracing::error!("Discord bot exited unexpectedly"),
    }
}

/// Build a CORS layer that allows credentials from the configured frontend origins.
/// `CORS_ALLOWED_ORIGINS` is a comma-separated list; defaults to `http://localhost:3000`.
/// Webhooks are unaffected (they don't use the browser).
fn build_cors_layer() -> CorsLayer {
    let raw = env::optional("CORS_ALLOWED_ORIGINS")
        .unwrap_or_else(|| "http://localhost:3000".to_string());
    let origins: Vec<HeaderValue> = raw
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .filter_map(|s| HeaderValue::from_str(s).ok())
        .collect();

    if origins.is_empty() {
        tracing::warn!("CORS_ALLOWED_ORIGINS produced no valid entries; cross-origin requests will be rejected");
    } else {
        tracing::info!("CORS allowed origins : {:?}", raw);
    }

    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            header::AUTHORIZATION,
            header::ACCEPT,
            header::COOKIE,
        ])
}

fn log_startup(http: &HttpConfig, bot: &BotConfig, auth: &AuthConfig, port: u16) {
    tracing::info!("HTTP server port     : {}", port);
    tracing::info!("Public URL           : {}", bot.public_url);

    match bot.channel_id {
        Some(id) => tracing::info!("Bot channel          : {}", id),
        None => tracing::info!("Bot channel          : unrestricted"),
    }

    match (&bot.github_app_id, &bot.github_repo) {
        (Some(app_id), Some(repo)) => {
            tracing::info!("GitHub App           : app {} → {}", app_id, repo)
        }
        _ => tracing::info!("GitHub App           : disabled"),
    }

    match &http.github_webhook_url {
        Some(_) => tracing::info!(
            "GitHub status channel: configured (secret: {})",
            if http.github_webhook_secret.is_some() {
                "yes"
            } else {
                "no"
            }
        ),
        None => tracing::info!("GitHub status channel: disabled"),
    }

    match &bot.lavalink_host {
        Some(host) => tracing::info!("Lavalink             : {}", host),
        None => tracing::info!("Lavalink             : disabled"),
    }

    match &bot.anthropic_api_key {
        Some(_) => tracing::info!("Anthropic AI titles  : enabled"),
        None => tracing::info!("Anthropic AI titles  : disabled (ANTHROPIC_API_KEY not set)"),
    }

    tracing::info!(
        "OAuth providers      : discord={}, github={}",
        if auth.discord.is_some() { "on" } else { "off" },
        if auth.github.is_some() { "on" } else { "off" },
    );
    tracing::info!(
        "Allowlist            : users={}, guilds={}, roles={}, bootstrap_discord={}, bootstrap_users={}",
        auth.allowed_discord_user_ids.len(),
        auth.allowed_discord_guild_ids.len(),
        auth.allowed_discord_role_ids.len(),
        auth.bootstrap_discord_ids.len(),
        auth.bootstrap_usernames.len(),
    );
    tracing::info!(
        "Local signup         : {}",
        if auth.allow_local_signup {
            "enabled"
        } else {
            "disabled (bootstrap admin can still register)"
        }
    );
}
