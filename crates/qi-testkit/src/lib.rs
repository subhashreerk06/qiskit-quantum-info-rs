#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Deterministic test support for `qiskit-quantum-info-rs`.
//!
//! The crate exists so randomized and differential tests can share a single
//! deterministic seeding policy instead of ad hoc local choices.

pub mod rng;

pub use rng::{DeterministicRng, Seed};
