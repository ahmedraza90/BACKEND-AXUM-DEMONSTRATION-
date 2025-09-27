use axum::{extract::State, response::Json};
use serde::Serialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::state::AppState;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub app_name: String,
    pub version: String,
    pub tasks_count: usize,
}

#[derive(Serialize)]
pub struct InfoResponse {
    pub message: String,
    pub request_id: Uuid,
    pub environment: String,
    pub uptime: String,
}

pub fn health_check(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        timestamp: chrono::Utc::now(),
        app_name: state.config.app_name.clone(),
        version: state.config.version.clone(),
        tasks_count: state.task_count(),
    })
}

pub fn get_info(State(state): State<Arc<AppState>>) -> Json<InfoResponse> {
    let request_id = Uuid::new_v4();
    Json(InfoResponse {
        message: format!("Welcome to {}", state.config.app_name),
        request_id,
        environment: format!("{:?}", state.config.environment),
        uptime: "Not implemented yet".to_string(),
    })
}
