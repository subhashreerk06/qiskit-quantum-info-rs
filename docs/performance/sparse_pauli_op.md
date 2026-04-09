# SparsePauliOp Performance Notes

## Numeric kernel first

Wave 3 keeps `SparsePauliOp` purely numeric. This avoids polluting simplify,
compose, matrix conversion, and grouping kernels with symbolic dispatch or
branch-heavy coefficient handling.

## Simplify path

The simplify path is:

1. compute a deterministic argsort over packed symplectic rows
2. gather rows once into sorted order
3. perform a single segmented reduction over contiguous equal rows
4. prune near-zero coefficients

The expensive step is sorting. After that, duplicate-heavy corpora reduce in a
single linear scan.

## Grouping path

Commuting groups are constructed from the implicit symplectic graph without
per-edge heap allocation. The algorithm checks compatibility against existing
groups in stable order and appends to the first compatible group.

This is not a maximal-clique solver. It is a deterministic production grouping
strategy chosen for predictable behavior and controlled allocation.

## Dense conversion

Dense conversion is explicitly guarded to small qubit counts. It is intended for
correctness, interoperability, and small-instance downstream use, not as a
large-instance sparse kernel.

## Large corpora

The benchmarks include a 100k-term coefficient scan to ensure the container
shape stays linear and avoids per-term object cloning pressure in simple hot
paths.

