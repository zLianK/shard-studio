use crate::{error::AppError, model::experiment_model::ExperimentRequest, state::AppState};
use axum::{Json, extract::State, http::StatusCode};

/// Handles the experiment request.
pub async fn experiment(
    State(state): State<AppState>,
    Json(payload): Json<ExperimentRequest>,
) -> Result<StatusCode, AppError> {
    state.experiment_service.start(payload)?;
    Ok(StatusCode::OK)
}
