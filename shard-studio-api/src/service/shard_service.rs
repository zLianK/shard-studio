use crate::{
    error::AppResult,
    model::{
        report_model::ShardingReport,
        shard_model::{ShardRequest, ShardingAlgorithm},
    },
    repository::{PostgresRepository, write::BulkWrite},
    service::{cluster_service::ClusterService, report_service::ReportService},
    sharding::{
        consistent_hash::ConsistentHashStrategy, hash::HashStrategy, strategy::ShardingStrategy,
    },
};
use std::{sync::Arc, time::Instant};
use tracing::info;

/// Number of rows handled at a time while reading a database.
pub const BATCH_SIZE: usize = 1000;

/// Service responsible for handling sharding operations.
#[derive(Debug, Clone)]
pub struct ShardService {
    cluster_service: Arc<ClusterService>,
    report_service: Arc<ReportService>,
}

impl ShardService {
    pub fn new(cluster_service: Arc<ClusterService>, report_service: Arc<ReportService>) -> Self {
        Self {
            cluster_service,
            report_service,
        }
    }

    /// Handles the sharding request. Distributes the rows of the main
    /// database across the shards following the requested strategy.
    pub async fn shard(&self, request: ShardRequest) -> AppResult<()> {
        let strategy = build_strategy(&request)?;
        let main = self.cluster_service.main().await?;
        let shards = self
            .cluster_service
            .start_shards(request.shards as usize)
            .await?;
        info!(
            "Sharding with {:?} strategy over {} shards",
            request.strategy, request.shards
        );

        self.cluster_service.flush_to_disk().await?;

        let started = Instant::now();
        let moved = distribute_rows(&main, &shards, strategy.as_ref()).await?;
        let elapsed = started.elapsed();

        info!("Moved {} data objects to {} shards", moved, shards.len());

        let sharding = ShardingReport::new(&request).duration(elapsed);
        self.report_service.set_sharding(sharding).await;
        Ok(())
    }
}

/// Reads every row of the main database, in batches, and writes each one
/// to the shard chosen by the strategy. Each shard is written within a single
/// transaction, committed only after every row was written. Returns the
/// number of rows moved.
async fn distribute_rows(
    main: &PostgresRepository,
    shards: &[PostgresRepository],
    strategy: &dyn ShardingStrategy,
) -> AppResult<u64> {
    let mut writes = begin_writes(shards).await?;

    let mut rows = main.bulk_read().await?;
    let mut moved = 0;
    loop {
        let batch = rows.next_batch(BATCH_SIZE).await?;
        if batch.is_empty() {
            break;
        }
        moved += batch.len() as u64;

        for (_, object) in batch {
            writes[strategy.shard_for(object.id)].add(object).await?;
        }
    }

    commit_writes(writes).await?;

    Ok(moved)
}

/// Starts a bulk write into each shard.
pub async fn begin_writes(shards: &[PostgresRepository]) -> AppResult<Vec<BulkWrite>> {
    let mut writes = Vec::with_capacity(shards.len());
    for shard in shards {
        writes.push(shard.bulk_write().await?);
    }
    Ok(writes)
}

/// Commits the writes, one after the other.
pub async fn commit_writes(writes: Vec<BulkWrite>) -> AppResult<()> {
    for write in writes {
        write.commit().await?;
    }
    Ok(())
}

/// Builds the sharding strategy described by the request.
pub fn build_strategy(request: &ShardRequest) -> AppResult<Box<dyn ShardingStrategy>> {
    Ok(match request.strategy {
        ShardingAlgorithm::Hash => Box::new(HashStrategy::new(request.shards)?),
        ShardingAlgorithm::ConsistentHash => Box::new(ConsistentHashStrategy::new(request.shards)?),
    })
}
