mod common;

use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

// Given: アプリケーションが起動している
// When:  GET /api/v1/health にリクエストする
// Then:  200 が返り、status が "ok" である
#[tokio::test]
async fn health_returns_ok() {
    let pool = common::test_pool().await;
    let state = common::test_state(pool).await;
    let app = common::test_app(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/health")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ok");
}

// Given: アプリケーションが起動しており、DB に接続可能である
// When:  GET /api/v1/ready にリクエストする
// Then:  200 が返り、status が "ready" である
#[tokio::test]
async fn ready_returns_ready() {
    let pool = common::test_pool().await;
    let state = common::test_state(pool).await;
    let app = common::test_app(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/ready")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ready");
}
