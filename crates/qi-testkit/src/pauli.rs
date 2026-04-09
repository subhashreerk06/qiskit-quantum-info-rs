//! Deterministic Pauli corpora and fixture serialization.

use serde::{Deserialize, Serialize};

use qi_core::{NumQubits, Phase4, QiError};
use qi_pauli::{Pauli, PauliAxis, SparsePauliOp, SparsePauliTerm};

use crate::rng::{DeterministicRng, Seed};

/// A serializable Pauli fixture.
///
/// Invariants:
/// - `label` is the canonical dense label emitted by `qi-pauli`
/// - `x_bits.len() == z_bits.len() == num_qubits`
/// - `phase` is a canonical residue in `0..4`
///
/// Canonical form:
/// - the fields are emitted exactly as stored
///
/// Complexity:
/// - construction from a [`Pauli`] is `O(num_qubits)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PauliFixture {
    /// The canonical dense label.
    pub label: String,
    /// The qubit count.
    pub num_qubits: u32,
    /// The canonical global phase residue.
    pub phase: u8,
    /// Canonical packed `z` words.
    pub z_words: Vec<u64>,
    /// Canonical packed `x` words.
    pub x_words: Vec<u64>,
    /// Expanded `z` bits in left-to-right qubit order.
    pub z_bits: Vec<bool>,
    /// Expanded `x` bits in left-to-right qubit order.
    pub x_bits: Vec<bool>,
}

impl PauliFixture {
    /// Construct a fixture from a canonical [`Pauli`].
    #[must_use]
    pub fn from_pauli(pauli: &Pauli) -> Self {
        let num_qubits = pauli.num_qubits();
        let z_bits = (0..num_qubits)
            .map(|qubit| {
                let word = (qubit / 64) as usize;
                let bit = qubit % 64;
                (pauli.z_words()[word] & (1u64 << bit)) != 0
            })
            .collect::<Vec<_>>();
        let x_bits = (0..num_qubits)
            .map(|qubit| {
                let word = (qubit / 64) as usize;
                let bit = qubit % 64;
                (pauli.x_words()[word] & (1u64 << bit)) != 0
            })
            .collect::<Vec<_>>();

        Self {
            label: pauli.to_label(),
            num_qubits,
            phase: pauli.phase().value(),
            z_words: pauli.z_words().to_vec(),
            x_words: pauli.x_words().to_vec(),
            z_bits,
            x_bits,
        }
    }
}

/// A named deterministic set of Pauli fixtures.
///
/// Invariants:
/// - `schema_version` is stable for a given fixture schema
/// - every contained fixture satisfies [`PauliFixture`] invariants
///
/// Canonical form:
/// - fixtures are stored in stable vector order
///
/// Complexity:
/// - serialization and deserialization are linear in the payload size
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PauliFixtureSet {
    /// The stable fixture schema version.
    pub schema_version: u32,
    /// The deterministic fixture cases.
    pub cases: Vec<PauliFixture>,
}

/// A serializable SparsePauliOp fixture for differential testing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SparsePauliOpFixture {
    /// Dense labels in stable row order.
    pub labels: Vec<String>,
    /// Numeric coefficients as `[re, im]` pairs.
    pub coeffs: Vec<[f64; 2]>,
    /// Simplified canonical dense labels.
    pub simplified_labels: Vec<String>,
    /// Simplified canonical coefficients as `[re, im]`.
    pub simplified_coeffs: Vec<[f64; 2]>,
    /// Deterministic commuting-group sizes.
    pub group_sizes: Vec<usize>,
    /// Dense matrix for small instances as `[re, im]` row-major entries.
    pub dense_matrix: Vec<[f64; 2]>,
}

/// A named deterministic set of SparsePauliOp fixtures.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SparsePauliOpFixtureSet {
    /// The stable fixture schema version.
    pub schema_version: u32,
    /// Deterministic operator fixtures.
    pub cases: Vec<SparsePauliOpFixture>,
}

/// Return a deterministic random corpus of canonical [`Pauli`] values.
pub fn deterministic_pauli_corpus(
    num_qubits: NumQubits,
    rows: usize,
    seed: Seed,
) -> Result<Vec<Pauli>, QiError> {
    let mut rng = DeterministicRng::new(seed);
    let mut corpus = Vec::with_capacity(rows);

    for _ in 0..rows {
        let prefix_phase = Phase4::new(i32::from(rng.next_bounded_u32(4) as u8));
        let mut indices = Vec::new();
        let mut axes = Vec::new();

        for qubit in 0..num_qubits.get() {
            match rng.next_bounded_u32(4) {
                0 => {}
                1 => {
                    indices.push(qubit);
                    axes.push(PauliAxis::X);
                }
                2 => {
                    indices.push(qubit);
                    axes.push(PauliAxis::Y);
                }
                _ => {
                    indices.push(qubit);
                    axes.push(PauliAxis::Z);
                }
            }
        }

        corpus.push(Pauli::from_sparse(
            num_qubits,
            &indices,
            &axes,
            prefix_phase,
        )?);
    }

    Ok(corpus)
}

/// Return the checked-in Wave 2 Pauli fixture set.
pub fn wave2_fixture_set() -> Result<PauliFixtureSet, QiError> {
    let cases = vec![
        PauliFixture::from_pauli(&Pauli::from_label("")?),
        PauliFixture::from_pauli(&Pauli::from_label("III")?),
        PauliFixture::from_pauli(&Pauli::from_label("XYZ")?),
        PauliFixture::from_pauli(&Pauli::from_label("-iYY")?),
        PauliFixture::from_pauli(&Pauli::from_label("iIXYZ")?),
        PauliFixture::from_pauli(&Pauli::from_sparse(
            NumQubits::new(6),
            &[0, 2, 5],
            &[PauliAxis::Z, PauliAxis::Y, PauliAxis::X],
            Phase4::new(3),
        )?),
        PauliFixture::from_pauli(&Pauli::from_sparse(
            NumQubits::new(9),
            &[1, 4, 8],
            &[PauliAxis::X, PauliAxis::Z, PauliAxis::Y],
            Phase4::new(2),
        )?),
        PauliFixture::from_pauli(&Pauli::from_sparse(
            NumQubits::new(70),
            &[0, 31, 32, 69],
            &[PauliAxis::X, PauliAxis::Y, PauliAxis::Z, PauliAxis::X],
            Phase4::new(1),
        )?),
    ];

    Ok(PauliFixtureSet {
        schema_version: 1,
        cases,
    })
}

/// Return the Wave 2 fixture set as pretty-printed JSON.
pub fn wave2_fixture_json_pretty() -> Result<String, QiError> {
    let fixtures = wave2_fixture_set()?;
    serde_json::to_string_pretty(&fixtures).map_err(|_| QiError::BackendUnavailable {
        backend: "serde_json",
    })
}

/// Return the checked-in SparsePauliOp fixture set for Wave 3.
pub fn sparse_pauli_op_fixture_set() -> Result<SparsePauliOpFixtureSet, QiError> {
    let tol = qi_core::Tolerance::new(1.0e-12, 1.0e-12)?;
    let cases = vec![
        SparsePauliOp::from_list(&[
            ("X", qi_core::ComplexScalar64::new(1.0, 0.0)),
            ("X", qi_core::ComplexScalar64::new(2.0, 0.0)),
            ("Z", qi_core::ComplexScalar64::new(0.0, 1.0)),
        ])?,
        SparsePauliOp::from_sparse_list(
            NumQubits::new(3),
            &[
                SparsePauliTerm::new(
                    vec![0, 2],
                    vec![PauliAxis::X, PauliAxis::Y],
                    Phase4::new(0),
                    qi_core::ComplexScalar64::new(1.0, 0.0),
                )?,
                SparsePauliTerm::new(
                    vec![1],
                    vec![PauliAxis::Z],
                    Phase4::new(0),
                    qi_core::ComplexScalar64::new(-1.0, 0.5),
                )?,
            ],
        )?,
    ]
    .into_iter()
    .map(|op| {
        let simplified = op.simplify(tol)?;
        let groups = simplified.group_commuting()?;
        let dense = simplified
            .to_matrix()?
            .into_iter()
            .map(|value| [value.re, value.im])
            .collect::<Vec<_>>();
        Ok(SparsePauliOpFixture {
            labels: op.to_list()?.into_iter().map(|(label, _)| label).collect(),
            coeffs: op
                .to_list()?
                .into_iter()
                .map(|(_, coeff)| [coeff.re, coeff.im])
                .collect(),
            simplified_labels: simplified
                .to_list()?
                .into_iter()
                .map(|(label, _)| label)
                .collect(),
            simplified_coeffs: simplified
                .to_list()?
                .into_iter()
                .map(|(_, coeff)| [coeff.re, coeff.im])
                .collect(),
            group_sizes: groups.iter().map(SparsePauliOp::len).collect(),
            dense_matrix: dense,
        })
    })
    .collect::<Result<Vec<_>, QiError>>()?;

    Ok(SparsePauliOpFixtureSet {
        schema_version: 1,
        cases,
    })
}

/// Return the SparsePauliOp fixture set as pretty-printed JSON.
pub fn sparse_pauli_op_fixture_json_pretty() -> Result<String, QiError> {
    serde_json::to_string_pretty(&sparse_pauli_op_fixture_set()?).map_err(|_| {
        QiError::BackendUnavailable {
            backend: "serde_json",
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{
        deterministic_pauli_corpus, sparse_pauli_op_fixture_json_pretty,
        sparse_pauli_op_fixture_set, wave2_fixture_json_pretty, wave2_fixture_set,
    };
    use crate::Seed;
    use qi_core::NumQubits;

    #[test]
    fn deterministic_corpus_is_reproducible() -> Result<(), qi_core::QiError> {
        let left = deterministic_pauli_corpus(NumQubits::new(5), 4, Seed::new(11))?;
        let right = deterministic_pauli_corpus(NumQubits::new(5), 4, Seed::new(11))?;
        assert_eq!(left, right);
        Ok(())
    }

    #[test]
    fn fixture_json_matches_embedded_python_fixture() -> Result<(), qi_core::QiError> {
        let generated = wave2_fixture_json_pretty()?;
        let checked_in = include_str!("../../../python/tests/fixtures/pauli_wave2.json");
        assert_eq!(generated.trim_end(), checked_in.trim_end());
        Ok(())
    }

    #[test]
    fn fixture_cases_are_canonical() -> Result<(), qi_core::QiError> {
        let fixtures = wave2_fixture_set()?;
        assert_eq!(fixtures.schema_version, 1);
        assert!(fixtures.cases.iter().all(|case| case.phase < 4));
        Ok(())
    }

    #[test]
    fn sparse_pauli_op_fixture_json_matches_embedded_python_fixture() -> Result<(), qi_core::QiError>
    {
        let generated = sparse_pauli_op_fixture_json_pretty()?;
        let checked_in = include_str!("../../../python/tests/fixtures/sparse_pauli_op_wave3.json");
        assert_eq!(generated.trim_end(), checked_in.trim_end());
        Ok(())
    }

    #[test]
    fn sparse_pauli_op_fixture_cases_are_stable() -> Result<(), qi_core::QiError> {
        let fixtures = sparse_pauli_op_fixture_set()?;
        assert_eq!(fixtures.schema_version, 1);
        assert!(!fixtures.cases.is_empty());
        Ok(())
    }
}
