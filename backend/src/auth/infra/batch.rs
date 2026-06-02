use sqlx::PgPool;
use tracing::info;

pub async fn cleanup_expired_tokens(pool: &PgPool) -> Result<(), sqlx::Error> {
    let result = sqlx::query("DELETE FROM refresh_tokens WHERE expires_at < NOW()")
        .execute(pool)
        .await?;

    info!(
        deleted_count = result.rows_affected(),
        "cleanup-expired-tokens completed"
    );

    Ok(())
}
