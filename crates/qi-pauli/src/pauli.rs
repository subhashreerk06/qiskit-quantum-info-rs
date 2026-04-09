//! Packed symplectic Pauli kernel.

use std::hash::{Hash, Hasher};

use qi_core::{
    Adjoint, CanonicalOrd, Canonicalize, ComplexScalar, Compose, Expand, HasNumQubits, NumQubits,
    PermuteQargs, Phase4, QiError, Tensor, Validate,
};

use crate::axis::PauliAxis;
use crate::clifford::CliffordPauliAction;

/// Maximum qubit count accepted by [`Pauli::to_dense_matrix`].
pub const MAX_DENSE_MATRIX_QUBITS: u32 = 8;

/// A qubit-only Pauli operator in packed symplectic form.
///
/// Symplectic semantics:
/// - the operator represented is `(-i)^phase Z^z X^x`
/// - `z` and `x` are packed bit-vectors in canonical left-to-right qubit order
/// - qubit `k` is stored in bit `k` of the packed word sequence
///
/// Phase convention:
/// - `phase` is a canonical residue modulo `4`
/// - `Phase4(0)` means no global phase factor
/// - `Phase4(1)` means multiplication by `-i`
/// - `Phase4(2)` means multiplication by `-1`
/// - `Phase4(3)` means multiplication by `i`
///
/// Canonical form:
/// - `z.len() == x.len() == ceil(num_qubits / 64)`
/// - `phase` is canonical modulo `4`
/// - unused trailing bits above `num_qubits` are zero in both `z` and `x`
/// - labels are I/O only and never stored as the canonical representation
///
/// Complexity:
/// - word-wise validation, commutation, and full-width composition are
///   `O(words_per_row)`
/// - bitwise accessors are `O(1)`
/// - qargs-restricted composition and permutation are `O(num_selected_qubits)`
/// - dense matrix conversion is `O(4^n)` and guarded to small `n`
///
/// Panic safety:
/// - all public constructors and operations validate and return [`QiError`]
/// - no public API panics on invalid user input
#[derive(Debug, Clone)]
pub struct Pauli {
    num_qubits: u32,
    z: Vec<u64>,
    x: Vec<u64>,
    phase: Phase4,
}

impl Pauli {
    /// Construct the identity Pauli on `num_qubits`.
    #[must_use]
    pub fn identity(num_qubits: NumQubits) -> Self {
        let words = words_for_qubits(num_qubits.get());
        Self {
            num_qubits: num_qubits.get(),
            z: vec![0; words],
            x: vec![0; words],
            phase: Phase4::new(0),
        }
    }

    /// Construct a Pauli from validated packed symplectic words.
    pub fn from_symplectic(
        num_qubits: NumQubits,
        z: Vec<u64>,
        x: Vec<u64>,
        phase: Phase4,
    ) -> Result<Self, QiError> {
        let expected_words = words_for_qubits(num_qubits.get());
        if z.len() != expected_words {
            return Err(QiError::LengthMismatch {
                context: "Pauli z symplectic storage",
                expected: expected_words,
                actual: z.len(),
            });
        }
        if x.len() != expected_words {
            return Err(QiError::LengthMismatch {
                context: "Pauli x symplectic storage",
                expected: expected_words,
                actual: x.len(),
            });
        }

        let mut pauli = Self {
            num_qubits: num_qubits.get(),
            z,
            x,
            phase,
        };
        pauli.validate()?;
        pauli.canonicalize();
        Ok(pauli)
    }

    /// Parse a Pauli from a strict dense-label grammar.
    ///
    /// Accepted grammar:
    /// - optional prefix in `{ "", "-", "i", "-i" }`
    /// - followed by zero or more axis characters in `{ I, X, Y, Z }`
    ///
    /// The label order is canonical left-to-right qubit order. The empty string
    /// denotes the zero-qubit identity.
    pub fn from_label(label: &str) -> Result<Self, QiError> {
        let (prefix_phase, body, body_offset) = parse_label_prefix(label)?;
        let num_qubits = NumQubits::try_from_usize(body.len())?;
        let mut pauli = Self::identity(num_qubits);
        let mut phase = i32::from(prefix_phase.value());

        for (index, byte) in body.bytes().enumerate() {
            let axis = match byte {
                b'I' => PauliAxis::I,
                b'X' => PauliAxis::X,
                b'Y' => PauliAxis::Y,
                b'Z' => PauliAxis::Z,
                _ => {
                    return Err(QiError::InvalidLabel {
                        label: label.into(),
                        position: body_offset + index,
                    });
                }
            };
            let (z, x, local_phase) = axis.symplectic_bits();
            pauli.set_bit(index as u32, z, x);
            phase += i32::from(local_phase);
        }

        pauli.phase = Phase4::new(phase);
        Ok(pauli)
    }

    /// Construct a Pauli from sparse qubit indices and per-index Pauli axes.
    ///
    /// Sparse form is canonical only when:
    /// - `indices` are strictly ascending and duplicate-free
    /// - `indices.len() == axes.len()`
    /// - every axis is one of `X`, `Y`, or `Z`
    ///
    /// Identity axes are rejected because sparse form stores only non-identity
    /// terms.
    pub fn from_sparse(
        num_qubits: NumQubits,
        indices: &[u32],
        axes: &[PauliAxis],
        prefix_phase: Phase4,
    ) -> Result<Self, QiError> {
        if indices.len() != axes.len() {
            return Err(QiError::LengthMismatch {
                context: "Pauli sparse axes",
                expected: indices.len(),
                actual: axes.len(),
            });
        }
        let qargs = qi_core::Qargs::new_for_num_qubits(indices.to_vec(), num_qubits)?;
        let mut pauli = Self::identity(num_qubits);
        let mut phase = i32::from(prefix_phase.value());

        for (position, axis) in qargs.iter().zip(axes.iter().copied()) {
            if axis == PauliAxis::I {
                return Err(QiError::InvalidSparseTerm {
                    index: position.get(),
                    detail: "identity axes are not permitted in sparse Pauli input",
                });
            }
            let (z, x, local_phase) = axis.symplectic_bits();
            pauli.set_bit(position.get(), z, x);
            phase += i32::from(local_phase);
        }

        pauli.phase = Phase4::new(phase);
        Ok(pauli)
    }

    /// Return the canonical dense label for this Pauli.
    ///
    /// The output uses the same strict grammar accepted by [`Pauli::from_label`].
    #[must_use]
    pub fn to_label(&self) -> String {
        let mut label = String::with_capacity(self.num_qubits as usize + 2);
        let mut y_count = 0u8;
        let mut body = Vec::with_capacity(self.num_qubits as usize);

        for qubit in 0..self.num_qubits {
            let axis = PauliAxis::from_bits(self.z_bit(qubit), self.x_bit(qubit));
            if axis == PauliAxis::Y {
                y_count = (y_count + 1) % 4;
            }
            body.push(axis.as_label_byte());
        }

        let prefix_phase = (i32::from(self.phase.value()) - i32::from(y_count)).rem_euclid(4);
        match prefix_phase {
            0 => {}
            1 => label.push_str("-i"),
            2 => label.push('-'),
            3 => label.push('i'),
            _ => unreachable!(),
        }

        for byte in body {
            label.push(char::from(byte));
        }
        label
    }

    /// Return the canonical phase residue.
    #[must_use]
    pub const fn phase(&self) -> Phase4 {
        self.phase
    }

    /// Return the qubit count.
    #[must_use]
    pub const fn num_qubits(&self) -> u32 {
        self.num_qubits
    }

    /// Return the packed canonical `z` words.
    #[must_use]
    pub fn z_words(&self) -> &[u64] {
        &self.z
    }

    /// Return the packed canonical `x` words.
    #[must_use]
    pub fn x_words(&self) -> &[u64] {
        &self.x
    }

    /// Return the symplectic inner product modulo `2`.
    pub fn symplectic_inner_product(&self, other: &Self) -> Result<u8, QiError> {
        ensure_same_num_qubits(self, other)?;
        let lhs = parity_words_and(&self.x, &other.z);
        let rhs = parity_words_and(&self.z, &other.x);
        Ok((lhs ^ rhs) as u8)
    }

    /// Return whether this Pauli commutes with `other`.
    pub fn commutes_with(&self, other: &Self) -> Result<bool, QiError> {
        Ok(self.symplectic_inner_product(other)? == 0)
    }

    /// Return whether this Pauli anticommutes with `other`.
    pub fn anticommutes_with(&self, other: &Self) -> Result<bool, QiError> {
        Ok(self.symplectic_inner_product(other)? == 1)
    }

    /// Return the inverse, which equals the adjoint for Pauli operators.
    #[must_use]
    pub fn inverse(&self) -> Self {
        self.adjoint()
    }

    /// Return the entrywise complex conjugate of this Pauli.
    ///
    /// Complexity:
    /// - `O(words_per_row)` because the packed words are cloned
    ///
    /// Panic safety:
    /// - this method does not panic
    #[must_use]
    pub fn conjugate(&self) -> Self {
        Self {
            num_qubits: self.num_qubits,
            z: self.z.clone(),
            x: self.x.clone(),
            phase: Phase4::new(-i32::from(self.phase.value())),
        }
    }

    /// Return the transpose of this Pauli.
    ///
    /// Complexity:
    /// - `O(words_per_row)` because the packed words are cloned
    ///
    /// Panic safety:
    /// - this method does not panic
    #[must_use]
    pub fn transpose(&self) -> Self {
        let yz_parity = parity_words_and(&self.z, &self.x);
        let phase_shift = if yz_parity { 2 } else { 0 };
        Self {
            num_qubits: self.num_qubits,
            z: self.z.clone(),
            x: self.x.clone(),
            phase: Phase4::new(i32::from(self.phase.value()) + phase_shift),
        }
    }

    /// Evolve this Pauli through a Clifford hook implementation.
    pub fn evolve_by<C>(&self, clifford: &C) -> Result<Self, QiError>
    where
        C: CliffordPauliAction,
    {
        clifford.evolve_pauli(self)
    }

    /// Convert this Pauli to a dense row-major matrix for small qubit counts.
    pub fn to_dense_matrix(&self) -> Result<Vec<ComplexScalar>, QiError> {
        if self.num_qubits > MAX_DENSE_MATRIX_QUBITS {
            return Err(QiError::DenseMatrixTooLarge {
                num_qubits: self.num_qubits,
                max_qubits: MAX_DENSE_MATRIX_QUBITS,
            });
        }

        let dim = 1usize << self.num_qubits;
        let mut matrix = vec![ComplexScalar::new(0.0, 0.0); dim.saturating_mul(dim)];
        let x_mask = self.small_bit_mask(&self.x);
        let z_mask = self.small_bit_mask(&self.z);
        let phase_factor = phase_factor(self.phase);

        for column in 0..dim {
            let row = column ^ x_mask;
            let sign = if ((z_mask & row).count_ones() & 1) == 0 {
                1.0
            } else {
                -1.0
            };
            matrix[row * dim + column] = phase_factor * ComplexScalar::new(sign, 0.0);
        }

        Ok(matrix)
    }

    fn small_bit_mask(&self, words: &[u64]) -> usize {
        if self.num_qubits == 0 {
            0
        } else {
            words.first().copied().unwrap_or(0) as usize
        }
    }

    fn z_bit(&self, qubit: u32) -> bool {
        bit_is_set(&self.z, qubit)
    }

    fn x_bit(&self, qubit: u32) -> bool {
        bit_is_set(&self.x, qubit)
    }

    fn set_bit(&mut self, qubit: u32, z: bool, x: bool) {
        set_bit_value(&mut self.z, qubit, z);
        set_bit_value(&mut self.x, qubit, x);
    }
}

impl PartialEq for Pauli {
    fn eq(&self, other: &Self) -> bool {
        self.num_qubits == other.num_qubits
            && self.phase == other.phase
            && self.z == other.z
            && self.x == other.x
    }
}

impl Eq for Pauli {}

impl Hash for Pauli {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.num_qubits.hash(state);
        self.phase.hash(state);
        self.z.hash(state);
        self.x.hash(state);
    }
}

impl HasNumQubits for Pauli {
    fn num_qubits(&self) -> Option<u32> {
        Some(self.num_qubits)
    }
}

impl Validate for Pauli {
    fn validate(&self) -> Result<(), QiError> {
        let expected_words = words_for_qubits(self.num_qubits);
        if self.z.len() != expected_words {
            return Err(QiError::LengthMismatch {
                context: "Pauli z symplectic storage",
                expected: expected_words,
                actual: self.z.len(),
            });
        }
        if self.x.len() != expected_words {
            return Err(QiError::LengthMismatch {
                context: "Pauli x symplectic storage",
                expected: expected_words,
                actual: self.x.len(),
            });
        }

        let mask = used_bits_mask(self.num_qubits);
        if expected_words > 0 && mask != u64::MAX {
            let last = expected_words - 1;
            if (self.z[last] & !mask) != 0 || (self.x[last] & !mask) != 0 {
                return Err(QiError::NotCanonical {
                    ordering: CanonicalOrd::LeastNonNegativePhaseResidue,
                });
            }
        }
        Ok(())
    }
}

impl Canonicalize for Pauli {
    fn canonicalize(&mut self) {
        let mask = used_bits_mask(self.num_qubits);
        if !self.z.is_empty() && mask != u64::MAX {
            let last = self.z.len() - 1;
            self.z[last] &= mask;
            self.x[last] &= mask;
        }
        self.phase = Phase4::new(i32::from(self.phase.value()));
    }
}

impl Adjoint for Pauli {
    fn adjoint(&self) -> Self {
        let yz_overlap = parity_words_and(&self.x, &self.z);
        let phase = Phase4::new(-i32::from(self.phase.value()) + 2 * i32::from(yz_overlap));
        Self {
            num_qubits: self.num_qubits,
            z: self.z.clone(),
            x: self.x.clone(),
            phase,
        }
    }
}

impl Tensor for Pauli {
    type Output = Pauli;

    fn tensor(&self, rhs: &Self) -> Self::Output {
        let num_qubits = self.num_qubits + rhs.num_qubits;
        let mut output = Self::identity(NumQubits::new(num_qubits));

        for qubit in 0..self.num_qubits {
            output.set_bit(qubit, self.z_bit(qubit), self.x_bit(qubit));
        }
        for qubit in 0..rhs.num_qubits {
            output.set_bit(self.num_qubits + qubit, rhs.z_bit(qubit), rhs.x_bit(qubit));
        }
        output.phase = Phase4::new(i32::from(self.phase.value()) + i32::from(rhs.phase.value()));
        output
    }
}

impl Expand for Pauli {
    type Output = Pauli;

    fn expand(&self, rhs: &Self) -> Self::Output {
        rhs.tensor(self)
    }
}

impl Compose for Pauli {
    type Output = Pauli;

    fn compose(&self, rhs: &Self, qargs: Option<&[u32]>) -> Result<Self::Output, QiError> {
        match qargs {
            None => {
                ensure_same_num_qubits(self, rhs)?;
                let phase = Phase4::new(
                    i32::from(self.phase.value())
                        + i32::from(rhs.phase.value())
                        + 2 * i32::from(parity_words_and(&self.x, &rhs.z)),
                );
                let z = self
                    .z
                    .iter()
                    .zip(rhs.z.iter())
                    .map(|(left, right)| left ^ right)
                    .collect::<Vec<_>>();
                let x = self
                    .x
                    .iter()
                    .zip(rhs.x.iter())
                    .map(|(left, right)| left ^ right)
                    .collect::<Vec<_>>();
                Pauli::from_symplectic(NumQubits::new(self.num_qubits), z, x, phase)
            }
            Some(qargs) => {
                let qargs = qi_core::Qargs::new_for_num_qubits(
                    qargs.to_vec(),
                    NumQubits::new(self.num_qubits),
                )?;
                if qargs.len() != rhs.num_qubits as usize {
                    return Err(QiError::InvalidQargs {
                        qargs: qargs.to_vec().into_boxed_slice(),
                        num_qubits: Some(self.num_qubits),
                    });
                }

                let mut output = self.clone();
                let mut phase = i32::from(self.phase.value()) + i32::from(rhs.phase.value());

                for (rhs_qubit, target_qubit) in qargs.iter().enumerate() {
                    let target = target_qubit.get();
                    if self.x_bit(target) && rhs.z_bit(rhs_qubit as u32) {
                        phase += 2;
                    }
                    let z = output.z_bit(target) ^ rhs.z_bit(rhs_qubit as u32);
                    let x = output.x_bit(target) ^ rhs.x_bit(rhs_qubit as u32);
                    output.set_bit(target, z, x);
                }

                output.phase = Phase4::new(phase);
                output.canonicalize();
                Ok(output)
            }
        }
    }
}

impl PermuteQargs for Pauli {
    fn permute(&self, perm: &[u32]) -> Result<Self, QiError> {
        validate_permutation(perm, self.num_qubits)?;
        let mut output = Self::identity(NumQubits::new(self.num_qubits));
        output.phase = self.phase;

        for (new_qubit, old_qubit) in perm.iter().copied().enumerate() {
            output.set_bit(
                new_qubit as u32,
                self.z_bit(old_qubit),
                self.x_bit(old_qubit),
            );
        }

        Ok(output)
    }
}

impl Pauli {
    /// Return whether this Pauli is the identity up to global phase.
    #[must_use]
    pub fn is_identity_support(&self) -> bool {
        self.z.iter().all(|value| *value == 0) && self.x.iter().all(|value| *value == 0)
    }
}

fn parse_label_prefix(label: &str) -> Result<(Phase4, &str, usize), QiError> {
    if let Some(rest) = label.strip_prefix("-i") {
        Ok((Phase4::new(1), rest, 2))
    } else if let Some(rest) = label.strip_prefix('-') {
        Ok((Phase4::new(2), rest, 1))
    } else if let Some(rest) = label.strip_prefix('i') {
        Ok((Phase4::new(3), rest, 1))
    } else {
        Ok((Phase4::new(0), label, 0))
    }
}

fn ensure_same_num_qubits(left: &Pauli, right: &Pauli) -> Result<(), QiError> {
    if left.num_qubits == right.num_qubits {
        Ok(())
    } else {
        Err(QiError::IncompatibleSubsystems {
            left: vec![2; left.num_qubits as usize].into_boxed_slice(),
            right: vec![2; right.num_qubits as usize].into_boxed_slice(),
        })
    }
}

fn validate_permutation(perm: &[u32], num_qubits: u32) -> Result<(), QiError> {
    if perm.len() != num_qubits as usize {
        return Err(QiError::LengthMismatch {
            context: "Pauli qubit permutation",
            expected: num_qubits as usize,
            actual: perm.len(),
        });
    }

    let mut seen = vec![false; num_qubits as usize];
    for (position, value) in perm.iter().copied().enumerate() {
        if value >= num_qubits {
            return Err(QiError::InvalidQargs {
                qargs: perm.to_vec().into_boxed_slice(),
                num_qubits: Some(num_qubits),
            });
        }
        let slot = value as usize;
        if seen[slot] {
            return Err(QiError::DuplicateQargs {
                qargs: perm.to_vec().into_boxed_slice(),
                duplicate: value,
                position,
            });
        }
        seen[slot] = true;
    }
    Ok(())
}

pub(crate) const fn words_for_qubits(num_qubits: u32) -> usize {
    num_qubits.div_ceil(64) as usize
}

pub(crate) const fn used_bits_mask(num_qubits: u32) -> u64 {
    let used = num_qubits % 64;
    if used == 0 {
        u64::MAX
    } else {
        (1u64 << used) - 1
    }
}

fn bit_is_set(words: &[u64], qubit: u32) -> bool {
    let word = (qubit / 64) as usize;
    let bit = qubit % 64;
    words
        .get(word)
        .map(|value| (value & (1u64 << bit)) != 0)
        .unwrap_or(false)
}

fn set_bit_value(words: &mut [u64], qubit: u32, value: bool) {
    let word = (qubit / 64) as usize;
    let bit = qubit % 64;
    let mask = 1u64 << bit;
    if value {
        words[word] |= mask;
    } else {
        words[word] &= !mask;
    }
}

fn parity_words_and(left: &[u64], right: &[u64]) -> bool {
    left.iter()
        .zip(right.iter())
        .fold(0u32, |acc, (lhs, rhs)| acc ^ (lhs & rhs).count_ones())
        & 1
        == 1
}

fn phase_factor(phase: Phase4) -> ComplexScalar {
    match phase.value() {
        0 => ComplexScalar::new(1.0, 0.0),
        1 => ComplexScalar::new(0.0, -1.0),
        2 => ComplexScalar::new(-1.0, 0.0),
        3 => ComplexScalar::new(0.0, 1.0),
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use qi_core::{Adjoint, Canonicalize, Compose, Expand, Tensor};

    use super::{Pauli, MAX_DENSE_MATRIX_QUBITS};
    use crate::axis::PauliAxis;

    fn pauli_label_strategy(max_qubits: usize) -> impl Strategy<Value = String> {
        let prefix = prop_oneof![
            Just(String::new()),
            Just("-".to_string()),
            Just("i".to_string()),
            Just("-i".to_string()),
        ];
        let axis = prop_oneof![Just('I'), Just('X'), Just('Y'), Just('Z'),];
        (prefix, prop::collection::vec(axis, 0..=max_qubits)).prop_map(|(prefix, body)| {
            let mut label = prefix;
            label.extend(body);
            label
        })
    }

    fn pauli_label_exact_strategy(num_qubits: usize) -> impl Strategy<Value = String> {
        let prefix = prop_oneof![
            Just(String::new()),
            Just("-".to_string()),
            Just("i".to_string()),
            Just("-i".to_string()),
        ];
        let axis = prop_oneof![Just('I'), Just('X'), Just('Y'), Just('Z')];
        (prefix, prop::collection::vec(axis, num_qubits)).prop_map(|(prefix, body)| {
            let mut label = prefix;
            label.extend(body);
            label
        })
    }

    fn pauli_label_pair_strategy(max_qubits: usize) -> impl Strategy<Value = (String, String)> {
        (0usize..=max_qubits).prop_flat_map(|qubits| {
            (
                pauli_label_exact_strategy(qubits),
                pauli_label_exact_strategy(qubits),
            )
        })
    }

    fn permutation_and_inverse(len: usize) -> (Vec<u32>, Vec<u32>) {
        let perm = (0..len as u32).rev().collect::<Vec<_>>();
        let mut inverse = vec![0u32; len];
        for (new, old) in perm.iter().copied().enumerate() {
            inverse[old as usize] = new as u32;
        }
        (perm, inverse)
    }

    #[test]
    fn dense_label_round_trip_with_phase_prefix() -> Result<(), qi_core::QiError> {
        let pauli = Pauli::from_label("iXYZ")?;
        assert_eq!(pauli.to_label(), "iXYZ");
        Ok(())
    }

    #[test]
    fn zero_qubit_labels_are_supported() -> Result<(), qi_core::QiError> {
        assert_eq!(Pauli::from_label("")?.to_label(), "");
        assert_eq!(Pauli::from_label("-")?.to_label(), "-");
        Ok(())
    }

    #[test]
    fn invalid_label_is_rejected() {
        let error = Pauli::from_label("XAQ");
        assert!(matches!(
            error,
            Err(qi_core::QiError::InvalidLabel {
                position: 1 | 2,
                ..
            })
        ));
    }

    #[test]
    fn sparse_constructor_rejects_identity_axes() {
        let error = Pauli::from_sparse(
            qi_core::NumQubits::new(3),
            &[1],
            &[PauliAxis::I],
            qi_core::Phase4::new(0),
        );
        assert!(matches!(
            error,
            Err(qi_core::QiError::InvalidSparseTerm { index: 1, .. })
        ));
    }

    #[test]
    fn large_sparse_label_places_bits_across_words() -> Result<(), qi_core::QiError> {
        let pauli = Pauli::from_sparse(
            qi_core::NumQubits::new(130),
            &[0, 64, 129],
            &[PauliAxis::X, PauliAxis::Y, PauliAxis::Z],
            qi_core::Phase4::new(0),
        )?;
        assert_eq!(pauli.to_label().len(), 130);
        assert_eq!(pauli.z_words().len(), 3);
        assert_eq!(pauli.x_words().len(), 3);
        Ok(())
    }

    #[test]
    fn phase_heavy_composition_matches_known_result() -> Result<(), qi_core::QiError> {
        let left = Pauli::from_label("Y")?;
        let right = Pauli::from_label("iX")?;
        let composed = left.compose(&right, None)?;
        assert_eq!(composed.to_label(), "Z");
        Ok(())
    }

    #[test]
    fn reversed_qargs_are_rejected_in_compose() -> Result<(), qi_core::QiError> {
        let left = Pauli::from_label("XYZ")?;
        let right = Pauli::from_label("YX")?;
        let error = left.compose(&right, Some(&[2, 0]));
        assert!(matches!(
            error,
            Err(qi_core::QiError::UnsortedIndices { .. })
        ));
        Ok(())
    }

    #[test]
    fn invalid_permutation_is_rejected() -> Result<(), qi_core::QiError> {
        let pauli = Pauli::from_label("XYZ")?;
        let error = qi_core::PermuteQargs::permute(&pauli, &[0, 0, 2]);
        assert!(matches!(
            error,
            Err(qi_core::QiError::DuplicateQargs { .. })
        ));
        Ok(())
    }

    #[test]
    fn dense_matrix_conversion_is_guarded() -> Result<(), qi_core::QiError> {
        let pauli = Pauli::from_label(&"I".repeat((MAX_DENSE_MATRIX_QUBITS + 1) as usize))?;
        let error = pauli.to_dense_matrix();
        assert!(matches!(
            error,
            Err(qi_core::QiError::DenseMatrixTooLarge { .. })
        ));
        Ok(())
    }

    #[test]
    fn all_identity_support_is_detected() -> Result<(), qi_core::QiError> {
        let pauli = Pauli::from_label("III")?;
        assert!(pauli.is_identity_support());
        Ok(())
    }

    proptest! {
        #[test]
        fn label_round_trip_for_valid_labels(label in pauli_label_strategy(32)) {
            let pauli = Pauli::from_label(&label)?;
            prop_assert_eq!(Pauli::from_label(&pauli.to_label())?, pauli);
        }

        #[test]
        fn commutation_is_symmetric((left, right) in pauli_label_pair_strategy(24)) {
            let left = Pauli::from_label(&left)?;
            let right = Pauli::from_label(&right)?;
            prop_assert_eq!(left.commutes_with(&right)?, right.commutes_with(&left)?);
            prop_assert_eq!(left.anticommutes_with(&right)?, right.anticommutes_with(&left)?);
        }

        #[test]
        fn tensor_is_associative(a in pauli_label_strategy(8), b in pauli_label_strategy(8), c in pauli_label_strategy(8)) {
            let a = Pauli::from_label(&a)?;
            let b = Pauli::from_label(&b)?;
            let c = Pauli::from_label(&c)?;
            prop_assert_eq!(a.tensor(&b).tensor(&c), a.tensor(&b.tensor(&c)));
            prop_assert_eq!(a.expand(&b), b.tensor(&a));
        }

        #[test]
        fn adjoint_is_involution(label in pauli_label_strategy(32)) {
            let pauli = Pauli::from_label(&label)?;
            prop_assert_eq!(pauli.adjoint().adjoint(), pauli.clone());
            prop_assert_eq!(pauli.inverse(), pauli.adjoint());
        }

        #[test]
        fn phase_normalization_is_stable(label in pauli_label_strategy(32)) {
            let mut pauli = Pauli::from_label(&label)?;
            pauli.canonicalize();
            prop_assert!(pauli.phase().value() < 4);
            prop_assert_eq!(Pauli::from_label(&pauli.to_label())?, pauli);
        }

        #[test]
        fn permutation_inversion_round_trips(label in pauli_label_strategy(16)) {
            let pauli = Pauli::from_label(&label)?;
            let (perm, inverse) = permutation_and_inverse(pauli.num_qubits() as usize);
            let permuted = qi_core::PermuteQargs::permute(&pauli, &perm)?;
            let restored = qi_core::PermuteQargs::permute(&permuted, &inverse)?;
            prop_assert_eq!(restored, pauli);
        }
    }
}
