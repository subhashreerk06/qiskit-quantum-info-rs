# Qargs Semantics

## Scope

`qi-core` freezes qargs as canonical metadata for addressing qubit subsets. This document defines the semantics that later crates must inherit rather than reinterpret.

## Canonical form

Qargs are canonical when they are stored as a strictly ascending sequence of logical qubit indices with no duplicates. The repository does not silently sort or deduplicate qargs. Non-canonical input is rejected.

This rule exists to keep three things stable:

1. equality and hashing of qargs-bearing objects
2. error reporting for subset composition and permutation
3. FFI and Python projection, where implicit canonicalization can hide bugs

## Empty qargs

The empty qargs list is valid and denotes the empty qubit selection. It is not an error by itself. Whether an empty selection is meaningful for a specific higher-level operation is left to the calling crate, but the metadata form is still canonical.

## Bounds semantics

Canonical qargs are not automatically tied to a specific qubit count. Bounds are checked only when a qargs list is validated against an object or layout with a known qubit count. This keeps `qi-core` lightweight while still freezing the metadata rules.

## Permutations

Permutation APIs that operate on qargs must document whether their permutation acts on:

- positions within the qargs list, or
- absolute logical qubit indices

`qi-core` uses position permutations for `Qargs::permute`. After permutation, the result is revalidated against canonical ascending order. A permutation that would produce non-canonical qargs is rejected rather than silently resorted.

