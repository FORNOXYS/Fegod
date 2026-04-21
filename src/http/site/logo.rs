use axum::http::{header, StatusCode};
use axum::{response::Response, routing::get, Router};

const LOGO_HV: &[u8] = include_bytes!("../../assets/logos/FORNOXYS_logo_RB_HV_white.png");

const LOGO_ICON: &[u8] = include_bytes!("../../assets/logos/FORNOXYS_logo_RB_white.png");

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    let assets = Router::new()
        .route("/logo.png", get(async || png_response(LOGO_HV)))
        .route("/logo-icon.png", get(async || png_response(LOGO_ICON)));

    Router::new()
        .route("/favicon.ico", get(async || png_response(LOGO_ICON)))
        .nest("/assets", assets)
}

fn png_response(bytes: &'static [u8]) -> Response<axum::body::Body> {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/png")
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .body(axum::body::Body::from(bytes))
        .unwrap()
}
