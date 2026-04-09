from qiskit_quantum_info_rs import SUPPORTED_QISKIT_SERIES, supports_qiskit_version


def test_supported_series_is_frozen() -> None:
    assert SUPPORTED_QISKIT_SERIES == "2.3.*"


def test_version_match_policy() -> None:
    assert supports_qiskit_version("2.3.4")
    assert not supports_qiskit_version("2.4.0")

