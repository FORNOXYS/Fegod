use axum::response::Html;

pub async fn tos() -> Html<&'static str> {
    Html(include_str!("../../../assets/tos.html"))
}

pub async fn privacy() -> Html<&'static str> {
    Html(include_str!("../../../assets/privacy.html"))
}
