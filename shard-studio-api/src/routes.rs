use crate::{controller::experiment_controller::experiment, state::AppState};
use axum::{Router, routing::post};

/// Configures the application routes for the Shard Studio API.
pub fn app_routes() -> Router<AppState> {
    Router::new().route("/experiment", post(experiment))
}
