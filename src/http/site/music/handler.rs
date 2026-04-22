use axum::response::Html;

pub async fn music() -> Html<&'static str> {
    Html(include_str!("../../../assets/music.html"))
}
