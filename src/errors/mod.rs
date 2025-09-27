use axum::{
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};

use serde::Serialize;
use thiserror::Error;

#[allow(dead_code)]
#[derive(Debug, Serialize, Error)]
pub enum AppError {
    #[error("Validation error: {message}")]
    Validation { message: String },

    #[error("Task Not found with id: {id}")]
    TaskNotFound { id: uuid::Uuid },

    #[error("Internal server error: {message}")]
    Internal { message: String },
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status_code, error_type, message) = match &self {
            AppError::Validation { message } => {
                (StatusCode::BAD_REQUEST, "validation_error", message.clone())
            }
            AppError::TaskNotFound { id } => (
                StatusCode::NOT_FOUND,
                "not_found",
                format!("Task with id {} not found", id),
            ),
            AppError::Internal { message } => {
                // Log internal errors but don't expose details to client
                tracing::error!("Internal error: {}", message);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "An internal error occurred".to_string(),
                )
            }
        };

        let error_response = ErrorResponse {
            error: error_type.to_string(),
            message,
        };

        (status_code, Json(error_response)).into_response()
    }
}

/// Convenient type alias for Results
#[allow(dead_code)]
pub type AppResult<T> = Result<T, AppError>;
