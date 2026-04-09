//! State descriptors.

use qi_core::SubsystemDims;

/// The high-level representation family for a state object.
///
/// Invariants:
/// - every variant names a valid state representation family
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
pub enum StateRepresentation {
    /// A pure statevector representation.
    Ket,
    /// A density-operator representation.
    DensityMatrix,
}

/// A validated state shape descriptor.
///
/// Invariants:
/// - `subsystems` is a valid left-to-right subsystem-dimension list
/// - `representation` names the stored representation family without hidden
///   coercions
///
/// Canonical form:
/// - the pair `(subsystems, representation)` exactly as stored
///
/// Complexity:
/// - construction is `O(1)` after `subsystems` validation
/// - queries are `O(1)`
///
/// Panic safety:
/// - this type does not panic during construction or querying
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateShape {
    subsystems: SubsystemDims,
    representation: StateRepresentation,
}

impl StateShape {
    /// Construct a state descriptor.
    #[must_use]
    pub fn new(subsystems: SubsystemDims, representation: StateRepresentation) -> Self {
        Self {
            subsystems,
            representation,
        }
    }

    /// Return the subsystem dimensions.
    #[must_use]
    pub fn subsystems(&self) -> &SubsystemDims {
        &self.subsystems
    }

    /// Return the representation family.
    #[must_use]
    pub const fn representation(&self) -> StateRepresentation {
        self.representation
    }
}

#[cfg(test)]
mod tests {
    use super::{StateRepresentation, StateShape};
    use qi_core::{CoreError, SubsystemDims};

    #[test]
    fn state_shape_preserves_representation() -> Result<(), CoreError> {
        let shape = StateShape::new(
            SubsystemDims::new(vec![3, 5])?,
            StateRepresentation::DensityMatrix,
        );
        assert_eq!(shape.representation(), StateRepresentation::DensityMatrix);
        assert_eq!(shape.subsystems().len(), 2);
        Ok(())
    }
}
