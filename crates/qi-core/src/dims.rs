//! Dimensionality and subsystem metadata.

use std::convert::TryFrom;

use crate::canonical::CanonicalOrd;
use crate::error::{DimsKind, QiError};
use crate::traits::{HasDims, HasNumQubits, Validate};

/// A validated qubit count.
///
/// Invariants:
/// - the stored count is representable as a `u32`
/// - the count refers specifically to qubits, not arbitrary subsystem
///   dimensions
///
/// Canonical form:
/// - the canonical representation is the exact `u32` qubit count
///
/// Complexity:
/// - construction and queries are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NumQubits(u32);

impl NumQubits {
    /// Construct a qubit count from a `u32`.
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Try to construct a qubit count from a `usize`.
    pub fn try_from_usize(value: usize) -> Result<Self, QiError> {
        u32::try_from(value)
            .map(Self)
            .map_err(|_| QiError::InvalidNumQubits {
                value: value as u64,
                max_supported: u32::MAX,
            })
    }

    /// Return the stored qubit count.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl From<NumQubits> for u32 {
    fn from(value: NumQubits) -> Self {
        value.get()
    }
}

impl HasNumQubits for NumQubits {
    fn num_qubits(&self) -> Option<u32> {
        Some(self.get())
    }
}

/// A validated canonical subsystem specification.
///
/// Invariants:
/// - every stored subsystem dimension is strictly positive
/// - dimensions are stored in canonical left-to-right subsystem order
/// - an empty slice is allowed and denotes the scalar or zero-subsystem case
///
/// Canonical form:
/// - an owned boxed slice of positive dimensions in left-to-right subsystem
///   order, with no hidden reordering or coercion
///
/// Complexity:
/// - validation is `O(n)` in the number of subsystems
/// - indexing and length queries are `O(1)`
/// - total-dimension computation is `O(n)`
///
/// Panic safety:
/// - construction validates invariants and returns [`QiError`] on failure
/// - query methods are panic-free
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SubsystemSpec(Box<[usize]>);

impl SubsystemSpec {
    /// Construct a validated subsystem specification from owned dimensions.
    pub fn new(raw_dims: Vec<usize>) -> Result<Self, QiError> {
        Self::from_dims(raw_dims)
    }

    /// Construct a validated subsystem specification from owned dimensions.
    pub fn from_dims(raw_dims: Vec<usize>) -> Result<Self, QiError> {
        validate_dims_slice(&raw_dims, DimsKind::Subsystem)?;
        Ok(Self(raw_dims.into_boxed_slice()))
    }

    /// Construct a qubit-only subsystem specification.
    #[must_use]
    pub fn qubits(num_qubits: NumQubits) -> Self {
        let dims = vec![2; num_qubits.get() as usize];
        Self(dims.into_boxed_slice())
    }

    /// Return the number of logical subsystems.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Return whether this is the scalar or zero-subsystem case.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Return the canonical left-to-right dimensions.
    #[must_use]
    pub fn dims(&self) -> &[usize] {
        &self.0
    }

    /// Iterate over dimensions in canonical left-to-right order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = usize> + '_ {
        self.0.iter().copied()
    }

    /// Return the checked total Hilbert-space dimension.
    pub fn total_dimension(&self) -> Result<usize, QiError> {
        self.iter().try_fold(1usize, |acc, dim| {
            acc.checked_mul(dim)
                .ok_or(QiError::InvalidDimsProductOverflow {
                    dims: self.dims().into(),
                    kind: DimsKind::Subsystem,
                })
        })
    }

    /// Return whether every subsystem is a qubit.
    #[must_use]
    pub fn is_qubit_only(&self) -> bool {
        self.iter().all(|dim| dim == 2)
    }

    /// Return the qubit count when all subsystem dimensions are equal to `2`.
    pub fn as_num_qubits(&self) -> Option<NumQubits> {
        if self.is_qubit_only() {
            NumQubits::try_from_usize(self.len()).ok()
        } else {
            None
        }
    }

    /// Return the canonical ordering policy used by this type.
    #[must_use]
    pub const fn canonical_ord(&self) -> CanonicalOrd {
        CanonicalOrd::SubsystemLeftToRight
    }
}

impl HasNumQubits for SubsystemSpec {
    fn num_qubits(&self) -> Option<u32> {
        self.as_num_qubits().map(NumQubits::get)
    }
}

impl Validate for SubsystemSpec {
    fn validate(&self) -> Result<(), QiError> {
        validate_dims_slice(self.dims(), DimsKind::Subsystem)
    }
}

/// A validated input/output subsystem layout.
///
/// Invariants:
/// - `input` and `output` are individually valid [`SubsystemSpec`] values
/// - each side preserves canonical left-to-right subsystem order
///
/// Canonical form:
/// - a pair of validated [`SubsystemSpec`] values without implicit reordering
///
/// Complexity:
/// - construction is `O(1)` after component validation
/// - dimension queries are `O(1)`
/// - square-layout checks are `O(n)`
///
/// Panic safety:
/// - this type is panic-free once constructed
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DimLayout {
    input: SubsystemSpec,
    output: SubsystemSpec,
}

impl DimLayout {
    /// Construct a validated layout from input and output subsystem
    /// specifications.
    #[must_use]
    pub fn new(input: SubsystemSpec, output: SubsystemSpec) -> Self {
        Self { input, output }
    }

    /// Construct a square layout with identical input and output dimensions.
    #[must_use]
    pub fn square(spec: SubsystemSpec) -> Self {
        Self {
            input: spec.clone(),
            output: spec,
        }
    }

    /// Return the input subsystem specification.
    #[must_use]
    pub fn input(&self) -> &SubsystemSpec {
        &self.input
    }

    /// Return the output subsystem specification.
    #[must_use]
    pub fn output(&self) -> &SubsystemSpec {
        &self.output
    }

    /// Return whether the input and output total dimensions are equal.
    pub fn is_square(&self) -> Result<bool, QiError> {
        Ok(self.input.total_dimension()? == self.output.total_dimension()?)
    }
}

impl HasDims for DimLayout {
    fn input_dims(&self) -> &[usize] {
        self.input.dims()
    }

    fn output_dims(&self) -> &[usize] {
        self.output.dims()
    }
}

impl HasNumQubits for DimLayout {
    fn num_qubits(&self) -> Option<u32> {
        match (self.input.as_num_qubits(), self.output.as_num_qubits()) {
            (Some(input), Some(output)) if input == output => Some(input.get()),
            _ => None,
        }
    }
}

impl Validate for DimLayout {
    fn validate(&self) -> Result<(), QiError> {
        self.input.validate()?;
        self.output.validate()
    }
}

pub(crate) fn validate_dims_slice(dims: &[usize], kind: DimsKind) -> Result<(), QiError> {
    if let Some((index, value)) = dims
        .iter()
        .copied()
        .enumerate()
        .find(|(_, value)| *value == 0)
    {
        return Err(QiError::InvalidDims {
            dims: dims.into(),
            kind,
            index,
            value,
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{DimLayout, NumQubits, SubsystemSpec};
    use crate::canonical::CanonicalOrd;
    use crate::error::{DimsKind, QiError};
    use crate::traits::{HasDims, HasNumQubits, Validate};

    #[test]
    fn subsystem_spec_accepts_scalar_case() -> Result<(), QiError> {
        let dims = SubsystemSpec::new(vec![])?;
        assert!(dims.is_empty());
        assert_eq!(dims.total_dimension()?, 1);
        assert_eq!(dims.canonical_ord(), CanonicalOrd::SubsystemLeftToRight);
        Ok(())
    }

    #[test]
    fn subsystem_spec_rejects_zero_dimension() {
        let error = SubsystemSpec::new(vec![2, 0, 3]);
        assert!(matches!(
            error,
            Err(QiError::InvalidDims {
                kind: DimsKind::Subsystem,
                index: 1,
                value: 0,
                ..
            })
        ));
    }

    #[test]
    fn subsystem_spec_reports_qubit_count_when_all_dims_are_two() -> Result<(), QiError> {
        let dims = SubsystemSpec::qubits(NumQubits::new(3));
        assert_eq!(dims.num_qubits(), Some(3));
        assert_eq!(dims.dims(), &[2, 2, 2]);
        Ok(())
    }

    #[test]
    fn dim_layout_has_dims_trait_view() -> Result<(), QiError> {
        let layout = DimLayout::new(
            SubsystemSpec::new(vec![2, 3])?,
            SubsystemSpec::new(vec![6])?,
        );
        assert_eq!(layout.input_dims(), &[2, 3]);
        assert_eq!(layout.output_dims(), &[6]);
        assert!(layout.is_square()?);
        Ok(())
    }

    #[test]
    fn num_qubits_from_large_usize_is_rejected() {
        let too_large = (u32::MAX as usize).saturating_add(1);
        let error = NumQubits::try_from_usize(too_large);
        assert!(matches!(error, Err(QiError::InvalidNumQubits { .. })));
    }

    proptest! {
        #[test]
        fn validated_dimensions_never_contain_zero(values in proptest::collection::vec(1usize..8, 0..8)) {
            let dims = SubsystemSpec::from_dims(values.clone());
            prop_assert!(dims.is_ok());
            if let Ok(dims) = dims {
                prop_assert!(dims.dims().iter().all(|value| *value > 0));
            }
        }
    }

    #[test]
    fn validate_round_trips_for_valid_dims() -> Result<(), QiError> {
        let dims = SubsystemSpec::new(vec![3, 5, 7])?;
        dims.validate()?;
        Ok(())
    }
}
