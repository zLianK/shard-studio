use crate::model::{
    reshard_model::ReshardRequest,
    seed_model::{Distribution, SeedRequest},
    shard_model::{ShardRequest, ShardingAlgorithm},
};
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Prefix of the name of every experiment report.
const REPORT_NAME_PREFIX: &str = "shard-studio-experiment";

/// Report of a single experiment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub name: String,
    pub seeding: Option<SeedingReport>,
    pub sharding: Option<ShardingReport>,
    pub resharding: Option<ReshardingReport>,
}

impl Report {
    /// Creates the empty report of a new experiment, named after the current timestamp.
    pub fn new() -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let name = format!("{REPORT_NAME_PREFIX}-{timestamp}");
        Self {
            name,
            seeding: None,
            sharding: None,
            resharding: None,
        }
    }
}

/// Converts a duration to seconds.
fn duration_to_secs(duration: Duration) -> f64 {
    duration.as_millis() as f64 / 1000.0
}

/// Data collected in the seeding stage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedingReport {
    pub distribution: Distribution,
    pub duration_secs: f64,
    pub key_histogram: Vec<KeyFrequency>,
    pub data_bytes: u64,
}

impl SeedingReport {
    /// Creates the report of the seeding stage.
    pub fn new(request: &SeedRequest) -> Self {
        Self {
            distribution: request.distribution,
            duration_secs: 0.0,
            key_histogram: Vec::new(),
            data_bytes: 0,
        }
    }

    /// Sets the number of rows stored under each key.
    pub fn key_histogram(mut self, key_histogram: Vec<KeyFrequency>) -> Self {
        self.key_histogram = key_histogram;
        self
    }

    /// Sets the size of the inserted rows.
    pub fn data_bytes(mut self, data_bytes: u64) -> Self {
        self.data_bytes = data_bytes;
        self
    }

    /// Sets the time taken to insert the rows.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration_secs = duration_to_secs(duration);
        self
    }
}

/// Data collected in the sharding stage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShardingReport {
    pub strategy: ShardingAlgorithm,
    pub shards: u64,
    pub duration_secs: f64,
}

impl ShardingReport {
    /// Creates the report of the sharding stage.
    pub fn new(request: &ShardRequest) -> Self {
        Self {
            strategy: request.strategy,
            shards: request.shards,
            duration_secs: 0.0,
        }
    }

    /// Sets the time taken to distribute the rows.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration_secs = duration_to_secs(duration);
        self
    }
}

/// Data collected in the resharding stage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReshardingReport {
    pub shards: u64,
    pub duration_secs: f64,
    pub moved_rows: u64,
    pub moved_bytes: u64,
    pub shard_sizes: Vec<ShardSize>,
}

/// Size of the rows of a single shard around the resharding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShardSize {
    pub shard: String,
    pub sharding_bytes: u64,
    pub resharding_bytes: u64,
}

impl ReshardingReport {
    /// Creates the report of the resharding stage.
    pub fn new(request: &ReshardRequest) -> Self {
        Self {
            shards: request.shards,
            duration_secs: 0.0,
            moved_rows: 0,
            moved_bytes: 0,
            shard_sizes: Vec::new(),
        }
    }

    /// Sets the size of each shard. The shards missing from `sharding` were
    /// added by the resharding, so they were empty.
    pub fn shard_sizes(mut self, sharding: &[u64], resharding: &[u64]) -> Self {
        self.shard_sizes = resharding
            .iter()
            .enumerate()
            .map(|(index, &resharding_bytes)| ShardSize {
                shard: format!("shard {index}"),
                sharding_bytes: sharding.get(index).copied().unwrap_or(0),
                resharding_bytes,
            })
            .collect();
        self
    }

    /// Sets the number of rows moved between shards and their size.
    pub fn moved(mut self, rows: u64, bytes: u64) -> Self {
        self.moved_rows = rows;
        self.moved_bytes = bytes;
        self
    }

    /// Sets the time taken to move the rows.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration_secs = duration_to_secs(duration);
        self
    }
}

/// Number of rows stored under a single key.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyFrequency {
    pub key: i64,
    pub count: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn new_report_is_named_after_the_prefix_and_has_no_seeding() {
        let report = Report::new();
        assert!(report.name.starts_with(REPORT_NAME_PREFIX));
        assert!(report.seeding.is_none());
    }

    #[test]
    fn report_is_serialized_with_the_shape_read_by_the_dashboards() {
        let report = Report {
            name: "experiment".into(),
            seeding: Some(SeedingReport {
                distribution: Distribution::Uniform,
                duration_secs: 1.234,
                key_histogram: vec![KeyFrequency { key: 1, count: 3 }],
                data_bytes: 6090,
            }),
            sharding: Some(ShardingReport {
                strategy: ShardingAlgorithm::Hash,
                shards: 4,
                duration_secs: 0.5,
            }),
            resharding: Some(ReshardingReport {
                shards: 2,
                duration_secs: 0.25,
                moved_rows: 10,
                moved_bytes: 2030,
                shard_sizes: vec![ShardSize {
                    shard: "shard 0".into(),
                    sharding_bytes: 4060,
                    resharding_bytes: 2030,
                }],
            }),
        };

        assert_eq!(
            serde_json::to_value(&report).unwrap(),
            json!({
                "name": "experiment",
                "seeding": {
                    "distribution": "UNIFORM",
                    "duration_secs": 1.234,
                    "key_histogram": [{ "key": 1, "count": 3 }],
                    "data_bytes": 6090,
                },
                "sharding": { "strategy": "HASH", "shards": 4, "duration_secs": 0.5 },
                "resharding": {
                    "shards": 2,
                    "duration_secs": 0.25,
                    "moved_rows": 10,
                    "moved_bytes": 2030,
                    "shard_sizes": [
                        { "shard": "shard 0", "sharding_bytes": 4060, "resharding_bytes": 2030 },
                    ],
                },
            })
        );
    }

    #[test]
    fn stages_not_run_yet_are_serialized_as_null() {
        let value = serde_json::to_value(Report::new()).unwrap();
        assert!(value["seeding"].is_null());
        assert!(value["sharding"].is_null());
        assert!(value["resharding"].is_null());
    }

    #[test]
    fn sharding_report_keeps_the_parameters_of_the_request() {
        let request = ShardRequest {
            strategy: ShardingAlgorithm::Hash,
            shards: 3,
        };

        let report = ShardingReport::new(&request).duration(Duration::from_millis(1500));

        assert!(matches!(report.strategy, ShardingAlgorithm::Hash));
        assert_eq!(report.shards, 3);
        assert_eq!(report.duration_secs, 1.5);
    }

    #[test]
    fn added_shards_are_empty_in_the_sharding() {
        let request = ReshardRequest { shards: 1 };

        let report = ReshardingReport::new(&request).shard_sizes(&[300], &[200, 100]);

        let sizes: Vec<_> = report
            .shard_sizes
            .iter()
            .map(|size| {
                (
                    size.shard.as_str(),
                    size.sharding_bytes,
                    size.resharding_bytes,
                )
            })
            .collect();
        assert_eq!(sizes, [("shard 0", 300, 200), ("shard 1", 0, 100)]);
    }

    #[test]
    fn duration_is_reported_in_seconds_with_milliseconds() {
        assert_eq!(duration_to_secs(Duration::from_micros(1_234_999)), 1.234);
        assert_eq!(duration_to_secs(Duration::from_millis(7)), 0.007);
        assert_eq!(duration_to_secs(Duration::ZERO), 0.0);
    }
}
