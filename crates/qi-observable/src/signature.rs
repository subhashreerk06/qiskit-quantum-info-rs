//! Observable descriptors.

/// The representation family an observable belongs to.
///
/// Invariants:
/// - every variant names a supported high-level observable family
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
pub enum ObservableDomain {
    /// A dense operator-backed observable.
    Dense,
    /// A Pauli-family observable.
    Pauli,
}

/// A narrow signature for future observable APIs.
///
/// Invariants:
/// - `arity` counts logical subsystems and is explicit
/// - `domain` indicates the intended representation family without implying a
///   concrete storage layout
///
/// Canonical form:
/// - the pair `(arity, domain)` exactly as stored
///
/// Complexity:
/// - construction and queries are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObservableSignature {
    arity: usize,
    domain: ObservableDomain,
}

impl ObservableSignature {
    /// Construct a new observable signature.
    #[must_use]
    pub const fn new(arity: usize, domain: ObservableDomain) -> Self {
        Self { arity, domain }
    }

    /// Return the logical subsystem count.
    #[must_use]
    pub const fn arity(self) -> usize {
        self.arity
    }

    /// Return the observable family.
    #[must_use]
    pub const fn domain(self) -> ObservableDomain {
        self.domain
    }
}

#[cfg(test)]
mod tests {
    use super::{ObservableDomain, ObservableSignature};

    #[test]
    fn signature_round_trips() {
        let signature = ObservableSignature::new(2, ObservableDomain::Pauli);
        assert_eq!(signature.arity(), 2);
        assert_eq!(signature.domain(), ObservableDomain::Pauli);
    }
}
