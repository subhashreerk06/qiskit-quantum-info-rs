#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Symmetry and canonicalization-facing contracts.

pub mod action;

pub use action::{SymmetryAction, SymmetryClass};
