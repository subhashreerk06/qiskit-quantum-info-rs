//! Canonical Pauli word types.

/// A single-qubit Pauli axis.
///
/// Invariants:
/// - every variant is a valid canonical symbol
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
    /// X Pauli on one qubit.
    X,
    /// Y Pauli on one qubit.
    Y,
    /// Z Pauli on one qubit.
    Z,
}

/// A canonical left-to-right Pauli word over qubits.
///
/// Invariants:
/// - entries are stored in left-to-right qubit order
/// - every entry is one of the canonical [`PauliAxis`] values
///
/// Canonical form:
/// - an owned boxed slice of [`PauliAxis`] values in left-to-right qubit order
///
/// Complexity:
/// - construction from an owned vector is `O(n)`
/// - length queries are `O(1)`
///
/// Panic safety:
/// - this type does not panic during construction or query operations
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PauliWord(Box<[PauliAxis]>);

impl PauliWord {
    /// Construct a canonical Pauli word from left-to-right qubit symbols.
    #[must_use]
    pub fn new(axes: Vec<PauliAxis>) -> Self {
        Self(axes.into_boxed_slice())
    }

    /// Return the number of qubits in the word.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Return whether the word has no qubits.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Iterate over the canonical left-to-right axis sequence.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = PauliAxis> + '_ {
        self.0.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::{PauliAxis, PauliWord};

    #[test]
    fn pauli_word_preserves_axis_order() {
        let word = PauliWord::new(vec![PauliAxis::X, PauliAxis::I, PauliAxis::Z]);
        assert_eq!(
            word.iter().collect::<Vec<_>>(),
            vec![PauliAxis::X, PauliAxis::I, PauliAxis::Z]
        );
    }
}
