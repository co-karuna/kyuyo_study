use axum::{extract::State, Extension, Json};
use axum_extra::extract::CookieJar;
use chrono::Utc;
use uuid::Uuid;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::repository::account as account_repo;
use super::repository::refresh_token as refresh_token_repo;
use super::token;
use crate::auth::domain;
use crate::error::AppError;
use crate::AppState;

#[derive(Debug, Deserialize, ToSchema)]
pub struct SignupRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    pub user: UserResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    pub error: String,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/signup",
    tag = "auth",
    request_body = SignupRequest,
    responses(
        (status = 200, description = "ユーザー登録成功", body = AuthResponse),
        (status = 400, description = "バリデーションエラー", body = ErrorBody),
        (status = 409, description = "メールアドレス重複", body = ErrorBody),
    )
)]
pub async fn signup(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(body): Json<SignupRequest>,
) -> Result<(CookieJar, Json<AuthResponse>), AppError> {
    domain::validate_signup(&body.email, &body.password)?;

    let password_hash = token::hash_password(&body.password)?;
    let account = account_repo::create(&state.pool, &body.email, &password_hash).await?;

    let access_token = token::generate_access_token(account.id, &account.email, &state.jwt_secret)?;
    let refresh = token::generate_refresh_token();
    let token_hash = token::hash_token(&refresh);

    refresh_token_repo::create(
        &state.pool,
        account.id,
        &token_hash,
        Utc::now() + chrono::Duration::days(7),
    )
    .await?;

    let jar = token::build_cookie_jar(jar, &access_token, &refresh);

    Ok((
        jar,
        Json(AuthResponse {
            user: UserResponse {
                id: account.id,
                email: account.email,
            },
        }),
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "ログイン成功", body = AuthResponse),
        (status = 400, description = "バリデーションエラー", body = ErrorBody),
        (status = 401, description = "認証失敗", body = ErrorBody),
    )
)]
pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(body): Json<LoginRequest>,
) -> Result<(CookieJar, Json<AuthResponse>), AppError> {
    domain::validate_login(&body.email, &body.password)?;

    let account = account_repo::find_by_email(&state.pool, &body.email)
        .await?
        .ok_or_else(|| {
            AppError::Unauthorized("メールアドレスまたはパスワードが正しくありません".to_string())
        })?;

    let password_hash = account.password_hash.as_deref().ok_or_else(|| {
        AppError::BadRequest(
            "パスワードが設定されていません。OAuth でログインしてください".to_string(),
        )
    })?;

    let valid = token::verify_password(&body.password, password_hash)?;
    if !valid {
        return Err(AppError::Unauthorized(
            "メールアドレスまたはパスワードが正しくありません".to_string(),
        ));
    }

    let access_token = token::generate_access_token(account.id, &account.email, &state.jwt_secret)?;
    let refresh = token::generate_refresh_token();
    let token_hash = token::hash_token(&refresh);

    refresh_token_repo::create(
        &state.pool,
        account.id,
        &token_hash,
        Utc::now() + chrono::Duration::days(7),
    )
    .await?;

    let jar = token::build_cookie_jar(jar, &access_token, &refresh);

    Ok((
        jar,
        Json(AuthResponse {
            user: UserResponse {
                id: account.id,
                email: account.email,
            },
        }),
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh",
    tag = "auth",
    responses(
        (status = 200, description = "トークンリフレッシュ成功", body = AuthResponse),
        (status = 401, description = "無効または期限切れのリフレッシュトークン", body = ErrorBody),
    )
)]
pub async fn refresh(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, Json<AuthResponse>), AppError> {
    let old_token = jar
        .get("refresh_token")
        .map(|c| c.value().to_string())
        .ok_or_else(|| AppError::Unauthorized("リフレッシュトークンがありません".to_string()))?;

    let old_hash = token::hash_token(&old_token);

    let stored = refresh_token_repo::consume_by_hash(&state.pool, &old_hash)
        .await?
        .ok_or_else(|| AppError::Unauthorized("無効なリフレッシュトークンです".to_string()))?;

    if stored.expires_at < Utc::now() {
        return Err(AppError::Unauthorized(
            "リフレッシュトークンの有効期限が切れています".to_string(),
        ));
    }

    let account = account_repo::find_by_id(&state.pool, stored.account_id)
        .await?
        .ok_or_else(|| AppError::NotFound("アカウントが見つかりません".to_string()))?;

    let access_token = token::generate_access_token(account.id, &account.email, &state.jwt_secret)?;
    let new_refresh = token::generate_refresh_token();
    let new_hash = token::hash_token(&new_refresh);

    refresh_token_repo::create(
        &state.pool,
        account.id,
        &new_hash,
        Utc::now() + chrono::Duration::days(7),
    )
    .await?;

    let jar = token::build_cookie_jar(jar, &access_token, &new_refresh);

    Ok((
        jar,
        Json(AuthResponse {
            user: UserResponse {
                id: account.id,
                email: account.email,
            },
        }),
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "auth",
    responses(
        (status = 200, description = "ログアウト成功"),
        (status = 401, description = "認証が必要", body = ErrorBody),
    ),
    security(("cookie_auth" = []))
)]
pub async fn logout(
    State(state): State<AppState>,
    Extension(current_user): Extension<token::CurrentUser>,
    jar: CookieJar,
) -> Result<CookieJar, AppError> {
    refresh_token_repo::delete_by_account(&state.pool, current_user.id).await?;

    Ok(token::clear_cookie_jar(jar))
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/me",
    tag = "auth",
    responses(
        (status = 200, description = "認証済みユーザー情報", body = AuthResponse),
        (status = 401, description = "認証が必要", body = ErrorBody),
    ),
    security(("cookie_auth" = []))
)]
pub async fn me(Extension(current_user): Extension<token::CurrentUser>) -> Json<AuthResponse> {
    Json(AuthResponse {
        user: UserResponse {
            id: current_user.id,
            email: current_user.email,
        },
    })
}
