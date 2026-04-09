//! Single-qubit Pauli axes.

/// A single-qubit Pauli axis.
///
/// Invariants:
/// - every variant denotes exactly one canonical single-qubit Pauli axis
/// - variants do not encode standalone global phase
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
pub enum PauliAxis {
    /// Identity on one qubit.
    I,
    /// X on one qubit.
    X,
    /// Y on one qubit.
    Y,
    /// Z on one qubit.
    Z,
}

impl PauliAxis {
    /// Return the canonical dense-label byte for this axis.
    #[must_use]
    pub const fn as_label_byte(self) -> u8 {
        match self {
            Self::I => b'I',
            Self::X => b'X',
            Self::Y => b'Y',
            Self::Z => b'Z',
        }
    }

    /// Return the canonical `(z, x)` symplectic bits and the local phase
    /// contribution in the `(-i)^phase Z^z X^x` convention.
    #[must_use]
    pub const fn symplectic_bits(self) -> (bool, bool, u8) {
        match self {
            Self::I => (false, false, 0),
            Self::X => (false, true, 0),
            Self::Y => (true, true, 1),
            Self::Z => (true, false, 0),
        }
    }

    /// Construct an axis from canonical symplectic bits.
    #[must_use]
    pub const fn from_bits(z: bool, x: bool) -> Self {
        match (z, x) {
            (false, false) => Self::I,
            (false, true) => Self::X,
            (true, true) => Self::Y,
            (true, false) => Self::Z,
        }
    }
}
