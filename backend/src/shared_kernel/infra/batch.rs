use sqlx::PgPool;

use crate::auth;

pub async fn dispatch(job: &str, pool: &PgPool) -> Result<(), Box<dyn std::error::Error>> {
    match job {
        "cleanup-expired-tokens" => auth::infra::batch::cleanup_expired_tokens(pool).await?,
        _ => return Err(format!("Unknown job: {job}").into()),
    }
    Ok(())
}
