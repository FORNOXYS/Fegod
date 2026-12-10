pub use sea_orm_migration::prelude::*;

mod m20260504_000001_create_users;
mod m20260504_000002_create_oauth_accounts;
mod m20260504_000003_create_rbac;
mod m20260504_000004_create_flags_and_settings;
mod m20260504_000005_create_audit_log;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260504_000001_create_users::Migration),
            Box::new(m20260504_000002_create_oauth_accounts::Migration),
            Box::new(m20260504_000003_create_rbac::Migration),
            Box::new(m20260504_000004_create_flags_and_settings::Migration),
            Box::new(m20260504_000005_create_audit_log::Migration),
        ]
    }
}

use anyhow::Context;
use fegod_db::DatabaseConnection;

/// Apply all pending migrations against `db`.
pub async fn run_migrations(db: &DatabaseConnection) -> anyhow::Result<()> {
    Migrator::up(db, None).await.context("running migrations")
}
