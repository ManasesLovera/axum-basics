mod routes;
mod state;
mod models;
mod handlers;
mod logging;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok(); // load .env file if present; ignores if missing

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        ).init();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env");

    let pool = sqlx::SqlitePool::connect(&database_url)
        .await
        .expect("failed to connect to database");

    ensure_migrations_up_to_date(&pool).await;

    let state = state::AppState::new(pool);
    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("my first axum server is running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}

async fn ensure_migrations_up_to_date(pool: &sqlx::SqlitePool) {
    let migrator = sqlx::migrate!("./migrations");

    let applied: Vec<i64> = match sqlx::query_scalar(
        "SELECT version FROM _sqlx_migrations ORDER BY version",
    )
    .fetch_all(pool)
    .await
    {
        Ok(versions) => versions,
        Err(sqlx::Error::Database(e)) if e.message().contains("no such table") => Vec::new(),
        Err(e) => panic!("failed to read _sqlx_migrations: {e}"),
    };

    let pending: Vec<i64> = migrator
        .migrations
        .iter()
        .map(|m| m.version)
        .filter(|v| !applied.contains(v))
        .collect();

    if !pending.is_empty() {
        panic!(
            "database is behind: pending migrations {pending:?}."
        );
    }
}
