//! Database-side helpers for users, OAuth accounts, and permissions.

use anyhow::Result;
use chrono::Utc;
use fegod_db::entities::{oauth_account, role, role_permission, user, user_role};
use fegod_db::DatabaseConnection;
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, JoinType, QueryFilter, QuerySelect, RelationTrait,
    Set,
};
use serde_json::Value as JsonValue;

#[derive(Debug, Clone)]
pub struct OauthProfile {
    pub provider: String,
    pub provider_user_id: String,
    pub username: Option<String>,
    pub email: Option<String>,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_at: Option<chrono::DateTime<Utc>>,
    pub raw_profile: Option<JsonValue>,
}

/// Look up a user via the OAuth account, or create one. The OAuth account row is upserted.
pub async fn find_or_create_user_from_oauth(
    db: &DatabaseConnection,
    profile: &OauthProfile,
) -> Result<user::Model> {
    let existing = oauth_account::Entity::find()
        .filter(oauth_account::Column::Provider.eq(profile.provider.clone()))
        .filter(oauth_account::Column::ProviderUserId.eq(profile.provider_user_id.clone()))
        .one(db)
        .await?;

    let now = Utc::now().fixed_offset();

    let user_model = if let Some(account) = &existing {
        let user = user::Entity::find_by_id(account.user_id)
            .one(db)
            .await?
            .ok_or_else(|| anyhow::anyhow!("oauth account points to a missing user"))?;
        user
    } else {
        let new_user = user::ActiveModel {
            username: Set(profile.username.clone()),
            email: Set(profile.email.clone()),
            password_hash: Set(None),
            display_name: Set(profile.display_name.clone()),
            avatar_url: Set(profile.avatar_url.clone()),
            is_active: Set(true),
            is_superuser: Set(false),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };
        new_user.insert(db).await?
    };

    let account_model = oauth_account::ActiveModel {
        id: existing.as_ref().map(|a| Set(a.id)).unwrap_or_default(),
        user_id: Set(user_model.id),
        provider: Set(profile.provider.clone()),
        provider_user_id: Set(profile.provider_user_id.clone()),
        provider_username: Set(profile.username.clone()),
        provider_email: Set(profile.email.clone()),
        access_token: Set(profile.access_token.clone()),
        refresh_token: Set(profile.refresh_token.clone()),
        expires_at: Set(profile.expires_at.map(|t| t.fixed_offset())),
        raw_profile: Set(profile.raw_profile.clone()),
        created_at: existing
            .as_ref()
            .map(|a| Set(a.created_at))
            .unwrap_or_else(|| Set(now)),
        updated_at: Set(now),
    };

    if existing.is_some() {
        account_model.update(db).await?;
    } else {
        account_model.insert(db).await?;
    }

    Ok(user_model)
}

pub async fn find_user_by_username(
    db: &DatabaseConnection,
    username: &str,
) -> Result<Option<user::Model>> {
    Ok(user::Entity::find()
        .filter(user::Column::Username.eq(username))
        .one(db)
        .await?)
}

pub async fn find_user_by_id(db: &DatabaseConnection, id: i64) -> Result<Option<user::Model>> {
    Ok(user::Entity::find_by_id(id).one(db).await?)
}

pub async fn create_local_user(
    db: &DatabaseConnection,
    username: &str,
    password_hash: &str,
) -> Result<user::Model> {
    let now = Utc::now().fixed_offset();
    let new_user = user::ActiveModel {
        username: Set(Some(username.to_owned())),
        email: Set(None),
        password_hash: Set(Some(password_hash.to_owned())),
        display_name: Set(Some(username.to_owned())),
        avatar_url: Set(None),
        is_active: Set(true),
        is_superuser: Set(false),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    };
    Ok(new_user.insert(db).await?)
}

/// Mark `user_id` as superuser and grant the `admin` role.
pub async fn promote_to_superuser(db: &DatabaseConnection, user_id: i64) -> Result<()> {
    let now = Utc::now().fixed_offset();

    let user = user::Entity::find_by_id(user_id)
        .one(db)
        .await?
        .ok_or_else(|| anyhow::anyhow!("user not found"))?;
    if !user.is_superuser {
        let mut active: user::ActiveModel = user.into();
        active.is_superuser = Set(true);
        active.updated_at = Set(now);
        active.update(db).await?;
    }

    let admin_role = role::Entity::find()
        .filter(role::Column::Name.eq("admin"))
        .one(db)
        .await?;
    if let Some(r) = admin_role {
        user_role::Entity::insert(user_role::ActiveModel {
            user_id: Set(user_id),
            role_id: Set(r.id),
            created_at: Set(now),
        })
        .on_conflict(
            OnConflict::columns([user_role::Column::UserId, user_role::Column::RoleId])
                .do_nothing()
                .to_owned(),
        )
        .do_nothing()
        .exec(db)
        .await?;
    }

    Ok(())
}

/// All permission codenames granted to `user_id` via their roles (no superuser
/// shortcut — a superuser has *every* permission, so callers must check
/// `is_superuser` separately). Used to enforce no-privilege-escalation when a
/// non-superuser admin grants roles.
pub async fn permission_codenames_for_user(
    db: &DatabaseConnection,
    user_id: i64,
) -> Result<Vec<String>> {
    use fegod_db::entities::permission;
    let perms = permission::Entity::find()
        .join(
            JoinType::InnerJoin,
            permission::Relation::RolePermission.def(),
        )
        .join(JoinType::InnerJoin, role_permission::Relation::Role.def())
        .join(JoinType::InnerJoin, role::Relation::UserRole.def())
        .filter(user_role::Column::UserId.eq(user_id))
        .all(db)
        .await?;
    Ok(perms.into_iter().map(|p| p.codename).collect())
}

/// All permission codenames conferred by any of `role_ids`.
pub async fn permission_codenames_for_roles(
    db: &DatabaseConnection,
    role_ids: &[i64],
) -> Result<Vec<String>> {
    if role_ids.is_empty() {
        return Ok(Vec::new());
    }
    use fegod_db::entities::permission;
    let perms = permission::Entity::find()
        .join(
            JoinType::InnerJoin,
            permission::Relation::RolePermission.def(),
        )
        .filter(role_permission::Column::RoleId.is_in(role_ids.iter().copied()))
        .all(db)
        .await?;
    Ok(perms.into_iter().map(|p| p.codename).collect())
}

/// Codenames for the given permission ids (order/duplicates not preserved).
pub async fn permission_codenames_by_ids(
    db: &DatabaseConnection,
    ids: &[i64],
) -> Result<Vec<String>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    use fegod_db::entities::permission;
    let perms = permission::Entity::find()
        .filter(permission::Column::Id.is_in(ids.iter().copied()))
        .all(db)
        .await?;
    Ok(perms.into_iter().map(|p| p.codename).collect())
}

/// True if `user_id` has the given permission (superuser shortcut applies).
pub async fn has_permission(db: &DatabaseConnection, user_id: i64, codename: &str) -> Result<bool> {
    let user = user::Entity::find_by_id(user_id)
        .one(db)
        .await?
        .ok_or_else(|| anyhow::anyhow!("user not found"))?;
    if !user.is_active {
        return Ok(false);
    }
    if user.is_superuser {
        return Ok(true);
    }

    use fegod_db::entities::permission;

    let count = permission::Entity::find()
        .filter(permission::Column::Codename.eq(codename))
        .join(
            JoinType::InnerJoin,
            permission::Relation::RolePermission.def(),
        )
        .join(JoinType::InnerJoin, role_permission::Relation::Role.def())
        .join(JoinType::InnerJoin, role::Relation::UserRole.def())
        .filter(user_role::Column::UserId.eq(user_id))
        .one(db)
        .await?;

    Ok(count.is_some())
}
