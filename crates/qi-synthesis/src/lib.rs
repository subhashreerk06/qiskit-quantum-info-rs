#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Synthesis-facing request contracts.

pub mod request;

pub use request::{SynthesisError, SynthesisRequest, SynthesisTarget};
