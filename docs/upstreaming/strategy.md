# Upstreaming Strategy

## Objective

The repository should be absorbable into Qiskit incrementally, with each accepted crate requiring minimal redesign. That implies crate boundaries aligned with stable mathematical concepts rather than local implementation convenience.

## Incremental absorption path

The expected upstream path is:

1. `qi-core` as a validated dimensionality and shape substrate.
2. general-dimension representation crates such as `qi-ops`, `qi-states`, and `qi-channels`.
3. qubit-specific families such as `qi-pauli` and `qi-clifford`.
4. narrow C ABI exposure once Rust semantics are stable enough to freeze.
5. Python integration that can substitute backend implementations without changing mathematical meaning.

This order mirrors the repository's strategic assumption that Qiskit will oxidize more core logic and expose it through a constrained interoperability layer.

## Why C comes before broad Python exposure

The C ABI is a better stability forcing function than Python wrappers. A C boundary demands explicit layout, ownership, error, and panic-safety rules. If the semantic core cannot survive that pressure, broad Python bindings would only hide the instability rather than solve it.

## Version and compatibility policy

The initial compatibility target is Qiskit `2.3.x`. The repository may expose Rust-native types with stronger invariants than Python-level classes, but public semantics must still correspond to Qiskit's mathematical behavior. If a future divergence is intentional, it must be documented in `docs/architecture` and `docs/invariants` before code relying on the divergence lands.

## Review and maintenance implications

Crates are kept small enough that upstream maintainers can review them independently:

- core invariants in one review stream
- arbitrary-dimension math in another
- qubit-specific algebra in another
- C/Python projection in yet another

This structure is more likely to survive upstream review than a single large crate with mixed concerns.

