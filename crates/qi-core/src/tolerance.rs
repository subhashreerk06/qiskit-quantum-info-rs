//! Approximate-comparison tolerances.

use crate::error::QiError;
use crate::traits::Validate;

/// A validated absolute and relative tolerance pair.
///
/// Invariants:
/// - `atol` is finite and non-negative
/// - `rtol` is finite and non-negative
/// - the tolerance does not imply any domain-specific normalization rule beyond
///   the standard comparison `|lhs - rhs| <= atol + rtol * max(|lhs|, |rhs|)`
///
/// Canonical form:
/// - the pair `(atol, rtol)` exactly as stored after validation
///
/// Complexity:
/// - construction and queries are `O(1)`
/// - scalar approximate comparisons are `O(1)`
///
/// Panic safety:
/// - invalid values return [`QiError`] instead of panicking
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tolerance {
    atol: f64,
    rtol: f64,
}

impl Tolerance {
    /// Construct a validated tolerance pair.
    pub fn new(atol: f64, rtol: f64) -> Result<Self, QiError> {
        let tolerance = Self { atol, rtol };
        tolerance.validate()?;
        Ok(tolerance)
    }

    /// Return the absolute tolerance.
    #[must_use]
    pub const fn atol(self) -> f64 {
        self.atol
    }

    /// Return the relative tolerance.
    #[must_use]
    pub const fn rtol(self) -> f64 {
        self.rtol
    }

    /// Compare two scalar values using the repository tolerance semantics.
    #[must_use]
    pub fn approx_eq_f64(self, lhs: f64, rhs: f64) -> bool {
        let scale = lhs.abs().max(rhs.abs());
        (lhs - rhs).abs() <= self.atol + self.rtol * scale
    }
}

impl Validate for Tolerance {
    fn validate(&self) -> Result<(), QiError> {
        if self.atol.is_finite() && self.rtol.is_finite() && self.atol >= 0.0 && self.rtol >= 0.0 {
            Ok(())
        } else {
            Err(QiError::InvalidTolerance {
                atol: self.atol,
                rtol: self.rtol,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Tolerance;
    use crate::error::QiError;

    #[test]
    fn tolerance_rejects_negative_values() {
        let error = Tolerance::new(-1.0, 0.0);
        assert!(matches!(
            error,
            Err(QiError::InvalidTolerance { atol, rtol }) if atol == -1.0 && rtol == 0.0
        ));
    }

    #[test]
    fn tolerance_uses_combined_absolute_and_relative_rule() -> Result<(), QiError> {
        let tolerance = Tolerance::new(1.0e-6, 1.0e-3)?;
        assert!(tolerance.approx_eq_f64(1000.0, 1000.5));
        assert!(!tolerance.approx_eq_f64(1.0, 1.01));
        Ok(())
    }
}
