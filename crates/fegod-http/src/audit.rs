//! Append-only audit trail. Admin handlers call [`record`] after every
//! mutation; the row is best-effort — failures are logged but do not abort the
//! triggering request.

use chrono::Utc;
use fegod_db::entities::audit_log;
use fegod_db::DatabaseConnection;
use sea_orm::{ActiveModelTrait, Set};
use serde_json::Value as JsonValue;

/// Record an audit row. `target_id` is `None` for actions that don't operate
/// on a specific row (e.g. bulk deletes). `metadata` is a free-form JSON
/// object, conventionally containing the changed fields.
///
/// This function never returns an error to the caller — if the insert fails
/// (DB hiccup, etc) we log and move on so audit failures don't break user-
/// facing actions. If you need stricter guarantees, write to the table
/// directly with `audit_log::Entity::insert`.
pub async fn record(
    db: &DatabaseConnection,
    user_id: Option<i64>,
    action: &str,
    target_type: &str,
    target_id: Option<i64>,
    metadata: Option<JsonValue>,
) {
    let row = audit_log::ActiveModel {
        user_id: Set(user_id),
        action: Set(action.to_owned()),
        target_type: Set(target_type.to_owned()),
        target_id: Set(target_id),
        metadata: Set(metadata),
        created_at: Set(Utc::now().fixed_offset()),
        ..Default::default()
    };
    if let Err(e) = row.insert(db).await {
        tracing::error!(
            error = %e,
            action,
            target_type,
            target_id,
            "audit log insert failed"
        );
    }
}
