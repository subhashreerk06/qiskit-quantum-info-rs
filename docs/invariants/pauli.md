# Pauli Canonicalization and Ordering

## Internal representation

`qi-pauli` uses packed symplectic storage as its canonical internal form:

`(-i)^phase Z^z X^x`

where:

- `phase` is a canonical residue modulo `4`
- `z` is a packed bit-vector over qubits
- `x` is a packed bit-vector over qubits
- qubit `k` is stored in bit `k` of the packed word stream

Dense labels are never the canonical internal representation. They are strict I/O.

## Phase convention

The phase convention is frozen as:

- `0` => `1`
- `1` => `-i`
- `2` => `-1`
- `3` => `i`

This choice makes `Y` naturally representable as:

`Y = (-i)^1 Z X`

and keeps composition cheap because the sign contribution from symplectic multiplication becomes an additive `+2` modulo `4`.

## Dense-label grammar

The accepted dense-label grammar is:

- optional prefix in `{ "", "-", "i", "-i" }`
- followed by zero or more qubit symbols in `{ I, X, Y, Z }`

Examples:

- `""` is the zero-qubit identity
- `XYZ` is a three-qubit Pauli
- `-iYY` is valid

Whitespace, lowercase letters, and unknown symbols are rejected.

## Label order

Label order is canonical left-to-right qubit order. The first character is logical qubit `0`, the second character is logical qubit `1`, and so on. Internal bit positions use the same logical ordering.

## Sparse-input canonicalization

Sparse Pauli input is canonical only when:

- indices are strictly ascending
- indices are duplicate-free
- all indices are in range
- only non-identity axes are supplied

Identity axes are rejected instead of silently dropped. Sparse constructors are not allowed to "clean up" malformed sparse input.

## Equality and hashing

Equality and hashing are defined on canonical packed symplectic data:

- same qubit count
- same canonical phase residue
- same canonical packed `z` words
- same canonical packed `x` words

Because all public constructors and mutating operations preserve canonicalization, `Eq` and `Hash` are stable and deterministic.

## Packed row order

`PackedPauliRows` stores rows in stable row-major order:

- row `r` occupies words `[r * words_per_row .. (r + 1) * words_per_row)` in both `z_words` and `x_words`
- `phase[r]` is the row phase

This ordering is part of the public contract and must not drift silently.

