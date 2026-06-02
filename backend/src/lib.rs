pub mod auth;
pub mod error;
pub mod health;
pub mod shared_kernel;
#[cfg(test)]
pub mod test_helpers;

use axum::Router;
use bb8::Pool;
use bb8_redis::RedisConnectionManager;
use sqlx::PgPool;

#[derive(Clone)]
pub struct OAuthConfig {
    pub google_client_id: String,
    pub google_client_secret: String,
    pub facebook_client_id: String,
    pub facebook_client_secret: String,
    pub redirect_base_url: String,
    pub frontend_url: String,
}

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub redis_pool: Pool<RedisConnectionManager>,
    pub jwt_secret: String,
    pub oauth_config: OAuthConfig,
}

/// Build the application router without CORS/tracing layers.
/// Used by both `main.rs` and integration tests.
pub fn app_router(state: AppState) -> Router {
    let api = Router::new()
        .merge(auth::router(state.clone()))
        .merge(health::router());

    Router::new().nest("/api/v1", api).with_state(state)
}
