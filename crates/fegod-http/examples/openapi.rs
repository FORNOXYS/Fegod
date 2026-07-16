//! Prints the merged OpenAPI document (everything `build_router` hosts) as
//! pretty JSON. This is the single source the frontend's TypeScript types are
//! generated from — regenerate the committed spec with:
//!
//! ```sh
//! cargo run -p fegod-http --example openapi > frontend/openapi.json
//! ```
//!
//! CI regenerates it and fails on any diff, so the spec can't drift from the
//! Rust serde/utoipa definitions.

fn main() {
    let doc = fegod_http::api_doc();
    let json = serde_json::to_string_pretty(&doc).expect("serialize OpenAPI document");
    println!("{json}");
}
