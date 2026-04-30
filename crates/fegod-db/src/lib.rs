//! Database layer for Fegod: SeaORM entities and migrations.
//!
//! Call [`connect`] to obtain a [`DatabaseConnection`] and [`run_migrations`] on
//! startup. Entities live under [`entities`].

pub mod entities;
pub mod migration;

pub use sea_orm::DatabaseConnection;

use anyhow::Context;
use sea_orm::{ConnectOptions, Database};
use sea_orm_migration::MigratorTrait;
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

    Database::connect(opts)
        .await
        .with_context(|| format!("connecting to database at {database_url}"))
}

/// Run all pending migrations against `db`.
pub async fn run_migrations(db: &DatabaseConnection) -> anyhow::Result<()> {
    migration::Migrator::up(db, None)
        .await
        .context("running migrations")
}
