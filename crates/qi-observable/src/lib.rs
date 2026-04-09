#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Observable-facing contracts built on top of operator semantics.

pub mod signature;

pub use signature::{ObservableDomain, ObservableSignature};
