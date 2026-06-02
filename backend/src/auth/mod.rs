pub mod domain;
pub mod infra;

use axum::{
    middleware::from_fn_with_state,
    routing::{get, post},
    Router,
};

use crate::AppState;

pub fn router(state: AppState) -> Router<AppState> {
    let public = Router::new()
        .route("/auth/signup", post(infra::handler::signup))
        .route("/auth/login", post(infra::handler::login))
        .route("/auth/refresh", post(infra::handler::refresh))
        .route("/oauth/:provider", get(infra::oauth_handler::oauth_start))
        .route(
            "/oauth/:provider/callback",
            get(infra::oauth_handler::oauth_callback),
        );

    let protected = Router::new()
        .route("/auth/logout", post(infra::handler::logout))
        .route("/auth/me", get(infra::handler::me))
        .layer(from_fn_with_state(state, infra::middleware::require_auth));

    public.merge(protected)
}
