use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::domain::models::account::Account;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct AccountRow {
    id: Uuid,
    email: String,
    password_hash: Option<String>,
}

impl From<AccountRow> for Account {
    fn from(row: AccountRow) -> Self {
        Self {
            id: row.id,
            email: row.email,
            password_hash: row.password_hash,
        }
    }
}

const SELECT_COLUMNS: &str = "id, email, password_hash";

pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<Account>, AppError> {
    let account = sqlx::query_as::<_, AccountRow>(&format!(
        "SELECT {SELECT_COLUMNS} FROM accounts WHERE email = $1"
    ))
    .bind(email)
    .fetch_optional(pool)
    .await?
    .map(Account::from);
    Ok(account)
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Account>, AppError> {
    let account = sqlx::query_as::<_, AccountRow>(&format!(
        "SELECT {SELECT_COLUMNS} FROM accounts WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?
    .map(Account::from);
    Ok(account)
}

pub async fn create(pool: &PgPool, email: &str, password_hash: &str) -> Result<Account, AppError> {
    let account = sqlx::query_as::<_, AccountRow>(&format!(
        "INSERT INTO accounts (email, password_hash) VALUES ($1, $2) RETURNING {SELECT_COLUMNS}"
    ))
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref db_err) if db_err.is_unique_violation() => {
            AppError::Conflict("このメールアドレスは既に登録されています".to_string())
        }
        _ => AppError::Internal(e.to_string()),
    })?;
    Ok(account.into())
}

pub async fn create_oauth_account(pool: &PgPool, email: &str) -> Result<Account, AppError> {
    let account = sqlx::query_as::<_, AccountRow>(&format!(
        "INSERT INTO accounts (email) VALUES ($1) RETURNING {SELECT_COLUMNS}"
    ))
    .bind(email)
    .fetch_one(pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref db_err) if db_err.is_unique_violation() => {
            AppError::Conflict("このメールアドレスは既に登録されています".to_string())
        }
        _ => AppError::Internal(e.to_string()),
    })?;
    Ok(account.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{clean_db, test_pool};

    // Given: 存在しないメールアドレス
    // When:  create で新規アカウントを作成する
    // Then:  指定したメールアドレスを持つ Account が返る
    #[tokio::test]
    async fn create_returns_account() {
        let pool = test_pool().await;
        clean_db(&pool).await;

        let account = create(&pool, "test@example.com", "hashed_pw")
            .await
            .unwrap();

        assert_eq!(account.email, "test@example.com");
        assert_eq!(account.password_hash.unwrap(), "hashed_pw");
    }

    // Given: 既に登録済みのメールアドレス
    // When:  同じメールアドレスで create を呼ぶ
    // Then:  AppError::Conflict が返る
    #[tokio::test]
    async fn create_duplicate_email_returns_conflict() {
        let pool = test_pool().await;
        clean_db(&pool).await;

        create(&pool, "dup@example.com", "hashed_pw").await.unwrap();
        let err = create(&pool, "dup@example.com", "hashed_pw")
            .await
            .unwrap_err();

        assert!(matches!(err, AppError::Conflict(_)));
    }

    // Given: 登録済みのアカウント
    // When:  そのメールアドレスで find_by_email を呼ぶ
    // Then:  該当する Account が返る
    #[tokio::test]
    async fn find_by_email_returns_account() {
        let pool = test_pool().await;
        clean_db(&pool).await;

        let created = create(&pool, "find@example.com", "hashed_pw")
            .await
            .unwrap();
        let found = find_by_email(&pool, "find@example.com").await.unwrap();

        assert_eq!(found.unwrap().id, created.id);
    }

    // Given: 登録されていないメールアドレス
    // When:  find_by_email を呼ぶ
    // Then:  None が返る
    #[tokio::test]
    async fn find_by_email_returns_none_for_unknown() {
        let pool = test_pool().await;
        clean_db(&pool).await;

        let found = find_by_email(&pool, "unknown@example.com").await.unwrap();

        assert!(found.is_none());
    }

    // Given: 登録済みのアカウント
    // When:  その ID で find_by_id を呼ぶ
    // Then:  該当する Account が返る
    #[tokio::test]
    async fn find_by_id_returns_account() {
        let pool = test_pool().await;
        clean_db(&pool).await;

        let created = create(&pool, "byid@example.com", "hashed_pw")
            .await
            .unwrap();
        let found = find_by_id(&pool, created.id).await.unwrap();

        assert_eq!(found.unwrap().email, "byid@example.com");
    }

    // Given: 存在しない UUID
    // When:  find_by_id を呼ぶ
    // Then:  None が返る
    #[tokio::test]
    async fn find_by_id_returns_none_for_unknown() {
        let pool = test_pool().await;
        clean_db(&pool).await;

        let found = find_by_id(&pool, Uuid::new_v4()).await.unwrap();

        assert!(found.is_none());
    }

    // Given: 存在しないメールアドレス
    // When:  create_oauth_account で OAuth アカウントを作成する
    // Then:  password_hash が None の Account が返る
    #[tokio::test]
    async fn create_oauth_account_has_no_password() {
        let pool = test_pool().await;
        clean_db(&pool).await;

        let account = create_oauth_account(&pool, "oauth@example.com")
            .await
            .unwrap();

        assert_eq!(account.email, "oauth@example.com");
        assert!(account.password_hash.is_none());
    }
}
