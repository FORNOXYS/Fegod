use sea_orm_migration::prelude::*;

mod m20260101_000001_create_users;
mod m20260101_000002_create_oauth_accounts;
mod m20260101_000003_create_rbac;
mod m20260101_000004_create_flags_and_settings;
mod m20260101_000005_create_audit_log;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260101_000001_create_users::Migration),
            Box::new(m20260101_000002_create_oauth_accounts::Migration),
            Box::new(m20260101_000003_create_rbac::Migration),
            Box::new(m20260101_000004_create_flags_and_settings::Migration),
            Box::new(m20260101_000005_create_audit_log::Migration),
        ]
    }
}
