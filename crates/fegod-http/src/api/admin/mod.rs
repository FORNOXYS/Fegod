//! Admin CRUD endpoints, mounted under `/api/admin/*`. All gated by the parent
//! `auth::require_auth` middleware (`admin.access`); each handler additionally
//! checks the resource-specific permission (`users.read`, `flags.write`, ...).

mod audit;
mod flags;
mod permissions;
mod roles;
mod settings;
mod users;
mod util;

use crate::AppState;
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new()
        .nest("/users", users::routes())
        .nest("/roles", roles::routes())
        .nest("/permissions", permissions::routes())
        .nest("/flags", flags::routes())
        .nest("/settings", settings::routes())
        .nest("/audit", audit::routes())
}
