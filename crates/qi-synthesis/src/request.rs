//! Synthesis request descriptors.

use std::num::NonZeroUsize;

use thiserror::Error;

/// The family of object a synthesis routine targets.
///
/// Invariants:
/// - every variant names a supported synthesis domain
///
/// Canonical form:
/// - variants are canonical by construction
///
/// Complexity:
/// - copying and comparison are `O(1)`
///
/// Panic safety:
/// - this enum is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SynthesisTarget {
    /// Clifford-family synthesis.
    Clifford,
    /// Dense linear-operator synthesis.
    LinearOperator,
}

/// Errors emitted by synthesis request validation.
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
pub enum SynthesisError {
    /// A zero maximum-qubit budget was requested.
    #[error("max qubits must be strictly positive")]
    ZeroMaxQubits,
}

/// A validated synthesis request descriptor.
///
/// Invariants:
/// - `max_qubits` is strictly positive
/// - `target` identifies the synthesis family explicitly
///
/// Canonical form:
/// - the pair `(target, max_qubits)` exactly as stored
///
/// Complexity:
/// - construction and queries are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SynthesisRequest {
    target: SynthesisTarget,
    max_qubits: NonZeroUsize,
}

impl SynthesisRequest {
    /// Construct a validated synthesis request.
    pub fn new(target: SynthesisTarget, max_qubits: usize) -> Result<Self, SynthesisError> {
        let max_qubits = NonZeroUsize::new(max_qubits).ok_or(SynthesisError::ZeroMaxQubits)?;
        Ok(Self { target, max_qubits })
    }

    /// Return the synthesis target family.
    #[must_use]
    pub const fn target(self) -> SynthesisTarget {
        self.target
    }

    /// Return the maximum qubit budget.
    #[must_use]
    pub const fn max_qubits(self) -> usize {
        self.max_qubits.get()
    }
}

#[cfg(test)]
mod tests {
    use super::{SynthesisError, SynthesisRequest, SynthesisTarget};

    #[test]
    fn synthesis_request_rejects_zero_budget() {
        assert_eq!(
            SynthesisRequest::new(SynthesisTarget::Clifford, 0),
            Err(SynthesisError::ZeroMaxQubits)
        );
    }
}
