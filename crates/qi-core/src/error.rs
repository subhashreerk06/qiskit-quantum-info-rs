//! Core error types.

use thiserror::Error;

/// Errors emitted by foundational validation routines.
///
/// Invariants:
/// - every variant corresponds to a stable category of validation failure
/// - variants do not carry hidden allocation or backtrace state
///
/// Canonical form:
/// - the canonical representation is the exact enum discriminant and payload,
///   which is empty in Wave 0
///
/// Complexity:
/// - copying and comparison are `O(1)`
///
/// Panic safety:
/// - this enum is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CoreError {
    /// The provided dimension was zero.
    #[error("subsystem dimensions must be strictly positive")]
    ZeroDimension,
    /// No subsystem dimensions were provided.
    #[error("at least one subsystem dimension is required")]
    EmptySubsystems,
    /// The product of subsystem dimensions exceeded `usize`.
    #[error("subsystem dimension product overflowed usize")]
    DimensionProductOverflow,
}
