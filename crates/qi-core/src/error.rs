//! Core error taxonomy.

use thiserror::Error;

use crate::canonical::CanonicalOrd;

/// The role of a dimension list within a validated object.
///
/// Invariants:
/// - each variant names a stable semantic role for a dimension list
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
pub enum DimsKind {
    /// A standalone subsystem specification.
    Subsystem,
    /// Input dimensions of an input/output layout.
    Input,
    /// Output dimensions of an input/output layout.
    Output,
}

/// The root error type for `qi-core` and downstream foundational semantics.
///
/// Invariants:
/// - each variant corresponds to a stable category of semantic failure
/// - structured payloads contain only diagnostic data required to explain the
///   failure without hidden backtraces or internal-only state
///
/// Canonical form:
/// - the canonical representation is the exact enum discriminant and stored
///   payload values
///
/// Complexity:
/// - constructing and cloning an error is `O(n)` in the size of any embedded
///   diagnostic vectors
/// - display formatting is linear in the formatted payload size
///
/// Panic safety:
/// - this enum is panic-free
#[derive(Debug, Clone, Error)]
pub enum QiError {
    /// A qubit count could not be represented as `u32`.
    #[error("invalid qubit count {value}; maximum supported qubit count is {max_supported}")]
    InvalidNumQubits {
        /// The rejected qubit count.
        value: u64,
        /// The maximum supported qubit count.
        max_supported: u32,
    },
    /// A dimension list contained an invalid value.
    #[error("invalid {kind:?} dimensions {dims:?}: entry {index} had value {value}, but subsystem dimensions must be strictly positive")]
    InvalidDims {
        /// The rejected dimension list.
        dims: Box<[usize]>,
        /// The semantic role of the dimension list.
        kind: DimsKind,
        /// The position of the invalid dimension.
        index: usize,
        /// The invalid dimension value.
        value: usize,
    },
    /// The product of dimensions overflowed `usize`.
    #[error("the product of {kind:?} dimensions {dims:?} overflowed usize")]
    InvalidDimsProductOverflow {
        /// The dimension list whose product overflowed.
        dims: Box<[usize]>,
        /// The semantic role of the dimension list.
        kind: DimsKind,
    },
    /// A value was required to be a power of two but was not.
    #[error("value {value} is not a power of two")]
    NonPowerOfTwo {
        /// The rejected value.
        value: usize,
    },
    /// Two subsystem specifications were incompatible for the requested
    /// operation.
    #[error("incompatible subsystem specifications: left {left:?}, right {right:?}")]
    IncompatibleSubsystems {
        /// The left-hand subsystem dimensions.
        left: Box<[usize]>,
        /// The right-hand subsystem dimensions.
        right: Box<[usize]>,
    },
    /// A qargs list was invalid for the requested context.
    #[error("invalid qargs {qargs:?} for {num_qubits:?} qubits")]
    InvalidQargs {
        /// The rejected qargs list.
        qargs: Box<[u32]>,
        /// The optional qubit count against which the qargs were validated.
        num_qubits: Option<u32>,
    },
    /// A qargs list contained a duplicate logical qubit index.
    #[error("qargs {qargs:?} contain duplicate index {duplicate} at position {position}")]
    DuplicateQargs {
        /// The rejected qargs list.
        qargs: Box<[u32]>,
        /// The duplicated index.
        duplicate: u32,
        /// The position at which the duplicate was observed.
        position: usize,
    },
    /// Integer indices were not strictly ascending.
    #[error("indices {indices:?} are not strictly ascending: position {position} had {current} after {previous}")]
    UnsortedIndices {
        /// The rejected index list.
        indices: Box<[u32]>,
        /// The previous index value.
        previous: u32,
        /// The current non-canonical value.
        current: u32,
        /// The position of the current non-canonical value.
        position: usize,
    },
    /// A sparse structure used the same dense index more than once.
    #[error("duplicate sparse index {index}")]
    DuplicateSparseIndex {
        /// The duplicated sparse index.
        index: usize,
    },
    /// A boundary vector length did not match the expected size.
    #[error("boundary vector length mismatch: expected {expected}, got {actual}")]
    BoundaryVectorMismatch {
        /// The expected boundary-vector length.
        expected: usize,
        /// The observed length.
        actual: usize,
    },
    /// A coefficient array length did not match the expected size.
    #[error("coefficient length mismatch: expected {expected}, got {actual}")]
    CoeffLengthMismatch {
        /// The expected coefficient count.
        expected: usize,
        /// The observed coefficient count.
        actual: usize,
    },
    /// An object required to be Hermitian was not.
    #[error("object is not Hermitian")]
    NonHermitian,
    /// An object required to be unitary was not.
    #[error("object is not unitary")]
    NonUnitary,
    /// A channel required to be completely positive was not.
    #[error("channel is not completely positive")]
    NonCompletelyPositive,
    /// A channel required to be trace preserving was not.
    #[error("channel is not trace preserving")]
    NonTracePreserving,
    /// A circuit was required to be Clifford but was not.
    #[error("circuit is not Clifford")]
    NonCliffordCircuit,
    /// A symplectic representation failed form validation.
    #[error("invalid symplectic form for {num_qubits} qubits")]
    InvalidSymplecticForm {
        /// The qubit count for the rejected symplectic form.
        num_qubits: u32,
    },
    /// Data was expected to be in canonical form but was not.
    #[error("object is not in canonical form under policy {ordering:?}")]
    NotCanonical {
        /// The canonical ordering policy that was violated.
        ordering: CanonicalOrd,
    },
    /// A parameterized coefficient is not supported by the requested backend or
    /// representation.
    #[error("parameterized coefficient is unsupported in {context}")]
    UnsupportedParameterizedCoefficient {
        /// The semantic context that rejected the parameterized coefficient.
        context: &'static str,
    },
    /// A qubit-specific Pauli-family operation was requested for non-qubit
    /// dimensions.
    #[error("general qudit dimensions {dims:?} are unsupported for Pauli-family semantics")]
    UnsupportedGeneralQuditForPauli {
        /// The non-qubit subsystem dimensions that were rejected.
        dims: Box<[usize]>,
    },
    /// A requested backend was not available.
    #[error("backend `{backend}` is unavailable")]
    BackendUnavailable {
        /// The unavailable backend identifier.
        backend: &'static str,
    },
    /// A null pointer crossed an FFI boundary where non-null was required.
    #[error("received null pointer for FFI argument `{argument}`")]
    FfiNullPointer {
        /// The argument name associated with the null pointer.
        argument: &'static str,
    },
    /// An opaque FFI handle was invalid.
    #[error("invalid FFI handle for `{handle_type}`")]
    FfiInvalidHandle {
        /// The semantic handle kind.
        handle_type: &'static str,
    },
    /// A textual label contained an invalid character or structure at a
    /// specific position.
    #[error("invalid label `{label}` at position {position}")]
    InvalidLabel {
        /// The rejected textual label.
        label: Box<str>,
        /// The byte position at which parsing failed.
        position: usize,
    },
    /// A sparse representation contained an invalid term.
    #[error("invalid sparse term at logical index {index}: {detail}")]
    InvalidSparseTerm {
        /// The logical subsystem or qubit index associated with the invalid
        /// sparse term.
        index: u32,
        /// A stable diagnostic detail string.
        detail: &'static str,
    },
    /// A vector or storage segment length did not match its required size.
    #[error("{context} length mismatch: expected {expected}, got {actual}")]
    LengthMismatch {
        /// The semantic context for the length mismatch.
        context: &'static str,
        /// The required length.
        expected: usize,
        /// The observed length.
        actual: usize,
    },
    /// A dense conversion was rejected because it exceeded the repository's
    /// small-instance guard.
    #[error(
        "dense matrix conversion is only supported up to {max_qubits} qubits, got {num_qubits}"
    )]
    DenseMatrixTooLarge {
        /// The rejected qubit count.
        num_qubits: u32,
        /// The maximum supported qubit count for the operation.
        max_qubits: u32,
    },
    /// A tolerance value was not finite or was negative.
    #[error("invalid tolerance with atol={atol} and rtol={rtol}; both values must be finite and non-negative")]
    InvalidTolerance {
        /// The rejected absolute tolerance.
        atol: f64,
        /// The rejected relative tolerance.
        rtol: f64,
    },
}

#[cfg(test)]
mod tests {
    use crate::canonical::CanonicalOrd;

    use super::{DimsKind, QiError};

    #[test]
    fn duplicate_qargs_display_is_stable() {
        let error = QiError::DuplicateQargs {
            qargs: vec![0, 2, 2].into_boxed_slice(),
            duplicate: 2,
            position: 2,
        };
        assert_eq!(
            error.to_string(),
            "qargs [0, 2, 2] contain duplicate index 2 at position 2"
        );
    }

    #[test]
    fn not_canonical_display_mentions_policy() {
        let error = QiError::NotCanonical {
            ordering: CanonicalOrd::IndexAscendingDistinct,
        };
        assert_eq!(
            error.to_string(),
            "object is not in canonical form under policy IndexAscendingDistinct"
        );
    }

    #[test]
    fn invalid_dims_display_is_structured() {
        let error = QiError::InvalidDims {
            dims: vec![2, 0, 3].into_boxed_slice(),
            kind: DimsKind::Subsystem,
            index: 1,
            value: 0,
        };
        assert_eq!(
            error.to_string(),
            "invalid Subsystem dimensions [2, 0, 3]: entry 1 had value 0, but subsystem dimensions must be strictly positive"
        );
    }
}
