# Global Invariants and Canonicalization Policy

## Determinism

All algorithms in this repository are deterministic by default. If a future algorithm admits randomized variants, the deterministic form remains the default surface and any randomized behavior must be explicitly parameterized by a seed or deterministic testkit object.

This policy exists for three reasons:

1. Differential testing against Qiskit requires reproducible failures.
2. FFI and Python surfaces are easier to reason about when hidden nondeterminism is absent.
3. Canonicalization rules cannot be defended upstream if equal mathematical inputs can yield different normal forms.

## Canonical subsystem ordering

The repository adopts a canonical left-to-right subsystem ordering. Public types that store per-subsystem data must state whether index `0` refers to the leftmost logical subsystem and must preserve that order in iteration, serialization, hashing, and equality.

No crate may invent its own subsystem ordering convention without documenting that divergence here and in the crate-level docs. Wave 0 establishes one ordering specifically to prevent later cross-crate drift.

## General dimensions versus qubit-only domains

The dense operator/state/channel stack must support arbitrary positive subsystem dimensions. Qubit-specific families are valid only in dedicated crates such as `qi-pauli` and `qi-clifford`.

General-dimension crates must not:

- silently coerce dimensions to powers of two
- assume subsystem dimension `2`
- use qubit-oriented naming when semantics are dimension-agnostic

Qubit-specific crates must document that they are qubit-only and must not imply broader dimensional validity.

## Canonical forms

A public type is not considered complete unless its canonical form is documented. In Wave 0 the canonical forms are intentionally modest but explicit:

- dimension lists are canonical as owned left-to-right sequences of strictly positive dimensions
- qubit-specific words are canonical as owned left-to-right sequences over explicitly enumerated qubit symbols
- shape descriptors are canonical when they store validated dimensions and representation tags without hidden reordering
- C-facing ABI values are canonical when they use fixed-width or layout-stable representations only

Future mathematical canonicalization rules, such as phase normalization or tableau row ordering, must extend this document before implementation lands.

## Panic-safety

Library crates must not rely on `unwrap()` or `expect()`. Panics must not cross the FFI boundary. Public APIs should prefer explicit error returns when validation can fail, and each public type must state whether its methods can panic. The default standard for production crates in this repository is panic-free validation and query APIs.

## Compatibility policy

The semantic reference line is Qiskit `2.3.x`. Compatibility means matching validated mathematical behavior and canonicalization rules where those are externally observable. It does not require reproducing Python's object model or implementation accidents.

