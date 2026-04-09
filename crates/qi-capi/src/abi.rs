//! ABI-stable FFI declarations.

/// The current C ABI version.
pub const QIQ_ABI_VERSION: u32 = 1;

/// Status codes returned by future C ABI entry points.
///
/// Invariants:
/// - every discriminant value is explicitly assigned and stable
/// - variants are safe to expose over a C ABI as integer codes
///
/// Canonical form:
/// - the canonical representation is the explicit `repr(C)` discriminant
///
/// Complexity:
/// - copying and comparison are `O(1)`
///
/// Panic safety:
/// - this enum is panic-free
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QiqStatusCode {
    /// The operation completed successfully.
    Ok = 0,
    /// The caller provided an invalid argument.
    InvalidArgument = 1,
    /// The operation failed for an internal reason.
    InternalError = 2,
}

/// Return the stable C ABI version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn qiq_abi_version() -> u32 {
    QIQ_ABI_VERSION
}

#[cfg(test)]
mod tests {
    use super::{qiq_abi_version, QIQ_ABI_VERSION};

    #[test]
    fn abi_version_function_matches_constant() {
        assert_eq!(qiq_abi_version(), QIQ_ABI_VERSION);
    }
}
