use axum::{
    extract::{State, Path},
    http::StatusCode,
    Json
};
use crate::models::{Task, CreateTask, UpdateTask};
use crate::state::AppState;

pub async fn list(
    State(state): State<AppState>,
) -> Result<Json<Vec<Task>>, StatusCode> {

    let tasks = sqlx::query_as::<_, Task>("SELECT id, title, done FROM tasks")
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(tasks))
}

pub async fn create(
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>), StatusCode> {

    let task = sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (title) VALUES (?) RETURNING id, title, done",
    )
    .bind(payload.title)
    .fetch_one(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(task)))
}

pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<u32>
) -> Result<Json<Task>, StatusCode> {

    let task = sqlx::query_as::<_, Task>(
        "SELECT id, title, done FROM tasks WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(task))
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<u32>,
    Json(payload): Json<UpdateTask>
) -> Result<Json<Task>, StatusCode> {

    let task = sqlx::query_as::<_, Task>(
            "UPDATE tasks
                SET title = COALESCE(?, title),
                    done  = COALESCE(?, done)
              WHERE id = ?
          RETURNING id, title, done",
        )
        .bind(payload.title)
        .bind(payload.done)
        .bind(id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

        Ok(Json(task))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<u32>
) -> StatusCode {

    let result = sqlx::query("DELETE FROM tasks WHERE id = ?")
            .bind(id)
            .execute(&state.pool)
            .await;

        match result {
            Ok(r) if r.rows_affected() == 1 => StatusCode::NO_CONTENT,
            Ok(_) => StatusCode::NOT_FOUND,
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }

}
