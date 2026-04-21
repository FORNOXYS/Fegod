mod api_docs;
mod bug_report;
mod feature_request;
mod help;
mod ping;
mod play;
mod test_resolved;
mod test_status;

pub use api_docs::api_docs;
pub use bug_report::bug_report;
pub use feature_request::feature_request;
pub use help::help;
pub use ping::ping;
pub use play::{play, stop};
pub use test_resolved::test_resolved;
pub use test_status::test_status;

use crate::bot::{Data, Error};

pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![
        help(),
        ping(),
        api_docs(),
        feature_request(),
        bug_report(),
        test_status(),
        test_resolved(),
        play(),
        stop(),
    ]
}
