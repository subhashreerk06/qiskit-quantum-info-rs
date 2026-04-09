//! Operator shape descriptors.

use qi_core::SubsystemDims;

/// A validated operator domain/codomain signature.
///
/// Invariants:
/// - `input` and `output` are individually valid canonical subsystem-dimension
///   lists
/// - subsystem ordering inside each list is left-to-right
///
/// Canonical form:
/// - a pair of owned [`SubsystemDims`] values without implicit reordering
///
/// Complexity:
/// - construction is `O(1)` after input validation
/// - square checks are `O(n)` through dimension-product queries
///
/// Panic safety:
/// - methods return boolean or owned values and do not panic
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorSignature {
    input: SubsystemDims,
    output: SubsystemDims,
}

impl OperatorSignature {
    /// Construct an operator signature from validated input and output
    /// dimensions.
    #[must_use]
    pub fn new(input: SubsystemDims, output: SubsystemDims) -> Self {
        Self { input, output }
    }

    /// Return the input subsystem dimensions.
    #[must_use]
    pub fn input(&self) -> &SubsystemDims {
        &self.input
    }

    /// Return the output subsystem dimensions.
    #[must_use]
    pub fn output(&self) -> &SubsystemDims {
        &self.output
    }

    /// Return whether the operator is square in total dimension.
    pub fn is_square(&self) -> Result<bool, qi_core::CoreError> {
        Ok(self.input.total_dimension()? == self.output.total_dimension()?)
    }
}

#[cfg(test)]
mod tests {
    use super::OperatorSignature;
    use qi_core::{CoreError, SubsystemDims};

    #[test]
    fn operator_square_query_matches_total_dimension() -> Result<(), CoreError> {
        let input = SubsystemDims::new(vec![2, 3])?;
        let output = SubsystemDims::new(vec![6])?;
        let signature = OperatorSignature::new(input, output);
        assert!(signature.is_square()?);
        Ok(())
    }
}
