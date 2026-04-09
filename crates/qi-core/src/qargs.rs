//! Canonical qargs metadata.

use crate::canonical::CanonicalOrd;
use crate::dims::NumQubits;
use crate::error::QiError;
use crate::index::QubitIndex;
use crate::traits::{Canonicalize, PermuteQargs, Validate};

/// A validated canonical qargs list.
///
/// Invariants:
/// - indices are stored in strictly ascending order
/// - indices are unique
/// - the list may be empty, in which case it denotes the empty subsystem
///   selection
/// - bounds against a specific qubit count are validated only when requested
///
/// Canonical form:
/// - an owned boxed slice of strictly ascending, duplicate-free logical qubit
///   indices
///
/// Complexity:
/// - validation is `O(n)` in the qargs length
/// - queries are `O(1)` or linear in the length for iteration
///
/// Panic safety:
/// - construction and validation return [`QiError`] instead of panicking
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Qargs(Box<[QubitIndex]>);

impl Qargs {
    /// Construct a validated canonical qargs list.
    pub fn new(raw_qargs: Vec<u32>) -> Result<Self, QiError> {
        validate_raw_qargs(&raw_qargs)?;
        let qargs = raw_qargs
            .into_iter()
            .map(QubitIndex::new)
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Ok(Self(qargs))
    }

    /// Construct a validated canonical qargs list and check it against a qubit
    /// count.
    pub fn new_for_num_qubits(raw_qargs: Vec<u32>, num_qubits: NumQubits) -> Result<Self, QiError> {
        let qargs = Self::new(raw_qargs)?;
        qargs.validate_for_num_qubits(num_qubits)?;
        Ok(qargs)
    }

    /// Return the number of selected qubits.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Return whether this qargs list is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Return the canonical ordering policy for qargs.
    #[must_use]
    pub const fn canonical_ord(&self) -> CanonicalOrd {
        CanonicalOrd::IndexAscendingDistinct
    }

    /// Iterate over the stored logical qubit indices.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = QubitIndex> + '_ {
        self.0.iter().copied()
    }

    /// Return the qargs as owned raw `u32` values.
    #[must_use]
    pub fn to_vec(&self) -> Vec<u32> {
        self.iter().map(QubitIndex::get).collect()
    }

    /// Validate that every qarg is in bounds for `num_qubits`.
    pub fn validate_for_num_qubits(&self, num_qubits: NumQubits) -> Result<(), QiError> {
        if self.iter().any(|index| index.get() >= num_qubits.get()) {
            return Err(QiError::InvalidQargs {
                qargs: self.to_vec().into_boxed_slice(),
                num_qubits: Some(num_qubits.get()),
            });
        }

        Ok(())
    }
}

impl Validate for Qargs {
    fn validate(&self) -> Result<(), QiError> {
        validate_raw_qargs(&self.to_vec())
    }
}

impl Canonicalize for Qargs {
    fn canonicalize(&mut self) {}
}

impl PermuteQargs for Qargs {
    fn permute(&self, perm: &[u32]) -> Result<Self, QiError> {
        if perm.len() != self.len() {
            return Err(QiError::InvalidQargs {
                qargs: perm.to_vec().into_boxed_slice(),
                num_qubits: None,
            });
        }

        let permutation = Qargs::new(perm.to_vec())?;
        let len_u32 = NumQubits::try_from_usize(self.len())?;
        permutation.validate_for_num_qubits(len_u32)?;

        let permuted = permutation
            .iter()
            .map(|position| self.0[position.get() as usize].get())
            .collect::<Vec<_>>();
        Qargs::new(permuted)
    }
}

pub(crate) fn validate_raw_qargs(raw_qargs: &[u32]) -> Result<(), QiError> {
    let mut previous = None;

    for (position, current) in raw_qargs.iter().copied().enumerate() {
        if let Some(prev) = previous {
            if current == prev {
                return Err(QiError::DuplicateQargs {
                    qargs: raw_qargs.into(),
                    duplicate: current,
                    position,
                });
            }
            if current < prev {
                return Err(QiError::UnsortedIndices {
                    indices: raw_qargs.into(),
                    previous: prev,
                    current,
                    position,
                });
            }
        }
        previous = Some(current);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::Qargs;
    use crate::error::QiError;
    use crate::traits::{PermuteQargs, Validate};
    use crate::NumQubits;

    #[test]
    fn qargs_detect_duplicate_indices() {
        let error = Qargs::new(vec![0, 2, 2]);
        assert!(matches!(
            error,
            Err(QiError::DuplicateQargs {
                duplicate: 2,
                position: 2,
                ..
            })
        ));
    }

    #[test]
    fn qargs_detect_unsorted_indices() {
        let error = Qargs::new(vec![0, 3, 2]);
        assert!(matches!(
            error,
            Err(QiError::UnsortedIndices {
                previous: 3,
                current: 2,
                position: 2,
                ..
            })
        ));
    }

    #[test]
    fn qargs_validate_bounds() {
        let error = Qargs::new_for_num_qubits(vec![0, 4], NumQubits::new(4));
        assert!(matches!(
            error,
            Err(QiError::InvalidQargs {
                num_qubits: Some(4),
                ..
            })
        ));
    }

    #[test]
    fn qargs_permutation_revalidates_canonical_order() -> Result<(), QiError> {
        let qargs = Qargs::new(vec![0, 2, 4])?;
        let error = qargs.permute(&[1, 0, 2]);
        assert!(matches!(error, Err(QiError::UnsortedIndices { .. })));
        Ok(())
    }

    proptest! {
        #[test]
        fn qargs_validation_matches_strict_ascending_property(values in proptest::collection::vec(0u32..16, 0..8)) {
            let result = Qargs::new(values.clone());
            let is_strict = values.windows(2).all(|pair| pair[0] < pair[1]);
            prop_assert_eq!(result.is_ok(), is_strict);
            if let Ok(qargs) = result {
                prop_assert!(qargs.validate().is_ok());
                prop_assert_eq!(qargs.to_vec(), values);
            }
        }
    }
}
