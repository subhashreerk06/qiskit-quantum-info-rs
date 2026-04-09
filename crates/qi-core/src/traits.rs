//! Foundational semantic traits.

use crate::error::QiError;
use crate::tolerance::Tolerance;

/// Report the qubit count for qubit-only objects when it is known.
///
/// Intended use:
/// - implement on qubit-only metadata and objects
/// - return `None` for general-dimension objects or mixed-dimension layouts
///
/// Semantic constraints:
/// - `Some(n)` must only be returned when the object is semantically qubit-only
/// - returning `None` must not be used to hide a validation failure
pub trait HasNumQubits {
    /// Return the number of qubits when the value is semantically qubit-only.
    fn num_qubits(&self) -> Option<u32>;
}

/// Expose validated input and output subsystem dimensions.
///
/// Intended use:
/// - implement on metadata objects with explicit input/output layouts
///
/// Semantic constraints:
/// - returned slices must be in canonical left-to-right subsystem order
/// - slices must remain valid for the duration of the borrow
pub trait HasDims {
    /// Return the validated canonical input dimensions.
    fn input_dims(&self) -> &[usize];

    /// Return the validated canonical output dimensions.
    fn output_dims(&self) -> &[usize];
}

/// Compute the semantic adjoint of a value.
///
/// Intended use:
/// - implement on algebraic objects with a well-defined adjoint operation
///
/// Semantic constraints:
/// - the result must preserve all invariants of `Self`
/// - the operation must be deterministic
pub trait Adjoint: Sized {
    /// Return the semantic adjoint of `self`.
    fn adjoint(&self) -> Self;
}

/// Tensor two values in canonical left-to-right order.
///
/// Intended use:
/// - implement on objects with a mathematically well-defined tensor product
///
/// Semantic constraints:
/// - `self.tensor(rhs)` must place `self` on the left and `rhs` on the right
/// - implementations must document any representation-specific allocation costs
pub trait Tensor<Rhs = Self> {
    /// The tensor result type.
    type Output;

    /// Compute the tensor product `self ⊗ rhs`.
    fn tensor(&self, rhs: &Rhs) -> Self::Output;
}

/// Tensor two values in expanded order.
///
/// Intended use:
/// - implement on objects that mirror Qiskit's `expand` semantics
///
/// Semantic constraints:
/// - `self.expand(rhs)` must correspond to `rhs.tensor(self)` at the semantic
///   layer
pub trait Expand<Rhs = Self> {
    /// The expanded result type.
    type Output;

    /// Compute the expanded composition ordering.
    fn expand(&self, rhs: &Rhs) -> Self::Output;
}

/// Compose two values, optionally on a qargs subset.
///
/// Intended use:
/// - implement on operator-like or channel-like objects
///
/// Semantic constraints:
/// - `qargs` must follow the qargs semantics frozen in `qi-core`
/// - implementations must reject invalid or incompatible compositions with
///   [`QiError`]
pub trait Compose<Rhs = Self> {
    /// The composition result type.
    type Output;

    /// Compose `self` with `rhs`, optionally restricted to `qargs`.
    fn compose(&self, rhs: &Rhs, qargs: Option<&[u32]>) -> Result<Self::Output, QiError>;
}

/// Compare two values approximately using explicit tolerance semantics.
///
/// Intended use:
/// - implement on numeric or representation-bearing objects
///
/// Semantic constraints:
/// - implementations must use the supplied [`Tolerance`] directly rather than
///   hidden global defaults
/// - the comparison must be deterministic
pub trait ApproxEq<Rhs = Self> {
    /// Return whether `self` and `rhs` are approximately equal under `tol`.
    fn approx_eq(&self, rhs: &Rhs, tol: Tolerance) -> bool;
}

/// Canonicalize a value in place.
///
/// Intended use:
/// - implement on mutable values that admit a canonical normal form
///
/// Semantic constraints:
/// - canonicalization must be deterministic
/// - a canonicalized value must satisfy the repository's documented ordering
///   and normalization rules
pub trait Canonicalize {
    /// Canonicalize `self` in place.
    fn canonicalize(&mut self);
}

/// Validate a value's invariants.
///
/// Intended use:
/// - implement on public metadata and representation-bearing objects with
///   explicit invariants
///
/// Semantic constraints:
/// - validation must not mutate the value
/// - failures must be reported through granular [`QiError`] variants
pub trait Validate {
    /// Validate the value's invariants.
    fn validate(&self) -> Result<(), QiError>;
}

/// Permute a value along a qargs or subsystem permutation.
///
/// Intended use:
/// - implement on objects with an explicit notion of qarg permutation
///
/// Semantic constraints:
/// - `perm` must be interpreted deterministically and documented by the
///   implementation
/// - invalid permutations must return [`QiError`]
pub trait PermuteQargs: Sized {
    /// Apply a deterministic qargs permutation.
    fn permute(&self, perm: &[u32]) -> Result<Self, QiError>;
}
