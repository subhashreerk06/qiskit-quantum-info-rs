#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Qubit-specific Clifford-family contracts.

pub mod tableau;

pub use tableau::{CliffordError, TableauWidth};
