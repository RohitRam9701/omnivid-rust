use axum::{extract::{Path, Query, State}, http::{header, HeaderValue, Method}, response::Html, routing::{get, post}, Json, Router};
use serde::Deserialize;
use std::{collections::HashMap, net::SocketAddr, sync::Arc, time::Duration};
use tower_http::{compression::CompressionLayer, cors::CorsLayer, trace::TraceLayer};
use omnivid_rust::{aggregator, catalog};

#[derive(Clone)]
struct AppState { http: reqwest::Client }

#[derive(Deserialize, Default)]
struct FeedQuery { filter: Option<String>, country: Option<String>, platform: Option<String> }
#[derive(Deserialize, Default)]
struct SearchQuery { q: Option<String>, country: Option<String>, platform: Option<String> }
#[derive(Deserialize, Default)]
struct ProviderConfig { keys: HashMap<String,String>, disabled_providers: Vec<String> }
#[derive(Deserialize, Default)]
struct FeedBody { filter: Option<String>, country: Option<String>, platform: Option<String>, keys: HashMap<String,String>, disabled_providers: Vec<String> }
#[derive(Deserialize, Default)]
struct SearchBody { q: Option<String>, country: Option<String>, platform: Option<String>, keys: HashMap<String,String>, disabled_providers: Vec<String> }

async fn index() -> Html<&'static str> { Html(include_str!("../public/index.html")) }
async fn health() -> Json<serde_json::Value> { Json(serde_json::json!({"status":"ok","service":"omnivid-rust","version":env!("CARGO_PKG_VERSION")})) }
async fn countries() -> Json<Vec<catalog::countries::Country>> { Json(catalog::countries::all()) }
async fn platforms(Path(code): Path<String>) -> Json<Vec<catalog::country_platforms::PlatformEntry>> { Json(catalog::country_platforms::for_country(&code)) }
async fn provider_status() -> Json<Vec<aggregator::ProviderStatus>> { Json(aggregator::provider_status()) }

async fn get_feed(State(state): State<Arc<AppState>>, Query(q): Query<FeedQuery>) -> Json<aggregator::FeedResponse> {
    let filter=q.filter.as_deref().unwrap_or("trending");
    let country=q.country.as_deref().unwrap_or("WORLD");
    Json(aggregator::run_feed(&state.http,filter,country,q.platform.as_deref(),&ProviderConfig::default()).await)
}
async fn post_feed(State(state): State<Arc<AppState>>, Json(body): Json<FeedBody>) -> Json<aggregator::FeedResponse> {
    let config=ProviderConfig{keys:body.keys,disabled_providers:body.disabled_providers};
    Json(aggregator::run_feed(&state.http,body.filter.as_deref().unwrap_or("trending"),body.country.as_deref().unwrap_or("WORLD"),body.platform.as_deref(),&config).await)
}
async fn get_search(State(state): State<Arc<AppState>>, Query(q): Query<SearchQuery>) -> Json<aggregator::FeedResponse> {
    Json(aggregator::run_search(&state.http,q.q.as_deref().unwrap_or(""),q.country.as_deref().unwrap_or("WORLD"),q.platform.as_deref(),&ProviderConfig::default()).await)
}
async fn post_search(State(state): State<Arc<AppState>>, Json(body): Json<SearchBody>) -> Json<aggregator::FeedResponse> {
    let config=ProviderConfig{keys:body.keys,disabled_providers:body.disabled_providers};
    Json(aggregator::run_search(&state.http,body.q.as_deref().unwrap_or(""),body.country.as_deref().unwrap_or("WORLD"),body.platform.as_deref(),&config).await)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into())).init();
    let http=reqwest::Client::builder().timeout(Duration::from_secs(8)).user_agent("OmniVid-Rust/0.2 (+https://github.com/RohitRam9701/omnivid-rust)").pool_max_idle_per_host(8).build().expect("HTTP client");
    let state=Arc::new(AppState{http});
    let cors=CorsLayer::new().allow_origin(HeaderValue::from_static("http://localhost:3000")).allow_methods([Method::GET,Method::POST]).allow_headers([header::CONTENT_TYPE]);
    let app=Router::new()
        .route("/",get(index))
        .route("/api/health",get(health))
        .route("/api/countries",get(countries))
        .route("/api/platforms/{code}",get(platforms))
        .route("/api/providers",get(provider_status))
        .route("/api/feed",get(get_feed).post(post_feed))
        .route("/api/search",get(get_search).post(post_search))
        .layer(cors).layer(CompressionLayer::new()).layer(TraceLayer::new_for_http())
        .with_state(state);
    let address:SocketAddr="0.0.0.0:3000".parse().expect("valid bind address");
    let listener=tokio::net::TcpListener::bind(address).await.expect("bind server");
    tracing::info!(%address,"OmniVid Rust listening");
    axum::serve(listener,app).await.expect("server error");
}
