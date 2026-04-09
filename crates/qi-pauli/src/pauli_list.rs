//! Packed Pauli list container.

use std::cmp::Ordering;

use qi_core::{Canonicalize, QiError, Validate};

use crate::{PackedPauliRowRef, PackedPauliRows, Pauli};

/// A production-quality list of Pauli rows backed by packed row-major storage.
///
/// Invariants:
/// - storage is owned through [`PackedPauliRows`]
/// - every row has the same qubit count
/// - rows remain in stable row order until explicitly reordered
///
/// Canonical form:
/// - the canonical storage is the underlying [`PackedPauliRows`] representation
/// - list ordering is not canonical unless explicitly sorted
///
/// Complexity:
/// - row access is `O(1)`
/// - conversion of one row to an owned [`Pauli`] is `O(words_per_row)`
/// - argsort is `O(m log m * words_per_row)` for `m` rows
///
/// Panic safety:
/// - all constructors validate storage invariants and return [`QiError`]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PauliList {
    rows: PackedPauliRows,
}

impl PauliList {
    /// Construct a [`PauliList`] from validated packed rows.
    #[must_use]
    pub fn new(rows: PackedPauliRows) -> Self {
        Self { rows }
    }

    /// Construct a [`PauliList`] from owned Paulis.
    pub fn from_paulis(paulis: &[Pauli]) -> Result<Self, QiError> {
        Ok(Self::new(PackedPauliRows::from_paulis(paulis)?))
    }

    /// Construct a [`PauliList`] by parsing dense labels.
    pub fn from_labels(labels: &[&str]) -> Result<Self, QiError> {
        let paulis = labels
            .iter()
            .map(|label| Pauli::from_label(label))
            .collect::<Result<Vec<_>, _>>()?;
        Self::from_paulis(&paulis)
    }

    /// Return the number of Pauli rows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.rows()
    }

    /// Return whether the list is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Return the shared qubit count.
    #[must_use]
    pub const fn num_qubits(&self) -> u32 {
        self.rows.num_qubits()
    }

    /// Return the backing packed rows.
    #[must_use]
    pub const fn packed_rows(&self) -> &PackedPauliRows {
        &self.rows
    }

    /// Return a borrowed row view.
    #[must_use]
    pub fn row(&self, row: usize) -> Option<PackedPauliRowRef<'_>> {
        self.rows.row(row)
    }

    /// Return dense labels in the current stable row order.
    pub fn to_labels(&self) -> Result<Vec<String>, QiError> {
        self.rows
            .iter_rows()
            .map(|row| row.to_pauli().map(|pauli| pauli.to_label()))
            .collect()
    }

    /// Return a deterministic permutation that sorts rows by canonical Pauli
    /// order.
    #[must_use]
    pub fn argsort(&self) -> Vec<usize> {
        let mut indices = (0..self.len()).collect::<Vec<_>>();
        indices.sort_by(|left, right| self.compare_indices(*left, *right).then(left.cmp(right)));
        indices
    }

    /// Return a canonically ordered copy of the list.
    pub fn sort(&self) -> Result<Self, QiError> {
        Ok(Self::new(self.rows.gather_rows(&self.argsort())?))
    }

    fn compare_indices(&self, left: usize, right: usize) -> Ordering {
        let words_per_row = self.rows.words_per_row();
        let left_start = left.saturating_mul(words_per_row);
        let right_start = right.saturating_mul(words_per_row);
        let left_end = left_start + words_per_row;
        let right_end = right_start + words_per_row;

        self.rows.z_storage()[left_start..left_end]
            .cmp(&self.rows.z_storage()[right_start..right_end])
            .then(
                self.rows.x_storage()[left_start..left_end]
                    .cmp(&self.rows.x_storage()[right_start..right_end]),
            )
            .then(self.rows.phase_storage()[left].cmp(&self.rows.phase_storage()[right]))
    }
}

impl Validate for PauliList {
    fn validate(&self) -> Result<(), QiError> {
        self.rows.validate()
    }
}

impl Canonicalize for PauliList {
    fn canonicalize(&mut self) {
        self.rows.canonicalize();
    }
}

pub(crate) fn compare_row_refs(
    left: PackedPauliRowRef<'_>,
    right: PackedPauliRowRef<'_>,
) -> Ordering {
    left.z_words()
        .cmp(right.z_words())
        .then(left.x_words().cmp(right.x_words()))
        .then(left.phase().value().cmp(&right.phase().value()))
}

#[cfg(test)]
mod tests {
    use crate::PauliList;

    #[test]
    fn pauli_list_sorts_deterministically() -> Result<(), qi_core::QiError> {
        let list = PauliList::from_labels(&["Z", "I", "X", "Y"])?;
        let sorted = list.sort()?;
        assert_eq!(sorted.to_labels()?, vec!["I", "X", "Z", "Y"]);
        Ok(())
    }
}
