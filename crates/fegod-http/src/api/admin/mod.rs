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
use utoipa::OpenApi;

pub fn routes() -> Router<AppState> {
    Router::new()
        .nest("/users", users::routes())
        .nest("/roles", roles::routes())
        .nest("/permissions", permissions::routes())
        .nest("/flags", flags::routes())
        .nest("/settings", settings::routes())
        .nest("/audit", audit::routes())
}

pub fn api_doc() -> utoipa::openapi::OpenApi {
    let mut doc = users::ApiDoc::openapi();
    doc.merge(roles::ApiDoc::openapi());
    doc.merge(permissions::ApiDoc::openapi());
    doc.merge(flags::ApiDoc::openapi());
    doc.merge(settings::ApiDoc::openapi());
    doc.merge(audit::ApiDoc::openapi());
    doc
}
