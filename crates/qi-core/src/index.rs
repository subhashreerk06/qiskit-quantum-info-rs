//! Index wrapper types.

/// A dense-storage index into a validated dense representation.
///
/// Invariants:
/// - the stored index is an exact dense offset
/// - the wrapper does not imply that the index has been bounds-checked against
///   any specific container
///
/// Canonical form:
/// - the canonical representation is the exact stored `usize`
///
/// Complexity:
/// - construction and queries are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DenseIndex(usize);

impl DenseIndex {
    /// Construct a dense index from a raw `usize`.
    #[must_use]
    pub const fn new(value: usize) -> Self {
        Self(value)
    }

    /// Return the stored dense index.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0
    }
}

impl From<DenseIndex> for usize {
    fn from(value: DenseIndex) -> Self {
        value.get()
    }
}

/// A logical qubit index.
///
/// Invariants:
/// - the stored index refers to a qubit position, not a general subsystem
///   position
/// - the wrapper does not imply that the index has been validated against a
///   particular object's qubit count
///
/// Canonical form:
/// - the canonical representation is the exact stored `u32`
///
/// Complexity:
/// - construction and queries are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QubitIndex(u32);

impl QubitIndex {
    /// Construct a qubit index from a raw `u32`.
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Return the stored qubit index.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl From<QubitIndex> for u32 {
    fn from(value: QubitIndex) -> Self {
        value.get()
    }
}
