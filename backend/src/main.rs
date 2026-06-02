use axum::{http::Method, response::Html, routing::get, Json, Router};
use bb8_redis::RedisConnectionManager;
use sqlx::postgres::PgPoolOptions;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;
use utoipa::OpenApi;

use backend::auth::infra::handler::{
    AuthResponse, ErrorBody as AuthErrorBody, LoginRequest, SignupRequest, UserResponse,
};
use backend::health::handler::{ErrorResponse, HealthResponse, ReadyResponse};
use backend::{app_router, AppState, OAuthConfig};

#[derive(OpenApi)]
#[openapi(
    info(title = "Backend API", description = "Backend API"),
    tags(
        (name = "auth", description = "Authentication endpoints"),
        (name = "health", description = "Health and readiness checks"),
    ),
    paths(
        backend::auth::infra::handler::signup,
        backend::auth::infra::handler::login,
        backend::auth::infra::handler::refresh,
        backend::auth::infra::handler::logout,
        backend::auth::infra::handler::me,
        backend::auth::infra::oauth_handler::oauth_start,
        backend::auth::infra::oauth_handler::oauth_callback,
        backend::health::handler::health,
        backend::health::handler::ready,
    ),
    components(schemas(
        SignupRequest, LoginRequest, AuthResponse, UserResponse, AuthErrorBody,
        HealthResponse, ReadyResponse, ErrorResponse,
    ))
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let redis_url = std::env::var("REDIS_URL").expect("REDIS_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    tracing::info!("Migrations applied successfully");

    // Redis pool
    let redis_manager = RedisConnectionManager::new(redis_url).expect("Invalid REDIS_URL");
    let redis_pool = bb8::Pool::builder()
        .build(redis_manager)
        .await
        .expect("Failed to create Redis pool");

    tracing::info!("Redis pool initialized");

    let oauth_config = OAuthConfig {
        google_client_id: std::env::var("GOOGLE_CLIENT_ID").unwrap_or_default(),
        google_client_secret: std::env::var("GOOGLE_CLIENT_SECRET").unwrap_or_default(),
        facebook_client_id: std::env::var("FACEBOOK_CLIENT_ID").unwrap_or_default(),
        facebook_client_secret: std::env::var("FACEBOOK_CLIENT_SECRET").unwrap_or_default(),
        redirect_base_url: std::env::var("REDIRECT_BASE_URL")
            .unwrap_or_else(|_| "http://localhost:3000".to_string()),
        frontend_url: std::env::var("FRONTEND_URL")
            .unwrap_or_else(|_| "http://localhost:8080".to_string()),
    };

    let state = AppState {
        pool: pool.clone(),
        redis_pool,
        jwt_secret,
        oauth_config,
    };

    let allowed_origins = std::env::var("ALLOWED_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:8080,http://127.0.0.1:8080".to_string());
    let origins: Vec<axum::http::HeaderValue> = allowed_origins
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
        ])
        .allow_credentials(true);

    // API doc routes
    let doc_routes = Router::new()
        .route("/api-doc/openapi.json", get(openapi_json))
        .route("/scalar", get(scalar_ui));

    let app = app_router(state)
        .merge(doc_routes)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind");

    tracing::info!("Listening on 0.0.0.0:3000");

    axum::serve(listener, app).await.expect("Server error");
}

async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

async fn scalar_ui() -> Html<&'static str> {
    Html(
        r#"<!doctype html>
<html>
<head>
    <title>Backend API – Scalar</title>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
</head>
<body>
    <script id="api-reference" data-url="/api-doc/openapi.json"></script>
    <script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference"></script>
</body>
</html>"#,
    )
}
