/// Loads `.env` from the current working directory if present. Idempotent.
pub fn load_dotenv() {
    let _ = dotenvy::dotenv();
}

/// Reads an env var or panics with a clear message naming the missing key.
pub fn require(key: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| panic!("{key} env var must be set"))
}

/// Reads an env var, returning `None` if unset.
pub fn optional(key: &str) -> Option<String> {
    std::env::var(key).ok()
}
