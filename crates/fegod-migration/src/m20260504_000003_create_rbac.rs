use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Roles::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Roles::Id)
                            .big_integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Roles::Name).string().not_null().unique_key())
                    .col(ColumnDef::new(Roles::Description).string())
                    .col(
                        ColumnDef::new(Roles::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Roles::UpdatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Permissions::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Permissions::Id)
                            .big_integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(Permissions::Codename)
                            .string()
                            .not_null()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(Permissions::Description).string())
                    .col(
                        ColumnDef::new(Permissions::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(RolePermissions::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(RolePermissions::RoleId)
                            .big_integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(RolePermissions::PermissionId)
                            .big_integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(RolePermissions::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .primary_key(
                        Index::create()
                            .col(RolePermissions::RoleId)
                            .col(RolePermissions::PermissionId),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_role_permissions_role")
                            .from(RolePermissions::Table, RolePermissions::RoleId)
                            .to(Roles::Table, Roles::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_role_permissions_permission")
                            .from(RolePermissions::Table, RolePermissions::PermissionId)
                            .to(Permissions::Table, Permissions::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(UserRoles::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(UserRoles::UserId).big_integer().not_null())
                    .col(ColumnDef::new(UserRoles::RoleId).big_integer().not_null())
                    .col(
                        ColumnDef::new(UserRoles::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .primary_key(
                        Index::create()
                            .col(UserRoles::UserId)
                            .col(UserRoles::RoleId),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_user_roles_user")
                            .from(UserRoles::Table, UserRoles::UserId)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_user_roles_role")
                            .from(UserRoles::Table, UserRoles::RoleId)
                            .to(Roles::Table, Roles::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        seed_default_permissions_and_roles(manager).await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(UserRoles::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(RolePermissions::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Permissions::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Roles::Table).to_owned())
            .await?;
        Ok(())
    }
}

async fn seed_default_permissions_and_roles(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    use sea_orm::ConnectionTrait;
    let db = manager.get_connection();
    let backend = db.get_database_backend();

    let perms: &[(&str, &str)] = &[
        (
            "admin.access",
            "Access the admin panel and authenticated APIs",
        ),
        ("users.read", "List and view users"),
        ("users.write", "Create, edit, and delete users"),
        ("roles.read", "List and view roles"),
        ("roles.write", "Create, edit, and delete roles"),
        ("flags.read", "Read feature flags"),
        ("flags.write", "Toggle and edit feature flags"),
        ("settings.read", "Read system settings"),
        ("settings.write", "Edit system settings"),
        ("audit.read", "Read the admin audit log"),
    ];

    for (codename, description) in perms {
        let stmt = Query::insert()
            .into_table(Permissions::Table)
            .columns([Permissions::Codename, Permissions::Description])
            .values_panic([(*codename).into(), (*description).into()])
            .on_conflict(
                OnConflict::column(Permissions::Codename)
                    .do_nothing()
                    .to_owned(),
            )
            .to_owned();
        db.execute(backend.build(&stmt)).await?;
    }

    let roles: &[(&str, &str)] = &[
        ("admin", "Full access to the admin panel"),
        ("staff", "General authenticated access"),
    ];

    for (name, description) in roles {
        let stmt = Query::insert()
            .into_table(Roles::Table)
            .columns([Roles::Name, Roles::Description])
            .values_panic([(*name).into(), (*description).into()])
            .on_conflict(OnConflict::column(Roles::Name).do_nothing().to_owned())
            .to_owned();
        db.execute(backend.build(&stmt)).await?;
    }

    let admin_perms = [
        "admin.access",
        "users.read",
        "users.write",
        "roles.read",
        "roles.write",
        "flags.read",
        "flags.write",
        "settings.read",
        "settings.write",
        "audit.read",
    ];
    let staff_perms = ["admin.access"];

    grant_role_permissions(manager, "admin", &admin_perms).await?;
    grant_role_permissions(manager, "staff", &staff_perms).await?;

    Ok(())
}

async fn grant_role_permissions(
    manager: &SchemaManager<'_>,
    role_name: &str,
    permission_codenames: &[&str],
) -> Result<(), DbErr> {
    use sea_orm::{ConnectionTrait, FromQueryResult, Statement};
    let db = manager.get_connection();
    let backend = db.get_database_backend();

    #[derive(FromQueryResult)]
    struct IdRow {
        id: i64,
    }

    let role_row = IdRow::find_by_statement(Statement::from_sql_and_values(
        backend,
        "SELECT id FROM roles WHERE name = $1",
        [role_name.into()],
    ))
    .one(db)
    .await?;
    let Some(role) = role_row else { return Ok(()) };

    for codename in permission_codenames {
        let perm_row = IdRow::find_by_statement(Statement::from_sql_and_values(
            backend,
            "SELECT id FROM permissions WHERE codename = $1",
            [(*codename).into()],
        ))
        .one(db)
        .await?;
        let Some(perm) = perm_row else { continue };

        let stmt = Query::insert()
            .into_table(RolePermissions::Table)
            .columns([RolePermissions::RoleId, RolePermissions::PermissionId])
            .values_panic([role.id.into(), perm.id.into()])
            .on_conflict(
                OnConflict::columns([RolePermissions::RoleId, RolePermissions::PermissionId])
                    .do_nothing()
                    .to_owned(),
            )
            .to_owned();
        db.execute(backend.build(&stmt)).await?;
    }

    Ok(())
}

#[derive(DeriveIden)]
enum Roles {
    Table,
    Id,
    Name,
    Description,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Permissions {
    Table,
    Id,
    Codename,
    Description,
    CreatedAt,
}

#[derive(DeriveIden)]
enum RolePermissions {
    Table,
    RoleId,
    PermissionId,
    CreatedAt,
}

#[derive(DeriveIden)]
enum UserRoles {
    Table,
    UserId,
    RoleId,
    CreatedAt,
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
}
