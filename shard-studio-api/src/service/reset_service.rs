use crate::{
    error::AppResult,
    service::{cluster_service::ClusterService, report_service::ReportService},
};
use std::sync::Arc;

/// Service responsible for resetting the simulation.
#[derive(Debug, Clone)]
pub struct ResetService {
    cluster_service: Arc<ClusterService>,
    report_service: Arc<ReportService>,
}

impl ResetService {
    pub fn new(cluster_service: Arc<ClusterService>, report_service: Arc<ReportService>) -> Self {
        Self {
            cluster_service,
            report_service,
        }
    }

    /// Resets the simulation by starting a new experiment report and
    /// resetting the cluster.
    pub async fn reset(&self) -> AppResult<()> {
        self.report_service.reset().await;
        self.cluster_service.reset().await
    }

    /// Removes only the shards, keeping the main database to be
    /// reused by the next repetition of the experiment.
    pub async fn reset_shards(&self) -> AppResult<()> {
        self.cluster_service.reset_shards().await
    }

    /// Resets only the sharding, keeping the main database and the seeding
    /// of the report to be reused by the next experiment.
    pub async fn reset_sharding(&self) -> AppResult<()> {
        self.report_service.reset_sharding().await;
        self.cluster_service.reset_shards().await
    }
}
