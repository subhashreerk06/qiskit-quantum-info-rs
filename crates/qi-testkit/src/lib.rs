#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Deterministic test support for `qiskit-quantum-info-rs`.
//!
//! The crate exists so randomized and differential tests can share a single
//! deterministic seeding policy instead of ad hoc local choices.

pub mod pauli;
pub mod rng;

pub use pauli::{
    deterministic_pauli_corpus, sparse_pauli_op_fixture_json_pretty, sparse_pauli_op_fixture_set,
    wave2_fixture_json_pretty, wave2_fixture_set, PauliFixture, PauliFixtureSet,
    SparsePauliOpFixture, SparsePauliOpFixtureSet,
};
pub use rng::{DeterministicRng, Seed};
