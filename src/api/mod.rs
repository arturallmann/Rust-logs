mod analyze;
mod health;
use analyze::analyze_logs;
use health::health;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post},
};

pub fn router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/analyze", post(analyze_logs))
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024))
}
