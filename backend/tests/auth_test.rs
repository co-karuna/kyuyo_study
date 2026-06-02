mod common;

use axum::http::{header, Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

/// Extract `Set-Cookie` headers from a response and build a `Cookie` header value.
fn extract_cookies(response: &axum::http::Response<axum::body::Body>) -> String {
    response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|val| {
            let s = val.to_str().ok()?;
            // Take only the "name=value" portion before the first ';'
            let nv = s.split(';').next()?;
            Some(nv.to_string())
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn signup_request(email: &str, password: &str) -> Request<axum::body::Body> {
    Request::builder()
        .method("POST")
        .uri("/api/v1/auth/signup")
        .header(header::CONTENT_TYPE, "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({ "email": email, "password": password }).to_string(),
        ))
        .unwrap()
}

fn login_request(email: &str, password: &str) -> Request<axum::body::Body> {
    Request::builder()
        .method("POST")
        .uri("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({ "email": email, "password": password }).to_string(),
        ))
        .unwrap()
}

fn logout_request(cookies: &str) -> Request<axum::body::Body> {
    Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .header(header::COOKIE, cookies)
        .body(axum::body::Body::empty())
        .unwrap()
}

fn me_request(cookies: &str) -> Request<axum::body::Body> {
    Request::builder()
        .method("GET")
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, cookies)
        .body(axum::body::Body::empty())
        .unwrap()
}

fn me_request_no_cookie() -> Request<axum::body::Body> {
    Request::builder()
        .method("GET")
        .uri("/api/v1/auth/me")
        .body(axum::body::Body::empty())
        .unwrap()
}

// ── signup ───────────────────────────────────────────────────────

// Given: 未登録のメールアドレスと8文字以上のパスワード
// When:  POST /api/v1/auth/signup にリクエストする
// Then:  200 が返り、レスポンスにユーザー情報が含まれる
//   And: access_token と refresh_token の HttpOnly Cookie が設定される
#[tokio::test]
async fn signup_creates_user_and_sets_cookies() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;
    let app = common::test_app(state);

    let response = app
        .oneshot(signup_request("user@example.com", "password123"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    // Verify Set-Cookie headers exist for access_token and refresh_token
    let cookies = extract_cookies(&response);
    assert!(
        cookies.contains("access_token="),
        "missing access_token cookie"
    );
    assert!(
        cookies.contains("refresh_token="),
        "missing refresh_token cookie"
    );

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["user"]["email"], "user@example.com");
}

// Given: 既に登録済みのメールアドレス
// When:  同じメールアドレスで POST /api/v1/auth/signup にリクエストする
// Then:  409 Conflict が返る
#[tokio::test]
async fn signup_duplicate_email_returns_conflict() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;

    // First signup
    let app = common::test_app(state.clone());
    let response = app
        .oneshot(signup_request("dup@example.com", "password123"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // Second signup with same email
    let app = common::test_app(state);
    let response = app
        .oneshot(signup_request("dup@example.com", "password123"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CONFLICT);
}

// Given: 8文字未満のパスワード
// When:  POST /api/v1/auth/signup にリクエストする
// Then:  400 Bad Request が返る
#[tokio::test]
async fn signup_short_password_returns_bad_request() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;
    let app = common::test_app(state);

    let response = app
        .oneshot(signup_request("short@example.com", "1234567")) // 7 chars
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

// ── login ────────────────────────────────────────────────────────

// Given: 登録済みのメールアドレスと正しいパスワード
// When:  POST /api/v1/auth/login にリクエストする
// Then:  200 が返り、レスポンスにユーザー情報が含まれる
//   And: access_token の Cookie が設定される
#[tokio::test]
async fn login_with_correct_password_succeeds() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;

    // signup first
    let app = common::test_app(state.clone());
    let resp = app
        .oneshot(signup_request("login@example.com", "password123"))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // login
    let app = common::test_app(state);
    let response = app
        .oneshot(login_request("login@example.com", "password123"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let cookies = extract_cookies(&response);
    assert!(cookies.contains("access_token="));

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["user"]["email"], "login@example.com");
}

// Given: 登録済みのメールアドレスと誤ったパスワード
// When:  POST /api/v1/auth/login にリクエストする
// Then:  401 Unauthorized が返る
#[tokio::test]
async fn login_with_wrong_password_returns_unauthorized() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;

    // signup
    let app = common::test_app(state.clone());
    let resp = app
        .oneshot(signup_request("wrong@example.com", "password123"))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // login with wrong password
    let app = common::test_app(state);
    let response = app
        .oneshot(login_request("wrong@example.com", "wrongpassword"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

// Given: 登録されていないメールアドレス
// When:  POST /api/v1/auth/login にリクエストする
// Then:  401 Unauthorized が返る
#[tokio::test]
async fn login_nonexistent_user_returns_unauthorized() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;
    let app = common::test_app(state);

    let response = app
        .oneshot(login_request("nobody@example.com", "password123"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

// ── logout ───────────────────────────────────────────────────────

// Given: ログイン済みのユーザー（有効な Cookie を保持）
// When:  POST /api/v1/auth/logout にリクエストする
// Then:  200 が返る
//   And: access_token と refresh_token の Cookie が Max-Age=0 でクリアされる
#[tokio::test]
async fn logout_clears_cookies() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;

    // signup to get cookies
    let app = common::test_app(state.clone());
    let response = app
        .oneshot(signup_request("logout@example.com", "password123"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let cookies = extract_cookies(&response);

    // logout with those cookies
    let app = common::test_app(state);
    let response = app.oneshot(logout_request(&cookies)).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    // Verify cookies are cleared (max-age=0)
    let set_cookies: Vec<String> = response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok().map(String::from))
        .collect();

    let access_cleared = set_cookies
        .iter()
        .any(|c| c.contains("access_token=") && c.contains("Max-Age=0"));
    let refresh_cleared = set_cookies
        .iter()
        .any(|c| c.contains("refresh_token=") && c.contains("Max-Age=0"));

    assert!(access_cleared, "access_token cookie should be cleared");
    assert!(refresh_cleared, "refresh_token cookie should be cleared");
}

// ── me ──────────────────────────────────────────────────────────

// Given: 有効な access_token Cookie を保持
// When:  GET /api/v1/auth/me にリクエストする
// Then:  200 が返り、レスポンスにユーザー情報が含まれる
#[tokio::test]
async fn me_with_valid_cookie_returns_user() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;

    // signup to get cookies
    let app = common::test_app(state.clone());
    let response = app
        .oneshot(signup_request("me@example.com", "password123"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let cookies = extract_cookies(&response);

    // call /auth/me with cookies
    let app = common::test_app(state);
    let response = app.oneshot(me_request(&cookies)).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["user"]["email"], "me@example.com");
}

// Given: Cookie なし
// When:  GET /api/v1/auth/me にリクエストする
// Then:  401 Unauthorized が返る
#[tokio::test]
async fn me_without_cookie_returns_unauthorized() {
    let pool = common::test_pool().await;
    common::clean_db(&pool).await;
    let state = common::test_state(pool).await;
    let app = common::test_app(state);

    let response = app.oneshot(me_request_no_cookie()).await.unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
