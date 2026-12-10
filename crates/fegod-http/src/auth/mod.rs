//! Authentication: OAuth (Discord, GitHub) + local password login + session-backed RBAC.

mod config;
mod error;
mod handler;
mod middleware;
mod oauth;
mod password;
mod router;
mod service;
mod session;

pub use config::{build_oauth_clients, AuthConfig};
pub use error::AuthError;
pub use middleware::{require_auth, CurrentUser};
pub use password::{hash_password, verify_password};
pub use router::{api_doc, routes};
pub use service::{
    create_local_user, find_user_by_username, has_permission, permission_codenames_by_ids,
    permission_codenames_for_roles, permission_codenames_for_user, promote_to_superuser,
};
pub use session::SESSION_USER_KEY;
