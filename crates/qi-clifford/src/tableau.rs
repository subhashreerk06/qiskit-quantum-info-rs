//! Tableau-facing qubit counts.

use std::num::NonZeroUsize;

use thiserror::Error;

/// Errors emitted by Clifford-specific validation.
///
/// Invariants:
/// - every variant corresponds to a stable validation failure category
///
/// Canonical form:
/// - the canonical representation is the exact enum discriminant
///
/// Complexity:
/// - copying and comparison are `O(1)`
///
/// Panic safety:
/// - this enum is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CliffordError {
    /// A zero-qubit tableau width was requested.
    #[error("tableau width must be at least one qubit")]
    ZeroQubitCount,
}

/// A validated non-zero qubit count for tableau-like structures.
///
/// Invariants:
/// - the count is strictly positive
/// - the count refers to qubits, not arbitrary subsystem dimensions
///
/// Canonical form:
/// - the unique positive integer stored as a `NonZeroUsize`
///
/// Complexity:
/// - construction and queries are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TableauWidth(NonZeroUsize);

impl TableauWidth {
    /// Construct a validated tableau width.
    pub fn new(value: usize) -> Result<Self, CliffordError> {
        NonZeroUsize::new(value)
            .map(Self)
            .ok_or(CliffordError::ZeroQubitCount)
    }

    /// Return the number of qubits.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0.get()
    }
}

#[cfg(test)]
mod tests {
    use super::{CliffordError, TableauWidth};

    #[test]
    fn tableau_width_rejects_zero() {
        assert_eq!(TableauWidth::new(0), Err(CliffordError::ZeroQubitCount));
    }
}
