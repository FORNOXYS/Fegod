//! Database layer for Fegod: SeaORM entities and connection helpers.
//!
//! Call [`connect`] to obtain a [`DatabaseConnection`]. Migrations live in the
//! sibling `fegod-migration` crate (call `fegod_migration::run_migrations`).

pub mod entities;

pub use sea_orm::DatabaseConnection;

use anyhow::Context;
use sea_orm::{ConnectOptions, Database};
use std::time::Duration;

/// Open a connection pool to the Postgres database at `database_url`.
pub async fn connect(database_url: &str) -> anyhow::Result<DatabaseConnection> {
    let mut opts = ConnectOptions::new(database_url.to_owned());
    opts.max_connections(20)
        .min_connections(1)
        .connect_timeout(Duration::from_secs(10))
        .acquire_timeout(Duration::from_secs(10))
        .idle_timeout(Duration::from_secs(60 * 10))
        .sqlx_logging(false);

    // Do NOT interpolate `database_url` into the error — it carries the
    // user:password and would leak into logs on any connection failure.
    Database::connect(opts)
        .await
        .context("connecting to the Postgres database (check DATABASE_URL)")
}
