#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
mkdir -p build
uv venv --allow-existing --python 3.12 .venv
uv pip install -r requirements.txt
bash capture.sh
RUSTC_WRAPPER='' cargo build -p rouge-cli --target-dir ../target
.venv/bin/python session.py
.venv/bin/python planes.py
bash stack.sh
RUSTC_WRAPPER='' cargo test --manifest-path demo/Cargo.toml --target-dir ../target
.venv/bin/python pulse.py
.venv/bin/python higher.py
.venv/bin/python master.py
.venv/bin/python player.py
