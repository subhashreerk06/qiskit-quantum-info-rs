#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Core dimensionality and validation contracts for `qiskit-quantum-info-rs`.
//!
//! The crate is intentionally small in Wave 0. It establishes repository-wide
//! contracts for positive subsystem dimensions, left-to-right subsystem
//! ordering, and explicit validation errors without committing to broader
//! operator or state semantics.

pub mod dims;
pub mod error;

pub use dims::{Dimension, SubsystemDims};
pub use error::CoreError;
