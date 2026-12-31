mod routes;
mod state;
mod models;
mod handlers;

#[tokio::main]
async fn main() {

    let state = state::AppState::new();
    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("my first axum server is running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}
