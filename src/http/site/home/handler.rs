use axum::response::Html;

pub async fn home() -> Html<String> {
    Html(
        include_str!("../../../assets/home.html")
            .replace("{{VERSION}}", env!("CARGO_PKG_VERSION")),
    )
}
