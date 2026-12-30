use crate::{
    error::AppResult,
    model::{
        report_model::ReshardingReport, reshard_model::ReshardRequest, shard_model::ShardRequest,
    },
    repository::{PostgresRepository, delete::BulkDelete},
    service::{
        cluster_service::ClusterService,
        report_service::ReportService,
        shard_service::{BATCH_SIZE, begin_writes, build_strategy, commit_writes},
    },
    sharding::strategy::ShardingStrategy,
};
use std::{sync::Arc, time::Instant};
use tracing::info;

/// Service responsible for handling resharding operations.
#[derive(Debug, Clone)]
pub struct ReshardService {
    cluster_service: Arc<ClusterService>,
    report_service: Arc<ReportService>,
}

impl ReshardService {
    pub fn new(cluster_service: Arc<ClusterService>, report_service: Arc<ReportService>) -> Self {
        Self {
            cluster_service,
            report_service,
        }
    }

    /// Handles the resharding request. Adds shards to the running ones and
    /// moves only the rows whose shard changes, keeping the sharding strategy.
    pub async fn reshard(
        &self,
        sharding: ShardRequest,
        resharding: ReshardRequest,
    ) -> AppResult<()> {
        let new_sharding = with_added_shards(sharding, resharding);
        let strategy = build_strategy(&new_sharding)?;
        let shards = self
            .cluster_service
            .add_shards(resharding.shards as usize)
            .await?;
        info!(
            "Resharding from {} to {} shards",
            sharding.shards, new_sharding.shards
        );

        let sharding_sizes = shard_sizes(&shards[..sharding.shards as usize]).await?;

        let started = Instant::now();
        let moved = redistribute_rows(&shards, sharding.shards as usize, strategy.as_ref()).await?;
        let elapsed = started.elapsed();
        let resharding_sizes = shard_sizes(&shards).await?;

        info!("Moved {} data objects between shards", moved.rows);

        let resharding = ReshardingReport::new(&resharding)
            .moved(moved.rows, moved.bytes)
            .shard_sizes(&sharding_sizes, &resharding_sizes)
            .duration(elapsed);
        self.report_service.set_resharding(resharding).await;
        Ok(())
    }
}

/// Returns the size of the rows of each shard.
async fn shard_sizes(shards: &[PostgresRepository]) -> AppResult<Vec<u64>> {
    let mut sizes = Vec::with_capacity(shards.len());
    for shard in shards {
        sizes.push(shard.data_bytes().await?);
    }
    Ok(sizes)
}

/// Amount of data moved between shards.
#[derive(Debug, Default)]
struct Moved {
    rows: u64,
    bytes: u64,
}

/// Moves the rows of the first `previous` shards that the strategy now
/// assigns to another one, reading them in batches. The deletes are committed
/// only after the copies, so no row is lost if a copy fails. Returns the
/// amount of data moved.
async fn redistribute_rows(
    shards: &[PostgresRepository],
    previous: usize,
    strategy: &dyn ShardingStrategy,
) -> AppResult<Moved> {
    let mut writes = begin_writes(shards).await?;
    let mut deletes = begin_deletes(&shards[..previous]).await?;

    let mut moved = Moved::default();
    for (current, (shard, delete)) in shards.iter().zip(&mut deletes).enumerate() {
        let mut last_row_id = 0;
        loop {
            let batch = shard.fetch_batch(last_row_id, BATCH_SIZE).await?;
            let Some((row_id, _)) = batch.last() else {
                break;
            };
            last_row_id = *row_id;

            let mut row_ids = Vec::new();
            for (row_id, object) in batch {
                let destination = strategy.shard_for(object.id);
                if destination != current {
                    moved.bytes += writes[destination].add(object).await?;
                    row_ids.push(row_id);
                }
            }
            delete.add(&row_ids).await?;
            moved.rows += row_ids.len() as u64;
        }
    }

    commit_writes(writes).await?;
    commit_deletes(deletes).await?;
    Ok(moved)
}

/// Starts a bulk delete on each shard.
async fn begin_deletes(shards: &[PostgresRepository]) -> AppResult<Vec<BulkDelete>> {
    let mut deletes = Vec::with_capacity(shards.len());
    for shard in shards {
        deletes.push(shard.bulk_delete().await?);
    }
    Ok(deletes)
}

/// Commits the deletes, one after the other.
async fn commit_deletes(deletes: Vec<BulkDelete>) -> AppResult<()> {
    for delete in deletes {
        delete.commit().await?;
    }
    Ok(())
}

/// Returns the sharding that results from adding the new shards.
fn with_added_shards(sharding: ShardRequest, resharding: ReshardRequest) -> ShardRequest {
    ShardRequest {
        shards: sharding.shards + resharding.shards,
        ..sharding
    }
}
