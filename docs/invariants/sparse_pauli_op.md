# SparsePauliOp Invariants

## Storage model

`SparsePauliOp` stores:

- one shared qubit count
- a `PackedPauliRows` corpus
- one numeric coefficient per row

The row count and coefficient count must match exactly.

## Canonical ordering

Canonical row order is deterministic and frozen as:

1. lexicographic compare packed `z` words
2. then lexicographic compare packed `x` words
3. then compare the canonical phase residue
4. if two rows compare equal, stable APIs preserve the original order unless an
   explicit reduction step coalesces them

`argsort()` returns indices in that order with stable original-index tie
breaking. `sort()` applies the permutation. `simplify()` sorts first.

## Duplicate handling

Duplicates are exact row duplicates under the canonical ordering above. They are
coalesced by:

1. sorting
2. scanning contiguous equal rows
3. summing numeric coefficients
4. pruning zero coefficients under the supplied tolerance

Rows with the same support but different global phase are not duplicates unless
their entire canonical Pauli row matches.

## Coefficient semantics

Wave 3 stores coefficients as numeric `Complex64` values only. Symbolic storage
is intentionally not introduced yet because it would place avoidable branching
pressure on numeric hot paths. The public API is shaped so a future symbolic
mode can be added behind a storage abstraction without changing the row-wise
numeric kernel.

## Tolerance semantics

- `simplify(tol)` uses `tol` only for zero pruning after coalescing
- `chop(tol)` zeros small real and imaginary parts first, then simplifies
- `equiv(other, tol)` compares after algebraic subtraction and simplification

No hidden global tolerance is used.

## Deterministic grouping

`group_commuting()` operates on the implicit symplectic commutation graph in
canonical row order and performs deterministic first-fit grouping. It does not
materialize per-edge adjacency lists.

