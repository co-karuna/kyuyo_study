use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use axum_extra::extract::CookieJar;
use jsonwebtoken::{decode, DecodingKey, Validation};

use super::token::{Claims, CurrentUser};
use crate::error::AppError;
use crate::AppState;

pub async fn require_auth(
    State(state): State<AppState>,
    jar: CookieJar,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = jar
        .get("access_token")
        .map(|c| c.value().to_string())
        .ok_or_else(|| AppError::Unauthorized("認証が必要です".to_string()))?;

    let claims = decode::<Claims>(
        &token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| AppError::Unauthorized("無効なトークンです".to_string()))?
    .claims;

    let user_id = claims
        .sub
        .parse()
        .map_err(|_| AppError::Unauthorized("無効なトークンです".to_string()))?;

    let current_user = CurrentUser {
        id: user_id,
        email: claims.email,
    };

    req.extensions_mut().insert(current_user);

    Ok(next.run(req).await)
}
