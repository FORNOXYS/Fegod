use axum::response::Html;
use tokio::fs;

pub async fn home() -> Html<String> {
    Html(
        fs::read_to_string("frontend/out/index.html")
            .await
            .unwrap_or_else(|_| not_built("index.html")),
    )
}

pub async fn music() -> Html<String> {
    Html(
        fs::read_to_string("frontend/out/music.html")
            .await
            .unwrap_or_else(|_| not_built("music.html")),
    )
}

pub async fn tos() -> Html<String> {
    Html(
        fs::read_to_string("frontend/out/tos.html")
            .await
            .unwrap_or_else(|_| not_built("tos.html")),
    )
}

pub async fn privacy() -> Html<String> {
    Html(
        fs::read_to_string("frontend/out/privacy.html")
            .await
            .unwrap_or_else(|_| not_built("privacy.html")),
    )
}

fn not_built(file: &str) -> String {
    format!(
        "<p style='font-family:sans-serif;padding:2rem'>Frontend not built ({file}) — \
         run <code>cd frontend &amp;&amp; bun install &amp;&amp; bun run build</code>.</p>"
    )
}
