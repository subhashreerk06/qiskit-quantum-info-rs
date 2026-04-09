//! Python-surface policy declarations.

/// The semantic compatibility line for the Python layer.
///
/// Invariants:
/// - values identify the supported external compatibility line explicitly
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
pub enum QiskitCompatibility {
    /// Compatibility is targeted at the Qiskit 2.3 line.
    Qiskit23,
}

/// Frozen policy metadata for the Python surface.
///
/// Invariants:
/// - `minimum_python_minor` is the inclusive minimum supported Python minor
///   version on CPython 3.x
/// - `compatibility` states the intended semantic target explicitly
///
/// Canonical form:
/// - the pair `(minimum_python_minor, compatibility)` exactly as stored
///
/// Complexity:
/// - construction and queries are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PythonPolicy {
    minimum_python_minor: u8,
    compatibility: QiskitCompatibility,
}

impl PythonPolicy {
    /// Return the Wave 0 Python-surface policy.
    #[must_use]
    pub const fn wave0() -> Self {
        Self {
            minimum_python_minor: 10,
            compatibility: QiskitCompatibility::Qiskit23,
        }
    }

    /// Return the minimum supported Python minor version.
    #[must_use]
    pub const fn minimum_python_minor(self) -> u8 {
        self.minimum_python_minor
    }

    /// Return the targeted Qiskit compatibility line.
    #[must_use]
    pub const fn compatibility(self) -> QiskitCompatibility {
        self.compatibility
    }
}

#[cfg(test)]
mod tests {
    use super::{PythonPolicy, QiskitCompatibility};

    #[test]
    fn wave0_policy_matches_repo_contract() {
        let policy = PythonPolicy::wave0();
        assert_eq!(policy.minimum_python_minor(), 10);
        assert_eq!(policy.compatibility(), QiskitCompatibility::Qiskit23);
    }
}
