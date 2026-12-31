use axum::{
    Router, Json,
    extract::{Path, Query},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};
// use std::collections::HashMap;

/*
 * Serialize: converts rust value into a data format (like JSON, TOML or bytes).
 */
#[derive(Serialize, Clone)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}

/*
 * Deserialize: converts data format back into Rust value.
 */
#[derive(Deserialize)]
struct CreateTask {
    title: String,
}

fn seed_tasks() -> Vec<Task> {
    vec![
        Task { id: 1, title: "Learn Rust".to_string(), done: false, },
        Task { id: 2, title: "Learn Axum".to_string(), done: false, },
        Task { id: 3, title: "Learn Computer Science".to_string(), done: false, },
    ]
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/tasks", get(list_tasks).post(create_task))
        .route("/tasks/{id}", get(get_task));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("my first axum server is running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Axum server is alive"
}

async fn health() -> &'static str {
    "ok"
}

async fn list_tasks() -> Json<Vec<Task>> {
    Json(seed_tasks())
}

async fn create_task(Json(payload): Json<CreateTask>) -> (StatusCode, Json<Task>) {

    let tasks = seed_tasks();

    let task = Task {
        id: tasks.len() as u32,
        title: payload.title,
        done: false
    };

    (StatusCode::CREATED, Json(task))
}

async fn get_task(Path(id): Path<u32>) -> Result<Json<Task>, StatusCode> {
    let tasks = seed_tasks();

    tasks
        .into_iter()
        .find(|t| t.id == id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
