#!/usr/bin/env bash
set -euo pipefail

python -m pip install --upgrade pip
python -m pip install -e ./python "qiskit==2.3.*" pytest
pytest python/tests

