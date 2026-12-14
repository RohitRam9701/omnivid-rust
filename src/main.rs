use axum::{extract::Path, http::header, response::Html, routing::get, Json, Router};
use serde::Serialize;
use std::net::SocketAddr;
use tower_http::{compression::CompressionLayer, trace::TraceLayer};

mod catalog;
mod domain;
mod search;

#[derive(Serialize)]
struct Health { status: String, service: String }
async fn health() -> Json<Health> { Json(Health { status: "ok".into(), service: "omnivid-rust".into() }) }
async fn countries() -> Json<Vec<catalog::countries::Country>> { Json(catalog::countries::all()) }
async fn country_platforms(Path(code): Path<String>) -> Json<Vec<String>> { Json(catalog::country_platforms::for_country(&code)) }
async fn index() -> Html<String> { Html(include_str!("../public/index.html").to_owned()) }
async fn stylesheet() -> impl axum::response::IntoResponse { ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], include_str!("../public/app.css")) }
async fn javascript() -> impl axum::response::IntoResponse { ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], include_str!("../public/app.js")) }

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into())).init();
    let app = Router::new()
        .route("/", get(index))
        .route("/api/health", get(health))
        .route("/api/countries", get(countries))
        .route("/api/platforms/{code}", get(country_platforms))
        .route("/assets/app.css", get(stylesheet))
        .route("/assets/app.js", get(javascript))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http());
    let address: SocketAddr = "127.0.0.1:3000".parse().expect("valid bind address");
    let listener = tokio::net::TcpListener::bind(address).await.expect("bind server");
    tracing::info!(%address, "OmniVid Rust listening");
    axum::serve(listener, app).await.expect("server error");
}
