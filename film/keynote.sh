set -eu
cd "$(dirname "$0")"
mkdir -p build/altitude/build/keynote
uv venv --allow-existing --python 3.12 .venv
grep -v '^kokoro-' requirements.txt | uv pip install -r -
export RUSTC_WRAPPER='' CARGO_TARGET_DIR="$PWD/../target"
cargo build --manifest-path demo/Cargo.toml --bin reel-photo --bin reel-canvas --bin daybreak --bin reel-daybreak
.venv/bin/python -m keynote.lock
(
    export FILM_UHD=1
    cd build/altitude
    ../../../target/debug/reel-photo
    ROUGE_SCRIPT=../../keynote/daybreak.steps ROUGE_SHOTS=build/keynote ../../../target/debug/daybreak
    ../../../target/debug/reel-daybreak
    ../../../target/debug/reel-canvas canvas
)
.venv/bin/python -m keynote.layouts
.venv/bin/python -m keynote.landscape
blender=${BLENDER:-$(command -v blender || echo /Applications/Blender.app/Contents/MacOS/Blender)}
"$blender" --background --factory-startup --python-exit-code 1 -P keynote/studio.py
if [ "${RESCORE:-0}" = 1 ]; then
    .venv/bin/python -m keynote.score
fi
.venv/bin/python -m keynote.film
.venv/bin/python -m keynote.player
