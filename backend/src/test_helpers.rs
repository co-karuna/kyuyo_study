use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

pub async fn test_pool() -> PgPool {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://app:password@localhost:5434/app_test".to_string());

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to test database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    pool
}

pub async fn clean_db(pool: &PgPool) {
    sqlx::query("TRUNCATE oauth_accounts, refresh_tokens, accounts CASCADE")
        .execute(pool)
        .await
        .expect("Failed to truncate tables");
}
