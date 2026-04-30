//! In-memory cache of `feature_flags` and `settings` rows, kept in sync with the DB
//! by the `/api/admin/*` mutation handlers. Reads are lock-free-ish (a brief
//! [`std::sync::RwLock`] read), so callers can hit `flag_enabled` / `setting` on
//! hot paths without touching Postgres.

use anyhow::Result;
use fegod_db::entities::{feature_flag, setting};
use fegod_db::DatabaseConnection;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::de::DeserializeOwned;
use serde_json::Value as JsonValue;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Clone, Debug)]
pub struct FlagState {
    pub enabled: bool,
    pub payload: Option<JsonValue>,
}

pub struct RuntimeConfig {
    flags: RwLock<HashMap<String, FlagState>>,
    settings: RwLock<HashMap<String, JsonValue>>,
}

impl RuntimeConfig {
    /// Build a config and prime the cache with whatever is already in the DB.
    pub async fn load(db: &DatabaseConnection) -> Result<Arc<Self>> {
        let cfg = Arc::new(Self {
            flags: RwLock::new(HashMap::new()),
            settings: RwLock::new(HashMap::new()),
        });
        cfg.refresh_all(db).await?;
        Ok(cfg)
    }

    /// Refresh every flag and setting from the DB. Used at boot.
    pub async fn refresh_all(&self, db: &DatabaseConnection) -> Result<()> {
        let flags = feature_flag::Entity::find().all(db).await?;
        let settings = setting::Entity::find().all(db).await?;

        let fmap: HashMap<String, FlagState> = flags
            .into_iter()
            .map(|f| {
                (
                    f.key,
                    FlagState {
                        enabled: f.enabled,
                        payload: f.payload,
                    },
                )
            })
            .collect();
        let smap: HashMap<String, JsonValue> =
            settings.into_iter().map(|s| (s.key, s.value)).collect();

        *self.flags.write().expect("flags lock poisoned") = fmap;
        *self.settings.write().expect("settings lock poisoned") = smap;
        Ok(())
    }

    /// Re-read a single flag from the DB. Removes it from the cache if the row is gone.
    pub async fn refresh_flag(&self, db: &DatabaseConnection, key: &str) -> Result<()> {
        let row = feature_flag::Entity::find()
            .filter(feature_flag::Column::Key.eq(key))
            .one(db)
            .await?;
        let mut guard = self.flags.write().expect("flags lock poisoned");
        match row {
            Some(f) => {
                guard.insert(
                    f.key,
                    FlagState {
                        enabled: f.enabled,
                        payload: f.payload,
                    },
                );
            }
            None => {
                guard.remove(key);
            }
        }
        Ok(())
    }

    /// Re-read a single setting from the DB. Removes it from the cache if the row is gone.
    pub async fn refresh_setting(&self, db: &DatabaseConnection, key: &str) -> Result<()> {
        let row = setting::Entity::find()
            .filter(setting::Column::Key.eq(key))
            .one(db)
            .await?;
        let mut guard = self.settings.write().expect("settings lock poisoned");
        match row {
            Some(s) => {
                guard.insert(s.key, s.value);
            }
            None => {
                guard.remove(key);
            }
        }
        Ok(())
    }

    /// True if the flag exists and is enabled. Unknown keys default to `false`.
    pub fn flag_enabled(&self, key: &str) -> bool {
        self.flags
            .read()
            .expect("flags lock poisoned")
            .get(key)
            .map(|f| f.enabled)
            .unwrap_or(false)
    }

    /// Snapshot of the flag state, or `None` if the flag isn't defined.
    pub fn flag(&self, key: &str) -> Option<FlagState> {
        self.flags
            .read()
            .expect("flags lock poisoned")
            .get(key)
            .cloned()
    }

    /// Read a setting and decode it into `T`. Returns `None` if the key is unset
    /// or the JSON doesn't decode into `T`.
    pub fn setting<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let guard = self.settings.read().expect("settings lock poisoned");
        let value = guard.get(key)?.clone();
        drop(guard);
        serde_json::from_value(value).ok()
    }

    /// Read a setting or fall back to `default` if missing or undecodable.
    pub fn setting_or<T: DeserializeOwned>(&self, key: &str, default: T) -> T {
        self.setting(key).unwrap_or(default)
    }

    /// Raw JSON value of a setting, useful when the caller wants to inspect it
    /// without deserialising into a concrete type.
    pub fn setting_raw(&self, key: &str) -> Option<JsonValue> {
        self.settings
            .read()
            .expect("settings lock poisoned")
            .get(key)
            .cloned()
    }
}
