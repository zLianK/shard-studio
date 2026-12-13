use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use error_stack::Report;
use serde_json::json;
use thiserror::Error;

/// Application-specific error type.
#[derive(Debug, Clone, Error)]
pub enum AppError {
    #[error("error occurred in seed distribution: {0}")]
    SeedDistributionError(String),
    #[error("docker operation failed: {0}")]
    DockerError(String),
    #[error("database operation failed: {0}")]
    DatabaseError(String),
    #[error("sharding operation failed: {0}")]
    ShardingError(String),
    #[error("cluster operation failed: {0}")]
    ClusterError(String),
    #[error("there is no main database running")]
    NoMainDatabase,
    #[error("report operation failed: {0}")]
    ReportError(String),
    #[error("there is no report in progress to save")]
    NoCurrentReport,
    #[error("invalid experiment: {0}")]
    ExperimentError(String),
    #[error("an experiment is already running")]
    ExperimentRunning,
}

/// Type alias for application results.
pub type AppResult<T> = Result<T, Report<AppError>>;

impl From<Report<AppError>> for AppError {
    fn from(report: Report<AppError>) -> Self {
        report.current_context().clone()
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::SeedDistributionError(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::DockerError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::DatabaseError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::ShardingError(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::ClusterError(msg) => (StatusCode::CONFLICT, msg),
            AppError::NoMainDatabase => (StatusCode::CONFLICT, self.to_string()),
            AppError::ReportError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::NoCurrentReport => (StatusCode::CONFLICT, self.to_string()),
            AppError::ExperimentError(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::ExperimentRunning => (StatusCode::CONFLICT, self.to_string()),
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}
