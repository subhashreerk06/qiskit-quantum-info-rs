#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! State-shape contracts for arbitrary subsystem dimensions.

pub mod shape;

pub use shape::{StateRepresentation, StateShape};
