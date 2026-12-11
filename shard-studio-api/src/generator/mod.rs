use crate::generator::strategy::DistributionStrategy;
use rand::{
    Rng, SeedableRng,
    rngs::{SmallRng, StdRng},
};
use serde::{Deserialize, Serialize};

pub mod hotspot;
pub mod strategy;
pub mod uniform;
pub mod zipfian;

/// Seed of the random keys.
const KEY_SEED: u64 = 42;

/// Seed of the random text.
const TEXT_SEED: u64 = KEY_SEED + 1;
/// The size, in bytes, of the text of every data object.
const TEXT_SIZE: usize = 200;

/// A data object that represents a single unit of data in the system.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataObject {
    pub id: u64,
    pub text: String,
}

impl DataObject {
    #[cfg(test)]
    pub fn new(id: u64, text: &str) -> Self {
        let text = text.to_string();
        Self { id, text }
    }

    /// Returns the bytes of the data object as a line of
    /// the database COPY text format.
    pub fn into_row(&self) -> Vec<u8> {
        format!("{}\t{}\n", self.id, self.text).into_bytes()
    }
}

/// A data generator that uses a distribution strategy
/// to generate data objects.
pub struct DataGenerator<T: DistributionStrategy> {
    strategy: T,
    key_rng: StdRng,
    text_rng: SmallRng,
}

impl<T: DistributionStrategy> DataGenerator<T> {
    pub fn new(strategy: T) -> Self {
        let key_rng = StdRng::seed_from_u64(KEY_SEED);
        let text_rng = SmallRng::seed_from_u64(TEXT_SEED);
        Self {
            strategy,
            key_rng,
            text_rng,
        }
    }

    /// Generates a data object using the distribution strategy.
    pub fn generate(&mut self) -> DataObject {
        let id = self.strategy.next(&mut self.key_rng);
        let text = self.random_text();
        DataObject { id, text }
    }

    /// Draws all the bytes of the text at once
    fn random_text(&mut self) -> String {
        let mut bytes = [0; TEXT_SIZE];
        self.text_rng.fill_bytes(&mut bytes);
        bytes
            .iter()
            .map(|byte| char::from(b'a' + byte % 26))
            .collect()
    }
}

#[cfg(test)]
pub mod test {
    use super::*;
    use crate::generator::hotspot::HotspotStrategy;
    use crate::generator::uniform::UniformStrategy;
    use crate::generator::zipfian::ZipfianStrategy;

    #[test]
    fn row_is_a_tab_separated_line() {
        let object = DataObject::new(7, "abc");
        assert_eq!(object.into_row(), b"7\tabc\n");
    }

    #[test]
    fn generate_zipfian_test() {
        let number_of_elements = 1000;

        let strategy = ZipfianStrategy::new(number_of_elements).unwrap();
        let mut generator = DataGenerator::new(strategy);

        for _ in 0..number_of_elements {
            let data = generator.generate();
            assert_eq!(data.text.len(), TEXT_SIZE);
            assert!(data.id >= 1 && data.id <= number_of_elements);
        }
    }

    #[test]
    fn generate_uniform_test() {
        let number_of_elements = 1000;

        let strategy = UniformStrategy::new(number_of_elements).unwrap();
        let mut generator = DataGenerator::new(strategy);

        for _ in 0..number_of_elements {
            let data = generator.generate();
            assert_eq!(data.text.len(), TEXT_SIZE);
            assert!(data.id >= 1 && data.id <= number_of_elements);
        }
    }

    #[test]
    fn generate_hotspot_test() {
        let number_of_elements = 10_000;
        let k = 1000;

        let strategy = HotspotStrategy::new(k).unwrap();
        let mut generator = DataGenerator::new(strategy);

        let mut hot = 0;
        for _ in 0..number_of_elements {
            let data = generator.generate();
            assert_eq!(data.text.len(), TEXT_SIZE);
            assert!(data.id >= 1 && data.id <= k);
            if data.id <= k / 5 {
                hot += 1;
            }
        }
        let ratio = hot as f64 / number_of_elements as f64;
        assert!((0.78..=0.82).contains(&ratio), "hot ratio was {ratio}");
    }

    #[test]
    fn every_generator_generates_the_same_data() {
        let data = || {
            let strategy = ZipfianStrategy::new(100).unwrap();
            let mut generator = DataGenerator::new(strategy);
            (0..50)
                .map(|_| generator.generate())
                .map(|object| (object.id, object.text))
                .collect::<Vec<_>>()
        };

        assert_eq!(data(), data());
    }

    #[test]
    fn text_is_random_and_safe_for_copy() {
        let strategy = UniformStrategy::new(100).unwrap();
        let mut generator = DataGenerator::new(strategy);

        let first = generator.generate().text;
        let second = generator.generate().text;

        assert_ne!(first, second);
        assert!(first.bytes().all(|byte| byte.is_ascii_lowercase()));
    }

    #[test]
    fn zipfian_concentrates_rows_on_the_first_keys() {
        let strategy = ZipfianStrategy::new(1000).unwrap();
        let mut generator = DataGenerator::new(strategy);

        let mut first = 0;
        let mut last = 0;
        for _ in 0..10_000 {
            match generator.generate().id {
                1 => first += 1,
                1000 => last += 1,
                _ => {}
            }
        }
        assert!(first > last * 10);
    }

    #[test]
    fn strategies_reject_an_empty_key_space() {
        assert!(UniformStrategy::new(0).is_err());
        assert!(ZipfianStrategy::new(0).is_err());
        assert!(HotspotStrategy::new(0).is_err());
    }
}
