use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use std::sync::Arc;
use tracing::{info, warn};
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    models::{CreateTaskRequest, Task, TaskListResponse, TaskResponse, UpdateTaskRequest},
    state::AppState,
};

pub async fn create_task(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateTaskRequest>,
) -> AppResult<(StatusCode, Json<TaskResponse>)> {
    req.validate()
        .map_err(|msg| AppError::Validation { message: msg });

    let (title, description) = req.into_clean();

    let task = Task::new(title, description);

    state.insert_task(task.clone());

    info!("Created task: {} ({})", task.title, task.id);

    Ok((StatusCode::CREATED, Json(TaskResponse { task })))
}

pub fn get_all_task(State(state): State<Arc<AppState>>) -> Json<TaskListResponse> {
    let tasks = state.get_all_task();
    let count = tasks.len();

    info!("Retrieved {} task", count);
    Json(TaskListResponse::new(tasks))
}

pub fn get_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TaskResponse>> {
    match state.get_task(&id) {
        Some(task) => {
            info!("id matched");
            Ok(Json(TaskResponse { task }))
        }
        None => {
            warn!("Task not found");
            Err(AppError::TaskNotFound { id })
        }
    }
}

pub async fn update_task(
    State(state): State<Arc<AppState>>,
    Json(req): Json<UpdateTaskRequest>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TaskResponse>> {
    // Validate request
    req.validate()
        .map_err(|err| AppError::Validation { message: err })?;

    if !req.has_updates() {
        return Err(AppError::Validation {
            message: "request has no data to update".to_string(),
        });
    }

    // Try to update the task
    let updated = state.update_task(&id, |task| {
        req.apply_to_task(task);
    });

    if updated {
        // Fetch the updated task to return in response
        match state.get_task(&id) {
            Some(task) => Ok(Json(TaskResponse { task })),
            None => Err(AppError::TaskNotFound { id }),
        }
    } else {
        Err(AppError::TaskNotFound { id })
    }
}
