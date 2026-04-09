#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! C ABI boundary for `qiskit-quantum-info-rs`.
//!
//! The ABI surface remains intentionally narrow until Rust semantics stabilize.
//! Wave 0 exposes only a version query and stable status codes so the FFI policy
//! is explicit before broader cross-language APIs exist.

pub mod abi;

pub use abi::{QiqStatusCode, QIQ_ABI_VERSION};
