//! Scalar aliases used across foundational APIs.

/// Single-precision complex scalar.
pub type ComplexScalar32 = num_complex::Complex32;

/// Double-precision complex scalar.
pub type ComplexScalar64 = num_complex::Complex64;

/// The default complex scalar used by foundational APIs.
///
/// The alias currently points to [`ComplexScalar64`] because early semantic
/// compatibility work prioritizes deterministic double-precision behavior.
pub type ComplexScalar = ComplexScalar64;
