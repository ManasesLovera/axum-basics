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

    let state = state::AppState::new();
    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("my first axum server is running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}
