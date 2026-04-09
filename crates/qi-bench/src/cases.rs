//! Deterministic benchmark cases.

use qi_core::{QiError, SubsystemSpec};

/// A benchmark case with a stable name and validated dimensions.
///
/// Invariants:
/// - `name` is a stable benchmark identifier chosen by the repository
/// - `dims` is a validated canonical left-to-right subsystem-dimension list
///
/// Canonical form:
/// - the pair `(name, dims)` exactly as stored
///
/// Complexity:
/// - construction is `O(1)` after dimension validation
/// - queries are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchmarkCase {
    name: &'static str,
    dims: SubsystemSpec,
}

impl BenchmarkCase {
    /// Construct a benchmark case.
    #[must_use]
    pub fn new(name: &'static str, dims: SubsystemSpec) -> Self {
        Self { name, dims }
    }

    /// Return the stable benchmark name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Return the validated subsystem dimensions.
    #[must_use]
    pub fn dims(&self) -> &SubsystemSpec {
        &self.dims
    }

    /// Return the repository smoke benchmark case.
    pub fn smoke() -> Result<Self, QiError> {
        Ok(Self::new(
            "subsystem_dims_total_dimension",
            SubsystemSpec::new(vec![2, 2, 2, 2])?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::BenchmarkCase;
    use qi_core::QiError;

    #[test]
    fn smoke_case_is_valid() -> Result<(), QiError> {
        let case = BenchmarkCase::smoke()?;
        assert_eq!(case.name(), "subsystem_dims_total_dimension");
        assert_eq!(case.dims().total_dimension()?, 16);
        Ok(())
    }
}
