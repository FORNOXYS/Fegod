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
pub use router::{api_doc, routes};
pub use service::has_permission;
pub use session::SESSION_USER_KEY;
