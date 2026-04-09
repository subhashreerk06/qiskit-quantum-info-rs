#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Operator-shape contracts for arbitrary subsystem dimensions.

pub mod operator;
pub mod shape;

pub use operator::Operator;
pub use shape::OperatorSignature;
