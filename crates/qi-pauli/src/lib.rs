#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Qubit-specific Pauli-family contracts.
//!
//! `qi-pauli` remains intentionally narrow in Wave 0. It defines the canonical
//! symbol set and word ordering that future Pauli operators will rely on.

pub mod word;

pub use word::{PauliAxis, PauliWord};
