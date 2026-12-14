use axum::{extract::{Path, Query, State}, http::header, response::Html, routing::get, Json, Router};
use serde::Deserialize;
use std::{collections::HashMap, net::SocketAddr, sync::Arc, time::Duration};
use tower_http::{compression::CompressionLayer, trace::TraceLayer};
use omnivid_rust::{aggregator, catalog};

#[derive(Clone)] struct AppState { http: reqwest::Client, db: Option<sqlx::PgPool> }
#[derive(Deserialize,Default)] struct FeedQuery { filter:Option<String>,country:Option<String>,platform:Option<String> }
#[derive(Deserialize,Default)] struct SearchQuery { q:Option<String>,country:Option<String>,platform:Option<String> }
#[derive(Deserialize,Default)] struct FeedBody { filter:Option<String>,country:Option<String>,platform:Option<String>,keys:HashMap<String,String>,#[serde(rename="disabledProviders")]disabled_providers:Vec<String> }
#[derive(Deserialize,Default)] struct SearchBody { q:Option<String>,country:Option<String>,platform:Option<String>,keys:HashMap<String,String>,#[serde(rename="disabledProviders")]disabled_providers:Vec<String> }
async fn index()->Html<&'static str>{Html(include_str!("../public/index.html"))}
async fn css()->impl axum::response::IntoResponse{([(header::CONTENT_TYPE,"text/css; charset=utf-8")],include_str!("../public/app.css"))}
async fn js()->impl axum::response::IntoResponse{([(header::CONTENT_TYPE,"text/javascript; charset=utf-8")],include_str!("../public/app.js"))}
async fn health(State(s):State<Arc<AppState>>)->Json<serde_json::Value>{Json(serde_json::json!({"status":"ok","service":"omnivid-rust","version":env!("CARGO_PKG_VERSION"),"database":if s.db.is_some(){"connected"}else{"not-configured"}}))}
async fn countries()->Json<Vec<catalog::countries::Country>>{Json(catalog::countries::all())}
async fn platforms(Path(code):Path<String>)->Json<Vec<catalog::country_platforms::PlatformEntry>>{Json(catalog::country_platforms::for_country(&code))}
async fn provider_status()->Json<Vec<aggregator::ProviderStatus>>{Json(aggregator::provider_status())}
async fn categories()->Json<Vec<omnivid_rust::domain::category::CategorySubject>>{Json(omnivid_rust::domain::category::built_in())}
async fn get_feed(State(s):State<Arc<AppState>>,Query(q):Query<FeedQuery>)->Json<aggregator::FeedResponse>{Json(aggregator::run_feed(&s.http,q.filter.as_deref().unwrap_or("trending"),q.country.as_deref().unwrap_or("WORLD"),q.platform.as_deref(),&aggregator::ProviderConfig::default()).await)}
async fn post_feed(State(s):State<Arc<AppState>>,Json(b):Json<FeedBody>)->Json<aggregator::FeedResponse>{let c=aggregator::ProviderConfig{keys:b.keys,disabled_providers:b.disabled_providers};Json(aggregator::run_feed(&s.http,b.filter.as_deref().unwrap_or("trending"),b.country.as_deref().unwrap_or("WORLD"),b.platform.as_deref(),&c).await)}
async fn get_search(State(s):State<Arc<AppState>>,Query(q):Query<SearchQuery>)->Json<aggregator::FeedResponse>{Json(aggregator::run_search(&s.http,q.q.as_deref().unwrap_or(""),q.country.as_deref().unwrap_or("WORLD"),q.platform.as_deref(),&aggregator::ProviderConfig::default()).await)}
async fn post_search(State(s):State<Arc<AppState>>,Json(b):Json<SearchBody>)->Json<aggregator::FeedResponse>{let c=aggregator::ProviderConfig{keys:b.keys,disabled_providers:b.disabled_providers};Json(aggregator::run_search(&s.http,b.q.as_deref().unwrap_or(""),b.country.as_deref().unwrap_or("WORLD"),b.platform.as_deref(),&c).await)}
#[tokio::main] async fn main(){tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_|"info".into())).init();let http=reqwest::Client::builder().timeout(Duration::from_secs(8)).user_agent("OmniVid-Rust/0.2").pool_max_idle_per_host(8).build().expect("HTTP client");let db=omnivid_rust::db::connect_from_env().await.expect("database connection/migrations failed");
 let state=Arc::new(AppState{http,db});let app=Router::new().route("/",get(index)).route("/assets/app.css",get(css)).route("/assets/app.js",get(js)).route("/api/health",get(health)).route("/api/countries",get(countries)).route("/api/platforms/{code}",get(platforms)).route("/api/providers",get(provider_status)).route("/api/categories",get(categories)).route("/api/feed",get(get_feed).post(post_feed)).route("/api/search",get(get_search).post(post_search)).layer(CompressionLayer::new()).layer(TraceLayer::new_for_http()).with_state(state);let addr:SocketAddr="0.0.0.0:3000".parse().unwrap();let listener=tokio::net::TcpListener::bind(addr).await.unwrap();tracing::info!(%addr,"OmniVid Rust listening");axum::serve(listener,app).await.unwrap();}
