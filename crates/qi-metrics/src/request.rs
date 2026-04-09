//! Metric requests.

/// The metric family requested by a caller.
///
/// Invariants:
/// - every variant names a mathematically meaningful metric family
///
/// Canonical form:
/// - variants are canonical by construction
///
/// Complexity:
/// - copying and comparison are `O(1)`
///
/// Panic safety:
/// - this enum is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MetricKind {
    /// Fidelity-like overlap semantics.
    Fidelity,
    /// Trace-distance semantics.
    TraceDistance,
}

/// A narrow metric request descriptor.
///
/// Invariants:
/// - `arity` is explicit and counts logical subsystems
/// - `kind` identifies the requested metric family
///
/// Canonical form:
/// - the pair `(kind, arity)` exactly as stored
///
/// Complexity:
/// - construction and queries are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MetricRequest {
    kind: MetricKind,
    arity: usize,
}

impl MetricRequest {
    /// Construct a metric request.
    #[must_use]
    pub const fn new(kind: MetricKind, arity: usize) -> Self {
        Self { kind, arity }
    }

    /// Return the metric family.
    #[must_use]
    pub const fn kind(self) -> MetricKind {
        self.kind
    }

    /// Return the logical subsystem count.
    #[must_use]
    pub const fn arity(self) -> usize {
        self.arity
    }
}

#[cfg(test)]
mod tests {
    use super::{MetricKind, MetricRequest};

    #[test]
    fn request_round_trips() {
        let request = MetricRequest::new(MetricKind::TraceDistance, 3);
        assert_eq!(request.kind(), MetricKind::TraceDistance);
        assert_eq!(request.arity(), 3);
    }
}
