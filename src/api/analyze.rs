use crate::analysis::{Summary, analyze};
use axum::{Json, extract::Query};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Options {
    top: Option<usize>,
}

pub async fn analyze_logs(Query(options): Query<Options>, body: String) -> Json<Summary> {
    let top = options.top.unwrap_or(3);
    let summary = analyze(&body, top);
    Json(summary)
}
