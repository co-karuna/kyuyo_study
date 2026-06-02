use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, SaltString},
    Argon2, PasswordHasher, PasswordVerifier,
};
use axum_extra::extract::cookie::Cookie;
use axum_extra::extract::CookieJar;
use chrono::Utc;
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use time::Duration;
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // account id
    pub email: String,
    pub exp: usize,
    pub iat: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct CurrentUser {
    pub id: Uuid,
    pub email: String,
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Password hash error: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    let parsed = PasswordHash::new(hash)
        .map_err(|e| AppError::Internal(format!("Password hash parse error: {e}")))?;

    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

pub fn generate_access_token(
    account_id: Uuid,
    email: &str,
    secret: &str,
) -> Result<String, AppError> {
    let now = Utc::now().timestamp() as usize;
    let claims = Claims {
        sub: account_id.to_string(),
        email: email.to_string(),
        iat: now,
        exp: now + 15 * 60, // 15 minutes
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("JWT encode error: {e}")))
}

pub fn generate_refresh_token() -> String {
    Uuid::new_v4().to_string()
}

pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn build_cookie_jar(jar: CookieJar, access_token: &str, refresh_token: &str) -> CookieJar {
    let same_site = cookie_same_site();

    let mut access_cookie = Cookie::build(("access_token", access_token.to_string()))
        .path("/")
        .http_only(true)
        .same_site(same_site)
        .max_age(Duration::minutes(15));
    if same_site == axum_extra::extract::cookie::SameSite::None {
        access_cookie = access_cookie.secure(true);
    }
    let access_cookie = access_cookie.build();

    let mut refresh_cookie = Cookie::build(("refresh_token", refresh_token.to_string()))
        .path("/api/v1/auth/refresh")
        .http_only(true)
        .same_site(same_site)
        .max_age(Duration::days(7));
    if same_site == axum_extra::extract::cookie::SameSite::None {
        refresh_cookie = refresh_cookie.secure(true);
    }
    let refresh_cookie = refresh_cookie.build();

    jar.add(access_cookie).add(refresh_cookie)
}

fn cookie_same_site() -> axum_extra::extract::cookie::SameSite {
    match std::env::var("COOKIE_SAME_SITE").as_deref() {
        Ok("None" | "none") => axum_extra::extract::cookie::SameSite::None,
        Ok("Strict" | "strict") => axum_extra::extract::cookie::SameSite::Strict,
        _ => axum_extra::extract::cookie::SameSite::Lax,
    }
}

pub fn clear_cookie_jar(jar: CookieJar) -> CookieJar {
    // max_age(Duration::seconds(0))で上書きすることでブラウザがCookieを削除する
    let access_cookie = Cookie::build(("access_token", ""))
        .path("/")
        .http_only(true)
        .max_age(Duration::seconds(0))
        .build();

    let refresh_cookie = Cookie::build(("refresh_token", ""))
        .path("/api/v1/auth/refresh")
        .http_only(true)
        .max_age(Duration::seconds(0))
        .build();

    jar.add(access_cookie).add(refresh_cookie)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonwebtoken::{decode, DecodingKey, Validation};

    // Given: 平文パスワード
    // When:  hash_password でハッシュ化し、verify_password で検証する
    // Then:  true が返る
    #[test]
    fn hash_and_verify_password_roundtrip() {
        let password = "secure-password-123";
        let hash = hash_password(password).unwrap();
        assert!(verify_password(password, &hash).unwrap());
    }

    // Given: 平文パスワードとそのハッシュ
    // When:  異なるパスワードで verify_password を呼ぶ
    // Then:  false が返る
    #[test]
    fn verify_password_rejects_wrong_password() {
        let hash = hash_password("correct-password").unwrap();
        assert!(!verify_password("wrong-password", &hash).unwrap());
    }

    // Given: account_id, email, secret
    // When:  generate_access_token で JWT を生成する
    // Then:  デコードした Claims の sub と email が一致する
    #[test]
    fn generate_access_token_contains_correct_claims() {
        let id = Uuid::new_v4();
        let email = "test@example.com";
        let secret = "test-secret";

        let token = generate_access_token(id, email, secret).unwrap();

        let claims = decode::<Claims>(
            &token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )
        .unwrap()
        .claims;

        assert_eq!(claims.sub, id.to_string());
        assert_eq!(claims.email, email);
    }

    // Given: なし
    // When:  generate_refresh_token を2回呼ぶ
    // Then:  異なる値が返る（UUID v4）
    #[test]
    fn generate_refresh_token_is_unique() {
        let t1 = generate_refresh_token();
        let t2 = generate_refresh_token();
        assert_ne!(t1, t2);
    }

    // Given: 同一の入力文字列
    // When:  hash_token を2回呼ぶ
    // Then:  同じハッシュ値が返る（決定的）
    #[test]
    fn hash_token_is_deterministic() {
        let token = "some-token-value";
        assert_eq!(hash_token(token), hash_token(token));
    }

    // Given: 異なる入力文字列
    // When:  hash_token をそれぞれ呼ぶ
    // Then:  異なるハッシュ値が返る
    #[test]
    fn hash_token_differs_for_different_inputs() {
        assert_ne!(hash_token("token-a"), hash_token("token-b"));
    }

    // Given: 空の CookieJar と access_token, refresh_token
    // When:  build_cookie_jar を呼ぶ
    // Then:  jar に access_token と refresh_token の Cookie が設定される
    #[test]
    fn build_cookie_jar_sets_both_cookies() {
        let jar = CookieJar::new();
        let jar = build_cookie_jar(jar, "at_value", "rt_value");

        assert_eq!(jar.get("access_token").unwrap().value(), "at_value");
        assert_eq!(jar.get("refresh_token").unwrap().value(), "rt_value");
    }

    // Given: Cookie が設定された CookieJar
    // When:  clear_cookie_jar を呼ぶ
    // Then:  Cookie の値が空になる
    #[test]
    fn clear_cookie_jar_clears_cookies() {
        let jar = CookieJar::new();
        let jar = build_cookie_jar(jar, "at_value", "rt_value");
        let jar = clear_cookie_jar(jar);

        assert_eq!(jar.get("access_token").unwrap().value(), "");
        assert_eq!(jar.get("refresh_token").unwrap().value(), "");
    }
}
