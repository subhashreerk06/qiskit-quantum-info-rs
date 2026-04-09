# `qi-core` Semantic Surface

## Purpose

`qi-core` is the semantic base crate for the repository. Its job is not to host heavy numerical kernels. Its job is to freeze the metadata and trait contracts that every later crate depends on.

Wave 1 establishes the following as foundational:

- validated subsystem metadata
- qubit-specific indexing and qargs metadata
- tolerance semantics
- canonical ordering descriptors
- modular phase wrappers
- granular public errors
- foundational semantic traits

## Why these types live in `qi-core`

These are cross-cutting semantics rather than representation-specific algorithms. If they were introduced later in operator, state, or Pauli crates, the dependency graph would force those higher-level crates to become de facto foundations.

By freezing them in `qi-core`, later crates can depend downward without circular design pressure.

## What does not belong here

`qi-core` intentionally does not contain:

- dense matrix implementations
- sparse representation engines
- Clifford tableaus
- Pauli algebra kernels
- channel representation conversions

Those belong in later crates once the foundational semantics are stable.

## Canonical ordering foundations

`qi-core` freezes canonical ordering foundations but not every future canonical form. The important distinction is:

- `qi-core` defines the basic rules, such as left-to-right subsystem order, ascending qargs order, and least non-negative modular phases
- later crates extend these foundations with representation-specific normal forms

That separation keeps the base crate stable while still allowing richer canonicalization later.
