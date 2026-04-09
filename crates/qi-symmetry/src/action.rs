//! Symmetry descriptors.

/// A symmetry family relevant to canonicalization.
///
/// Invariants:
/// - every variant names a valid symmetry family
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
pub enum SymmetryClass {
    /// Permutations of subsystems.
    Permutation,
    /// Local phase transformations.
    LocalPhase,
}

/// A narrow symmetry-action descriptor.
///
/// Invariants:
/// - `subsystems` counts the logical subsystems the action addresses
/// - `class` identifies the family without implying a concrete algorithm
///
/// Canonical form:
/// - the pair `(class, subsystems)` exactly as stored
///
/// Complexity:
/// - construction and queries are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SymmetryAction {
    class: SymmetryClass,
    subsystems: usize,
}

impl SymmetryAction {
    /// Construct a symmetry action descriptor.
    #[must_use]
    pub const fn new(class: SymmetryClass, subsystems: usize) -> Self {
        Self { class, subsystems }
    }

    /// Return the symmetry class.
    #[must_use]
    pub const fn class(self) -> SymmetryClass {
        self.class
    }

    /// Return the addressed subsystem count.
    #[must_use]
    pub const fn subsystems(self) -> usize {
        self.subsystems
    }
}

#[cfg(test)]
mod tests {
    use super::{SymmetryAction, SymmetryClass};

    #[test]
    fn action_round_trips() {
        let action = SymmetryAction::new(SymmetryClass::Permutation, 4);
        assert_eq!(action.class(), SymmetryClass::Permutation);
        assert_eq!(action.subsystems(), 4);
    }
}
