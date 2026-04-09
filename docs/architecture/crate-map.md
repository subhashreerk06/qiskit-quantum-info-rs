# Crate Map

## General-dimension core

### `qi-core`

`qi-core` owns repository-wide foundational contracts:

- subsystem dimensions
- shared shape validation
- canonical left-to-right subsystem ordering
- foundational error types that do not assume qubits

This crate must remain small and conservative because every mathematically serious crate depends on it.

### `qi-ops`

`qi-ops` will own operator-facing contracts for arbitrary subsystem dimensions. It is separate from `qi-states` and `qi-channels` because operators, states, and channels have different representation families, canonicalization rules, and likely performance tradeoffs.

### `qi-states`

`qi-states` will own statevector and density-operator semantics for arbitrary subsystem dimensions, including ordering and conversion contracts that are meaningful independent of circuit synthesis or Pauli structure.

### `qi-channels`

`qi-channels` will own completely-positive trace-preserving and related channel representations over arbitrary subsystem dimensions. It is split from `qi-ops` because channels need representation-specific invariants such as Kraus, Choi, superoperator, and Stinespring forms.

## Qubit-specific families

### `qi-pauli`

`qi-pauli` is explicitly qubit-specific. It should not become the back door through which qubit assumptions leak into arbitrary-dimension crates.

### `qi-clifford`

`qi-clifford` is also qubit-specific and is expected to host tableau-style and symplectic-facing structures. Its separation keeps qubit-only canonicalization rules from constraining the general-dimensional operator stack.

## Higher-level contracts

### `qi-observable`

`qi-observable` sits above representation-level operators and provides observable-specific contract boundaries.

### `qi-metrics`

`qi-metrics` owns distance, overlap, and comparison semantics. It is isolated so algorithmic precision and performance tradeoffs can be reviewed independently from representation storage.

### `qi-symmetry`

`qi-symmetry` centralizes canonicalization helpers and symmetry-related concepts that are shared across multiple mathematical domains.

### `qi-synthesis`

`qi-synthesis` hosts synthesis request and result contracts. Keeping it separate prevents circuit-construction concerns from polluting the representation crates.

## Integration surfaces

### `qi-capi`

`qi-capi` is the narrow C surface. It must expose only ABI-stable layouts and non-panicking entry points.

### `qi-py`

`qi-py` is the Python-facing policy crate. It remains intentionally narrow until the Rust semantic layer freezes enough to justify a broader binding.

## Support crates

### `qi-testkit`

`qi-testkit` provides deterministic randomized-test infrastructure and future differential-test support. It exists to prevent ad hoc randomness and inconsistent fixture generation across crates.

### `qi-bench`

`qi-bench` hosts benchmark definitions and benchmark-specific input generation so performance tracking stays explicit and reviewable.

### `xtask`

`xtask` provides repository orchestration commands for linting, testing, documentation builds, and benchmark smoke runs. The goal is a single auditable entry point for local and CI verification flows.

