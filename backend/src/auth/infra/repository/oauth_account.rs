use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, sqlx::FromRow)]
pub struct OAuthAccount {
    pub id: Uuid,
    pub account_id: Uuid,
    pub provider: String,
    pub provider_user_id: String,
}

pub async fn find_by_provider(
    pool: &PgPool,
    provider: &str,
    provider_user_id: &str,
) -> Result<Option<OAuthAccount>, AppError> {
    let row = sqlx::query_as::<_, OAuthAccount>(
        "SELECT id, account_id, provider, provider_user_id FROM oauth_accounts WHERE provider = $1 AND provider_user_id = $2",
    )
    .bind(provider)
    .bind(provider_user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn create(
    pool: &PgPool,
    account_id: Uuid,
    provider: &str,
    provider_user_id: &str,
) -> Result<OAuthAccount, AppError> {
    let row = sqlx::query_as::<_, OAuthAccount>(
        "INSERT INTO oauth_accounts (account_id, provider, provider_user_id) VALUES ($1, $2, $3) RETURNING id, account_id, provider, provider_user_id",
    )
    .bind(account_id)
    .bind(provider)
    .bind(provider_user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref db_err) if db_err.is_unique_violation() => {
            AppError::Conflict("このプロバイダーは既にリンクされています".to_string())
        }
        _ => AppError::Internal(e.to_string()),
    })?;
    Ok(row)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::infra::repository::account as account_repo;
    use crate::test_helpers::{clean_db, test_pool};

    // Given: 登録済みのアカウント
    // When:  create で OAuth アカウントを作成する
    // Then:  作成された OAuthAccount が返る
    #[tokio::test]
    async fn create_returns_oauth_account() {
        let pool = test_pool().await;
        clean_db(&pool).await;

        let account = account_repo::create(&pool, "oauth@example.com", "hash")
            .await
            .unwrap();
        let oauth = create(&pool, account.id, "google", "google-123")
            .await
            .unwrap();

        assert_eq!(oauth.account_id, account.id);
        assert_eq!(oauth.provider, "google");
        assert_eq!(oauth.provider_user_id, "google-123");
    }

    // Given: 既にリンク済みの provider + provider_user_id
    // When:  同じ組み合わせで create を呼ぶ
    // Then:  AppError::Conflict が返る
    #[tokio::test]
    async fn create_duplicate_provider_user_returns_conflict() {
        let pool = test_pool().await;
        clean_db(&pool).await;

        let account = account_repo::create(&pool, "dup-oauth@example.com", "hash")
            .await
            .unwrap();
        create(&pool, account.id, "google", "google-dup")
            .await
            .unwrap();

        let account2 = account_repo::create(&pool, "dup-oauth2@example.com", "hash")
            .await
            .unwrap();
        let err = create(&pool, account2.id, "google", "google-dup")
            .await
            .unwrap_err();

        assert!(matches!(err, AppError::Conflict(_)));
    }

    // Given: リンク済みの OAuth アカウント
    // When:  find_by_provider で検索する
    // Then:  該当する OAuthAccount が返る
    #[tokio::test]
    async fn find_by_provider_returns_account() {
        let pool = test_pool().await;
        clean_db(&pool).await;

        let account = account_repo::create(&pool, "find-oauth@example.com", "hash")
            .await
            .unwrap();
        create(&pool, account.id, "facebook", "fb-123")
            .await
            .unwrap();

        let found = find_by_provider(&pool, "facebook", "fb-123").await.unwrap();

        assert!(found.is_some());
        assert_eq!(found.unwrap().account_id, account.id);
    }

    // Given: リンクされていない provider + provider_user_id
    // When:  find_by_provider で検索する
    // Then:  None が返る
    #[tokio::test]
    async fn find_by_provider_returns_none_for_unknown() {
        let pool = test_pool().await;
        clean_db(&pool).await;

        let found = find_by_provider(&pool, "google", "nonexistent")
            .await
            .unwrap();

        assert!(found.is_none());
    }
}
