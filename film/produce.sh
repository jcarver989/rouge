set -eu
cd "$(dirname "$0")"
mkdir -p build
uv venv --allow-existing --python 3.12 .venv
uv pip install -r requirements.txt
for asset in kokoro-v1.0.onnx voices-v1.0.bin; do
    if [ ! -s "build/$asset" ]; then
        curl -fLsS --retry 2 "https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.0/$asset" -o "build/$asset.tmp"
        mv "build/$asset.tmp" "build/$asset"
    fi
done
shasum -a 256 -c models.sha256
export RUSTC_WRAPPER='' CARGO_TARGET_DIR="$PWD/../target"
cargo test --manifest-path demo/Cargo.toml --workspace
cargo build --manifest-path demo/Cargo.toml --workspace --bins
cargo build -p rouge-cli --target-dir ../target
rm -rf build/photo build/canvas build/bug build/fixed build/amp
../target/debug/reel-photo
.venv/bin/python reel.py photo
../target/debug/reel-canvas
../target/debug/reel-amp
.venv/bin/python session.py
.venv/bin/python narration.py
.venv/bin/python score.py
.venv/bin/python mix.py
.venv/bin/python master.py
.venv/bin/python player.py
