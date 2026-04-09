# Tolerance and Determinism Semantics

## Tolerance rule

`qi-core` freezes tolerance semantics as:

`|lhs - rhs| <= atol + rtol * max(|lhs|, |rhs|)`

There is no hidden global default at the foundational layer. Callers must pass a `Tolerance` value explicitly when they want approximate comparison.

## Validation

Both `atol` and `rtol` must be finite and non-negative. NaN, infinity, and negative tolerances are rejected. This ensures later crates do not accidentally propagate invalid tolerance state across Rust, C, and Python boundaries.

## Deterministic algorithms

All foundational semantics are deterministic by default. This includes:

- qargs validation order
- dimension validation
- canonical ordering checks
- modular phase normalization
- tolerance-based scalar comparisons

The deterministic policy is not an optimization detail. It is a semantic requirement for differential testing and eventual cross-language stability.

## Modular phase wrappers

`Phase2`, `Phase4`, and `Phase8` exist because several later qubit-specific families naturally operate over small modular phase groups. Freezing these wrappers in `qi-core` prevents every downstream crate from inventing its own phase normalization rule.

Their canonical form is the least non-negative residue. The repository does not use ad hoc signed representatives such as `-1 mod 4` internally once the value is inside a phase wrapper.

