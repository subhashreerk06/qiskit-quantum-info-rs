# Architecture Overview

## Intent

This repository exists to host a Rust-native quantum-information core that can plausibly become part of Qiskit's long-term implementation substrate. The design target is not "Rust bindings around Python semantics" and not "Python API first". Instead, the repository establishes semantics in Rust, then projects those semantics through a constrained C ABI, and only then broadens Python exposure.

That sequencing matters for upstream absorbability. Qiskit maintainers need a semantic core with explicit invariants, deterministic canonicalization rules, and crate boundaries that map to distinct maintainership and review concerns. A Python-first design would reverse those priorities and make the Rust layer a compatibility detail instead of the authoritative implementation.

## Three-surface architecture

The eventual public architecture has three surfaces:

1. Rust API: the canonical semantic layer and internal composition point.
2. C ABI: a stability-oriented interoperability layer for compiled-language consumers and future upstream embedding.
3. Python binding layer: a constrained translation layer used after semantics stabilize, initially for differential testing and backend substitution experiments.

Only the Rust layer is allowed to grow first. The C ABI grows after the Rust semantics have a stable canonical form, and the Python layer grows after both the Rust and C surfaces have proven they can carry those semantics without hidden reinterpretation.

## Why the repository is split into crates

The split is driven by mathematical boundaries and likely upstream integration seams:

- General subsystem-dimension primitives belong in `qi-core`.
- Dense operator/state/channel logic for arbitrary subsystem dimensions belongs in separate crates because those domains evolve at different rates and have different canonical forms.
- Qubit-specific families such as Pauli and Clifford are deliberately separated to avoid contaminating arbitrary-dimension APIs with qubit assumptions.
- FFI and Python surfaces are isolated because they optimize for stability and interoperability, not for internal expressiveness.
- Test and benchmark support are isolated so verification infrastructure can evolve without polluting production crates.

This partitioning permits incremental adoption by Qiskit. Upstream can absorb the dimensionality core, then operators, then states and channels, without accepting Python or FFI policy at the same time.

## Semantic freeze policy

Broad FFI and Python exposure is deferred until the Rust semantics are stable enough that canonicalization, ordering, shape validation, and error contracts are not still moving. The repository therefore accepts a temporary asymmetry: the Rust layer may be richer than the FFI and Python layers for a substantial period.

This is intentional. It avoids locking unstable internal representations into public cross-language contracts.

## Compatibility and version policy

The initial behavioral target is Qiskit `2.3.x`. Compatibility is semantic, not source-identical. Where Rust-native types impose stronger invariants than Python objects, the Rust semantics should still round-trip to the same mathematical meaning and canonical ordering.

MSRV is pinned to Rust `1.85` because this repository is meant to be upstreamable and reproducible. The Python layer targets Python `3.10+`. Phase one focuses on UNIX platforms; Windows support is desirable but not a blocker for the early waves.

