//! Dimension primitives shared by the repository.

use std::num::NonZeroUsize;

use crate::CoreError;

/// A validated positive subsystem dimension.
///
/// Invariants:
/// - the stored value is strictly positive
/// - the value is stable for the life of the object
///
/// Canonical form:
/// - the canonical representation is the unique positive integer stored as a
///   `NonZeroUsize`
///
/// Complexity:
/// - construction is `O(1)`
/// - querying the value is `O(1)`
///
/// Panic safety:
/// - this type does not panic under normal construction or query paths
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Dimension(NonZeroUsize);

impl Dimension {
    /// Construct a validated subsystem dimension.
    pub fn new(value: usize) -> Result<Self, CoreError> {
        NonZeroUsize::new(value)
            .map(Self)
            .ok_or(CoreError::ZeroDimension)
    }

    /// Return the stored positive dimension.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0.get()
    }
}

/// A validated ordered list of subsystem dimensions.
///
/// Invariants:
/// - the list is non-empty
/// - every subsystem dimension is strictly positive
/// - elements are stored in canonical left-to-right subsystem order
///
/// Canonical form:
/// - an owned boxed slice of [`Dimension`] values in left-to-right subsystem
///   order
///
/// Complexity:
/// - validation is `O(n)` in the number of subsystems
/// - indexing and length queries are `O(1)`
/// - total-dimension computation is `O(n)`
///
/// Panic safety:
/// - construction validates all invariants and returns errors instead of
///   panicking
/// - query methods are panic-free
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SubsystemDims(Box<[Dimension]>);

impl SubsystemDims {
    /// Construct a canonical subsystem-dimension list.
    pub fn new(raw_dims: Vec<usize>) -> Result<Self, CoreError> {
        if raw_dims.is_empty() {
            return Err(CoreError::EmptySubsystems);
        }

        let dims = raw_dims
            .into_iter()
            .map(Dimension::new)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self(dims.into_boxed_slice()))
    }

    /// Return the number of subsystems.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Return whether the list is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Iterate over subsystem dimensions in canonical left-to-right order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = Dimension> + '_ {
        self.0.iter().copied()
    }

    /// Return the total Hilbert-space dimension as a checked product.
    pub fn total_dimension(&self) -> Result<usize, CoreError> {
        self.iter().try_fold(1usize, |acc, dim| {
            acc.checked_mul(dim.get())
                .ok_or(CoreError::DimensionProductOverflow)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Dimension, SubsystemDims};
    use crate::CoreError;

    #[test]
    fn dimension_rejects_zero() {
        assert_eq!(Dimension::new(0), Err(CoreError::ZeroDimension));
    }

    #[test]
    fn subsystem_dims_preserve_left_to_right_order() -> Result<(), CoreError> {
        let dims = SubsystemDims::new(vec![2, 3, 5])?;
        let collected = dims.iter().map(Dimension::get).collect::<Vec<_>>();
        assert_eq!(collected, vec![2, 3, 5]);
        assert_eq!(dims.total_dimension()?, 30);
        Ok(())
    }
}
