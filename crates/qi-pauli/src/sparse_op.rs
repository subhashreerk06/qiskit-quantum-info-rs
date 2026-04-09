//! Sparse Pauli operators.

use qi_core::{
    Adjoint, Canonicalize, ComplexScalar, ComplexScalar64, Compose, Expand, HasNumQubits,
    NumQubits, PermuteQargs, Phase4, QiError, Tensor, Validate,
};
use qi_ops::Operator;

use crate::{
    pauli::MAX_DENSE_MATRIX_QUBITS, pauli_list::compare_row_refs, PackedPauliRowRef,
    PackedPauliRows, Pauli, PauliAxis,
};

/// A sparse Pauli term for sparse-list I/O.
///
/// Invariants:
/// - `indices` are strictly ascending and duplicate-free
/// - `indices.len() == axes.len()`
/// - `axes` contains only non-identity terms
/// - `coeff` is the numeric coefficient attached to the term
///
/// Canonical form:
/// - sparse indices are stored in ascending order with left-to-right qubit
///   semantics
///
/// Complexity:
/// - construction validation is `O(k)` in the sparse support size
///
/// Panic safety:
/// - invalid input is reported through [`QiError`]
#[derive(Debug, Clone, PartialEq)]
pub struct SparsePauliTerm {
    indices: Vec<u32>,
    axes: Vec<PauliAxis>,
    phase: Phase4,
    coeff: ComplexScalar64,
}

impl SparsePauliTerm {
    /// Construct a sparse Pauli term.
    pub fn new(
        indices: Vec<u32>,
        axes: Vec<PauliAxis>,
        phase: Phase4,
        coeff: ComplexScalar64,
    ) -> Result<Self, QiError> {
        if indices.len() != axes.len() {
            return Err(QiError::LengthMismatch {
                context: "SparsePauliTerm axes",
                expected: indices.len(),
                actual: axes.len(),
            });
        }
        let _ = qi_core::Qargs::new(indices.clone())?;
        if let Some((index, _)) = axes
            .iter()
            .enumerate()
            .find(|(_, axis)| matches!(axis, PauliAxis::I))
        {
            return Err(QiError::InvalidSparseTerm {
                index: indices[index],
                detail: "identity axes are not permitted in sparse Pauli terms",
            });
        }
        Ok(Self {
            indices,
            axes,
            phase,
            coeff,
        })
    }

    /// Return the sparse indices.
    #[must_use]
    pub fn indices(&self) -> &[u32] {
        &self.indices
    }

    /// Return the sparse axes.
    #[must_use]
    pub fn axes(&self) -> &[PauliAxis] {
        &self.axes
    }

    /// Return the phase residue.
    #[must_use]
    pub const fn phase(&self) -> Phase4 {
        self.phase
    }

    /// Return the numeric coefficient.
    #[must_use]
    pub const fn coeff(&self) -> ComplexScalar64 {
        self.coeff
    }
}

/// A sparse operator expressed as a numeric linear combination of packed Pauli
/// rows.
///
/// Invariants:
/// - `paulis.rows() == coeffs.len()`
/// - every coefficient belongs to the Pauli at the same row index
/// - numeric kernels are branch-free with respect to symbolic coefficient modes
///   because this wave stores only numeric coefficients
///
/// Canonical form:
/// - canonical row order is lexicographic on packed `z` words, then packed `x`
///   words, then phase residue, with stable original-index tie-breaking
/// - `simplify()` canonicalizes to that order, coalesces exact duplicate Paulis,
///   and prunes zero coefficients
///
/// Complexity:
/// - `simplify()` is `O(m log m * words_per_row)` for `m` terms, followed by a
///   linear segmented reduction
/// - `compose`, `tensor`, and `expand` are `O(mn * words_per_row)` for `m` and
///   `n` terms
/// - dense conversion is `O(m * 4^n)` and guarded to small `n`
///
/// Panic safety:
/// - all public constructors and operations validate input and return
///   [`QiError`]
#[derive(Debug, Clone, PartialEq)]
pub struct SparsePauliOp {
    num_qubits: u32,
    paulis: PackedPauliRows,
    coeffs: Vec<ComplexScalar64>,
}

impl SparsePauliOp {
    /// Construct a sparse operator from packed rows and numeric coefficients.
    pub fn new(paulis: PackedPauliRows, coeffs: Vec<ComplexScalar64>) -> Result<Self, QiError> {
        if paulis.rows() != coeffs.len() {
            return Err(QiError::CoeffLengthMismatch {
                expected: paulis.rows(),
                actual: coeffs.len(),
            });
        }
        let op = Self {
            num_qubits: paulis.num_qubits(),
            paulis,
            coeffs,
        };
        op.validate()?;
        Ok(op)
    }

    /// Construct an operator from dense-label terms.
    pub fn from_list(items: &[(&str, ComplexScalar64)]) -> Result<Self, QiError> {
        let mut paulis = Vec::with_capacity(items.len());
        let mut coeffs = Vec::with_capacity(items.len());
        for (label, coeff) in items {
            paulis.push(Pauli::from_label(label)?);
            coeffs.push(*coeff);
        }
        let rows = PackedPauliRows::from_paulis(&paulis)?;
        Self::new(rows, coeffs)
    }

    /// Construct an operator from sparse Pauli terms.
    pub fn from_sparse_list(
        num_qubits: NumQubits,
        items: &[SparsePauliTerm],
    ) -> Result<Self, QiError> {
        let mut paulis = Vec::with_capacity(items.len());
        let mut coeffs = Vec::with_capacity(items.len());
        for item in items {
            paulis.push(Pauli::from_sparse(
                num_qubits,
                item.indices(),
                item.axes(),
                item.phase(),
            )?);
            coeffs.push(item.coeff());
        }
        Self::new(PackedPauliRows::from_paulis(&paulis)?, coeffs)
    }

    /// Return the number of terms.
    #[must_use]
    pub fn len(&self) -> usize {
        self.coeffs.len()
    }

    /// Return whether the operator has no terms.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.coeffs.is_empty()
    }

    /// Return the shared qubit count.
    #[must_use]
    pub const fn num_qubits(&self) -> u32 {
        self.num_qubits
    }

    /// Return the packed Pauli rows.
    #[must_use]
    pub const fn paulis(&self) -> &PackedPauliRows {
        &self.paulis
    }

    /// Return the numeric coefficients.
    #[must_use]
    pub fn coeffs(&self) -> &[ComplexScalar64] {
        &self.coeffs
    }

    /// Return terms as dense labels and coefficients in current row order.
    pub fn to_list(&self) -> Result<Vec<(String, ComplexScalar64)>, QiError> {
        self.paulis
            .iter_rows()
            .zip(self.coeffs.iter().copied())
            .map(|(row, coeff)| row.to_pauli().map(|pauli| (pauli.to_label(), coeff)))
            .collect()
    }

    /// Return terms as sparse Pauli terms in current row order.
    pub fn to_sparse_list(&self) -> Result<Vec<SparsePauliTerm>, QiError> {
        self.paulis
            .iter_rows()
            .zip(self.coeffs.iter().copied())
            .map(|(row, coeff)| sparse_term_from_row(row, coeff))
            .collect()
    }

    /// Return the deterministic canonical argsort permutation.
    #[must_use]
    pub fn argsort(&self) -> Vec<usize> {
        let mut indices = (0..self.len()).collect::<Vec<_>>();
        indices.sort_by(|left, right| self.compare_indices(*left, *right).then(left.cmp(right)));
        indices
    }

    /// Return a copy sorted by canonical Pauli row order.
    pub fn sort(&self) -> Result<Self, QiError> {
        let order = self.argsort();
        let rows = self.paulis.gather_rows(&order)?;
        let coeffs = order.iter().map(|index| self.coeffs[*index]).collect();
        Self::new(rows, coeffs)
    }

    /// Canonicalize row order, coalesce exact duplicate rows, and prune zero
    /// coefficients.
    pub fn simplify(&self, tol: qi_core::Tolerance) -> Result<Self, QiError> {
        if self.is_empty() {
            return Self::new(
                PackedPauliRows::new(
                    NumQubits::new(self.num_qubits),
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                )?,
                Vec::new(),
            );
        }

        let order = self.argsort();
        let sorted_rows = self.paulis.gather_rows(&order)?;
        let sorted_coeffs = order
            .iter()
            .map(|index| self.coeffs[*index])
            .collect::<Vec<_>>();

        let mut reduced_order = Vec::new();
        let mut reduced_coeffs = Vec::new();
        let mut current_row = 0usize;
        while current_row < sorted_rows.rows() {
            let Some(row_ref) = sorted_rows.row(current_row) else {
                return Err(QiError::LengthMismatch {
                    context: "simplify current row index",
                    expected: sorted_rows.rows(),
                    actual: current_row,
                });
            };
            let mut coeff = sorted_coeffs[current_row];
            let mut next = current_row + 1;
            while next < sorted_rows.rows() {
                let Some(next_row) = sorted_rows.row(next) else {
                    return Err(QiError::LengthMismatch {
                        context: "simplify next row index",
                        expected: sorted_rows.rows(),
                        actual: next,
                    });
                };
                if compare_row_refs(row_ref, next_row) != std::cmp::Ordering::Equal {
                    break;
                }
                coeff += sorted_coeffs[next];
                next += 1;
            }

            if !complex_is_zero(coeff, tol) {
                reduced_order.push(current_row);
                reduced_coeffs.push(coeff);
            }
            current_row = next;
        }

        let rows = sorted_rows.gather_rows(&reduced_order)?;
        Self::new(rows, reduced_coeffs)
    }

    /// Chop small real and imaginary parts and remove resulting zero terms.
    pub fn chop(&self, tol: qi_core::Tolerance) -> Result<Self, QiError> {
        let coeffs = self
            .coeffs
            .iter()
            .copied()
            .map(|coeff| chop_complex(coeff, tol))
            .collect::<Vec<_>>();
        Self::new(self.paulis.clone(), coeffs)?.simplify(tol)
    }

    /// Conjugate the operator elementwise.
    pub fn conjugate(&self) -> Result<Self, QiError> {
        let mut rows = Vec::with_capacity(self.len());
        let mut coeffs = Vec::with_capacity(self.len());
        for (row, coeff) in self.paulis.iter_rows().zip(self.coeffs.iter().copied()) {
            rows.push(row.to_pauli()?.conjugate());
            coeffs.push(coeff.conj());
        }
        Self::new(PackedPauliRows::from_paulis(&rows)?, coeffs)
    }

    /// Transpose the operator.
    pub fn transpose(&self) -> Result<Self, QiError> {
        let mut rows = Vec::with_capacity(self.len());
        for row in self.paulis.iter_rows() {
            rows.push(row.to_pauli()?.transpose());
        }
        Self::new(PackedPauliRows::from_paulis(&rows)?, self.coeffs.clone())
    }

    /// Raise the operator to a non-negative integer power.
    pub fn power(&self, exponent: u32, tol: qi_core::Tolerance) -> Result<Self, QiError> {
        let identity_label = "I".repeat(self.num_qubits as usize);
        if exponent == 0 {
            return Self::from_list(&[(identity_label.as_str(), ComplexScalar64::new(1.0, 0.0))]);
        }

        let mut base = self.clone();
        let mut remaining = exponent;
        let mut result =
            Self::from_list(&[(identity_label.as_str(), ComplexScalar64::new(1.0, 0.0))])?;

        while remaining > 0 {
            if remaining & 1 == 1 {
                result = result.compose(&base, None)?.simplify(tol)?;
            }
            remaining >>= 1;
            if remaining > 0 {
                base = base.compose(&base, None)?.simplify(tol)?;
            }
        }
        Ok(result)
    }

    /// Return whether this operator is approximately equivalent to `other`.
    pub fn equiv(&self, other: &Self, tol: qi_core::Tolerance) -> Result<bool, QiError> {
        let diff = Self::sum(
            &[
                self.clone(),
                other.clone().scale(ComplexScalar64::new(-1.0, 0.0)),
            ],
            tol,
        )?;
        Ok(diff.is_empty())
    }

    /// Return a scaled copy of the operator.
    #[must_use]
    pub fn scale(mut self, factor: ComplexScalar64) -> Self {
        for coeff in &mut self.coeffs {
            *coeff *= factor;
        }
        self
    }

    /// Sum several sparse Pauli operators and simplify the result.
    pub fn sum(ops: &[Self], tol: qi_core::Tolerance) -> Result<Self, QiError> {
        let Some(first) = ops.first() else {
            return Self::new(
                PackedPauliRows::new(NumQubits::new(0), Vec::new(), Vec::new(), Vec::new())?,
                Vec::new(),
            );
        };
        let num_qubits = first.num_qubits;
        let total_terms: usize = ops.iter().map(Self::len).sum();
        let words_per_row = first.paulis.words_per_row();
        let mut z_words = Vec::with_capacity(total_terms.saturating_mul(words_per_row));
        let mut x_words = Vec::with_capacity(total_terms.saturating_mul(words_per_row));
        let mut phase = Vec::with_capacity(total_terms);
        let mut coeffs = Vec::with_capacity(total_terms);

        for op in ops {
            if op.num_qubits != num_qubits {
                return Err(QiError::IncompatibleSubsystems {
                    left: vec![2; num_qubits as usize].into_boxed_slice(),
                    right: vec![2; op.num_qubits as usize].into_boxed_slice(),
                });
            }
            z_words.extend_from_slice(op.paulis.z_storage());
            x_words.extend_from_slice(op.paulis.x_storage());
            phase.extend_from_slice(op.paulis.phase_storage());
            coeffs.extend_from_slice(&op.coeffs);
        }

        Self::new(
            PackedPauliRows::new(NumQubits::new(num_qubits), z_words, x_words, phase)?,
            coeffs,
        )?
        .simplify(tol)
    }

    /// Convert to a dense row-major matrix for small qubit counts.
    pub fn to_matrix(&self) -> Result<Vec<ComplexScalar>, QiError> {
        if self.num_qubits > MAX_DENSE_MATRIX_QUBITS {
            return Err(QiError::DenseMatrixTooLarge {
                num_qubits: self.num_qubits,
                max_qubits: MAX_DENSE_MATRIX_QUBITS,
            });
        }

        let dim = 1usize << self.num_qubits;
        let mut matrix = vec![ComplexScalar::new(0.0, 0.0); dim.saturating_mul(dim)];
        for (row, coeff) in self.paulis.iter_rows().zip(self.coeffs.iter().copied()) {
            let pauli_matrix = row.to_pauli()?.to_dense_matrix()?;
            for (target, source) in matrix.iter_mut().zip(pauli_matrix.iter()) {
                *target += coeff * *source;
            }
        }
        Ok(matrix)
    }

    /// Convert to a dense [`Operator`].
    pub fn to_operator(&self) -> Result<Operator, QiError> {
        Operator::from_pauli_matrix(NumQubits::new(self.num_qubits), self.to_matrix()?)
    }

    /// Partition terms into deterministic commuting groups induced by the
    /// implicit symplectic commutation graph.
    pub fn group_commuting(&self) -> Result<Vec<Self>, QiError> {
        let sorted = self.sort()?;
        let mut groups: Vec<Vec<usize>> = Vec::new();

        'outer: for index in 0..sorted.len() {
            let Some(candidate_row) = sorted.paulis.row(index) else {
                return Err(QiError::LengthMismatch {
                    context: "group commuting candidate row index",
                    expected: sorted.len(),
                    actual: index,
                });
            };
            let candidate = candidate_row.to_pauli()?;
            for group in &mut groups {
                let mut commutes = true;
                for member in group.iter().copied() {
                    let Some(existing_row) = sorted.paulis.row(member) else {
                        return Err(QiError::LengthMismatch {
                            context: "group commuting member row index",
                            expected: sorted.len(),
                            actual: member,
                        });
                    };
                    let existing = existing_row.to_pauli()?;
                    if !candidate.commutes_with(&existing)? {
                        commutes = false;
                        break;
                    }
                }
                if commutes {
                    group.push(index);
                    continue 'outer;
                }
            }
            groups.push(vec![index]);
        }

        groups
            .into_iter()
            .map(|group| {
                let rows = sorted.paulis.gather_rows(&group)?;
                let coeffs = group.iter().map(|index| sorted.coeffs[*index]).collect();
                Self::new(rows, coeffs)
            })
            .collect()
    }

    /// Compute the expectation value against a statevector.
    pub fn expectation_value_statevector(
        &self,
        statevector: &[ComplexScalar64],
    ) -> Result<ComplexScalar64, QiError> {
        let expected = 1usize << self.num_qubits;
        if statevector.len() != expected {
            return Err(QiError::LengthMismatch {
                context: "statevector expectation input",
                expected,
                actual: statevector.len(),
            });
        }

        let mut value = ComplexScalar64::new(0.0, 0.0);
        for (row, coeff) in self.paulis.iter_rows().zip(self.coeffs.iter().copied()) {
            let pauli = row.to_pauli()?;
            let phase = match pauli.phase().value() {
                0 => ComplexScalar64::new(1.0, 0.0),
                1 => ComplexScalar64::new(0.0, -1.0),
                2 => ComplexScalar64::new(-1.0, 0.0),
                3 => ComplexScalar64::new(0.0, 1.0),
                _ => unreachable!(),
            };
            let mut term = ComplexScalar64::new(0.0, 0.0);
            for index in 0..expected {
                let target = flip_index_by_x(&pauli, index);
                let sign = if z_parity_for_basis_index(&pauli, target) {
                    -1.0
                } else {
                    1.0
                };
                term += statevector[index].conj()
                    * (phase * ComplexScalar64::new(sign, 0.0))
                    * statevector[target];
            }
            value += coeff * term;
        }
        Ok(value)
    }

    /// Compute the expectation value against a computational-basis bitstring.
    pub fn expectation_value_basis_bits(&self, bits: &[bool]) -> Result<ComplexScalar64, QiError> {
        if bits.len() != self.num_qubits as usize {
            return Err(QiError::LengthMismatch {
                context: "basis expectation input",
                expected: self.num_qubits as usize,
                actual: bits.len(),
            });
        }

        let mut total = ComplexScalar64::new(0.0, 0.0);
        for (row, coeff) in self.paulis.iter_rows().zip(self.coeffs.iter().copied()) {
            let pauli = row.to_pauli()?;
            if pauli.x_words().iter().any(|word| *word != 0) {
                continue;
            }
            let phase = match pauli.phase().value() {
                0 => ComplexScalar64::new(1.0, 0.0),
                1 => ComplexScalar64::new(0.0, -1.0),
                2 => ComplexScalar64::new(-1.0, 0.0),
                3 => ComplexScalar64::new(0.0, 1.0),
                _ => unreachable!(),
            };
            let parity = bits
                .iter()
                .enumerate()
                .filter(|(index, _)| pauli.z_words()[index / 64] & (1u64 << (index % 64)) != 0)
                .fold(false, |acc, (_, bit)| acc ^ *bit);
            let sign = if parity { -1.0 } else { 1.0 };
            total += coeff * phase * ComplexScalar64::new(sign, 0.0);
        }
        Ok(total)
    }
}

impl Validate for SparsePauliOp {
    fn validate(&self) -> Result<(), QiError> {
        self.paulis.validate()?;
        if self.paulis.rows() != self.coeffs.len() {
            return Err(QiError::CoeffLengthMismatch {
                expected: self.paulis.rows(),
                actual: self.coeffs.len(),
            });
        }
        Ok(())
    }
}

impl HasNumQubits for SparsePauliOp {
    fn num_qubits(&self) -> Option<u32> {
        Some(self.num_qubits)
    }
}

impl Adjoint for SparsePauliOp {
    fn adjoint(&self) -> Self {
        let mut rows = Vec::with_capacity(self.len());
        for row in self.paulis.iter_rows() {
            match row.to_pauli() {
                Ok(pauli) => rows.push(pauli.adjoint()),
                Err(error) => panic!("validated SparsePauliOp row failed to decode: {error}"),
            }
        }
        let coeffs = self
            .coeffs
            .iter()
            .map(|coeff| coeff.conj())
            .collect::<Vec<_>>();
        match PackedPauliRows::from_paulis(&rows).and_then(|rows| Self::new(rows, coeffs)) {
            Ok(op) => op,
            Err(error) => panic!("validated SparsePauliOp adjoint failed: {error}"),
        }
    }
}

impl Tensor for SparsePauliOp {
    type Output = Result<Self, QiError>;

    fn tensor(&self, rhs: &Self) -> Self::Output {
        let mut paulis = Vec::with_capacity(self.len().saturating_mul(rhs.len()));
        let mut coeffs = Vec::with_capacity(self.len().saturating_mul(rhs.len()));
        for (left_row, left_coeff) in self.paulis.iter_rows().zip(self.coeffs.iter().copied()) {
            let left = left_row.to_pauli()?;
            for (right_row, right_coeff) in rhs.paulis.iter_rows().zip(rhs.coeffs.iter().copied()) {
                paulis.push(left.tensor(&right_row.to_pauli()?));
                coeffs.push(left_coeff * right_coeff);
            }
        }
        Self::new(PackedPauliRows::from_paulis(&paulis)?, coeffs)
    }
}

impl Expand for SparsePauliOp {
    type Output = Result<Self, QiError>;

    fn expand(&self, rhs: &Self) -> Self::Output {
        rhs.tensor(self)
    }
}

impl Compose for SparsePauliOp {
    type Output = Self;

    fn compose(&self, rhs: &Self, qargs: Option<&[u32]>) -> Result<Self::Output, QiError> {
        let mut paulis = Vec::with_capacity(self.len().saturating_mul(rhs.len()));
        let mut coeffs = Vec::with_capacity(self.len().saturating_mul(rhs.len()));
        for (left_row, left_coeff) in self.paulis.iter_rows().zip(self.coeffs.iter().copied()) {
            let left = left_row.to_pauli()?;
            for (right_row, right_coeff) in rhs.paulis.iter_rows().zip(rhs.coeffs.iter().copied()) {
                paulis.push(left.compose(&right_row.to_pauli()?, qargs)?);
                coeffs.push(left_coeff * right_coeff);
            }
        }
        Self::new(PackedPauliRows::from_paulis(&paulis)?, coeffs)
    }
}

impl PermuteQargs for SparsePauliOp {
    fn permute(&self, perm: &[u32]) -> Result<Self, QiError> {
        let paulis = self
            .paulis
            .iter_rows()
            .map(|row| row.to_pauli()?.permute(perm))
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(PackedPauliRows::from_paulis(&paulis)?, self.coeffs.clone())
    }
}

impl Canonicalize for SparsePauliOp {
    fn canonicalize(&mut self) {
        self.paulis.canonicalize();
    }
}

fn complex_is_zero(value: ComplexScalar64, tol: qi_core::Tolerance) -> bool {
    tol.approx_eq_f64(value.re, 0.0) && tol.approx_eq_f64(value.im, 0.0)
}

fn chop_complex(value: ComplexScalar64, tol: qi_core::Tolerance) -> ComplexScalar64 {
    ComplexScalar64::new(
        if tol.approx_eq_f64(value.re, 0.0) {
            0.0
        } else {
            value.re
        },
        if tol.approx_eq_f64(value.im, 0.0) {
            0.0
        } else {
            value.im
        },
    )
}

fn sparse_term_from_row(
    row: PackedPauliRowRef<'_>,
    coeff: ComplexScalar64,
) -> Result<SparsePauliTerm, QiError> {
    let pauli = row.to_pauli()?;
    let mut indices = Vec::new();
    let mut axes = Vec::new();
    for qubit in 0..pauli.num_qubits() {
        let z = pauli.z_words()[(qubit / 64) as usize] & (1u64 << (qubit % 64)) != 0;
        let x = pauli.x_words()[(qubit / 64) as usize] & (1u64 << (qubit % 64)) != 0;
        let axis = PauliAxis::from_bits(z, x);
        if axis != PauliAxis::I {
            indices.push(qubit);
            axes.push(axis);
        }
    }
    SparsePauliTerm::new(indices, axes, pauli.phase(), coeff)
}

impl SparsePauliOp {
    fn compare_indices(&self, left: usize, right: usize) -> std::cmp::Ordering {
        let words_per_row = self.paulis.words_per_row();
        let left_start = left.saturating_mul(words_per_row);
        let right_start = right.saturating_mul(words_per_row);
        let left_end = left_start + words_per_row;
        let right_end = right_start + words_per_row;

        self.paulis.z_storage()[left_start..left_end]
            .cmp(&self.paulis.z_storage()[right_start..right_end])
            .then(
                self.paulis.x_storage()[left_start..left_end]
                    .cmp(&self.paulis.x_storage()[right_start..right_end]),
            )
            .then(self.paulis.phase_storage()[left].cmp(&self.paulis.phase_storage()[right]))
    }
}

fn flip_index_by_x(pauli: &Pauli, index: usize) -> usize {
    let mut target = index;
    for qubit in 0..pauli.num_qubits() as usize {
        if pauli.x_words()[qubit / 64] & (1u64 << (qubit % 64)) != 0 {
            target ^= 1usize << qubit;
        }
    }
    target
}

fn z_parity_for_basis_index(pauli: &Pauli, index: usize) -> bool {
    let mut parity = false;
    for qubit in 0..pauli.num_qubits() as usize {
        let z = pauli.z_words()[qubit / 64] & (1u64 << (qubit % 64)) != 0;
        let bit = ((index >> qubit) & 1usize) == 1;
        parity ^= z && bit;
    }
    parity
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use qi_core::{Compose, Expand, PermuteQargs, Tensor, Tolerance};

    use super::{SparsePauliOp, SparsePauliTerm};
    use crate::{PauliAxis, PauliList};

    fn coeff(re: f64, im: f64) -> qi_core::ComplexScalar64 {
        qi_core::ComplexScalar64::new(re, im)
    }

    #[test]
    fn pauli_list_interops_with_packed_rows() -> Result<(), qi_core::QiError> {
        let list = PauliList::from_labels(&["X", "Z"])?;
        assert_eq!(
            list.row(0)
                .ok_or(qi_core::QiError::BackendUnavailable { backend: "row" })?
                .to_pauli()?
                .to_label(),
            "X"
        );
        assert_eq!(list.to_labels()?, vec!["X", "Z"]);
        Ok(())
    }

    #[test]
    fn sparse_pauli_from_and_to_list_round_trips() -> Result<(), qi_core::QiError> {
        let op = SparsePauliOp::from_list(&[("X", coeff(1.0, 0.0)), ("-iY", coeff(0.0, 2.0))])?;
        let list = op.to_list()?;
        assert_eq!(list[0].0, "X");
        assert_eq!(list[1].0, "-iY");
        Ok(())
    }

    #[test]
    fn sparse_pauli_sparse_list_round_trip() -> Result<(), qi_core::QiError> {
        let op = SparsePauliOp::from_sparse_list(
            qi_core::NumQubits::new(3),
            &[SparsePauliTerm::new(
                vec![0, 2],
                vec![PauliAxis::X, PauliAxis::Z],
                qi_core::Phase4::new(0),
                coeff(1.0, 0.0),
            )?],
        )?;
        let terms = op.to_sparse_list()?;
        assert_eq!(terms[0].indices(), &[0, 2]);
        assert_eq!(terms[0].axes(), &[PauliAxis::X, PauliAxis::Z]);
        Ok(())
    }

    #[test]
    fn simplify_coalesces_duplicates_and_prunes_zero() -> Result<(), qi_core::QiError> {
        let op = SparsePauliOp::from_list(&[
            ("X", coeff(1.0, 0.0)),
            ("X", coeff(-1.0, 0.0)),
            ("Z", coeff(2.0, 0.0)),
            ("Z", coeff(3.0, 0.0)),
        ])?;
        let simplified = op.simplify(Tolerance::new(1.0e-12, 1.0e-12)?)?;
        assert_eq!(
            simplified.to_list()?,
            vec![("Z".to_string(), coeff(5.0, 0.0))]
        );
        Ok(())
    }

    #[test]
    fn sort_and_argsort_are_deterministic() -> Result<(), qi_core::QiError> {
        let op = SparsePauliOp::from_list(&[
            ("Z", coeff(1.0, 0.0)),
            ("I", coeff(2.0, 0.0)),
            ("X", coeff(3.0, 0.0)),
        ])?;
        assert_eq!(op.argsort(), vec![1, 2, 0]);
        assert_eq!(
            op.sort()?
                .to_list()?
                .into_iter()
                .map(|(label, _)| label)
                .collect::<Vec<_>>(),
            vec!["I", "X", "Z"]
        );
        Ok(())
    }

    #[test]
    fn group_commuting_is_stable() -> Result<(), qi_core::QiError> {
        let op = SparsePauliOp::from_list(&[
            ("X", coeff(1.0, 0.0)),
            ("Z", coeff(1.0, 0.0)),
            ("I", coeff(1.0, 0.0)),
            ("X", coeff(2.0, 0.0)),
        ])?;
        let groups = op.group_commuting()?;
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].to_list()?.len(), 3);
        assert_eq!(groups[1].to_list()?.len(), 1);
        Ok(())
    }

    #[test]
    fn tensor_expand_and_compose_cover_edge_cases() -> Result<(), qi_core::QiError> {
        let left = SparsePauliOp::from_list(&[("X", coeff(2.0, 0.0))])?;
        let right = SparsePauliOp::from_list(&[("Z", coeff(3.0, 0.0))])?;
        assert_eq!(left.tensor(&right)?.to_list()?[0].0, "XZ");
        assert_eq!(left.expand(&right)?.to_list()?[0].0, "ZX");
        assert_eq!(left.compose(&right, None)?.to_list()?[0].0, "-iY");
        Ok(())
    }

    #[test]
    fn power_handles_edge_cases() -> Result<(), qi_core::QiError> {
        let op = SparsePauliOp::from_list(&[("X", coeff(1.0, 0.0))])?;
        let tol = Tolerance::new(1.0e-12, 1.0e-12)?;
        assert_eq!(op.power(0, tol)?.to_list()?[0].0, "I");
        assert_eq!(op.power(2, tol)?.simplify(tol)?.to_list()?[0].0, "I");
        Ok(())
    }

    #[test]
    fn to_matrix_matches_small_known_case() -> Result<(), qi_core::QiError> {
        let op = SparsePauliOp::from_list(&[("X", coeff(1.0, 0.0)), ("Z", coeff(1.0, 0.0))])?;
        let matrix = op.to_matrix()?;
        assert_eq!(matrix.len(), 4);
        assert_eq!(matrix[0], coeff(1.0, 0.0));
        assert_eq!(matrix[1], coeff(1.0, 0.0));
        assert_eq!(matrix[2], coeff(1.0, 0.0));
        assert_eq!(matrix[3], coeff(-1.0, 0.0));
        Ok(())
    }

    #[test]
    fn expectation_values_work() -> Result<(), qi_core::QiError> {
        let op = SparsePauliOp::from_list(&[("Z", coeff(2.0, 0.0))])?;
        let basis = op.expectation_value_basis_bits(&[true])?;
        assert_eq!(basis, coeff(-2.0, 0.0));
        let state = vec![coeff(1.0, 0.0), coeff(0.0, 0.0)];
        let state_value = op.expectation_value_statevector(&state)?;
        assert_eq!(state_value, coeff(2.0, 0.0));
        Ok(())
    }

    #[test]
    fn equiv_uses_tolerance() -> Result<(), qi_core::QiError> {
        let left = SparsePauliOp::from_list(&[("X", coeff(1.0, 0.0))])?;
        let right = SparsePauliOp::from_list(&[("X", coeff(1.0 + 1.0e-10, 0.0))])?;
        assert!(left.equiv(&right, Tolerance::new(1.0e-8, 1.0e-8)?)?);
        Ok(())
    }

    proptest! {
        #[test]
        fn simplify_is_idempotent(labels in prop::collection::vec(prop_oneof![Just("I"), Just("X"), Just("Y"), Just("Z")], 0..16)) {
            let items = labels.iter().map(|label| (*label, coeff(1.0, 0.0))).collect::<Vec<_>>();
            let op = SparsePauliOp::from_list(&items)?;
            let tol = Tolerance::new(1.0e-12, 1.0e-12)?;
            let simplified = op.simplify(tol)?;
            prop_assert_eq!(simplified.clone().simplify(tol)?, simplified);
        }

        #[test]
        fn permutation_round_trips_operator(labels in prop::collection::vec(prop_oneof![Just("I"), Just("X"), Just("Y"), Just("Z")], 0..8)) {
            let joined = labels.concat();
            let op = SparsePauliOp::from_list(&[(&joined, coeff(1.0, 0.0))])?;
            let perm = (0..labels.len() as u32).rev().collect::<Vec<_>>();
            let inverse = perm.clone();
            let permuted = op.permute(&perm)?;
            prop_assert_eq!(permuted.permute(&inverse)?, op);
        }
    }
}
