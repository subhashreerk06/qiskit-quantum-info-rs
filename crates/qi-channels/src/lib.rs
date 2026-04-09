#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Channel-shape contracts for arbitrary subsystem dimensions.

pub mod shape;

pub use shape::{ChannelRepresentation, ChannelShape};
