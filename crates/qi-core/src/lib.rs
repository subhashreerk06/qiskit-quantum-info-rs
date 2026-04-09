#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Foundational semantic contracts for `qiskit-quantum-info-rs`.
//!
//! `qi-core` is the semantic base crate for the repository. It freezes the
//! foundational metadata and error contracts that later crates rely on:
//!
//! - validated subsystem and input/output dimension metadata
//! - canonical qargs semantics
//! - modular phase wrappers used by qubit-specific families
//! - deterministic tolerance semantics
//! - granular, upstream-friendly core errors
//! - foundational traits for validation, canonicalization, tensoring, and
//!   composition

pub mod canonical;
pub mod dims;
pub mod error;
pub mod index;
pub mod phase;
pub mod qargs;
pub mod scalar;
pub mod tolerance;
pub mod traits;

pub use canonical::CanonicalOrd;
pub use dims::{DimLayout, NumQubits, SubsystemSpec};
pub use error::{DimsKind, QiError};
pub use index::{DenseIndex, QubitIndex};
pub use phase::{Phase2, Phase4, Phase8};
pub use qargs::Qargs;
pub use scalar::{ComplexScalar, ComplexScalar32, ComplexScalar64};
pub use tolerance::Tolerance;
pub use traits::{
    Adjoint, ApproxEq, Canonicalize, Compose, Expand, HasDims, HasNumQubits, PermuteQargs, Tensor,
    Validate,
};
