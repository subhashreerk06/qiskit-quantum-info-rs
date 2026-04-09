#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Python binding policy crate.
//!
//! This crate does not yet expose broad Python bindings. It defines the frozen
//! compatibility policy that future binding code must satisfy once Rust
//! semantics are stable enough for projection into Python.

pub mod policy;

pub use policy::{PythonPolicy, QiskitCompatibility};
