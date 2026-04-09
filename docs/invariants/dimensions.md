# Dimension Semantics

## General subsystem dimensions

`qi-core` freezes general subsystem dimensions as left-to-right sequences of strictly positive integers. The sequence may be empty, which denotes the scalar or zero-subsystem case and has total dimension `1`.

This means:

- `[2, 3]` denotes a two-subsystem object with total dimension `6`
- `[]` denotes a scalar or zero-subsystem object with total dimension `1`
- `[2, 0]` is invalid because subsystem dimensions must be strictly positive

## General dimensions versus qubit-only metadata

General-dimension metadata belongs in `SubsystemSpec` and `DimLayout`. Qubit-only metadata belongs in types such as `NumQubits`, `QubitIndex`, and `Qargs`.

The qubit-only interpretation is available only when the general dimensions are exactly all `2`. `qi-core` does not silently coerce arbitrary dimensions into qubit counts. If later crates require qubit-only semantics and receive non-qubit dimensions, they should return explicit errors such as `UnsupportedGeneralQuditForPauli`.

## Input/output layouts

Input and output dimensions are modeled explicitly through `DimLayout`. This avoids the common trap of overloading one dimension list to mean both domain and codomain. Future operator, state, and channel crates depend on this distinction.

## Product and overflow semantics

Total-dimension calculations use checked multiplication. Overflow is reported as a structured `QiError`, not as wraparound and not as a panic. This rule is foundational because every later dense representation will depend on size calculations.

