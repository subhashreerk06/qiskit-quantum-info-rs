#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
//! Packed symplectic Pauli kernel.
//!
//! `qi-pauli` is the first mathematically serious subsystem in the repository.
//! Its canonical internal representation is packed symplectic:
//! `(-i)^phase Z^z X^x`, with `z` and `x` stored in packed `u64` words.
//! Dense labels exist only as strict parsing and serialization I/O.

pub mod axis;
pub mod clifford;
pub mod packed;
pub mod pauli;
pub mod pauli_list;
pub mod sparse_op;

pub use axis::PauliAxis;
pub use clifford::CliffordPauliAction;
pub use packed::{PackedPauliRowRef, PackedPauliRows};
pub use pauli::{Pauli, MAX_DENSE_MATRIX_QUBITS};
pub use pauli_list::PauliList;
pub use sparse_op::{SparsePauliOp, SparsePauliTerm};
