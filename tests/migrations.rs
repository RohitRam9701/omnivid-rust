use sqlx::postgres::PgPoolOptions;
use std::env;

#[tokio::test]
async fn all_schema_migrations_apply_and_required_tables_exist() {
    let Ok(database_url) = env::var("DATABASE_URL") else {
        eprintln!("DATABASE_URL is not set; skipping PostgreSQL migration smoke test");
        return;
    };
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await
        .expect("connect to test PostgreSQL");

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("all SQLx migrations should apply");

    let required_tables = [
        "accounts",
        "sessions",
        "profiles",
        "profile_provider_settings",
        "profile_categories",
        "custom_sections",
        "channels",
        "library_entries",
        "native_videos",
        "native_video_comments",
        "native_video_likes",
        "storage_configs",
        "adult_mode_settings",
        "profile_unlocks",
        "profile_pin_attempts",
        "adult_mode_unlocks",
        "profile_active_channels",
        "profile_custom_platforms",
    ];

    for table in required_tables {
        let exists: bool = sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL")
            .bind(table)
            .fetch_one(&pool)
            .await
            .expect("query PostgreSQL catalog");
        assert!(exists, "required table {table} must exist after migrations");
    }

    let clip_supported: bool = sqlx::query_scalar(
        "SELECT pg_get_constraintdef(oid) LIKE '%clip%' FROM pg_constraint WHERE conname = 'library_entries_entry_type_check'"
    )
    .fetch_one(&pool)
    .await
    .expect("query library entry type constraint");
    assert!(clip_supported, "library entry type constraint must allow clip entries");

    pool.close().await;
}
