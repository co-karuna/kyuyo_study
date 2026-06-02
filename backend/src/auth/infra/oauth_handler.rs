use axum::extract::{Path, Query, State};
use axum::response::Redirect;
use axum_extra::extract::CookieJar;
use bb8_redis::redis::AsyncCommands;
use chrono::Utc;
use oauth2::basic::BasicClient;
use oauth2::{
    AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, PkceCodeChallenge,
    PkceCodeVerifier, RedirectUrl, TokenResponse, TokenUrl,
};
use serde::Deserialize;

use super::repository::account as account_repo;
use super::repository::oauth_account as oauth_account_repo;
use super::repository::refresh_token as refresh_token_repo;
use super::token;
use crate::error::AppError;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct OAuthCallbackQuery {
    pub code: String,
    pub state: String,
}

// ── public handlers ─────────────────────────────────────────────

#[utoipa::path(
    get,
    path = "/api/v1/oauth/{provider}",
    tag = "auth",
    params(
        ("provider" = String, Path, description = "OAuth provider (google or facebook)"),
    ),
    responses(
        (status = 302, description = "OAuth プロバイダーにリダイレクト"),
        (status = 400, description = "不明なプロバイダー", body = super::handler::ErrorBody),
    )
)]
pub async fn oauth_start(
    State(state): State<AppState>,
    Path(provider): Path<String>,
) -> Result<Redirect, AppError> {
    let client = build_oauth_client(&provider, &state)?;

    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

    let mut auth_request = client.authorize_url(CsrfToken::new_random);
    for scope in scopes_for_provider(&provider) {
        auth_request = auth_request.add_scope(scope);
    }
    let (auth_url, csrf_state) = auth_request.set_pkce_challenge(pkce_challenge).url();

    // Store PKCE verifier in Redis with 10 min TTL
    let redis_key = format!("oauth_state:{}", csrf_state.secret());
    let redis_value = serde_json::json!({
        "pkce_verifier": pkce_verifier.secret(),
        "provider": provider,
    })
    .to_string();

    let mut conn = state.redis_pool.get().await?;
    conn.set_ex::<_, _, ()>(&redis_key, &redis_value, 600)
        .await
        .map_err(|e| AppError::Internal(format!("Redis error: {e}")))?;

    Ok(Redirect::to(auth_url.as_str()))
}

#[utoipa::path(
    get,
    path = "/api/v1/oauth/{provider}/callback",
    tag = "auth",
    params(
        ("provider" = String, Path, description = "OAuth provider (google or facebook)"),
        ("code" = String, Query, description = "Authorization code"),
        ("state" = String, Query, description = "CSRF state"),
    ),
    responses(
        (status = 302, description = "フロントエンドにリダイレクト"),
        (status = 401, description = "無効な state", body = super::handler::ErrorBody),
    )
)]
pub async fn oauth_callback(
    State(state): State<AppState>,
    Path(provider): Path<String>,
    Query(query): Query<OAuthCallbackQuery>,
    jar: CookieJar,
) -> Result<(CookieJar, Redirect), AppError> {
    // 1. Retrieve PKCE verifier from Redis
    let redis_key = format!("oauth_state:{}", query.state);
    let mut conn = state.redis_pool.get().await?;
    let stored: Option<String> = conn
        .get(&redis_key)
        .await
        .map_err(|e| AppError::Internal(format!("Redis error: {e}")))?;

    let stored = stored.ok_or_else(|| {
        AppError::Unauthorized("無効または期限切れの OAuth state です".to_string())
    })?;

    // Delete used state
    conn.del::<_, ()>(&redis_key)
        .await
        .map_err(|e| AppError::Internal(format!("Redis error: {e}")))?;

    let stored_data: serde_json::Value = serde_json::from_str(&stored)
        .map_err(|e| AppError::Internal(format!("JSON parse error: {e}")))?;

    let stored_provider = stored_data["provider"].as_str().unwrap_or_default();
    if stored_provider != provider {
        return Err(AppError::Unauthorized(
            "プロバイダーが一致しません".to_string(),
        ));
    }

    let pkce_secret = stored_data["pkce_verifier"]
        .as_str()
        .ok_or_else(|| AppError::Internal("PKCE verifier not found in Redis".to_string()))?;
    let pkce_verifier = PkceCodeVerifier::new(pkce_secret.to_string());

    // 2. Exchange code for token using oauth2 crate's built-in reqwest client
    let client = build_oauth_client(&provider, &state)?;

    let token_result = client
        .exchange_code(AuthorizationCode::new(query.code))
        .set_pkce_verifier(pkce_verifier)
        .request_async(oauth2::reqwest::async_http_client)
        .await
        .map_err(|e| AppError::Internal(format!("Token exchange error: {e}")))?;

    let access_token_str = token_result.access_token().secret();

    // 3. Fetch user info
    let (provider_user_id, email) = fetch_user_info(&provider, access_token_str).await?;

    // 4. Find or create account
    let account = find_or_create_account(&state, &provider, &provider_user_id, &email).await?;

    // 5. Issue JWT + refresh token
    let jwt = token::generate_access_token(account.id, &account.email, &state.jwt_secret)?;
    let refresh = token::generate_refresh_token();
    let token_hash = token::hash_token(&refresh);

    refresh_token_repo::create(
        &state.pool,
        account.id,
        &token_hash,
        Utc::now() + chrono::Duration::days(7),
    )
    .await?;

    let jar = token::build_cookie_jar(jar, &jwt, &refresh);

    // 6. Redirect to frontend
    Ok((jar, Redirect::to(&state.oauth_config.frontend_url)))
}

// ── private helpers ─────────────────────────────────────────────

fn build_oauth_client(provider: &str, state: &AppState) -> Result<BasicClient, AppError> {
    let config = &state.oauth_config;
    let redirect_url = format!(
        "{}/api/v1/oauth/{}/callback",
        config.redirect_base_url, provider
    );

    match provider {
        "google" => {
            let client = BasicClient::new(
                ClientId::new(config.google_client_id.clone()),
                Some(ClientSecret::new(config.google_client_secret.clone())),
                AuthUrl::new("https://accounts.google.com/o/oauth2/v2/auth".to_string())
                    .map_err(|e| AppError::Internal(format!("Invalid auth URL: {e}")))?,
                Some(
                    TokenUrl::new("https://oauth2.googleapis.com/token".to_string())
                        .map_err(|e| AppError::Internal(format!("Invalid token URL: {e}")))?,
                ),
            )
            .set_redirect_uri(
                RedirectUrl::new(redirect_url)
                    .map_err(|e| AppError::Internal(format!("Invalid redirect URL: {e}")))?,
            );
            Ok(client)
        }
        "facebook" => {
            let client = BasicClient::new(
                ClientId::new(config.facebook_client_id.clone()),
                Some(ClientSecret::new(config.facebook_client_secret.clone())),
                AuthUrl::new("https://www.facebook.com/v19.0/dialog/oauth".to_string())
                    .map_err(|e| AppError::Internal(format!("Invalid auth URL: {e}")))?,
                Some(
                    TokenUrl::new(
                        "https://graph.facebook.com/v19.0/oauth/access_token".to_string(),
                    )
                    .map_err(|e| AppError::Internal(format!("Invalid token URL: {e}")))?,
                ),
            )
            .set_redirect_uri(
                RedirectUrl::new(redirect_url)
                    .map_err(|e| AppError::Internal(format!("Invalid redirect URL: {e}")))?,
            );
            Ok(client)
        }
        _ => Err(AppError::BadRequest(format!(
            "不明なプロバイダー: {provider}"
        ))),
    }
}

fn scopes_for_provider(provider: &str) -> Vec<oauth2::Scope> {
    match provider {
        "google" => vec![
            oauth2::Scope::new("openid".to_string()),
            oauth2::Scope::new("email".to_string()),
            oauth2::Scope::new("profile".to_string()),
        ],
        "facebook" => vec![oauth2::Scope::new("email".to_string())],
        _ => vec![],
    }
}

#[derive(Debug, Deserialize)]
struct GoogleUserInfo {
    sub: String,
    email: String,
}

#[derive(Debug, Deserialize)]
struct FacebookUserInfo {
    id: String,
    email: Option<String>,
}

async fn fetch_user_info(provider: &str, access_token: &str) -> Result<(String, String), AppError> {
    let client = reqwest::Client::new();

    match provider {
        "google" => {
            let user_info: GoogleUserInfo = client
                .get("https://www.googleapis.com/oauth2/v3/userinfo")
                .bearer_auth(access_token)
                .send()
                .await?
                .json()
                .await?;
            Ok((user_info.sub, user_info.email))
        }
        "facebook" => {
            let user_info: FacebookUserInfo = client
                .get("https://graph.facebook.com/me?fields=id,email")
                .bearer_auth(access_token)
                .send()
                .await?
                .json()
                .await?;
            let email = user_info.email.ok_or_else(|| {
                AppError::BadRequest(
                    "Facebook アカウントにメールアドレスが設定されていません".to_string(),
                )
            })?;
            Ok((user_info.id, email))
        }
        _ => Err(AppError::BadRequest(format!(
            "不明なプロバイダー: {provider}"
        ))),
    }
}

async fn find_or_create_account(
    state: &AppState,
    provider: &str,
    provider_user_id: &str,
    email: &str,
) -> Result<crate::auth::domain::models::account::Account, AppError> {
    // 1. Check if OAuth link already exists
    if let Some(oauth) =
        oauth_account_repo::find_by_provider(&state.pool, provider, provider_user_id).await?
    {
        let account = account_repo::find_by_id(&state.pool, oauth.account_id)
            .await?
            .ok_or_else(|| {
                AppError::Internal("OAuth にリンクされたアカウントが見つかりません".to_string())
            })?;
        return Ok(account);
    }

    // 2. Check if account with same email exists (auto-link)
    if let Some(account) = account_repo::find_by_email(&state.pool, email).await? {
        oauth_account_repo::create(&state.pool, account.id, provider, provider_user_id).await?;
        return Ok(account);
    }

    // 3. Create new account without password
    let account = account_repo::create_oauth_account(&state.pool, email).await?;
    oauth_account_repo::create(&state.pool, account.id, provider, provider_user_id).await?;
    Ok(account)
}
