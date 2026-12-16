use crate::error::{AppError, AppResult};
use error_stack::bail;
use serde::{Deserialize, Serialize};

const MIN_SHARDS: u64 = 2;
pub const MAX_SHARDS: u64 = 16;

/// The strategy used to decide which shard each row is written to.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ShardingAlgorithm {
    #[serde(rename(serialize = "HASH", deserialize = "hash"))]
    Hash,
    #[serde(rename(serialize = "CONSISTENT_HASH", deserialize = "consistent_hash"))]
    ConsistentHash,
}

/// Parameters for sharding.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct ShardRequest {
    /// Strategy used to assign rows to shards.
    pub strategy: ShardingAlgorithm,
    /// Number of shard instances.
    pub shards: u64,
}

impl ShardRequest {
    /// Checks that the number of shards is within the limits.
    pub fn validate(&self) -> AppResult<()> {
        if !(MIN_SHARDS..=MAX_SHARDS).contains(&self.shards) {
            bail!(AppError::ShardingError(format!(
                "the number of shards must be between {MIN_SHARDS} and {MAX_SHARDS}"
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_of_shards_must_be_within_limits() {
        let request = |shards| ShardRequest {
            strategy: ShardingAlgorithm::Hash,
            shards,
        };
        assert!(request(MIN_SHARDS - 1).validate().is_err());
        assert!(request(MIN_SHARDS).validate().is_ok());
        assert!(request(MAX_SHARDS).validate().is_ok());
        assert!(request(MAX_SHARDS + 1).validate().is_err());
    }

    #[test]
    fn hash_is_deserialized() {
        let json = r#"{"strategy":"hash","shards":3}"#;
        let request: ShardRequest = serde_json::from_str(json).unwrap();
        assert!(matches!(request.strategy, ShardingAlgorithm::Hash));
        assert_eq!(request.shards, 3);
    }

    #[test]
    fn hash_is_serialized_in_uppercase() {
        let json = serde_json::to_string(&ShardingAlgorithm::Hash).unwrap();
        assert_eq!(json, r#""HASH""#);
    }

    #[test]
    fn consistent_hash_is_deserialized() {
        let json = r#"{"strategy":"consistent_hash","shards":3}"#;
        let request: ShardRequest = serde_json::from_str(json).unwrap();
        assert!(matches!(
            request.strategy,
            ShardingAlgorithm::ConsistentHash
        ));
    }

    #[test]
    fn consistent_hash_is_serialized_in_uppercase() {
        let json = serde_json::to_string(&ShardingAlgorithm::ConsistentHash).unwrap();
        assert_eq!(json, r#""CONSISTENT_HASH""#);
    }

    #[test]
    fn unknown_strategy_is_rejected() {
        let request = serde_json::from_str::<ShardRequest>(r#"{"strategy":"range","shards":3}"#);
        assert!(request.is_err());
    }
}
