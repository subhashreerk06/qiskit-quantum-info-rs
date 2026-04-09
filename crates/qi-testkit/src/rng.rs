//! Deterministic RNG helpers for tests and benchmarks.

use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;

/// A deterministic seed value for repository-wide randomized tests.
///
/// Invariants:
/// - the stored `u64` is used verbatim to derive a reproducible RNG state
///
/// Canonical form:
/// - the canonical representation is the exact `u64` seed value
///
/// Complexity:
/// - copying and comparison are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seed(u64);

impl Seed {
    /// Construct a seed from a fixed integer value.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Return the raw seed value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A deterministic ChaCha-based RNG wrapper for tests and benchmarks.
///
/// Invariants:
/// - the internal RNG state is derived only from the associated [`Seed`]
/// - repeated construction from the same seed yields identical output streams
///
/// Canonical form:
/// - the canonical representation is the unique `ChaCha8Rng` state seeded from
///   the stored [`Seed`]
///
/// Complexity:
/// - construction is `O(1)`
/// - number generation is `O(1)` per draw
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone)]
pub struct DeterministicRng {
    seed: Seed,
    rng: ChaCha8Rng,
}

impl DeterministicRng {
    /// Construct a deterministic RNG from a fixed seed.
    #[must_use]
    pub fn new(seed: Seed) -> Self {
        Self {
            seed,
            rng: ChaCha8Rng::seed_from_u64(seed.get()),
        }
    }

    /// Return the seed used to initialize the RNG.
    #[must_use]
    pub const fn seed(&self) -> Seed {
        self.seed
    }

    /// Draw the next `u64` from the deterministic stream.
    pub fn next_u64(&mut self) -> u64 {
        self.rng.next_u64()
    }
}

#[cfg(test)]
mod tests {
    use super::{DeterministicRng, Seed};

    #[test]
    fn deterministic_rng_repeats_for_same_seed() {
        let seed = Seed::new(7);
        let mut left = DeterministicRng::new(seed);
        let mut right = DeterministicRng::new(seed);
        assert_eq!(left.next_u64(), right.next_u64());
        assert_eq!(left.next_u64(), right.next_u64());
    }
}
