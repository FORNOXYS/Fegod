mod api_docs;
mod feature_request;
mod help;
mod ping;
mod test_resolved;
mod test_status;

pub use api_docs::api_docs;
pub use feature_request::feature_request;
pub use help::help;
pub use ping::ping;
pub use test_resolved::test_resolved;
pub use test_status::test_status;

use crate::bot::{Data, Error};

pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![
        help(),
        ping(),
        api_docs(),
        feature_request(),
        test_status(),
        test_resolved(),
    ]
}
