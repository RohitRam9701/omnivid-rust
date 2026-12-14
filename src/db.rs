use sqlx::{postgres::PgPoolOptions,PgPool};
use std::time::Duration;

/// Connects only when DATABASE_URL is supplied. Migrations are applied before
/// the pool is exposed to request handlers.
pub async fn connect_from_env()->Result<Option<PgPool>,sqlx::Error>{
 let Ok(url)=std::env::var("DATABASE_URL") else{return Ok(None)};
 let pool=PgPoolOptions::new().max_connections(10).acquire_timeout(Duration::from_secs(5)).connect(&url).await?;
 sqlx::migrate!("./migrations").run(&pool).await?;
 Ok(Some(pool))
}
