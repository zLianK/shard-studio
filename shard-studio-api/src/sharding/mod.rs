pub mod consistent_hash;
pub mod hash;
pub mod strategy;

use murmur3::murmur3_x64_128;

/// Hashes a value with MurmurHash3, keeping the first 64 bits of the 128-bit variant.
pub fn murmur3(value: u64, seed: u32) -> u64 {
    murmur3_x64_128(&mut value.to_le_bytes().as_slice(), seed)
        .expect("reading from a slice cannot fail") as u64
}
