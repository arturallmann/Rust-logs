use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Query},
    http::{HeaderValue, Method},
    routing::{get, post},
};
use log_analyzer::analysis::{Summary, analyze};
use tower_http::cors::CorsLayer;

use serde::Deserialize;

#[derive(Deserialize)]
struct Options {
    top: Option<usize>,
}

async fn health() -> &'static str {
    "ok"
}

async fn analyze_logs(Query(options): Query<Options>, body: String) -> Json<Summary> {
    let top = options.top.unwrap_or(3);
    let summary = analyze(&body, top);
    Json(summary)
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(3000);

    let allowed_origin: String = std::env::var("ALLOWED_ORIGIN")
        .ok()
        .unwrap_or("http://localhost:5173".to_string());

    let origin: HeaderValue = allowed_origin
        .parse()
        .expect("ALLOWED_ORIGIN is a valid header value");

    let cors = CorsLayer::new()
        .allow_origin(origin)
        .allow_methods([Method::GET, Method::POST]);

    let app = Router::new()
        .route("/health", get(health))
        .route("/analyze", post(analyze_logs))
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024))
        .layer(cors);

    let address = &format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(address).await.expect(address);
    println!("Listening on {address}");
    axum::serve(listener, app).await.expect("server runs");
}
