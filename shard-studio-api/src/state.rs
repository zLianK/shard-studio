use crate::service::experiment_service::ExperimentService;
use std::sync::Arc;

/// Application state shared across the Shard Studio API.
#[derive(Debug, Clone)]
pub struct AppState {
    pub experiment_service: Arc<ExperimentService>,
}
