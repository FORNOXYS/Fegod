mod api_docs;
mod help;
pub(crate) mod music;
mod ping;
mod report;
mod version;

use crate::bot::{Data, Error};

pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![
        help::help(),
        ping::ping(),
        api_docs::api_docs(),
        report::report(),
        music::music(),
        version::version(),
    ]
}
