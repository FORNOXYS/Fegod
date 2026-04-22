use axum::http::{header, StatusCode};
use axum::response::Response;

const LOGO_HV: &[u8] = include_bytes!("../../../assets/logos/FORNOXYS_logo_RB_HV_white.png");
const LOGO_ICON: &[u8] = include_bytes!("../../../assets/logos/FORNOXYS_logo_RB_white.png");

pub async fn logo_hv() -> Response<axum::body::Body> {
    png_response(LOGO_HV)
}

pub async fn logo_icon() -> Response<axum::body::Body> {
    png_response(LOGO_ICON)
}

pub async fn favicon() -> Response<axum::body::Body> {
    png_response(LOGO_ICON)
}

fn png_response(bytes: &'static [u8]) -> Response<axum::body::Body> {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/png")
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .body(axum::body::Body::from(bytes))
        .unwrap()
}
