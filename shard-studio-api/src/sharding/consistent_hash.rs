use crate::{
    error::{AppError, AppResult},
    sharding::{murmur3, strategy::ShardingStrategy},
};
use error_stack::bail;

/// Number of virtual nodes placed on the ring for each shard.
const VIRTUAL_NODES: u64 = 150;

/// Seed for the ring points, so they don't coincide with the key hashes.
const RING_SEED: u32 = 1;

/// A sharding strategy that maps each key to the next point on a hash ring.
pub struct ConsistentHashStrategy {
    /// Ring points, sorted by hash.
    ring: Vec<(u64, usize)>,
}

impl ConsistentHashStrategy {
    /// Creates a strategy over `shard_count` shards.
    pub fn new(shard_count: u64) -> AppResult<Self> {
        if shard_count <= 1 {
            bail!(AppError::ShardingError(
                "the number of shards must be at least 2".into()
            ));
        }

        let mut ring: Vec<(u64, usize)> = (0..shard_count)
            .flat_map(|shard| {
                (0..VIRTUAL_NODES).map(move |node| {
                    let point = murmur3((shard << 32) | node, RING_SEED);
                    (point, shard as usize)
                })
            })
            .collect();
        ring.sort_unstable();

        Ok(Self { ring })
    }
}

impl ShardingStrategy for ConsistentHashStrategy {
    fn shard_for(&self, key: u64) -> usize {
        let hash = murmur3(key, 0);
        let index = self.ring.partition_point(|&(point, _)| point < hash);
        self.ring[index % self.ring.len()].1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn less_than_two_shards_is_rejected() {
        assert!(ConsistentHashStrategy::new(0).is_err());
        assert!(ConsistentHashStrategy::new(1).is_err());
        assert!(ConsistentHashStrategy::new(2).is_ok());
    }

    #[test]
    fn sequential_keys_are_spread_reasonably() {
        let shards = 4;
        let keys = 20_000u64;
        let strategy = ConsistentHashStrategy::new(shards).unwrap();

        let mut counts = vec![0u64; shards as usize];
        for key in 1..=keys {
            counts[strategy.shard_for(key)] += 1;
        }

        let expected = keys / shards;
        for count in counts {
            assert!(count > expected * 6 / 10 && count < expected * 14 / 10);
        }
    }

    #[test]
    fn shard_is_deterministic_and_in_range() {
        let strategy = ConsistentHashStrategy::new(4).unwrap();
        for key in (1..=1000).chain([u64::MAX]) {
            let shard = strategy.shard_for(key);
            assert!(shard < 4);
            assert_eq!(shard, strategy.shard_for(key));
        }
    }

    #[test]
    fn same_key_goes_to_the_same_shard_in_any_instance() {
        let first = ConsistentHashStrategy::new(8).unwrap();
        let second = ConsistentHashStrategy::new(8).unwrap();
        for key in [1, 42, 1_000_000, u64::MAX] {
            assert_eq!(first.shard_for(key), second.shard_for(key));
        }
    }

    #[test]
    fn every_shard_receives_rows() {
        let strategy = ConsistentHashStrategy::new(16).unwrap();
        let mut used = [false; 16];
        for key in 1..=2000 {
            used[strategy.shard_for(key)] = true;
        }
        assert!(used.iter().all(|&shard| shard));
    }

    #[test]
    fn small_keys_are_not_all_on_the_first_shard() {
        let strategy = ConsistentHashStrategy::new(4).unwrap();
        assert!((1..VIRTUAL_NODES).any(|key| strategy.shard_for(key) != 0));
    }

    #[test]
    fn adding_a_shard_only_moves_keys_to_the_new_shard() {
        let before = ConsistentHashStrategy::new(4).unwrap();
        let after = ConsistentHashStrategy::new(5).unwrap();
        let keys = 20_000u64;

        let mut moved = 0u64;
        for key in 1..=keys {
            let (old, new) = (before.shard_for(key), after.shard_for(key));
            if old != new {
                assert_eq!(new, 4, "key {key} moved between old shards");
                moved += 1;
            }
        }

        // Ideally 1/5 of the keys move.
        let expected = keys / 5;
        assert!(moved > expected * 6 / 10 && moved < expected * 14 / 10);
    }
}
