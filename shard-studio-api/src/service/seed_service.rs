use crate::{
    error::AppResult,
    generator::{
        DataGenerator, hotspot::HotspotStrategy, strategy::DistributionStrategy,
        uniform::UniformStrategy, zipfian::ZipfianStrategy,
    },
    model::{
        report_model::SeedingReport,
        seed_model::{Distribution, SeedRequest},
    },
    repository::PostgresRepository,
    service::{cluster_service::ClusterService, report_service::ReportService},
};
use std::{sync::Arc, time::Instant};
use tracing::info;

/// Service responsible for handling seeding operations.
#[derive(Debug, Clone)]
pub struct SeedService {
    cluster_service: Arc<ClusterService>,
    report_service: Arc<ReportService>,
}

impl SeedService {
    pub fn new(cluster_service: Arc<ClusterService>, report_service: Arc<ReportService>) -> Self {
        Self {
            cluster_service,
            report_service,
        }
    }

    /// Handles the seeding request: `n` rows with ids in `1..=k`
    /// following the requested distribution.
    pub async fn seed(&self, request: SeedRequest) -> AppResult<()> {
        let repository = self
            .cluster_service
            .start_main(request.distribution)
            .await?;

        self.cluster_service.flush_to_disk().await?;

        let started = Instant::now();
        data_seeding(&repository, &request).await?;
        let elapsed = started.elapsed();

        let seeding = SeedingReport::new(&request)
            .key_histogram(repository.key_histogram().await?)
            .data_bytes(repository.data_bytes().await?)
            .duration(elapsed);
        self.report_service.set_seeding(seeding).await;

        Ok(())
    }
}

/// Inserts the rows described by the request into the repository.
async fn data_seeding(repository: &PostgresRepository, request: &SeedRequest) -> AppResult<()> {
    let SeedRequest { distribution, n, k } = *request;

    let strategy: Box<dyn DistributionStrategy> = match distribution {
        Distribution::Uniform => Box::new(UniformStrategy::new(k)?),
        Distribution::Zipfian => Box::new(ZipfianStrategy::new(k)?),
        Distribution::Hotspot => Box::new(HotspotStrategy::new(k)?),
    };

    let mut generator = DataGenerator::new(strategy);
    let mut write = repository.bulk_write().await?;
    for _ in 0..n {
        write.add(generator.generate()).await?;
    }
    write.commit().await?;

    info!("Seeded {} data objects into PostgreSQL", n);
    Ok(())
}
