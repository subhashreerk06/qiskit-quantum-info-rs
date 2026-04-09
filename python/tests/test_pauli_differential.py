import json
from pathlib import Path

from qiskit.quantum_info import Pauli


def _load_fixture() -> dict:
    fixture_path = Path(__file__).parent / "fixtures" / "pauli_wave2.json"
    return json.loads(fixture_path.read_text())


def test_pauli_fixture_schema_is_stable() -> None:
    fixture = _load_fixture()
    assert fixture["schema_version"] == 1
    assert fixture["cases"]


def test_qiskit_parses_wave2_pauli_fixture_labels() -> None:
    fixture = _load_fixture()
    for case in fixture["cases"]:
        qiskit_pauli = Pauli(case["label"])
        assert qiskit_pauli.to_label() == case["label"]
        assert qiskit_pauli.z.astype(int).tolist() == [int(bit) for bit in reversed(case["z_bits"])]
        assert qiskit_pauli.x.astype(int).tolist() == [int(bit) for bit in reversed(case["x_bits"])]
