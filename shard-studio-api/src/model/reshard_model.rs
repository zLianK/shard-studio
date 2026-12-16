use crate::{
    error::{AppError, AppResult},
    model::shard_model::MAX_SHARDS,
};
use error_stack::bail;
use serde::Deserialize;

/// Parameters for resharding.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct ReshardRequest {
    /// Number of shard instances added to the existing ones.
    pub shards: u64,
}

impl ReshardRequest {
    /// Checks that the number of new shards is within the limits.
    pub fn validate(&self) -> AppResult<()> {
        if !(1..=MAX_SHARDS).contains(&self.shards) {
            bail!(AppError::ShardingError(format!(
                "the number of new shards must be between 1 and {MAX_SHARDS}"
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_of_new_shards_must_be_within_limits() {
        let request = |shards| ReshardRequest { shards };
        assert!(request(0).validate().is_err());
        assert!(request(1).validate().is_ok());
        assert!(request(MAX_SHARDS).validate().is_ok());
        assert!(request(MAX_SHARDS + 1).validate().is_err());
    }
}
