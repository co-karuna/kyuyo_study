mod common;

use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

fn oauth_start_request(provider: &str) -> Request<axum::body::Body> {
    Request::builder()
        .method("GET")
        .uri(&format!("/api/v1/oauth/{provider}"))
        .body(axum::body::Body::empty())
        .unwrap()
}

fn oauth_callback_request(provider: &str, code: &str, state: &str) -> Request<axum::body::Body> {
    Request::builder()
        .method("GET")
        .uri(&format!(
            "/api/v1/oauth/{provider}/callback?code={code}&state={state}"
        ))
        .body(axum::body::Body::empty())
        .unwrap()
}

// Given: 不明なプロバイダー
// When:  GET /api/v1/oauth/unknown にリクエストする
// Then:  400 Bad Request が返る
#[tokio::test]
async fn oauth_start_unknown_provider_returns_bad_request() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;
    let app = common::test_app(state);

    let response = app.oneshot(oauth_start_request("unknown")).await.unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

// Given: Google プロバイダー
// When:  GET /api/v1/oauth/google にリクエストする
// Then:  302 リダイレクトが返り、Location が accounts.google.com を含む
#[tokio::test]
async fn oauth_start_google_redirects() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;
    let app = common::test_app(state);

    let response = app.oneshot(oauth_start_request("google")).await.unwrap();

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    let location = response
        .headers()
        .get("location")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(
        location.contains("accounts.google.com"),
        "should redirect to Google: {location}"
    );
}

// Given: Facebook プロバイダー
// When:  GET /api/v1/oauth/facebook にリクエストする
// Then:  302 リダイレクトが返り、Location が facebook.com を含む
#[tokio::test]
async fn oauth_start_facebook_redirects() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;
    let app = common::test_app(state);

    let response = app.oneshot(oauth_start_request("facebook")).await.unwrap();

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    let location = response
        .headers()
        .get("location")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(
        location.contains("facebook.com"),
        "should redirect to Facebook: {location}"
    );
}

// Given: 不正な state パラメータ
// When:  GET /api/v1/oauth/google/callback?code=xxx&state=invalid にリクエストする
// Then:  401 Unauthorized が返る
#[tokio::test]
async fn oauth_callback_invalid_state_returns_unauthorized() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;
    let app = common::test_app(state);

    let response = app
        .oneshot(oauth_callback_request(
            "google",
            "fake-code",
            "invalid-state",
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json["error"].as_str().unwrap().contains("state"));
}
