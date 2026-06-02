use sqlx::postgres::PgPoolOptions;

use backend::auth::infra::token::hash_password;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    let email = "test@example.com";
    let password = "password123";
    let password_hash = hash_password(password).expect("Failed to hash password");

    let result = sqlx::query(
        "INSERT INTO accounts (email, password_hash) VALUES ($1, $2) ON CONFLICT (email) DO NOTHING",
    )
    .bind(email)
    .bind(&password_hash)
    .execute(&pool)
    .await
    .expect("Failed to insert seed account");

    if result.rows_affected() > 0 {
        println!("Seed account created: {email} / {password}");
    } else {
        println!("Seed account already exists: {email}");
    }
}
