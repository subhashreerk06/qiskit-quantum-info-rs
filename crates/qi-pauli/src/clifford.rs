//! Clifford evolution hook traits for Paulis.

use qi_core::QiError;

use crate::pauli::Pauli;

/// A hook trait for Clifford-like objects that can evolve a [`Pauli`].
///
/// Intended use:
/// - concrete Clifford-family implementations in later crates implement this
///   trait to expose Pauli evolution without forcing `qi-pauli` to depend on a
///   Clifford representation crate
///
/// Semantic constraints:
/// - the returned [`Pauli`] must preserve the `(-i)^phase Z^z X^x` convention
/// - implementations must be deterministic
/// - invalid evolutions must return [`QiError`]
pub trait CliffordPauliAction {
    /// Evolve `pauli` through `self`.
    fn evolve_pauli(&self, pauli: &Pauli) -> Result<Pauli, QiError>;
}
