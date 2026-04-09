# qiskit-quantum-info-rs

`qiskit-quantum-info-rs` is a Rust-native quantum-information core intended to be a plausible upstream substrate for Qiskit, not a thin Rust wrapper around Python `qiskit.quantum_info` and not a compatibility veneer over another Rust project.

The repository is deliberately layered around one semantic engine and three public surfaces:

1. Native Rust crates for implementation quality, internal composition, and serious Rust users.
2. A narrow C ABI that can be stabilized for compiled-language integration and future upstream exposure.
3. Python bindings only after Rust semantics are stable enough to support differential testing and eventual backend substitution.

## Compatibility targets

- Initial semantic target: Qiskit `2.3.x`.
- MSRV: Rust `1.85`.
- Python support for bindings and differential harnesses: Python `3.10+`.
- Platform priority: UNIX-first; Windows support is not a phase-one gate.

## Non-goals for Wave 0

- No broad quantum-information API surface yet.
- No fake implementation of mathematically serious routines.
- No Python-first architecture.
- No unstable Rust layout exposed through the C surface.

Wave 0 freezes engineering rules, repository shape, crate boundaries, and canonicalization policy before algorithmic work starts.

## Crate map

- `qi-core`: shared dimensionality, shape, and error contracts.
- `qi-pauli`: qubit-specific Pauli family types and canonicalization rules.
- `qi-ops`: dense operator shape and operator-level contracts for arbitrary subsystem dimensions.
- `qi-observable`: observable-facing contracts that sit above operators.
- `qi-states`: state shape and representation contracts for arbitrary subsystem dimensions.
- `qi-channels`: channel shape and representation contracts for arbitrary subsystem dimensions.
- `qi-clifford`: qubit-specific Clifford-family contracts.
- `qi-metrics`: distance and overlap API contracts.
- `qi-symmetry`: symmetry and canonicalization helpers.
- `qi-synthesis`: synthesis-facing request and result contracts.
- `qi-capi`: C ABI boundary and stable surface declarations.
- `qi-py`: Python binding policy crate; semantics remain subordinate to Rust.
- `qi-testkit`: deterministic randomized-test support and future differential harness utilities.
- `qi-bench`: benchmark harnesses and benchmark input definitions.
- `xtask`: repository orchestration commands for CI and local verification.

## Roadmap alignment

The repository is split so Qiskit can absorb crates incrementally rather than requiring a monolithic redesign. The general-dimension stack (`qi-core`, `qi-ops`, `qi-states`, `qi-channels`) is kept separate from qubit-specific families (`qi-pauli`, `qi-clifford`, sparse or tableau-oriented work) so future upstreaming can preserve mathematically valid boundaries.

Semantics are expected to freeze in Rust first. The C ABI broadens only after those semantics become stable, and Python broadens only after the Rust and C surfaces are defensible.

Further detail is documented in:

- `docs/architecture/overview.md`
- `docs/architecture/crate-map.md`
- `docs/invariants/global.md`
- `docs/performance/principles.md`
- `docs/upstreaming/strategy.md`

