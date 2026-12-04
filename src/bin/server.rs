use axum::Router;
use axum::http::{HeaderValue, Method};
use log_analyzer::api::router;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(3000);

    let allowed_origin: String =
        std::env::var("ALLOWED_ORIGIN").unwrap_or("http://localhost:5173".to_string());

    let origin: HeaderValue = allowed_origin
        .parse()
        .expect("ALLOWED_ORIGIN is a valid header value");

    let cors = CorsLayer::new()
        .allow_origin(origin)
        .allow_methods([Method::GET, Method::POST]);

    let static_dir: String = std::env::var("STATIC_DIR").unwrap_or("frontend/dist".to_string());

    let app = Router::new()
        .nest("/api", router())
        .fallback_service(ServeDir::new(static_dir))
        .layer(cors);

    let address = &format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(address).await.expect(address);
    println!("Listening on {address}");
    axum::serve(listener, app).await.expect("server runs");
}
