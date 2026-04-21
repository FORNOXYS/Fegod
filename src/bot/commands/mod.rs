mod api_docs;
mod help;
mod ping;
mod play;
mod report;
mod test_resolved;
mod test_status;

pub use api_docs::api_docs;
pub use help::help;
pub use ping::ping;
pub use play::{play, stop};
pub use report::report;
pub use test_resolved::test_resolved;
pub use test_status::test_status;

use crate::bot::{Data, Error};

pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![
        help(),
        ping(),
        api_docs(),
        report(),
        test_status(),
        test_resolved(),
        play(),
        stop(),
    ]
}
