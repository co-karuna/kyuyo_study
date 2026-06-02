use axum::Router;
use backend::{AppState, OAuthConfig};
use bb8_redis::RedisConnectionManager;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

/// Connect to the `app_test` database and run migrations.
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

/// Build an `AppState` for tests.
pub async fn test_state(pool: PgPool) -> AppState {
    let redis_url =
        std::env::var("TEST_REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string());
    let redis_manager = RedisConnectionManager::new(redis_url).expect("Invalid REDIS_URL");
    let redis_pool = bb8::Pool::builder()
        .build(redis_manager)
        .await
        .expect("Failed to create Redis pool");

    AppState {
        pool,
        redis_pool,
        jwt_secret: "test-secret".to_string(),
        oauth_config: OAuthConfig {
            google_client_id: "test-google-id".to_string(),
            google_client_secret: "test-google-secret".to_string(),
            facebook_client_id: "test-facebook-id".to_string(),
            facebook_client_secret: "test-facebook-secret".to_string(),
            redirect_base_url: "http://localhost:3000".to_string(),
            frontend_url: "http://localhost:8080".to_string(),
        },
    }
}

/// Build the application `Router` (no CORS / tracing layers).
pub fn test_app(state: AppState) -> Router {
    backend::app_router(state)
}

/// Truncate all application tables to ensure test isolation.
pub async fn clean_db(pool: &PgPool) {
    sqlx::query("TRUNCATE oauth_accounts, refresh_tokens, accounts CASCADE")
        .execute(pool)
        .await
        .expect("Failed to truncate tables");
}
