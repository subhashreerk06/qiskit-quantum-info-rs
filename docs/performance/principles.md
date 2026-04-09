# Performance Principles

## Correctness precedes optimization

This repository optimizes in the following order:

1. semantic correctness
2. upstream absorbability
3. deterministic behavior
4. performance
5. API clarity
6. testability

Performance work that undermines canonicalization or makes invariants implicit is not acceptable.

## Explicit cost models

Public types and algorithms should document complexity notes close to the API boundary. The purpose is not to promise micro-optimizations in Wave 0, but to ensure cost surfaces are visible before broad semantics land.

Examples:

- dimension-list validation is linear in the number of subsystems
- shape queries should be constant time after construction
- canonicalization passes must state whether they allocate or reorder data

## Benchmark strategy

Benchmarks belong in `qi-bench`, not scattered ad hoc through production crates. Each benchmark should:

- use deterministic inputs
- state which invariant or performance question it exercises
- remain small enough to run in CI smoke mode when requested

Future regression tracking can expand on this base without changing crate responsibilities.

## Allocation discipline

The repository favors validated owned representations at public boundaries because they make invariants explicit and simplify FFI/Python projection. Internal optimization may later introduce borrowing and arena-based storage where those changes are justified by measurement and do not weaken semantics.

## FFI and Python cost awareness

Cross-language surfaces must optimize for stability first. Avoiding redundant copies is important, but not at the cost of exposing unstable layouts or lifetime traps. It is acceptable for the Rust core to have richer internal representations than the C and Python layers in the early waves.

