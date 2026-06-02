use clap::Parser;
use sqlx::postgres::PgPoolOptions;
use tracing::error;

#[derive(Parser)]
#[command(name = "batch", about = "Run a batch job")]
struct Cli {
    /// Job name to execute (e.g. cleanup-expired-tokens)
    job: String,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let cli = Cli::parse();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    if let Err(e) = backend::shared_kernel::infra::batch::dispatch(&cli.job, &pool).await {
        error!(job = %cli.job, error = %e, "Batch job failed");
        std::process::exit(1);
    }
}
