pub mod models;

use crate::error::AppError;

pub fn validate_signup(email: &str, password: &str) -> Result<(), AppError> {
    if email.is_empty() || password.is_empty() {
        return Err(AppError::BadRequest(
            "メールアドレスとパスワードは必須です".to_string(),
        ));
    }

    if password.len() < 8 {
        return Err(AppError::BadRequest(
            "パスワードは8文字以上で入力してください".to_string(),
        ));
    }

    Ok(())
}

pub fn validate_login(email: &str, password: &str) -> Result<(), AppError> {
    if email.is_empty() || password.is_empty() {
        return Err(AppError::BadRequest(
            "メールアドレスとパスワードは必須です".to_string(),
        ));
    }

    Ok(())
}
