import json
from pathlib import Path

import numpy as np
from qiskit.quantum_info import SparsePauliOp


def _fixture() -> dict:
    path = Path(__file__).parent / "fixtures" / "sparse_pauli_op_wave3.json"
    return json.loads(path.read_text())


def _pauli_sort_key(label: str) -> tuple[int, int, int]:
    phase = 0
    body = label
    if label.startswith("-i"):
        phase = 1
        body = label[2:]
    elif label.startswith("-"):
        phase = 2
        body = label[1:]
    elif label.startswith("i"):
        phase = 3
        body = label[1:]

    z_mask = 0
    x_mask = 0
    for qubit, axis in enumerate(body):
        if axis in {"Y", "Z"}:
            z_mask |= 1 << qubit
        if axis in {"X", "Y"}:
            x_mask |= 1 << qubit
        if axis == "Y":
            phase = (phase + 1) % 4
    return (z_mask, x_mask, phase)


def _canonicalized_terms(op: SparsePauliOp) -> tuple[list[str], list[list[float]]]:
    labels = list(op.paulis.to_labels())
    coeffs = [list(map(float, (complex(value).real, complex(value).imag))) for value in op.coeffs]
    ordered = sorted(zip(labels, coeffs), key=lambda item: _pauli_sort_key(item[0]))
    return [label for label, _ in ordered], [coeff for _, coeff in ordered]


def _num_qubits_from_label(label: str) -> int:
    if label.startswith("-i"):
        return len(label) - 2
    if label.startswith("-") or label.startswith("i"):
        return len(label) - 1
    return len(label)


def _reverse_bits(index: int, width: int) -> int:
    reversed_index = 0
    for offset in range(width):
        reversed_index = (reversed_index << 1) | ((index >> offset) & 1)
    return reversed_index


def _matrix_to_qi_core_order(matrix: np.ndarray, num_qubits: int) -> np.ndarray:
    if num_qubits <= 1:
        return matrix

    dim = 1 << num_qubits
    remapped = np.zeros_like(matrix)
    for row in range(dim):
        mapped_row = _reverse_bits(row, num_qubits)
        for col in range(dim):
            mapped_col = _reverse_bits(col, num_qubits)
            remapped[mapped_row, mapped_col] = matrix[row, col]
    return remapped


def test_sparse_pauli_op_fixture_schema_is_stable() -> None:
    fixture = _fixture()
    assert fixture["schema_version"] == 1
    assert fixture["cases"]


def test_qiskit_sparse_pauli_op_matches_wave3_fixture() -> None:
    fixture = _fixture()
    for case in fixture["cases"]:
        op = SparsePauliOp(case["labels"], np.array([complex(*coeff) for coeff in case["coeffs"]], dtype=np.complex128))
        simplified = op.simplify()
        labels, coeffs = _canonicalized_terms(simplified)
        assert labels == case["simplified_labels"]
        assert coeffs == case["simplified_coeffs"]
        groups = simplified.group_commuting()
        assert [len(group) for group in groups] == case["group_sizes"]
        num_qubits = _num_qubits_from_label(case["simplified_labels"][0]) if case["simplified_labels"] else 0
        matrix = _matrix_to_qi_core_order(simplified.to_matrix(), num_qubits)
        flattened = [[float(value.real), float(value.imag)] for value in matrix.reshape(-1)]
        assert flattened == case["dense_matrix"]
