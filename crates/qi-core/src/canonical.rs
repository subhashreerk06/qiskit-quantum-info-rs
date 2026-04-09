//! Canonical ordering policy descriptors.

use crate::error::QiError;

/// Repository-wide canonical ordering policies.
///
/// Invariants:
/// - each variant names a stable canonicalization rule used by `qi-core`
/// - the enum does not imply that arbitrary Rust `Ord` implementations are
///   valid for mathematical objects
///
/// Canonical form:
/// - variants are canonical by construction
///
/// Complexity:
/// - copying and comparison are `O(1)`
/// - policy checks delegated through helper methods are linear in the checked
///   slice length
///
/// Panic safety:
/// - this enum and its helper methods are panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CanonicalOrd {
    /// Subsystems are stored and traversed in declared left-to-right order.
    SubsystemLeftToRight,
    /// Integer indices are stored in strictly ascending order without
    /// duplicates.
    IndexAscendingDistinct,
    /// Phase residues are normalized to the least non-negative residue modulo
    /// the wrapper's modulus.
    LeastNonNegativePhaseResidue,
}

impl CanonicalOrd {
    /// Validate that `indices` are in canonical strictly ascending order.
    pub fn validate_indices(self, indices: &[u32]) -> Result<(), QiError> {
        match self {
            Self::IndexAscendingDistinct => crate::qargs::validate_raw_qargs(indices),
            Self::SubsystemLeftToRight | Self::LeastNonNegativePhaseResidue => Ok(()),
        }
    }

    /// Return whether `indices` satisfy this canonical ordering policy.
    #[must_use]
    pub fn is_canonical_indices(self, indices: &[u32]) -> bool {
        self.validate_indices(indices).is_ok()
    }
}
