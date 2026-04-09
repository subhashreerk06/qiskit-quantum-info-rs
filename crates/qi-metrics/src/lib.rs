#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Metric and comparison contracts.

pub mod request;

pub use request::{MetricKind, MetricRequest};
