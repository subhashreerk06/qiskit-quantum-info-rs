//! Dense operator container.

use qi_core::{ComplexScalar, NumQubits, QiError, SubsystemSpec, Validate};

use crate::shape::OperatorSignature;

/// A dense row-major operator.
///
/// Invariants:
/// - `signature` is square for Pauli-derived operators
/// - `data.len() == input_total * output_total`
/// - data is stored in row-major order
///
/// Canonical form:
/// - row-major dense matrix storage paired with an explicit signature
///
/// Complexity:
/// - construction validation is `O(1)` after size computation
/// - element access is `O(1)`
///
/// Panic safety:
/// - invalid matrix sizes return [`QiError`]
#[derive(Debug, Clone, PartialEq)]
pub struct Operator {
    signature: OperatorSignature,
    data: Vec<ComplexScalar>,
}

impl Operator {
    /// Construct a dense operator from an explicit signature and row-major
    /// data.
    pub fn new(signature: OperatorSignature, data: Vec<ComplexScalar>) -> Result<Self, QiError> {
        let expected =
            signature.input().total_dimension()? * signature.output().total_dimension()?;
        if data.len() != expected {
            return Err(QiError::LengthMismatch {
                context: "dense operator matrix data",
                expected,
                actual: data.len(),
            });
        }
        Ok(Self { signature, data })
    }

    /// Construct a square qubit operator from row-major matrix data.
    pub fn from_pauli_matrix(
        num_qubits: NumQubits,
        data: Vec<ComplexScalar>,
    ) -> Result<Self, QiError> {
        let dims = SubsystemSpec::qubits(num_qubits);
        let signature = OperatorSignature::new(dims.clone(), dims);
        Self::new(signature, data)
    }

    /// Return the operator signature.
    #[must_use]
    pub fn signature(&self) -> &OperatorSignature {
        &self.signature
    }

    /// Return the row-major dense matrix data.
    #[must_use]
    pub fn data(&self) -> &[ComplexScalar] {
        &self.data
    }
}

impl Validate for Operator {
    fn validate(&self) -> Result<(), QiError> {
        let expected = self.signature.input().total_dimension()?
            * self.signature.output().total_dimension()?;
        if self.data.len() != expected {
            return Err(QiError::LengthMismatch {
                context: "dense operator matrix data",
                expected,
                actual: self.data.len(),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use qi_core::{ComplexScalar, NumQubits};

    use super::Operator;

    #[test]
    fn operator_from_pauli_matrix_validates() -> Result<(), qi_core::QiError> {
        let operator = Operator::from_pauli_matrix(
            NumQubits::new(1),
            vec![
                ComplexScalar::new(1.0, 0.0),
                ComplexScalar::new(0.0, 0.0),
                ComplexScalar::new(0.0, 0.0),
                ComplexScalar::new(-1.0, 0.0),
            ],
        )?;
        assert_eq!(operator.data().len(), 4);
        Ok(())
    }
}
