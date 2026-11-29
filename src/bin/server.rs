use axum::{
    Json, Router,
    extract::Query,
    routing::{get, post},
};
use log_analyzer::analysis::{Summary, analyze};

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
    let app = Router::new()
        .route("/health", get(health))
        .route("/analyze", post(analyze_logs));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("port 3000 is free");
    println!("Listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("server runs");
}
