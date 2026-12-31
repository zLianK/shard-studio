use crate::{
    docker::{
        create_and_start_container,
        postgres::PostgresContainer,
        remove_containers_with_prefix,
        utils::{
            container_name_main, container_name_shard, database_name_prefixes, shard_name_prefix,
        },
    },
    error::{AppError, AppResult},
    model::seed_model::Distribution,
    repository::PostgresRepository,
};
use error_stack::bail;
use tokio::sync::Mutex;
use tracing::info;

/// Databases of the current simulation.
#[derive(Debug, Default)]
struct Cluster {
    main: Option<PostgresRepository>,
    shards: Vec<PostgresRepository>,
}

/// Service responsible for starting the databases
/// of the simulation and for keeping them until
/// the simulation is reset.
#[derive(Debug)]
pub struct ClusterService {
    cluster: Mutex<Cluster>,
}

impl ClusterService {
    pub fn new() -> Self {
        Self {
            cluster: Mutex::new(Cluster::default()),
        }
    }

    /// Starts the main database and keeps it in the cluster.
    pub async fn start_main(&self, distribution: Distribution) -> AppResult<PostgresRepository> {
        let mut cluster = self.cluster.lock().await;
        if cluster.main.is_some() {
            bail!(AppError::ClusterError(
                "the main database is already running".into()
            ));
        }

        let container_name = container_name_main(distribution.name());
        let repository = start_repository(container_name).await?;
        cluster.main = Some(repository.clone());
        Ok(repository)
    }

    /// Returns the main database.
    pub async fn main(&self) -> AppResult<PostgresRepository> {
        match &self.cluster.lock().await.main {
            Some(repository) => Ok(repository.clone()),
            None => bail!(AppError::NoMainDatabase),
        }
    }

    /// Starts `count` shard databases and keeps them in the cluster.
    /// The position of each repository is the index of its shard.
    pub async fn start_shards(&self, count: usize) -> AppResult<Vec<PostgresRepository>> {
        let mut cluster = self.cluster.lock().await;
        if cluster.main.is_none() {
            bail!(AppError::NoMainDatabase);
        }
        if !cluster.shards.is_empty() {
            bail!(AppError::ClusterError(
                "the shards are already running".into()
            ));
        }

        append_shards(&mut cluster, count).await
    }

    /// Starts more shard databases next to the running ones.
    pub async fn add_shards(&self, count: usize) -> AppResult<Vec<PostgresRepository>> {
        let mut cluster = self.cluster.lock().await;
        if cluster.shards.is_empty() {
            bail!(AppError::ClusterError("the shards are not running".into()));
        }

        append_shards(&mut cluster, count).await
    }

    /// Writes the pending data of every running database to the disk.
    pub async fn flush_to_disk(&self) -> AppResult<()> {
        let cluster = self.cluster.lock().await;
        for repository in cluster.main.iter().chain(&cluster.shards) {
            repository.flush_to_disk().await?;
        }
        Ok(())
    }

    /// Closes the connections to every database, forgets them and
    /// removes the database containers.
    pub async fn reset(&self) -> AppResult<()> {
        let mut cluster = self.cluster.lock().await;
        if let Some(main) = cluster.main.take() {
            main.close().await;
        }
        close_shards(&mut cluster).await;
        for prefix in database_name_prefixes() {
            remove_containers_with_prefix(&prefix).await?;
        }
        Ok(())
    }

    /// Closes the connections to the shards, forgets them and
    /// removes their containers.
    pub async fn reset_shards(&self) -> AppResult<()> {
        let mut cluster = self.cluster.lock().await;
        close_shards(&mut cluster).await;
        remove_containers_with_prefix(&shard_name_prefix()).await
    }
}

/// Starts shard databases after the ones already in the cluster.
async fn append_shards(cluster: &mut Cluster, count: usize) -> AppResult<Vec<PostgresRepository>> {
    let first = cluster.shards.len();
    for index in first..first + count {
        let container_name = container_name_shard(index);
        let repository = start_repository(container_name).await?;
        cluster.shards.push(repository);
    }
    Ok(cluster.shards.clone())
}

/// Closes the connections to the shards and forgets them.
async fn close_shards(cluster: &mut Cluster) {
    for shard in std::mem::take(&mut cluster.shards) {
        shard.close().await;
    }
}

/// Starts a PostgreSQL container with the given name and returns a
/// repository connected to it, with the table already created.
async fn start_repository(name: String) -> AppResult<PostgresRepository> {
    let container = PostgresContainer::new(name);
    let host_port = container.host_port();
    let id = create_and_start_container(container).await?;

    info!("Started PostgreSQL container with ID: {}", id);

    let repository = PostgresRepository::connect(host_port).await?;
    repository.create_table().await?;

    Ok(repository)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn shards_cannot_be_added_before_the_sharding() {
        let service = ClusterService::new();
        let error = service.add_shards(1).await.unwrap_err();
        assert!(matches!(error.current_context(), AppError::ClusterError(_)));
    }

    #[tokio::test]
    async fn main_is_missing_before_the_seeding() {
        let service = ClusterService::new();
        let error = service.main().await.unwrap_err();
        assert!(matches!(error.current_context(), AppError::NoMainDatabase));
    }

    #[tokio::test]
    async fn shards_cannot_start_without_the_main_database() {
        let service = ClusterService::new();
        let error = service.start_shards(2).await.unwrap_err();
        assert!(matches!(error.current_context(), AppError::NoMainDatabase));
    }
}
