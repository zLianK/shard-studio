use crate::{
    error::{AppError, AppResult},
    model::experiment_model::ExperimentRequest,
    service::{
        report_service::ReportService, reset_service::ResetService,
        reshard_service::ReshardService, seed_service::SeedService, shard_service::ShardService,
    },
};
use error_stack::bail;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tracing::{error, info};

/// Service responsible for running a complete experiment.
#[derive(Debug, Clone)]
pub struct ExperimentService {
    seed_service: Arc<SeedService>,
    shard_service: Arc<ShardService>,
    reshard_service: Arc<ReshardService>,
    reset_service: Arc<ResetService>,
    report_service: Arc<ReportService>,
    running: Arc<AtomicBool>,
}

impl ExperimentService {
    pub fn new(
        seed_service: Arc<SeedService>,
        shard_service: Arc<ShardService>,
        reshard_service: Arc<ReshardService>,
        reset_service: Arc<ResetService>,
        report_service: Arc<ReportService>,
    ) -> Self {
        Self {
            seed_service,
            shard_service,
            reshard_service,
            reset_service,
            report_service,
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Validates the request and starts the experiment in the background.
    pub fn start(&self, request: ExperimentRequest) -> AppResult<()> {
        request.validate()?;

        if self.running.swap(true, Ordering::AcqRel) {
            bail!(AppError::ExperimentRunning);
        }
        let running = RunningGuard(self.running.clone());

        let service = self.clone();
        tokio::spawn(async move {
            let _running = running;
            service.run_and_clean_up(request).await;
        });
        Ok(())
    }

    /// Runs the experiment and removes the database containers.
    async fn run_and_clean_up(&self, request: ExperimentRequest) {
        info!("Experiment started: {} repetitions", request.repetitions);
        match self.run(request).await {
            Ok(()) => info!("Experiment finished"),
            Err(err) => error!("Experiment failed: {err:?}"),
        }

        if let Err(err) = self.reset_service.reset().await {
            error!("Failed to reset after the experiment: {err:?}");
        }
    }

    /// Seeds the main database once, then shards and reshards it on every repetition.
    async fn run(&self, request: ExperimentRequest) -> AppResult<()> {
        self.reset_service.reset().await?;
        let base_name = self.report_service.current().await.name;

        self.seed_service.seed(request.seed).await?;

        for run in 1..=request.repetitions {
            info!("Repetition {run} of {}", request.repetitions);
            if run > 1 {
                self.reset_service.reset_shards().await?;
            }
            self.report_service.start_run(&base_name, run).await;
            self.shard_service.shard(request.sharding).await?;
            self.reshard_service
                .reshard(request.sharding, request.resharding)
                .await?;
            self.report_service.save_current().await?;
        }
        Ok(())
    }
}

/// Marks the experiment as finished when dropped.
struct RunningGuard(Arc<AtomicBool>);

impl Drop for RunningGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
