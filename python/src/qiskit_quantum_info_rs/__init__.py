"""Python differential-test harness for qiskit-quantum-info-rs.

This package is intentionally narrow in Wave 0. It publishes compatibility
metadata and helper functions for differential-test orchestration without
claiming that the Rust semantic surface is ready for broad Python binding.
"""

SUPPORTED_QISKIT_SERIES = "2.3.*"
"""Pinned Qiskit series used by the Wave 0 differential harness."""


def supports_qiskit_version(version: str) -> bool:
    """Return whether ``version`` belongs to the supported Qiskit series."""
    return version.startswith("2.3.")

