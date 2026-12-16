use crate::{
    error::{AppError, AppResult},
    model::{reshard_model::ReshardRequest, seed_model::SeedRequest, shard_model::ShardRequest},
};
use error_stack::bail;
use serde::Deserialize;

/// Parameters for experiment.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct ExperimentRequest {
    /// Parameters for seeding.
    pub seed: SeedRequest,
    /// Parameters for sharding.
    pub sharding: ShardRequest,
    /// Parameters for resharding.
    pub resharding: ReshardRequest,
    /// Times to repeat the experiment.
    pub repetitions: u32,
}

impl ExperimentRequest {
    /// Checks the validity of the experiment parameters.
    pub fn validate(&self) -> AppResult<()> {
        if self.repetitions == 0 {
            bail!(AppError::ExperimentError(
                "the number of repetitions must be at least 1".into()
            ));
        }
        self.sharding.validate()?;
        self.resharding.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(repetitions: u32) -> ExperimentRequest {
        let json = format!(
            r#"{{
                "seed": {{ "distribution": "zipfian", "n": 1000, "k": 50 }},
                "sharding": {{ "strategy": "hash", "shards": 4 }},
                "resharding": {{ "shards": 2 }},
                "repetitions": {repetitions}
            }}"#
        );
        serde_json::from_str(&json).unwrap()
    }

    #[test]
    fn request_is_deserialized() {
        let request = request(3);
        assert_eq!(request.seed.n, 1000);
        assert_eq!(request.sharding.shards, 4);
        assert_eq!(request.resharding.shards, 2);
        assert_eq!(request.repetitions, 3);
    }

    #[test]
    fn request_without_repetitions_is_rejected() {
        let json = r#"{
            "seed": { "distribution": "uniform", "n": 1, "k": 1 },
            "sharding": { "strategy": "hash", "shards": 2 },
            "resharding": { "shards": 1 }
        }"#;
        assert!(serde_json::from_str::<ExperimentRequest>(json).is_err());
    }

    #[test]
    fn request_without_resharding_is_rejected() {
        let json = r#"{
            "seed": { "distribution": "uniform", "n": 1, "k": 1 },
            "sharding": { "strategy": "hash", "shards": 2 },
            "repetitions": 1
        }"#;
        assert!(serde_json::from_str::<ExperimentRequest>(json).is_err());
    }

    #[test]
    fn repetitions_must_be_at_least_one() {
        assert!(request(0).validate().is_err());
        assert!(request(1).validate().is_ok());
        assert!(request(5).validate().is_ok());
    }
}
