//! Packed row-major Pauli corpora.

use std::cmp::Ordering;

use qi_core::{Canonicalize, NumQubits, Phase4, QiError, Validate};

use crate::pauli::{words_for_qubits, Pauli};

/// Term-major packed storage for many Pauli rows.
///
/// Invariants:
/// - `words_per_row` equals `ceil(num_qubits / 64)`
/// - `z_words.len() == rows * words_per_row`
/// - `x_words.len() == rows * words_per_row`
/// - `phase.len() == rows`
/// - every stored phase entry is a canonical residue in `0..4`
/// - unused bits above `num_qubits` are zero in every row
///
/// Canonical form:
/// - row-major packed `z` words, row-major packed `x` words, and one canonical
///   phase byte per row
///
/// Complexity:
/// - construction validation is `O(rows * words_per_row)`
/// - row access is `O(1)`
/// - conversion of one row to an owned [`Pauli`] is `O(words_per_row)`
///
/// Panic safety:
/// - validation errors are reported through [`QiError`]
/// - row accessors do not panic on in-range indices
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackedPauliRows {
    num_qubits: u32,
    words_per_row: usize,
    z_words: Vec<u64>,
    x_words: Vec<u64>,
    phase: Vec<u8>,
}

impl PackedPauliRows {
    /// Construct a validated packed row container from raw packed storage.
    pub fn new(
        num_qubits: NumQubits,
        z_words: Vec<u64>,
        x_words: Vec<u64>,
        phase: Vec<u8>,
    ) -> Result<Self, QiError> {
        let words_per_row = words_for_qubits(num_qubits.get());
        let row_count = phase.len();
        let expected_words = row_count.saturating_mul(words_per_row);

        if z_words.len() != expected_words {
            return Err(QiError::LengthMismatch {
                context: "packed Pauli z storage",
                expected: expected_words,
                actual: z_words.len(),
            });
        }
        if x_words.len() != expected_words {
            return Err(QiError::LengthMismatch {
                context: "packed Pauli x storage",
                expected: expected_words,
                actual: x_words.len(),
            });
        }

        let mut rows = Self {
            num_qubits: num_qubits.get(),
            words_per_row,
            z_words,
            x_words,
            phase,
        };
        rows.validate()?;
        rows.canonicalize();
        Ok(rows)
    }

    /// Construct packed rows from owned Paulis that all have the same qubit
    /// count.
    pub fn from_paulis(paulis: &[Pauli]) -> Result<Self, QiError> {
        let Some(first) = paulis.first() else {
            return Self::new(NumQubits::new(0), Vec::new(), Vec::new(), Vec::new());
        };

        let num_qubits = first.num_qubits();
        let words_per_row = words_for_qubits(num_qubits);
        let mut z_words = Vec::with_capacity(paulis.len().saturating_mul(words_per_row));
        let mut x_words = Vec::with_capacity(paulis.len().saturating_mul(words_per_row));
        let mut phase = Vec::with_capacity(paulis.len());

        for pauli in paulis {
            if pauli.num_qubits() != num_qubits {
                return Err(QiError::IncompatibleSubsystems {
                    left: vec![2; num_qubits as usize].into_boxed_slice(),
                    right: vec![2; pauli.num_qubits() as usize].into_boxed_slice(),
                });
            }
            z_words.extend_from_slice(pauli.z_words());
            x_words.extend_from_slice(pauli.x_words());
            phase.push(pauli.phase().value());
        }

        Self::new(NumQubits::new(num_qubits), z_words, x_words, phase)
    }

    /// Return the number of rows stored in the container.
    #[must_use]
    pub fn rows(&self) -> usize {
        self.phase.len()
    }

    /// Return the number of qubits per row.
    #[must_use]
    pub const fn num_qubits(&self) -> u32 {
        self.num_qubits
    }

    /// Return the number of packed words per row.
    #[must_use]
    pub const fn words_per_row(&self) -> usize {
        self.words_per_row
    }

    /// Return a borrowed row view.
    #[must_use]
    pub fn row(&self, row: usize) -> Option<PackedPauliRowRef<'_>> {
        if row >= self.rows() {
            return None;
        }
        let start = row.saturating_mul(self.words_per_row);
        let end = start + self.words_per_row;
        Some(PackedPauliRowRef {
            num_qubits: self.num_qubits,
            z_words: &self.z_words[start..end],
            x_words: &self.x_words[start..end],
            phase: self.phase[row],
        })
    }

    /// Iterate over borrowed row views in stable row-major order.
    pub fn iter_rows(&self) -> impl ExactSizeIterator<Item = PackedPauliRowRef<'_>> + '_ {
        (0..self.rows()).map(|row| {
            let start = row.saturating_mul(self.words_per_row);
            let end = start + self.words_per_row;
            PackedPauliRowRef {
                num_qubits: self.num_qubits,
                z_words: &self.z_words[start..end],
                x_words: &self.x_words[start..end],
                phase: self.phase[row],
            }
        })
    }

    /// Return the packed row-major `z` storage.
    #[must_use]
    pub fn z_storage(&self) -> &[u64] {
        &self.z_words
    }

    /// Return the packed row-major `x` storage.
    #[must_use]
    pub fn x_storage(&self) -> &[u64] {
        &self.x_words
    }

    /// Return the packed row-major phase storage.
    #[must_use]
    pub fn phase_storage(&self) -> &[u8] {
        &self.phase
    }

    /// Return a new container gathering rows in the order given by `indices`.
    pub fn gather_rows(&self, indices: &[usize]) -> Result<Self, QiError> {
        let mut z_words = Vec::with_capacity(indices.len().saturating_mul(self.words_per_row));
        let mut x_words = Vec::with_capacity(indices.len().saturating_mul(self.words_per_row));
        let mut phase = Vec::with_capacity(indices.len());

        for index in indices {
            let Some(row) = self.row(*index) else {
                return Err(QiError::LengthMismatch {
                    context: "packed Pauli row gather index",
                    expected: self.rows(),
                    actual: *index,
                });
            };
            z_words.extend_from_slice(row.z_words());
            x_words.extend_from_slice(row.x_words());
            phase.push(row.phase().value());
        }

        Self::new(NumQubits::new(self.num_qubits), z_words, x_words, phase)
    }

    /// Compare two row indices using canonical row order.
    pub fn compare_rows(&self, left: usize, right: usize) -> Result<Ordering, QiError> {
        let Some(left_row) = self.row(left) else {
            return Err(QiError::LengthMismatch {
                context: "packed Pauli left row index",
                expected: self.rows(),
                actual: left,
            });
        };
        let Some(right_row) = self.row(right) else {
            return Err(QiError::LengthMismatch {
                context: "packed Pauli right row index",
                expected: self.rows(),
                actual: right,
            });
        };
        Ok(super::pauli_list::compare_row_refs(left_row, right_row))
    }
}

impl Validate for PackedPauliRows {
    fn validate(&self) -> Result<(), QiError> {
        let expected_words = self.rows().saturating_mul(self.words_per_row);
        if self.z_words.len() != expected_words {
            return Err(QiError::LengthMismatch {
                context: "packed Pauli z storage",
                expected: expected_words,
                actual: self.z_words.len(),
            });
        }
        if self.x_words.len() != expected_words {
            return Err(QiError::LengthMismatch {
                context: "packed Pauli x storage",
                expected: expected_words,
                actual: self.x_words.len(),
            });
        }
        if self.phase.iter().any(|phase| *phase >= 4) {
            return Err(QiError::NotCanonical {
                ordering: qi_core::CanonicalOrd::LeastNonNegativePhaseResidue,
            });
        }

        for row in self.iter_rows() {
            row.to_pauli()?.validate()?;
        }
        Ok(())
    }
}

impl Canonicalize for PackedPauliRows {
    fn canonicalize(&mut self) {
        for value in &mut self.phase {
            *value %= 4;
        }
        let trailing_mask = crate::pauli::used_bits_mask(self.num_qubits);
        if trailing_mask == u64::MAX || self.words_per_row == 0 {
            return;
        }

        for row in 0..self.rows() {
            let last = row.saturating_mul(self.words_per_row) + (self.words_per_row - 1);
            self.z_words[last] &= trailing_mask;
            self.x_words[last] &= trailing_mask;
        }
    }
}

/// A borrowed row view into [`PackedPauliRows`].
///
/// Invariants:
/// - the slices point to exactly one row of a validated `PackedPauliRows`
///   container
/// - the stored phase is a canonical residue in `0..4`
///
/// Canonical form:
/// - borrowed slices in stable row-major order
///
/// Complexity:
/// - queries are `O(1)`
/// - conversion to an owned [`Pauli`] is `O(words_per_row)`
///
/// Panic safety:
/// - this view is panic-free
#[derive(Debug, Clone, Copy)]
pub struct PackedPauliRowRef<'a> {
    num_qubits: u32,
    z_words: &'a [u64],
    x_words: &'a [u64],
    phase: u8,
}

impl<'a> PackedPauliRowRef<'a> {
    /// Return the qubit count for this row.
    #[must_use]
    pub const fn num_qubits(self) -> u32 {
        self.num_qubits
    }

    /// Return the borrowed packed `z` words for this row.
    #[must_use]
    pub const fn z_words(self) -> &'a [u64] {
        self.z_words
    }

    /// Return the borrowed packed `x` words for this row.
    #[must_use]
    pub const fn x_words(self) -> &'a [u64] {
        self.x_words
    }

    /// Return the canonical phase residue for this row.
    #[must_use]
    pub fn phase(self) -> Phase4 {
        Phase4::new(i32::from(self.phase))
    }

    /// Convert the row to an owned [`Pauli`].
    pub fn to_pauli(self) -> Result<Pauli, QiError> {
        Pauli::from_symplectic(
            NumQubits::new(self.num_qubits),
            self.z_words.to_vec(),
            self.x_words.to_vec(),
            self.phase(),
        )
    }
}

#[cfg(test)]
mod tests {
    use qi_core::{NumQubits, Phase4};

    use super::PackedPauliRows;
    use crate::{Pauli, PauliAxis};

    #[test]
    fn packed_rows_round_trip_rows() -> Result<(), qi_core::QiError> {
        let rows = PackedPauliRows::from_paulis(&[
            Pauli::from_label("XYZ")?,
            Pauli::from_sparse(
                NumQubits::new(3),
                &[0, 2],
                &[PauliAxis::Z, PauliAxis::Y],
                Phase4::new(0),
            )?,
        ])?;

        assert_eq!(rows.rows(), 2);
        assert_eq!(
            rows.row(1)
                .ok_or(qi_core::QiError::BackendUnavailable {
                    backend: "packed rows row access",
                })?
                .to_pauli()?
                .to_label(),
            "ZIY"
        );
        Ok(())
    }
}
