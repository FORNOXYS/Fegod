use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Initializes a `tracing_subscriber` registry with `EnvFilter` from `RUST_LOG`,
/// falling back to `default_filter` if unset. Strips ANSI codes for log file friendliness.
pub fn init(default_filter: &str) {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| default_filter.into()),
        )
        .with(tracing_subscriber::fmt::layer().with_ansi(false))
        .init();
}
